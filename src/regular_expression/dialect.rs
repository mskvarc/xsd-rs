//! The two languages of regular expressions, and the settings that a caller chooses for them.

use core::str::FromStr;

/// The language of a regular expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dialect {
    /// The language of XSD 1.1 Part 2 appendix G. An expression has to match a whole text.
    Xsd,
    /// The language of XSD with the additions of XQuery 1.0 and XPath 2.0 Functions and Operators (Second Edition) section
    /// 7.6.1. These are anchors, lazy quantifiers, capture groups, back-references and `\$`. An expression matches anywhere
    /// in a text.
    XPath(Flags),
}

/// The flags of a regular expression of XPath (Functions and Operators section 7.6.1.1). The default stands for a call
/// without flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Flags {
    /// Whether the wildcard `.` matches a line feed, which the flag `s` turns on.
    pub(super) wildcard: Wildcard,
    /// Whether the anchors match at every line, which the flag `m` turns on.
    pub(super) anchors: Anchors,
    /// Whether the expression ignores case, which the flag `i` turns on.
    pub(super) case: Case,
    /// Whether the expression can be laid out with whitespace, which the flag `x` turns on.
    pub(super) whitespace: Whitespace,
}

/// Which characters the wildcard `.` of XPath matches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Wildcard {
    /// The wildcard matches every character but the line feed.
    #[default]
    AllButLineFeed,
    /// The wildcard matches every character.
    Everything,
}

/// Where the anchors `^` and `$` of XPath match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Anchors {
    /// They match at the start and at the end of the text.
    #[default]
    Text,
    /// They match at the start and at the end of each line. A line feed at the end of the text does not start another line.
    Lines,
}

/// Whether an expression distinguishes upper case and lower case.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Case {
    /// A letter matches only itself.
    #[default]
    Sensitive,
    /// A letter matches its case-variants too.
    Insensitive,
}

/// What whitespace means in an expression of XPath. In a character class expression it always stands for itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Whitespace {
    /// Whitespace matches itself.
    #[default]
    Significant,
    /// Whitespace is skipped, as if it had been removed before the expression was read.
    Ignored,
}

/// What `\p{IsX}` and `\P{IsX}` match when no block has the name `X` (XSD 1.1 Part 2 section G.4.2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnknownBlocks {
    /// They match every character, as the Recommendation requires.
    MatchEverything,
    /// They match no character, which the Recommendation allows at the option of the user.
    MatchNothing,
}

/// A character is not one of the letters `s`, `m`, `i` and `x`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UnknownFlag(pub(crate) char);

/// Parses the letters of the flags, which can stand in any order and more than once.
impl FromStr for Flags {
    type Err = UnknownFlag;

    fn from_str(letters: &str) -> Result<Flags, UnknownFlag> {
        letters.chars().try_fold(Flags::default(), |flags, letter| match letter {
            's' => Ok(Flags {
                wildcard: Wildcard::Everything,
                ..flags
            }),
            'm' => Ok(Flags {
                anchors: Anchors::Lines,
                ..flags
            }),
            'i' => Ok(Flags {
                case: Case::Insensitive,
                ..flags
            }),
            'x' => Ok(Flags {
                whitespace: Whitespace::Ignored,
                ..flags
            }),
            other => Err(UnknownFlag(other)),
        })
    }
}

/// The language of XPath with these flags.
impl From<Flags> for Dialect {
    fn from(flags: Flags) -> Dialect {
        Dialect::XPath(flags)
    }
}
