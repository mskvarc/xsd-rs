//! `xs:hexBinary` and `xs:base64Binary`.

use crate::{literals::fault, registry::assert_countless_without_order};
use std::{collections::HashSet, hash::Hash};
use xsd_rs::{
    Datatype,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::Lexical,
};

/// The characters that stand for six bits each in `xs:base64Binary`, in the order of their code points.
const ALPHABET: &str = "+/0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// The octets of a literal.
fn octets<T: XsdType + Into<Vec<u8>>>(literal: &str) -> Vec<u8> {
    xsd_rs::parse::<T>(literal).unwrap().into()
}

/// The canonical representation of the value of a literal.
fn canonical<T: XsdType>(literal: &str) -> String {
    xsd_rs::parse::<T>(literal).unwrap().to_string()
}

/// Sequences of octets of every length up to 100, and some that are longer than what is read or written at once.
fn sequences() -> impl Iterator<Item = Vec<u8>> {
    let octet = |index: usize| u8::try_from(index * 151 % 256).unwrap();
    (0..=100)
        .chain([255, 512, 513, 767, 768, 769, 1023, 1024, 1025, 5000])
        .map(move |length| (0..length).map(octet).collect())
}

/// Asserts that any sequence of octets is a value of `T`, and that its text reads back as the same octets.
fn assert_values<T: XsdType + From<Vec<u8>> + Into<Vec<u8>> + AsRef<[u8]>>() {
    for sequence in sequences() {
        let value = T::from(sequence.clone());
        assert_eq!(value.as_ref(), sequence);
        assert_eq!(octets::<T>(&value.to_string()), sequence);
    }
}

/// Asserts that the values of the literals are equal and identical exactly where the literals stand in one group.
fn assert_equality<T: XsdType + Eq + Hash>(groups: &[&[&str]]) {
    let read = |literal: &str| xsd_rs::parse::<T>(literal).unwrap();
    for (index, group) in groups.iter().enumerate() {
        for (other_index, others) in groups.iter().enumerate() {
            for (first, second) in group.iter().flat_map(|first| others.iter().map(move |second| (first, second))) {
                let (value, other) = (read(first), read(second));
                let is_same = index == other_index;
                assert_eq!((value == other, value.identical(&other)), (is_same, is_same), "{first:?} and {second:?}");
            }
        }
    }
    let values = groups.iter().flat_map(|group| group.iter()).map(|literal| read(literal));
    assert_eq!(values.collect::<HashSet<_>>().len(), groups.len());
}

/// Characters outside of `allowed` whose octets are, with those of `allowed`, all that a text can hold.
fn characters_of_every_octet_outside(allowed: &str) -> Vec<char> {
    let mut octets = HashSet::new();
    let has_new_octet = |character: &char| {
        let known = octets.len();
        octets.extend(character.encode_utf8(&mut [0; 4]).bytes());
        octets.len() > known
    };
    let mut characters = ('\0'..=char::MAX).filter(has_new_octet).collect::<Vec<_>>();
    // UTF-8 never has the octets 0xC0, 0xC1 and 0xF5 to 0xFF.
    assert_eq!(octets.len(), 256 - 13);
    characters.retain(|character| !allowed.contains(*character));
    characters
}

/// The lengths around `blocks`, which a codec reads at once, for literals in groups of `group` characters.
fn lengths_around(blocks: &[usize], group: usize) -> impl Iterator<Item = usize> {
    blocks.iter().flat_map(move |block| [block - group, *block, block + group])
}

/// Asserts that each of `others` is refused at each of `places` in a literal whose characters are `step` octets apart.
///
/// It replaces as many characters as it has octets, so the length alone never gives the text away.
fn assert_refused_at<T: XsdType>(literal: &str, step: usize, places: impl Iterator<Item = usize>, others: &[char]) {
    assert_eq!(fault::<T>(literal), None);
    for place in places {
        for other in others {
            let end = place + (other.len_utf8() - 1) * step + 1;
            let Some((start, end)) = literal.get(..place).zip(literal.get(end..)) else {
                continue;
            };
            let text = format!("{start}{other}{end}");
            assert_eq!(fault::<T>(&text), Some(place), "{text:?}");
        }
    }
}

