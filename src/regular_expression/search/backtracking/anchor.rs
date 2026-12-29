//! The positions at which an anchor matches (XQuery 1.0 and XPath 2.0 Functions and Operators section 7.6.1.1).

/// An anchor, which is `^` or `$` under one setting of the flag `m`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Anchor {
    /// `^` without the flag. It matches at the start of the text.
    StartOfText,
    /// `$` without the flag. It matches at the end of the text.
    EndOfText,
    /// `^` with the flag. It matches at the start of the text and after each line feed, except after one that ends the text.
    StartOfLine,
    /// `$` with the flag. It matches in front of each line feed, and at the end of a text that does not end with one.
    EndOfLine,
}

impl Anchor {
    /// Whether the anchor matches at this byte offset of a text.
    pub(super) fn matches_at(self, text: &str, position: usize) -> bool {
        let is_start = position == 0;
        let is_end = position == text.len();
        let is_after_line_feed = || text.get(..position).is_some_and(|before| before.ends_with('\n'));
        let is_before_line_feed = || text.get(position..).is_some_and(|after| after.starts_with('\n'));
        match self {
            Anchor::StartOfText => is_start,
            Anchor::EndOfText => is_end,
            Anchor::StartOfLine => is_start || !is_end && is_after_line_feed(),
            Anchor::EndOfLine => is_before_line_feed() || is_end && !is_after_line_feed(),
        }
    }
}
