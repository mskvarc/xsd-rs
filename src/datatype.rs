//! The built-in datatypes as data.

use crate::{Primitive, canonical_text::write_in_parts, datatype::registry::entry, facet::Variety};
use core::fmt;

mod construction;
mod facets;
pub(crate) mod iri;
mod literal;
pub(crate) mod primitive;
pub(crate) mod registry;
mod value;

/// One of the 49 built-in datatypes (XSD 1.1 Part 2 section 3).
///
/// [`SimpleType`](crate::SimpleType) is any datatype, including the ones that you define, and every `Datatype` converts
/// into one.
///
/// The Recommendation is final and the crate adds no datatypes, so a `match` needs no wildcard arm. To sort datatypes
/// into kinds, match on [`primitive`](Datatype::primitive), which has 19 answers instead of 49. To find the ones for
/// numbers, ask [`numeric`](Datatype::numeric).
///
/// - [`from_iri`](Datatype::from_iri) and [`from_name`](Datatype::from_name) find a datatype, and
///   [`iri`](Datatype::iri) and [`name`](Datatype::name) go the other way. [`str::parse`] reads `xs:integer` and
///   `integer`.
/// - [`validate`](Datatype::validate) checks a literal, and [`parse`](Datatype::parse) reads it as a
///   [`Value`](crate::Value). [`parse_typed`](Datatype::parse_typed) keeps the datatype with the value.
/// - [`canonicalize`](Datatype::canonicalize) returns the canonical spelling of a literal, which is the one to store.
///   [`canonical_text`](Datatype::canonical_text) does the same for a value, and
///   [`is_canonical`](Datatype::is_canonical) says whether a literal already has that spelling.
/// - [`contains`](Datatype::contains) says whether a value belongs to the datatype, and
///   [`TypedValue::new`](crate::TypedValue::new) also says why not.
/// - [`base_type`](Datatype::base_type), [`is_derived_from`](Datatype::is_derived_from) and
///   [`facets`](Datatype::facets) describe the datatype.
/// - [`restrict`](Datatype::restrict) starts a new datatype.
///
/// No operation trims whitespace, except [`normalize_white_space`](Datatype::normalize_white_space). If you know the
/// datatype at compile time, read the literal with [`xsd_rs::parse`](crate::parse) as one of the types in [this
/// table](crate#the-rust-type-of-each-datatype).
///
/// ```
/// use xsd_rs::Datatype;
///
/// let iri = "http://www.w3.org/2001/XMLSchema#unsignedByte";
/// let datatype = Datatype::from_iri(iri).ok_or("no such datatype")?;
/// assert_eq!(datatype, Datatype::UnsignedByte);
/// assert_eq!(datatype.numeric(), Some(true));
/// assert_eq!(datatype.canonicalize("+007")?, "7");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The order is that of [`all`](Datatype::all).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Datatype {
    /// `xs:anySimpleType`, the base of every other datatype. A literal of this datatype stands for several values.
    AnySimpleType,
    /// `xs:anyAtomicType`, the base of the primitive datatypes.
    AnyAtomicType,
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
    /// `xs:normalizedString`, strings without a tab, a line feed or a carriage return.
    NormalizedString,
    /// `xs:token`, normalized strings without a space at either end or two spaces in a row.
    Token,
    /// `xs:language`, language tags such as `en-US`. Only their shape is checked.
    Language,
    /// `xs:NMTOKEN`, tokens made of the characters that are allowed in an XML name.
    NmToken,
    /// `xs:NMTOKENS`, one or more `xs:NMTOKEN`.
    NmTokens,
    /// `xs:Name`, XML 1.0 names, which may contain colons.
    Name,
    /// `xs:NCName`, names without a colon.
    NcName,
    /// `xs:ID`, identifiers of elements.
    Id,
    /// `xs:IDREF`, references to an `xs:ID`.
    IdRef,
    /// `xs:IDREFS`, one or more `xs:IDREF`.
    IdRefs,
    /// `xs:ENTITY`, names of unparsed entities that a document declares.
    Entity,
    /// `xs:ENTITIES`, one or more `xs:ENTITY`.
    Entities,
    /// `xs:integer`, integers of any size.
    Integer,
    /// `xs:nonPositiveInteger`, integers up to 0.
    NonPositiveInteger,
    /// `xs:negativeInteger`, integers up to −1.
    NegativeInteger,
    /// `xs:long`, the integers of an `i64`.
    Long,
    /// `xs:int`, the integers of an `i32`.
    Int,
    /// `xs:short`, the integers of an `i16`.
    Short,
    /// `xs:byte`, the integers of an `i8`.
    Byte,
    /// `xs:nonNegativeInteger`, integers from 0.
    NonNegativeInteger,
    /// `xs:unsignedLong`, the integers of a `u64`.
    UnsignedLong,
    /// `xs:unsignedInt`, the integers of a `u32`.
    UnsignedInt,
    /// `xs:unsignedShort`, the integers of a `u16`.
    UnsignedShort,
    /// `xs:unsignedByte`, the integers of a `u8`. `-0` is a literal of it and of every other unsigned datatype.
    UnsignedByte,
    /// `xs:positiveInteger`, integers from 1.
    PositiveInteger,
    /// `xs:yearMonthDuration`, durations of months only.
    YearMonthDuration,
    /// `xs:dayTimeDuration`, durations of seconds only.
    DayTimeDuration,
    /// `xs:dateTimeStamp`, `xs:dateTime` with a time zone offset.
    DateTimeStamp,
}