#[test]
fn hex_1_a_value_is_any_sequence_of_octets() {
    assert_values::<HexBinary>();
}

#[test]
fn hex_2_a_literal_is_two_digits_for_each_octet() {
    for literal in ["", "0FB7", "0fb7", "00", "0fB7aA"] {
        assert_eq!(fault::<HexBinary>(literal), None, "{literal:?}");
    }
    for (text, position) in [
        ("0", 1),
        ("0FB", 3),
        ("0x0F", 1),
        ("0F B7", 2),
        ("GG", 0),
        (" 0F", 0),
        ("0F ", 2),
        ("0F\n", 2),
        ("\u{ff10}\u{ff11}", 0),
        ("0\u{e9}", 1),
    ] {
        assert_eq!(fault::<HexBinary>(text), Some(position), "{text:?}");
    }
    let accepted = ('\0'..=char::MAX).filter(|character| Lexical::<HexBinary>::new(&format!("0{character}")).is_ok());
    assert_eq!(accepted.collect::<String>(), "0123456789ABCDEFabcdef");
}

#[test]
fn hex_2_a_fault_is_found_at_any_place() {
    for length in 1..=200 {
        let digits = "a7".repeat(length).split_off(length);
        let end = (length % 2 == 1).then_some(length);
        assert_eq!(fault::<HexBinary>(&digits), end, "{length} digits");
        for position in 0..length {
            let mut text = digits.clone();
            text.replace_range(position..=position, "g");
            assert_eq!(fault::<HexBinary>(&text), Some(position), "{text}");
        }
    }
}

#[test]
fn hex_2_no_other_octet_passes_at_any_place() {
    let others = characters_of_every_octet_outside("0123456789ABCDEFabcdef");
    for length in lengths_around(&[16, 32, 64, 128], 2).chain([194]) {
        assert_refused_at::<HexBinary>(&"a7".repeat(length / 2), 1, 0..length, &others);
    }
}

/// A codec reads more than 1 KiB of octets in a loop of its own.
#[test]
fn hex_2_no_other_octet_passes_at_the_start_or_the_end_of_a_long_literal() {
    let others = characters_of_every_octet_outside("0123456789ABCDEFabcdef");
    let length = 2178;
    assert_refused_at::<HexBinary>(&"a7".repeat(length / 2), 1, (0..130).chain(length - 130..length), &others);
}

#[test]
fn hex_3_the_first_digit_of_an_octet_gives_the_high_bits() {
    assert_eq!(octets::<HexBinary>("0FB7"), [0b0000_1111, 0b1011_0111]);
    let digits = ["0123456789abcdef", "0123456789ABCDEF"].map(|digits| digits.chars().collect::<Vec<_>>());
    for octet in 0..=u8::MAX {
        let (high, low) = (usize::from(octet / 16), usize::from(octet % 16));
        for (first, second) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let literal = String::from_iter([digits[first][high], digits[second][low]]);
            assert_eq!(octets::<HexBinary>(&literal), [octet], "{literal}");
        }
    }
}

#[test]
fn hex_4_the_canonical_digits_are_of_upper_case() {
    for (literal, expected) in [("0fb7", "0FB7"), ("0FB7", "0FB7"), ("", ""), ("abcdefABCDEF", "ABCDEFABCDEF")] {
        assert_eq!(canonical::<HexBinary>(literal), expected);
    }
    for sequence in sequences() {
        let text = HexBinary::from(sequence.clone()).to_string();
        assert_eq!(text.len(), 2 * sequence.len());
        for (digits, octet) in text.as_bytes().chunks(2).zip(sequence) {
            assert_eq!(digits, format!("{octet:02X}").as_bytes());
        }
    }
}

