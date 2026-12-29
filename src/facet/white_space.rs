//! The `whiteSpace` facet.

use crate::{
    definition::constraint::{Constraint, Violation},
    facet::FacetKind,
    xml_chars::{NoLineBreaks, SingleSpaces, WHITE_SPACE, length_before_white_space},
};
use alloc::{borrow::Cow, string::String};

/// What the `whiteSpace` facet does to a text that is not a literal yet (XSD 1.1 Part 2 section 4.3.6).
///
/// [`normalize_white_space`](crate::Datatype::normalize_white_space) is the operation that does it. Every other one takes the
/// text as it is, and refuses one that the facet of a derived datatype would change.
///
/// Whitespace is the tab, the line feed, the carriage return and the space. No other character of Unicode is.
///
/// ```
/// use xsd_rs::{Datatype, facet::WhiteSpace};
///
/// let white_space = |datatype: Datatype| datatype.facets().white_space();
/// assert_eq!(white_space(Datatype::String), Some(WhiteSpace::Preserve));
/// assert_eq!(white_space(Datatype::Date), Some(WhiteSpace::Collapse));
/// assert_eq!(
///     Datatype::Date.normalize_white_space(" 2002-10-10\n"),
///     "2002-10-10"
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WhiteSpace {
    /// Nothing changes.
    Preserve,
    /// Each tab, line feed and carriage return becomes a space.
    Replace,
    /// As `Replace`, then each run of spaces becomes one space, and those at the start and at the end go.
    Collapse,
}

impl WhiteSpace {
    /// The value as a schema document writes it, such as `collapse`.
    ///
    /// ```
    /// use xsd_rs::facet::WhiteSpace;
    ///
    /// assert_eq!(WhiteSpace::Collapse.name(), "collapse");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            WhiteSpace::Preserve => "preserve",
            WhiteSpace::Replace => "replace",
            WhiteSpace::Collapse => "collapse",
        }
    }

    /// The value that a schema document writes so. `None` for every other text. Names are case-sensitive.
    ///
    /// ```
    /// use xsd_rs::facet::WhiteSpace;
    ///
    /// let preserve = WhiteSpace::from_name("preserve");
    /// assert_eq!(preserve, Some(WhiteSpace::Preserve));
    /// assert_eq!(WhiteSpace::from_name("Preserve"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<WhiteSpace> {
        [WhiteSpace::Preserve, WhiteSpace::Replace, WhiteSpace::Collapse]
            .into_iter()
            .find(|value| value.name() == name)
    }

    /// The text as the facet leaves it. It is borrowed when nothing changes, and when only its ends do.
    pub(crate) fn normalize(self, text: &str) -> Cow<'_, str> {
        match self {
            WhiteSpace::Preserve => Cow::Borrowed(text),
            WhiteSpace::Replace => replaced(text),
            WhiteSpace::Collapse => collapsed(text),
        }
    }

    /// The place in the order of the constraint below, from the least restrictive on.
    fn rank(self) -> u8 {
        match self {
            WhiteSpace::Preserve => 0,
            WhiteSpace::Replace => 1,
            WhiteSpace::Collapse => 2,
        }
    }

    /// Whether the facet changes more than `base` does.
    pub(super) fn is_stricter_than(self, base: WhiteSpace) -> bool {
        self.rank() > base.rank()
    }

    /// Checks the facet of a restriction against that of its base type (section 4.3.6.4).
    pub(super) fn check_step(self, base: WhiteSpace) -> Result<(), Violation> {
        if base.is_stricter_than(self) {
            Err(Violation {
                facet: FacetKind::WhiteSpace,
                constraint: Constraint::WhiteSpaceRestriction,
            })
        } else {
            Ok(())
        }
    }

    /// Whether the facet takes whitespace away at an end of a text.
    pub(crate) fn trims(self, text: &str) -> bool {
        self == WhiteSpace::Collapse && (text.starts_with(WHITE_SPACE) || text.ends_with(WHITE_SPACE))
    }

    /// Whether the facet leaves a text as it is. A step that makes the facet stricter keeps no other literal (XSD 1.1 Part 2
    /// section 2.3).
    pub(super) fn keeps(self, text: &str) -> bool {
        match self {
            WhiteSpace::Preserve => true,
            WhiteSpace::Replace => !has_line_break(text),
            WhiteSpace::Collapse => text.trim_matches(WHITE_SPACE).len() == text.len() && !changes_between_words(text),
        }
    }
}