impl Datatype {
    /// The 49 datatypes, in the order of the sections that define them (XSD 1.1 Part 2 sections 3.2 to 3.4).
    ///
    /// The two special ones come first, then the 19 primitive ones and the 28 ordinary ones. This is also the order of
    /// the variants, and it stays the same for the whole major version.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::Variety};
    ///
    /// let lists = Datatype::all()
    ///     .into_iter()
    ///     .filter(|datatype| datatype.variety() == Some(Variety::List));
    /// assert!(lists.eq([Datatype::NmTokens, Datatype::IdRefs, Datatype::Entities]));
    /// ```
    #[must_use]
    pub const fn all() -> [Datatype; 49] {
        [
            Datatype::AnySimpleType,
            Datatype::AnyAtomicType,
            Datatype::String,
            Datatype::Boolean,
            Datatype::Decimal,
            Datatype::Float,
            Datatype::Double,
            Datatype::Duration,
            Datatype::DateTime,
            Datatype::Time,
            Datatype::Date,
            Datatype::GYearMonth,
            Datatype::GYear,
            Datatype::GMonthDay,
            Datatype::GDay,
            Datatype::GMonth,
            Datatype::HexBinary,
            Datatype::Base64Binary,
            Datatype::AnyUri,
            Datatype::QName,
            Datatype::Notation,
            Datatype::NormalizedString,
            Datatype::Token,
            Datatype::Language,
            Datatype::NmToken,
            Datatype::NmTokens,
            Datatype::Name,
            Datatype::NcName,
            Datatype::Id,
            Datatype::IdRef,
            Datatype::IdRefs,
            Datatype::Entity,
            Datatype::Entities,
            Datatype::Integer,
            Datatype::NonPositiveInteger,
            Datatype::NegativeInteger,
            Datatype::Long,
            Datatype::Int,
            Datatype::Short,
            Datatype::Byte,
            Datatype::NonNegativeInteger,
            Datatype::UnsignedLong,
            Datatype::UnsignedInt,
            Datatype::UnsignedShort,
            Datatype::UnsignedByte,
            Datatype::PositiveInteger,
            Datatype::YearMonthDuration,
            Datatype::DayTimeDuration,
            Datatype::DateTimeStamp,
        ]
    }