#[test]
fn hex_5_two_values_are_equal_when_their_octets_are_the_same() {
    assert_equality::<HexBinary>(&[&[""], &["00"], &["0000"], &["0fb7", "0FB7", "0fB7"], &["0fb8"], &["b70f"]]);
}

#[test]
fn hex_8_the_sequences_are_countless_and_without_an_order() {
    assert_countless_without_order(Datatype::HexBinary);
}

#[test]
fn b64_1_a_value_is_any_sequence_of_octets() {
    assert_values::<Base64Binary>();
}

#[test]
fn b64_2_a_literal_holds_66_characters_and_no_other() {
    let accepted = |start: &str, end: &str| {
        let is_accepted = |character: &char| Lexical::<Base64Binary>::new(&format!("{start}{character}{end}")).is_ok();
        ('\0'..=char::MAX).filter(is_accepted).collect::<String>()
    };
    assert_eq!(accepted("AQI", ""), ALPHABET.replace("9A", "9=A"));
    assert_eq!(accepted("AQ", "D"), ALPHABET);
    assert_eq!(accepted("AQ", "ID"), " ");
    for (text, position) in [("AQ\nID", 2), ("AQ\tID", 2), ("AQ\r\nID", 2), ("A-I_", 1), ("\u{e9}QID", 0)] {
        assert_eq!(fault::<Base64Binary>(text), Some(position), "{text:?}");
    }
}

#[test]
fn b64_2_no_other_octet_passes_at_any_place() {
    let others = characters_of_every_octet_outside(&format!("{ALPHABET}= "));
    for length in lengths_around(&[16, 32, 64, 128], 4) {
        assert_refused_at::<Base64Binary>(&"AQID".repeat(length / 4), 1, 0..length, &others);
    }
}

#[test]
fn b64_2_no_other_octet_passes_at_any_place_among_spaces() {
    let others = characters_of_every_octet_outside(&format!("{ALPHABET}= "));
    for length in lengths_around(&[16, 32, 64], 4) {
        let literal = format!("{}A Q I D", "A Q I D ".repeat(length / 4 - 1));
        assert_refused_at::<Base64Binary>(&literal, 2, (0..length).map(|place| 2 * place), &others);
    }
}

/// A literal with spaces and more than 1 KiB is read in blocks, and all but the last one hold no padding.
#[test]
fn b64_2_no_other_octet_passes_in_the_first_block_among_spaces() {
    let others = characters_of_every_octet_outside(&format!("{ALPHABET}= "));
    let literal = format!("{}AQID", "AQID ".repeat(300));
    assert_refused_at::<Base64Binary>(&literal, 1, (0..32).map(|group| 5 * group), &others);
}

/// The two characters that a literal may hold, and not everywhere, in place of one of the others.
#[test]
fn b64_3_a_space_or_a_padding_out_of_place_is_found_in_a_long_literal() {
    for length in lengths_around(&[16, 32, 64, 128], 4) {
        for place in 0..length {
            let literal = |character: char| {
                let mut literal = "AQID".repeat(length / 4);
                literal.replace_range(place..=place, &character.to_string());
                literal
            };
            let is_last = place + 1 == length;
            // Behind `AQ` a second padding is missing, and behind `AQI` one ends the literal.
            let padding = if place % 4 < 2 { place } else { place + 1 };
            assert_eq!(fault::<Base64Binary>(&literal('=')), (!is_last).then_some(padding), "{place} of {length}");
            // One character is missing in the last group, and a space is not the first or the last character.
            let space = if place == 0 { 0 } else { length };
            assert_eq!(fault::<Base64Binary>(&literal(' ')), Some(space), "{place} of {length}");
        }
    }
}

