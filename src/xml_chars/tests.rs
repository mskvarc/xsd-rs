use crate::{
    scan::fault::{Expected, Fault},
    xml_chars::{AllowedControls, character, is_char, is_name_char, is_name_start_char, open_characters, string},
};
use alloc::{format, vec::Vec};
use core::{hint::black_box, ops::RangeInclusive};
use std::time::{Duration, Instant};

/// `Char` as XML 1.0 (Fifth Edition) section 2.2 prints it.
const CHAR: &str = "#x9 | #xA | #xD | [#x20-#xD7FF] | [#xE000-#xFFFD] | [#x10000-#x10FFFF]";

/// `NameStartChar` as XML 1.0 (Fifth Edition) section 2.3 prints it.
const NAME_START_CHAR: &str = r#"":" | [A-Z] | "_" | [a-z] | [#xC0-#xD6] | [#xD8-#xF6] | [#xF8-#x2FF] | [#x370-#x37D] | [#x37F-#x1FFF] | [#x200C-#x200D] | [#x2070-#x218F] | [#x2C00-#x2FEF] | [#x3001-#xD7FF] | [#xF900-#xFDCF] | [#xFDF0-#xFFFD] | [#x10000-#xEFFFF]"#;

/// What `NameChar` adds to `NameStartChar`, as XML 1.0 (Fifth Edition) section 2.3 prints it.
const MORE_NAME_CHARS: &str = r#""-" | "." | [0-9] | #xB7 | [#x0300-#x036F] | [#x203F-#x2040]"#;

/// The code points of a production that is printed as alternatives of characters and ranges.
fn ranges(production: &str) -> Vec<RangeInclusive<u32>> {
    let code_point = |text: &str| match text.strip_prefix("#x") {
        Some(digits) => u32::from_str_radix(digits, 16).unwrap(),
        None => u32::from(text.chars().next().unwrap()),
    };
    let range = |part: &str| {
        let part = part.trim_matches(['[', ']', '"']);
        let (first, last) = part.split_once('-').filter(|(first, _)| !first.is_empty()).unwrap_or((part, part));
        code_point(first)..=code_point(last)
    };
    production.split(" | ").map(range).collect()
}

/// Compares a predicate with productions at every code point that a `char` can have.
fn assert_class(is_member: fn(char) -> bool, productions: &[&str]) {
    let ranges = productions.iter().flat_map(|production| ranges(production)).collect::<Vec<_>>();
    for character in '\0'..=char::MAX {
        let expected = ranges.iter().any(|range| range.contains(&u32::from(character)));
        assert_eq!(is_member(character), expected, "U+{:04X}", u32::from(character));
    }
}

#[test]
fn ch_1_every_code_point_against_char() {
    assert_class(is_char, &[CHAR]);
    let refused = '\0'..=char::MAX;
    for character in refused.filter(|character| u32::from(*character) < 0x100 || u32::from(*character) > 0xEFFF) {
        let literal = format!("0123456789abcdef{character}");
        let expected = if is_char(character) {
            Ok(())
        } else {
            Err(Fault {
                position: 16,
                reason: Expected::XmlCharacter,
            })
        };
        assert_eq!(string(&literal), expected, "U+{:04X}", u32::from(character));
    }
}

#[test]
fn ch_2_every_code_point_against_name_start_char() {
    assert_class(is_name_start_char, &[NAME_START_CHAR]);
}

#[test]
fn ch_3_every_code_point_against_name_char() {
    assert_class(is_name_char, &[NAME_START_CHAR, MORE_NAME_CHARS]);
}

#[test]
fn ch_6_no_control_character_that_only_xml_1_1_allows_is_read() {
    // XML 1.1 (Second Edition) section 2.2 allows U+0001 to U+001F.
    for character in '\u{1}'..='\u{1f}' {
        assert_eq!(is_char(character), matches!(character, '\t' | '\n' | '\r'), "U+{:04X}", u32::from(character));
    }
}

#[test]
fn a_string_is_refused_at_its_first_character_that_xml_forbids() {
    assert_eq!(string("a\tb\nc\r\u{85}\u{ff21}\u{fffd}\u{1d11e}"), Ok(()));
    let texts = [
        (format!("{}\u{ffff}\0", "\u{ff21}".repeat(40)), 120),
        (format!("{}\u{fffe}", "\t\n\u{ff21}ab".repeat(20)), 140),
        (format!("{}\t\u{1}", "\t\tabcdefghijklmnopqrst".repeat(3)), 67),
    ];
    for (text, position) in texts {
        let reason = Expected::XmlCharacter;
        assert_eq!(string(&text), Err(Fault { position, reason }), "{text:?}");
    }
}

/// The time of the shortest of several runs. Other work on the machine can only slow a run down.
fn shortest(run: impl Fn()) -> Duration {
    let time = || {
        let start = Instant::now();
        (0..20).for_each(|_| run());
        start.elapsed()
    };
    (0..7).map(|_| time()).min().unwrap()
}

#[test]
fn cost_1_a_text_of_open_characters_costs_what_the_check_of_each_does() {
    /// The characters that XML allows, each at its byte offset.
    fn check(position: usize, found: char) -> Result<(), Fault> {
        character(position, black_box(found))
    }
    // The class leaves the characters open that end each of these pieces.
    for piece in ["\u{ffc6}", "a\u{ffc6}", "abcdefgh\u{ffc6}"] {
        let text = piece.repeat(1_000);
        let each = || assert_eq!(text.char_indices().try_for_each(|(position, found)| check(position, found)), Ok(()));
        let kernel = || assert_eq!(open_characters::<AllowedControls, Fault>(black_box(&text), 0, check), Ok(()));
        // A kernel for each open character takes about five times as long. A bad ratio is measured again.
        let is_alike = (0..20).any(|_| shortest(kernel) < 3 * shortest(each));
        assert!(is_alike, "{piece:?} and so on");
    }
}
