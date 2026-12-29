//! The primitive datatypes as data.

use crate::{Datatype, canonical_text::write_in_parts};
use core::fmt;

/// One of the 19 primitive datatypes (XSD 1.1 Part 2 section 3.3).
///
/// Every atomic datatype is one of them or derives from one, and its values are values of that primitive datatype. So a
/// `match` over the 19 covers every atomic datatype, including the ones that you define.
///
/// ```
/// use xsd_rs::{Datatype, Primitive};
///
/// assert_eq!(Datatype::Byte.primitive(), Some(Primitive::Decimal));
/// assert_eq!(Datatype::from(Primitive::Decimal), Datatype::Decimal);
/// ```
///
/// The order is that of [`all`](Primitive::all).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Primitive {
    /// `xs:string`, any characters that XML allows, whitespace included.
    String,
    /// `xs:boolean`, true and false.
    Boolean,
    /// `xs:decimal`, decimal numbers of any size and any precision.
    Decimal,
    /// `xs:float`, IEEE 754 binary32 numbers.
    Float,
    /// `xs:double`, IEEE 754 binary64 numbers.
    Double,
    /// `xs:duration`, a number of months and a number of seconds.
    Duration,
    /// `xs:dateTime`, a date and a time of day, with or without a time zone offset.
    DateTime,
    /// `xs:time`, a time of day that recurs each day.
    Time,
    /// `xs:date`, a day of the calendar.
    Date,
    /// `xs:gYearMonth`, a month of one year.
    GYearMonth,
    /// `xs:gYear`, a year.
    GYear,
    /// `xs:gMonthDay`, a day that recurs each year.
    GMonthDay,
    /// `xs:gDay`, a day that recurs each month.
    GDay,
    /// `xs:gMonth`, a month that recurs each year.
    GMonth,
    /// `xs:hexBinary`, octets, written with two hexadecimal digits each.
    HexBinary,
    /// `xs:base64Binary`, octets, written in Base64.
    Base64Binary,
    /// `xs:anyURI`, a reference to a resource, which doesn't have to be a legal IRI.
    AnyUri,
    /// `xs:QName`, a namespace name and a local part.
    QName,
    /// `xs:NOTATION`, the name of a notation that a schema declares.
    Notation,
}

impl Primitive {
    /// The 19 primitive datatypes, in the order of the Recommendation.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Primitive, facet::Ordered};
    ///
    /// let sortable = Primitive::all()
    ///     .into_iter()
    ///     .filter(|primitive| Datatype::from(*primitive).ordered() == Some(Ordered::Total));
    /// assert!(sortable.eq([Primitive::Decimal]));
    /// ```
    #[must_use]
    pub const fn all() -> [Primitive; 19] {
        [
            Primitive::String,
            Primitive::Boolean,
            Primitive::Decimal,
            Primitive::Float,
            Primitive::Double,
            Primitive::Duration,
            Primitive::DateTime,
            Primitive::Time,
            Primitive::Date,
            Primitive::GYearMonth,
            Primitive::GYear,
            Primitive::GMonthDay,
            Primitive::GDay,
            Primitive::GMonth,
            Primitive::HexBinary,
            Primitive::Base64Binary,
            Primitive::AnyUri,
            Primitive::QName,
            Primitive::Notation,
        ]
    }

    /// The local name of the datatype, such as `dateTime`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.datatype().name()
    }

    /// The datatype of the same name.
    const fn datatype(self) -> Datatype {
        match self {
            Primitive::String => Datatype::String,
            Primitive::Boolean => Datatype::Boolean,
            Primitive::Decimal => Datatype::Decimal,
            Primitive::Float => Datatype::Float,
            Primitive::Double => Datatype::Double,
            Primitive::Duration => Datatype::Duration,
            Primitive::DateTime => Datatype::DateTime,
            Primitive::Time => Datatype::Time,
            Primitive::Date => Datatype::Date,
            Primitive::GYearMonth => Datatype::GYearMonth,
            Primitive::GYear => Datatype::GYear,
            Primitive::GMonthDay => Datatype::GMonthDay,
            Primitive::GDay => Datatype::GDay,
            Primitive::GMonth => Datatype::GMonth,
            Primitive::HexBinary => Datatype::HexBinary,
            Primitive::Base64Binary => Datatype::Base64Binary,
            Primitive::AnyUri => Datatype::AnyUri,
            Primitive::QName => Datatype::QName,
            Primitive::Notation => Datatype::Notation,
        }
    }
}

/// Writes `xs:` and the [name](Primitive::name). A width and a fill apply, and a precision has no effect.
impl fmt::Display for Primitive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_in_parts(f, |out| write!(out, "xs:{}", self.name()))
    }
}

/// The datatype of the same name.
impl From<Primitive> for Datatype {
    fn from(primitive: Primitive) -> Datatype {
        primitive.datatype()
    }
}