/// Whether the text has a tab, a line feed or a carriage return.
fn has_line_break(text: &str) -> bool {
    length_before_white_space::<NoLineBreaks>(text) < text.len()
}

/// Whether `Collapse` changes something in a text that starts and ends with a word.
fn changes_between_words(text: &str) -> bool {
    length_before_white_space::<SingleSpaces>(text) < text.len()
}

/// The text with a space for each tab, line feed and carriage return.
fn replaced(text: &str) -> Cow<'_, str> {
    let mut next = length_before_white_space::<NoLineBreaks>(text);
    if next == text.len() {
        return Cow::Borrowed(text);
    }
    // The text keeps its length, so the memory for it is asked for once.
    let mut replaced = String::with_capacity(text.len());
    let mut rest = text;
    while next < rest.len() {
        let (part, others) = rest.split_at(next);
        replaced.push_str(part);
        replaced.push(' ');
        rest = others.split_at(1).1;
        next = length_before_white_space::<NoLineBreaks>(rest);
    }
    replaced.push_str(rest);
    Cow::Owned(replaced)
}

/// The words of the text with one space between each two.
fn collapsed(text: &str) -> Cow<'_, str> {
    /// Two words in a row of fewer bytes let the next characters be copied one by one, because the search for the end of each
    /// word takes longer.
    const SHORT: usize = 3;
    let text = text.trim_matches(WHITE_SPACE);
    let mut next = length_before_white_space::<SingleSpaces>(text);
    if next == text.len() {
        return Cow::Borrowed(text);
    }
    let mut words = String::with_capacity(text.len());
    let (mut rest, mut before) = (text, SHORT);
    while next < rest.len() {
        let (part, others) = rest.split_at(next);
        words.push_str(part);
        // The part ends with the first of several spaces, or with a word before another whitespace.
        end_word(&mut words);
        rest = others.trim_start_matches(WHITE_SPACE);
        if next.max(before) < SHORT {
            rest = copy_some_characters(&mut words, rest);
        }
        before = next;
        next = length_before_white_space::<SingleSpaces>(rest);
    }
    words.push_str(rest);
    // A caller can keep the text for long, so it does not hold on to memory for whitespace that is gone.
    if words.len() < words.capacity() / 2 {
        words.shrink_to_fit();
    }
    Cow::Owned(words)
}

/// Puts one space behind the last word.
fn end_word(words: &mut String) {
    if !words.ends_with(' ') {
        words.push(' ');
    }
}

/// Copies the words of the next characters one by one, with one space between each two, and gives what is left of the text.
fn copy_some_characters<'t>(words: &mut String, text: &'t str) -> &'t str {
    /// The number of characters.
    const SOME: usize = 32;
    let mut characters = text.chars();
    for character in characters.by_ref().take(SOME) {
        if WHITE_SPACE.contains(&character) {
            end_word(words);
        } else {
            words.push(character);
        }
    }
    let rest = characters.as_str();
    if words.ends_with(' ') { rest.trim_start_matches(WHITE_SPACE) } else { rest }
}

#[cfg(test)]
mod tests {
    use crate::facet::WhiteSpace;
    use alloc::{borrow::Cow, format, string::String, vec::Vec};

    /// The texts and what `Replace` and `Collapse` leave of them.
    const CASES: [(&str, &str, &str); 9] = [
        ("", "", ""),
        ("a b", "a b", "a b"),
        (" a b ", " a b ", "a b"),
        ("a  b", "a  b", "a b"),
        ("\ta\r\nb\n", " a  b ", "a b"),
        (" \t\n\r ", "     ", ""),
        ("a\tb", "a b", "a b"),
        ("\u{a0}a\u{2003}\u{85} ", "\u{a0}a\u{2003}\u{85} ", "\u{a0}a\u{2003}\u{85}"),
        (" one two  three four ", " one two  three four ", "one two three four"),
    ];

