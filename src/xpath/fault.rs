//! The static errors of an XPath expression.

use crate::error::Limit;
use core::fmt;

/// A static error, with its position and the rule that is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    /// The byte offset of the token at fault. It is the length of the text when the text ends too early.
    pub(crate) position: usize,
    /// The rule that is broken.
    pub(crate) rule: StaticRule,
}

/// The rule of XPath 2.0 that is broken at the position of a [`Fault`].
///
/// `Display` writes a clause that follows "because".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StaticRule {
    /// The character has to start a token of XPath.
    Token,
    /// Every character has to be one that XML allows.
    XmlCharacter,
    /// A comment has to end with `:)`.
    Comment,
    /// A string literal has to end with the quotation mark that it starts with.
    StringLiteral,
    /// A number must not touch a name or another number.
    NumberEnd,
    /// The syntax requires an operand here.
    Operand,
    /// The syntax requires an operator here, or the end of the text.
    Operator,
    /// Two operators of this precedence need parentheses.
    Associativity,
    /// The syntax requires this token here.
    Expected(&'static str),
    /// The syntax requires a name here.
    Name,
    /// A node test has to follow an axis.
    NodeTest,
    /// The name of an axis has to be one of the thirteen that XPath has.
    Axis,
    /// The name of a construct such as `if` cannot be the name of a function without a prefix.
    ReservedName,
    /// A prefix has to be bound to a namespace.
    Prefix,
    /// The prefix in a string literal that is cast to `xs:QName` has to be bound to a namespace.
    PrefixInLiteral,
    /// A variable has to be in scope.
    Variable,
    /// A function with this name and this number of arguments has to exist.
    Function,
    /// An atomic type with this name has to exist.
    AtomicType,
    /// The target type of a cast has to be one that a value can have as its own.
    TargetType,
    /// A schema type with this name has to exist.
    SchemaType,
    /// An element or an attribute with this name has to be declared.
    Declaration,
}

impl StaticRule {
    /// The code of the static error (XPath 2.0 appendix G).
    pub(crate) fn code(self) -> &'static str {
        match self {
            StaticRule::Token
            | StaticRule::XmlCharacter
            | StaticRule::Comment
            | StaticRule::StringLiteral
            | StaticRule::NumberEnd
            | StaticRule::Operand
            | StaticRule::Operator
            | StaticRule::Associativity
            | StaticRule::Expected(_)
            | StaticRule::Name
            | StaticRule::NodeTest
            | StaticRule::Axis
            | StaticRule::ReservedName => "XPST0003",
            StaticRule::Prefix => "XPST0081",
            // XQuery 1.0 and XPath 2.0 Functions and Operators section 5.3 makes this error a static one too.
            StaticRule::PrefixInLiteral => "FONS0004",
            StaticRule::Variable | StaticRule::SchemaType | StaticRule::Declaration => "XPST0008",
            StaticRule::Function => "XPST0017",
            StaticRule::AtomicType => "XPST0051",
            StaticRule::TargetType => "XPST0080",
        }
    }
}

impl fmt::Display for StaticRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            StaticRule::Expected(token) => return write!(f, "`{token}` is expected"),
            StaticRule::Token => "no token of XPath starts with this character",
            StaticRule::XmlCharacter => "XML 1.0 does not allow the character",
            StaticRule::Comment => "the comment is not closed",
            StaticRule::StringLiteral => "the string literal is not closed",
            StaticRule::NumberEnd => "a space is needed after the number",
            StaticRule::Operand => "an operand is expected",
            StaticRule::Operator => "an operator is expected",
            StaticRule::Associativity => "the operation in front of the operator needs parentheses",
            StaticRule::Name => "a name is expected",
            StaticRule::NodeTest => "a node test is expected after the axis",
            StaticRule::Axis => "no axis has this name",
            StaticRule::ReservedName => "a function with this name needs a prefix",
            StaticRule::Prefix => "the prefix is not among the namespaces of the assertion",
            StaticRule::PrefixInLiteral => "the prefix in the string literal is not among the namespaces of the assertion",
            StaticRule::Variable => "no variable with this name is in scope",
            StaticRule::Function => "no function has this name and this number of arguments",
            StaticRule::AtomicType => "no atomic type has this name",
            StaticRule::TargetType => "no value can be cast to this type",
            StaticRule::SchemaType => "no type has this name",
            StaticRule::Declaration => "no element or attribute with this name is declared",
        })
    }
}

/// Why the parser returns no expression for a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The text has a static error.
    Fault(Fault),
    /// The text exceeds a limit of this crate.
    Limit(Limit),
}

impl From<Fault> for Refusal {
    fn from(fault: Fault) -> Refusal {
        Refusal::Fault(fault)
    }
}

impl From<Limit> for Refusal {
    fn from(limit: Limit) -> Refusal {
        Refusal::Limit(limit)
    }
}
