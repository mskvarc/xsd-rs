//! What led to an [`Error`](crate::Error).

#[cfg(feature = "assertions")]
use crate::xpath::error_code::ErrorCode;
use crate::{Primitive, error::Limit, facet::FacetKind, scan::fault::Expected};
use core::{fmt, num::NonZeroU16};

/// The one thing that led to a refusal, where the error knows more than its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    /// What the grammar has at the place. A constructor has this cause too, where a literal can have the same fault.
    Grammar(Expected),
    /// What a value has to be, where no literal can have the fault.
    Value(Requirement),
    /// What the context does not have.
    Declaration(Declaration),
    /// The facet that refused. A pattern and an assertion have an index, because a datatype can have several.
    Facet(FacetKind, Index),
    /// The bound that refused a value, because the two cannot be compared.
    Incomparable(FacetKind),
    /// The limit that is exceeded.
    Limit(Limit),
    /// An assertion that refused a list under one member type of an item, where another member type can have the item. The
    /// assertion was not asked about every combination.
    OtherMemberType(Index),
    /// An assertion that raised an error, with the code of the error. An error that the assertion names itself has none.
    #[cfg(feature = "assertions")]
    RaisedError(Option<ErrorCode>, Index),
    /// The current time, which an assertion asked for and nothing tells.
    #[cfg(feature = "assertions")]
    NoCurrentTime,
}

impl Cause {
    /// Whether the operation asked about two values, and not about one.
    pub(super) fn is_about_two_values(self) -> bool {
        self == Cause::Value(Requirement::OffsetOfBoth)
    }

    /// The facet that refused.
    pub(super) fn facet(self) -> Option<FacetKind> {
        match self {
            Cause::Facet(facet, _) | Cause::Incomparable(facet) => Some(facet),
            Cause::OtherMemberType(_) => Some(FacetKind::Assertions),
            #[cfg(feature = "assertions")]
            Cause::RaisedError(_, _) => Some(FacetKind::Assertions),
            #[cfg(feature = "assertions")]
            Cause::NoCurrentTime => None,
            Cause::Grammar(_) | Cause::Value(_) | Cause::Declaration(_) | Cause::Limit(_) => None,
        }
    }

    /// The place of the pattern or the assertion that refused, among all those of the datatype.
    pub(super) fn index(self) -> Option<usize> {
        match self {
            Cause::Facet(_, index) | Cause::OtherMemberType(index) => index.get(),
            #[cfg(feature = "assertions")]
            Cause::RaisedError(_, index) => index.get(),
            #[cfg(feature = "assertions")]
            Cause::NoCurrentTime => None,
            Cause::Grammar(_) | Cause::Value(_) | Cause::Declaration(_) | Cause::Incomparable(_) | Cause::Limit(_) => None,
        }
    }

    /// The same cause without the place of a pattern or an assertion, for an error that does not name the datatype with it.
    pub(super) fn without_index(self) -> Cause {
        match self {
            Cause::Facet(facet, _) => Cause::from(facet),
            Cause::OtherMemberType(_) => Cause::OtherMemberType(Index::NONE),
            #[cfg(feature = "assertions")]
            Cause::RaisedError(code, _) => Cause::RaisedError(code, Index::NONE),
            #[cfg(feature = "assertions")]
            Cause::NoCurrentTime => self,
            Cause::Grammar(_) | Cause::Value(_) | Cause::Declaration(_) | Cause::Incomparable(_) | Cause::Limit(_) => self,
        }
    }

    /// The limit that is exceeded.
    pub(super) fn limit(self) -> Option<Limit> {
        if let Cause::Limit(limit) = self { Some(limit) } else { None }
    }

    /// Whether the value can have a canonical representation, and nothing but its place in the value space is open.
    pub(super) fn leaves_value_open(self) -> bool {
        matches!(self, Cause::OtherMemberType(_))
    }
}

/// The place of a pattern among all patterns of a datatype, or of an assertion among all of its assertions.
///
/// An [`Error`](crate::Error) has two bytes of room for it beside the code of an error, so a place behind the first 65,535 is
/// not kept. No datatype has as many patterns, because the number of derivation steps has a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Index(
    /// The place, counted from 1.
    Option<NonZeroU16>,
);

impl Index {
    /// No place, for a facet that a datatype has once.
    const NONE: Index = Index(None);

    /// This place, counted from 0, or none.
    pub(crate) fn new(index: impl Into<Option<usize>>) -> Index {
        let number = index.into().and_then(|index| index.checked_add(1));
        Index(number.and_then(|number| u16::try_from(number).ok()).and_then(NonZeroU16::new))
    }

    /// The place, counted from 0.
    fn get(self) -> Option<usize> {
        self.0.map(|number| usize::from(number.get()) - 1)
    }
}