    #[test]
    fn ws_1_each_value_changes_what_it_says() {
        for (text, replaced, collapsed) in CASES {
            assert_eq!(WhiteSpace::Preserve.normalize(text), text);
            assert_eq!(WhiteSpace::Replace.normalize(text), replaced, "{text:?}");
            assert_eq!(WhiteSpace::Collapse.normalize(text), collapsed, "{text:?}");
        }
    }

    #[test]
    fn ws_1_every_text_of_a_few_characters_is_what_the_section_says() {
        // The texts stand behind others of up to two blocks, with control characters that are no whitespace among them.
        let pieces = [" ", "\t", "\n", "\r", "a", "\0", "\u{b}", "é"];
        for length in 0..=5 {
            for number in 0..8_usize.pow(length) {
                let text = (0..length).map(|place| pieces[number >> (3 * place) & 7]).collect::<String>();
                for front in ["", "one two three f", "one two three fou \0r five six se"] {
                    let text = format!("{front}{text}");
                    let replaced = text.replace(['\t', '\n', '\r'], " ");
                    let collapsed = replaced.split(' ').filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ");
                    assert_eq!(WhiteSpace::Replace.normalize(&text), replaced, "{text:?}");
                    assert_eq!(WhiteSpace::Collapse.normalize(&text), collapsed, "{text:?}");
                    assert_eq!(WhiteSpace::Replace.keeps(&text), replaced == text, "{text:?}");
                    assert_eq!(WhiteSpace::Collapse.keeps(&text), collapsed == text, "{text:?}");
                }
            }
        }
    }

    #[test]
    fn ws_1_whitespace_behind_short_words_is_one_space_at_every_place() {
        // Two short words let the next characters be copied one by one, and the whitespace lies before, across and behind the
        // last one of them.
        for length in 0..100 {
            let word = "c".repeat(length);
            for white_space in [" ", "\t", "  ", "\t ", " \n", "\r\n", " \t ", "   "] {
                let text = format!("a\tb\t{word}{white_space}d");
                let words = text.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
                assert_eq!(WhiteSpace::Collapse.normalize(&text), words, "{text:?}");
            }
        }
    }

    #[test]
    fn a_text_that_stays_as_it_is_is_borrowed() {
        for white_space in [WhiteSpace::Preserve, WhiteSpace::Replace, WhiteSpace::Collapse] {
            for (_, _, collapsed) in CASES {
                assert!(matches!(white_space.normalize(collapsed), Cow::Borrowed(text) if text == collapsed));
            }
        }
        assert!(matches!(WhiteSpace::Collapse.normalize("\n a b\t"), Cow::Borrowed("a b")));
        assert!(matches!(WhiteSpace::Replace.normalize("a\n"), Cow::Owned(_)));
    }

    #[test]
    fn a_text_that_loses_little_is_not_copied_again() {
        let normalized = WhiteSpace::Collapse.normalize("one  two  three").into_owned();
        assert_eq!(normalized, "one two three");
        assert!(normalized.capacity() >= "one  two  three".len(), "{}", normalized.capacity());
    }

    #[test]
    fn a_text_that_changes_keeps_little_memory_that_it_does_not_use() {
        // `Replace` keeps the length, and `Collapse` may keep up to twice what the words need.
        for (white_space, unit, most) in [(WhiteSpace::Replace, "\t", 1), (WhiteSpace::Collapse, " ", 2), (WhiteSpace::Collapse, "\ta", 2)] {
            let text = format!("a{}b", unit.repeat(10_000));
            let normalized = white_space.normalize(&text).into_owned();
            assert!(
                normalized.capacity() <= most * normalized.len() + 16,
                "{} for {}",
                normalized.capacity(),
                normalized.len()
            );
        }
    }
}