#[test]
fn b64_3_a_literal_is_groups_of_four_with_a_space_behind_any_but_the_last_character() {
    for literal in ["", "AQI=", "AQ==", "AQID", "A Q I D", "AQ= =", "A Q = =", "AQI =", "AQID AQ==", "AQ IDAQ I ="] {
        assert_eq!(fault::<Base64Binary>(literal), None, "{literal:?}");
    }
    for (text, position) in [
        ("AQI", 3),
        ("AQ=", 3),
        ("A", 1),
        ("=", 0),
        (" AQID", 0),
        ("AQID ", 5),
        ("AQ  ID", 3),
        ("AQ=D", 3),
        ("AQI= ", 4),
        ("AQ==AQ==", 4),
        ("AQI=AQID", 4),
    ] {
        assert_eq!(fault::<Base64Binary>(text), Some(position), "{text:?}");
    }
}

#[test]
fn b64_4_the_characters_of_a_literal_are_a_multiple_of_four() {
    for spaced in [false, true] {
        for count in 0..=20 {
            let characters = vec!["A"; count];
            let text = characters.join(if spaced { " " } else { "" });
            let expected = (count % 4 != 0).then_some(text.len());
            assert_eq!(fault::<Base64Binary>(&text), expected, "{text:?}");
        }
    }
    assert_eq!(fault::<Base64Binary>(" "), Some(0));
    for (padding, position) in [("=", None), ("==", Some(4)), ("===", Some(4)), ("= =", Some(4))] {
        assert_eq!(fault::<Base64Binary>(&format!("AQI{padding}")), position, "{padding}");
    }
}

#[test]
fn b64_5_the_bits_that_belong_to_no_octet_are_zero() {
    for (text, position) in [("AR==", 2), ("AQJ=", 3), ("AR = =", 3), ("AQID AQJ =", 9), ("AQIDAf==", 6)] {
        assert_eq!(fault::<Base64Binary>(text), Some(position), "{text:?}");
    }
    assert_eq!(fault::<Base64Binary>("ARJD"), None);
}

#[test]
fn b64_6_a_line_may_have_any_length() {
    let long = "AQID".repeat(100_000);
    assert_eq!(octets::<Base64Binary>(&long), [1, 2, 3].repeat(100_000));
}

/// The examples are those of RFC 3548 section 9.
#[test]
fn b64_7_a_literal_is_decoded_without_its_spaces() {
    let sequence = [0x14, 0xFB, 0x9C, 0x03, 0xD9, 0x7E];
    for (literal, length) in [
        ("FPucA9l+", 6),
        ("FPucA9k=", 5),
        ("FPucAw==", 4),
        ("FPuc A9l+", 6),
        ("F P u c A 9 l +", 6),
        ("FPucAw= =", 4),
        ("F PucA9k =", 5),
        ("", 0),
    ] {
        assert_eq!(octets::<Base64Binary>(literal), sequence[..length], "{literal}");
    }
}

/// Every way to put spaces at equal distances into literals around the size of what is read at once.
#[test]
fn b64_7_spaces_change_no_octet_at_any_place() {
    for sequence in sequences() {
        let characters = Base64Binary::from(sequence.clone()).to_string().chars().collect::<Vec<_>>();
        for distance in [1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 76, 1021, 1024, 1027] {
            let lines = characters.chunks(distance).map(|line| line.iter().collect::<String>());
            let literal = lines.collect::<Vec<_>>().join(" ");
            assert_eq!(octets::<Base64Binary>(&literal), sequence, "{literal}");
            assert_eq!(fault::<Base64Binary>(&literal), None);
        }
    }
}

/// A fault behind the first block of a literal with spaces has its exact place too.
#[test]
fn b64_7_a_fault_is_found_behind_many_spaces() {
    let start = "AQID ".repeat(400);
    for (end, position) in [("AQI", 3), ("AR==", 2), ("AQ  ID", 3), ("AQID ", 5), ("AQ==", 4), ("AQ== AQID", 4), ("AQ-D", 2)] {
        let expected = (end != "AQ==").then_some(start.len() + position);
        assert_eq!(fault::<Base64Binary>(&format!("{start}{end}")), expected, "{end:?}");
    }
    for groups in 250..260 {
        let padded = format!("{}AQ== {start}AQID", "AQID ".repeat(groups));
        assert_eq!(fault::<Base64Binary>(&padded), Some(5 * groups + 4));
    }
}