/// What a literal depends on that only a context declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Declaration {
    /// The namespace of a prefix.
    Prefix,
    /// The namespace of a name without a prefix.
    DefaultNamespace,
    /// A notation.
    Notation,
    /// An unparsed entity.
    UnparsedEntity,
}

/// What a constructor or a conversion asks of a value, and what no grammar can ask of a literal.
///
/// `Display` writes a clause that follows "because".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Requirement {
    /// An hour of a value, which has no hour 24.
    HourOfDay,
    /// Less than a second in nanoseconds.
    FractionOfSecond,
    /// Months and seconds that are not on two sides of zero.
    SameSign,
    /// A duration without seconds.
    MonthsAlone,
    /// A duration without months.
    SecondsAlone,
    /// A duration that is not below zero.
    NotNegative,
    /// A duration without a part of a nanosecond.
    WholeNanoseconds,
    /// A duration that is not too long for another type.
    LengthInRange,
    /// Two dates or times that both have an offset, or that both have none.
    OffsetOfBoth,
    /// A date and a time that do not have two different offsets.
    OneOffset,
    /// A date and time with an offset, which is an instant.
    Instant,
    /// A number without a fraction.
    WholeNumber,
    /// A value of the primitive datatype of the target, and not of this one.
    OtherPrimitive(Primitive),
    /// An atomic value, or a list of one item, which is that item.
    OneItem,
    /// An item of a list, which has a literal that is not empty and has no whitespace.
    Item,
    /// A date or a time without an offset.
    #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
    WithoutOffset,
    /// A date and a time with an offset.
    #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
    WithOffset,
    /// An offset without seconds.
    #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
    WholeMinutes,
    /// A year that another type holds.
    #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
    YearInRange,
    /// An instant that another type holds.
    #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
    InstantInRange,
}

impl From<Expected> for Cause {
    fn from(reason: Expected) -> Cause {
        Cause::Grammar(reason)
    }
}

impl From<Requirement> for Cause {
    fn from(requirement: Requirement) -> Cause {
        Cause::Value(requirement)
    }
}

impl From<Declaration> for Cause {
    fn from(declaration: Declaration) -> Cause {
        Cause::Declaration(declaration)
    }
}

impl From<FacetKind> for Cause {
    fn from(facet: FacetKind) -> Cause {
        Cause::Facet(facet, Index::NONE)
    }
}

impl From<Limit> for Cause {
    fn from(limit: Limit) -> Cause {
        Cause::Limit(limit)
    }
}

/// Writes what the value has to be, and what it is where that is one thing.
impl fmt::Display for Requirement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Requirement::OtherPrimitive(primitive) => return write!(f, "the value is an {primitive}"),
            Requirement::OneItem => "the value is a list, and only a list of one item is an atomic value",
            Requirement::Item => "an item of a list is not empty and has no whitespace",
            Requirement::HourOfDay => "an hour is a number from 0 to 23, and 24 is only a way to write midnight",
            Requirement::FractionOfSecond => "the fraction of a second has at most 999,999,999 nanoseconds",
            Requirement::SameSign => "the months and the seconds of a duration cannot have different signs",
            Requirement::MonthsAlone => "the duration has days or a time, and only years and months are allowed",
            Requirement::SecondsAlone => "the duration has years or months, and only days and a time are allowed",
            Requirement::NotNegative => "the duration is negative, and the other type holds no negative one",
            Requirement::WholeNanoseconds => "the seconds have more than nine fraction digits, and the other type holds whole nanoseconds",
            Requirement::LengthInRange => "the duration is longer than the other type can hold",
            Requirement::OffsetOfBoth => "only one of them has a time zone offset",
            Requirement::OneOffset => "the date and the time have different time zone offsets",
            Requirement::Instant => "a value without a time zone offset is no instant",
            Requirement::WholeNumber => "the number has a fraction, and an integer has none",
            #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
            Requirement::WithoutOffset => "the value has a time zone offset, and the other type holds none",
            #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
            Requirement::WithOffset => "the value has no time zone offset, and the other type needs one",
            #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
            Requirement::WholeMinutes => "the time zone offset has seconds, and one of XML Schema has whole minutes",
            #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
            Requirement::YearInRange => "the year is beyond those that the other type holds",
            #[cfg(any(feature = "chrono-0_4", feature = "jiff-1"))]
            Requirement::InstantInRange => "the instant is beyond those that the other type holds",
        })
    }
}

/// Writes the name of what is declared, as in "the prefix".
impl fmt::Display for Declaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Declaration::Prefix => "the prefix",
            Declaration::DefaultNamespace => "the default namespace",
            Declaration::Notation => "the notation",
            Declaration::UnparsedEntity => "the unparsed entity",
        })
    }
}
