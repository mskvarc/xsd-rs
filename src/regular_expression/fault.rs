//! The syntax errors of a regular expression, and the reasons why an expression is not compiled.

use crate::error::Limit;
use core::fmt;

/// A syntax error in a regular expression, with its position and the rule that is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    /// The byte offset of the first character with which the text can no longer become a regular expression. It is the length
    /// of the text when the text ends too early.
    pub(crate) position: usize,
    /// The rule that the character breaks.
    pub(crate) rule: SyntaxRule,
}

/// The rule of XSD 1.1 Part 2 appendix G that is broken at the position of a [`Fault`].
///
/// `Display` writes a clause that follows "because".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SyntaxRule {
    /// The syntax requires this character here.
    Character(char),
    /// A quantifier has to follow an atom.
    Quantifier,
    /// The opening parenthesis of a group must not have a `?` after it, as in the `(?:` of other languages.
    Group,
    /// A quantity in braces is one number, or two numbers with a comma, and the second one can be left out.
    Quantity,
    /// The first number of a quantity must not be larger than the second one.
    QuantityOrder,
    /// A closing parenthesis needs an open group.
    Parenthesis,
    /// A metacharacter needs a backslash to stand for itself.
    Metacharacter,
    /// A backslash has to start one of the escapes of the language.
    Escape,
    /// A category escape has to name a general category or a block.
    Property,
    /// A character group needs at least one member, also in front of a subtraction.
    EmptyGroup,
    /// Both ends of a character range are single characters, and a hyphen there needs a backslash.
    Range,
    /// A character range must not end before it starts.
    RangeOrder,
    /// Every character of a regular expression has to be one that XML allows.
    XmlCharacter,
    /// A back-reference has to name a group that is closed before it.
    BackReference,
}

impl fmt::Display for SyntaxRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            SyntaxRule::Character(character) => return write!(f, "`{character}` is expected"),
            SyntaxRule::Quantifier => "a quantifier has to follow a character, a character class or a group",
            SyntaxRule::Group => "a group cannot start with `(?`",
            SyntaxRule::Quantity => "a quantity is written like {2}, {2,} or {2,5}",
            SyntaxRule::QuantityOrder => "the first number of the quantity is greater than the second one",
            SyntaxRule::Parenthesis => "the parenthesis does not close any group",
            SyntaxRule::Metacharacter => "the character has to be escaped with a backslash",
            SyntaxRule::Escape => "the backslash does not start an escape of the language",
            SyntaxRule::Property => "no general category has this name, and the name of a block starts with Is",
            SyntaxRule::EmptyGroup => "the character class is empty",
            SyntaxRule::Range => "both ends of a range have to be single characters, and a hyphen there has to be escaped",
            SyntaxRule::RangeOrder => "the range ends before it starts",
            SyntaxRule::XmlCharacter => "XML 1.0 does not allow the character",
            SyntaxRule::BackReference => "no group with this number is closed before it",
        })
    }
}

/// Why an expression has no compiled form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// A branch has a syntax error.
    Fault {
        /// The index of the branch among those that were given, starting at 0.
        branch: usize,
        /// The syntax error, with its position in this branch.
        fault: Fault,
    },
    /// The expression is well formed and exceeds a limit of this crate.
    Limit(Limit),
}

impl From<Limit> for Refusal {
    fn from(limit: Limit) -> Refusal {
        Refusal::Limit(limit)
    }
}