    /// The local name of the datatype, such as `unsignedByte`.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::UnsignedByte.name(), "unsignedByte");
    /// assert_eq!(Datatype::UnsignedByte.to_string(), "xs:unsignedByte");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        entry(self).name
    }

    /// The base type. `None` for `xs:anySimpleType`, whose base isn't a simple type.
    ///
    /// The base type of `xs:NMTOKENS`, `xs:IDREFS` and `xs:ENTITIES` is a list without a name. This method skips it and
    /// returns `AnySimpleType`. [`SimpleType::base_type`](crate::SimpleType::base_type) returns the list itself.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::Byte.base_type(), Some(Datatype::Short));
    /// assert_eq!(Datatype::Decimal.base_type(), Some(Datatype::AnyAtomicType));
    /// assert_eq!(Datatype::AnySimpleType.base_type(), None);
    /// ```
    #[must_use]
    pub const fn base_type(self) -> Option<Datatype> {
        entry(self).base_type
    }

    /// The primitive datatype that this one derives from, or the datatype itself if it's primitive.
    ///
    /// `None` for `xs:anySimpleType`, `xs:anyAtomicType` and the three lists.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Primitive};
    ///
    /// /// The type of a column for the values of a datatype.
    /// fn column(datatype: Datatype) -> &'static str {
    ///     match datatype.primitive() {
    ///         Some(Primitive::Decimal) => "NUMERIC",
    ///         Some(Primitive::Float | Primitive::Double) => "DOUBLE PRECISION",
    ///         Some(Primitive::Boolean) => "BOOLEAN",
    ///         Some(_) | None => "TEXT",
    ///     }
    /// }
    ///
    /// assert_eq!(column(Datatype::UnsignedByte), "NUMERIC");
    /// assert_eq!(column(Datatype::Language), "TEXT");
    /// assert_eq!(Datatype::NmTokens.primitive(), None);
    /// ```
    #[doc(alias = "kind")]
    #[must_use]
    pub const fn primitive(self) -> Option<Primitive> {
        entry(self).primitive()
    }

    /// Whether the values are atomic or lists. `None` for `xs:anySimpleType`, which has both.
    #[must_use]
    pub const fn variety(self) -> Option<Variety> {
        entry(self).variety()
    }

    /// The datatype of the items of `xs:NMTOKENS`, `xs:IDREFS` and `xs:ENTITIES`. `None` for every other datatype.
    #[must_use]
    #[inline]
    pub const fn item_type(self) -> Option<Datatype> {
        entry(self).item_type()
    }

    /// Whether the datatype is `xs:anySimpleType` or `xs:anyAtomicType`.
    #[must_use]
    pub const fn is_special(self) -> bool {
        matches!(self, Datatype::AnySimpleType | Datatype::AnyAtomicType)
    }

    /// Whether the datatype is one of the 19 primitive ones.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let ordinary = Datatype::all()
    ///     .into_iter()
    ///     .filter(|datatype| !datatype.is_special() && !datatype.is_primitive());
    /// assert_eq!(ordinary.count(), 28);
    /// ```
    #[must_use]
    pub const fn is_primitive(self) -> bool {
        matches!(self.base_type(), Some(Datatype::AnyAtomicType))
    }

    /// Whether `other` is the base type of this datatype, or the base type of that one, and so on. No datatype derives
    /// from itself.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert!(Datatype::Byte.is_derived_from(Datatype::Integer));
    /// assert!(!Datatype::Byte.is_derived_from(Datatype::Byte));
    /// ```
    #[must_use]
    pub const fn is_derived_from(self, other: Datatype) -> bool {
        let mut ancestor = self.base_type();
        while let Some(datatype) = ancestor {
            if datatype as u8 == other as u8 {
                return true;
            }
            ancestor = datatype.base_type();
        }
        false
    }
}

/// Writes `xs:` and the [name](Datatype::name). A width and a fill apply, and a precision has no effect.
impl fmt::Display for Datatype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_in_parts(f, |out| write!(out, "xs:{}", self.name()))
    }
}