#[test]
fn b64_8_the_canonical_text_has_no_space() {
    for (literal, expected) in [
        ("A Q I D", "AQID"),
        ("AQ= =", "AQ=="),
        ("AQI =", "AQI="),
        ("AQID", "AQID"),
        ("", ""),
        ("+/+/ z w = =", "+/+/zw=="),
    ] {
        assert_eq!(canonical::<Base64Binary>(literal), expected);
    }
    // Six bits for each character, from the first octet on.
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".chars().collect::<Vec<_>>();
    for sequence in sequences() {
        let mut expected = String::new();
        for part in sequence.chunks(3) {
            let bits = (0..3).fold(0, |bits, index| bits << 8 | usize::from(part.get(index).copied().unwrap_or(0)));
            let characters = [18, 12, 6, 0].map(|shift| alphabet[bits >> shift & 63]);
            expected.extend(characters.iter().take(part.len() + 1));
            expected.push_str(&"=".repeat(3 - part.len()));
        }
        assert_eq!(Base64Binary::from(sequence).to_string(), expected);
    }
}

#[test]
fn b64_9_the_length_is_three_quarters_of_the_characters() {
    for literal in ["", "AQI=", "AQ==", "AQID", "A Q I D", "AQID AQ= =", "AQIDAQID AQI ="] {
        let characters = literal.chars().filter(|character| !matches!(character, ' ' | '=')).count();
        assert_eq!(xsd_rs::parse::<Base64Binary>(literal).unwrap().len(), characters * 3 / 4, "{literal:?}");
    }
    assert_eq!(xsd_rs::parse::<Base64Binary>("AQI=").unwrap().len(), 2);
}

#[test]
fn b64_10_two_values_are_equal_when_their_octets_are_the_same() {
    assert_equality::<Base64Binary>(&[&[""], &["AQID", "A Q I D", "AQ ID"], &["AQIE"], &["AQ==", "AQ= ="], &["aqid"], &["AQID AQID"]]);
}

#[test]
fn b64_11_the_two_datatypes_have_the_same_fundamental_facets() {
    assert_countless_without_order(Datatype::Base64Binary);
}

#[test]
fn hex_7_an_octet_counts_as_one_in_both_datatypes() {
    assert_eq!(xsd_rs::parse::<HexBinary>("0FB7").unwrap().len(), 2);
    assert_eq!(xsd_rs::parse::<Base64Binary>("D7c=").unwrap().len(), 2);
}

/// The text of a value is a text to a formatter, whatever its length.
#[test]
fn a_width_applies_to_the_text_of_a_value() {
    let value = HexBinary::from([0x0F, 0xB7]);
    assert_eq!(
        format!("{value:>6}|{value:<6}|{value:*^6}|{value:#}|{value:3}"),
        "  0FB7|0FB7  |*0FB7*|0FB7|0FB7"
    );
    let value = Base64Binary::from([1; 1500]);
    assert_eq!(format!("{value:.<2001}"), format!("{value}."));
    // A part of the text is the text of other octets.
    let (hexadecimal, base64) = (HexBinary::from([0x0F, 0xB7]), Base64Binary::from([1, 2, 3]));
    assert_eq!(
        format!("{hexadecimal:.2}|{hexadecimal:6.2}|{base64:.0}|{base64:>6.4}"),
        "0FB7|0FB7  |AQID|  AQID"
    );
}

#[test]
fn octets_are_shown_as_their_text() {
    let values = (HexBinary::from([0x0F, 0xB7]), Base64Binary::from([0x0F, 0xB7]));
    assert_eq!(format!("{values:?}"), "(HexBinary(0FB7), Base64Binary(D7c=))");
}
