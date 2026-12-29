//! The fundamental facets.

/// The shape of the values of a datatype (XSD 1.1 Part 2 section 4.1.1).
///
/// ```
/// use xsd_rs::{Datatype, SimpleType, facet::Variety};
///
/// assert_eq!(Datatype::Date.variety(), Some(Variety::Atomic));
/// assert_eq!(Datatype::NmTokens.variety(), Some(Variety::List));
///
/// let date_or_year = SimpleType::union_of([Datatype::Date, Datatype::GYear])?;
/// assert_eq!(date_or_year.variety(), Some(Variety::Union));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variety {
    /// Each value is one item that has no parts.
    Atomic,
    /// Each value is a sequence of atomic values.
    List,
    /// Each value is a value of one of the member types.
    Union,
}

/// The order of the values of a datatype (XSD 1.1 Part 2 section 4.2.1).
///
/// A restriction keeps the answer of its base type, even where it leaves only values that can all be compared. The
/// answer for `xs:dateTimeStamp` is therefore `Partial`, although
/// [`DateTimeStamp`](crate::temporal::DateTimeStamp) implements `Ord`.
///
/// ```
/// use xsd_rs::{Datatype, facet::Ordered};
///
/// assert_eq!(Datatype::Decimal.ordered(), Some(Ordered::Total));
/// assert_eq!(Datatype::DateTime.ordered(), Some(Ordered::Partial));
/// assert_eq!(Datatype::String.ordered(), Some(Ordered::False));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ordered {
    /// The Recommendation prescribes no order, so two values are equal or incomparable.
    False,
    /// Some pairs of values are incomparable.
    Partial,
    /// Every two values can be compared.
    Total,
}

/// The size of a value space (XSD 1.1 Part 2 section 4.2.3).
///
/// ```
/// use xsd_rs::{Datatype, facet::Cardinality};
///
/// assert_eq!(Datatype::Byte.cardinality(), Some(Cardinality::Finite));
/// assert_eq!(
///     Datatype::Integer.cardinality(),
///     Some(Cardinality::CountablyInfinite)
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cardinality {
    /// The values are finitely many.
    Finite,
    /// The values are as many as the integers.
    CountablyInfinite,
}

/// The four fundamental facets (XSD 1.1 Part 2 section 4.2).
#[derive(Clone, Copy, Debug)]
pub(crate) struct FundamentalFacets {
    /// Whether the values have an order.
    pub(crate) ordered: Ordered,
    /// Whether the values have a smallest and a largest one.
    pub(crate) bounded: bool,
    /// Whether the values are finitely many.
    pub(crate) cardinality: Cardinality,
    /// Whether the values are numbers.
    pub(crate) numeric: bool,
}
