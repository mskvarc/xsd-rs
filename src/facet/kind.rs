//! The names of the constraining facets.

use core::fmt;
use iri_rs::{Iri, iri};

/// One of the fourteen constraining facets (XSD 1.1 Part 2 section 4.3).
///
/// ```
/// use xsd_rs::facet::FacetKind;
///
/// assert_eq!(FacetKind::MaxInclusive.name(), "maxInclusive");
/// assert_eq!(
///     FacetKind::MaxInclusive.iri(),
///     "http://www.w3.org/2001/XMLSchema#maxInclusive"
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FacetKind {
    /// `length`, the exact length of a text, of an octet sequence or of a list.
    Length,
    /// `minLength`, the smallest length.
    MinLength,
    /// `maxLength`, the largest length.
    MaxLength,
    /// `pattern`, the regular expressions that a literal matches.
    Pattern,
    /// `enumeration`, the only values allowed.
    Enumeration,
    /// `whiteSpace`, which whitespace `normalize_white_space` changes, and which a literal therefore cannot hold.
    WhiteSpace,
    /// `maxInclusive`, the largest value.
    MaxInclusive,
    /// `maxExclusive`, a value above every value allowed.
    MaxExclusive,
    /// `minExclusive`, a value below every value allowed.
    MinExclusive,
    /// `minInclusive`, the smallest value.
    MinInclusive,
    /// `totalDigits`, the largest number of digits of a decimal.
    TotalDigits,
    /// `fractionDigits`, the largest number of digits after the point of a decimal.
    FractionDigits,
    /// `assertions`, the XPath tests that a value passes.
    Assertions,
    /// `explicitTimezone`, whether a date or time value has an offset.
    ExplicitTimezone,
}

impl FacetKind {
    /// The fourteen facets, in the order of the Recommendation.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::FacetKind};
    ///
    /// let fixed = FacetKind::all()
    ///     .into_iter()
    ///     .filter(|facet| Datatype::DateTimeStamp.facets().is_fixed(*facet));
    /// assert!(fixed.eq([FacetKind::WhiteSpace, FacetKind::ExplicitTimezone]));
    /// ```
    #[must_use]
    pub const fn all() -> [FacetKind; 14] {
        [
            FacetKind::Length,
            FacetKind::MinLength,
            FacetKind::MaxLength,
            FacetKind::Pattern,
            FacetKind::Enumeration,
            FacetKind::WhiteSpace,
            FacetKind::MaxInclusive,
            FacetKind::MaxExclusive,
            FacetKind::MinExclusive,
            FacetKind::MinInclusive,
            FacetKind::TotalDigits,
            FacetKind::FractionDigits,
            FacetKind::Assertions,
            FacetKind::ExplicitTimezone,
        ]
    }

    /// The name of the facet in the Recommendation, such as `maxInclusive`.
    ///
    /// ```
    /// use xsd_rs::facet::FacetKind;
    ///
    /// const PATTERN: &str = FacetKind::Pattern.name();
    /// assert_eq!(PATTERN, "pattern");
    /// ```
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.name_and_iri().0
    }

    /// The IRI of the facet, `http://www.w3.org/2001/XMLSchema#` followed by its name.
    ///
    /// The method is `const`, so tables of IRIs can be constants.
    ///
    /// ```
    /// use iri_rs::Iri;
    /// use xsd_rs::facet::FacetKind;
    ///
    /// const LENGTHS: [Iri<&str>; 2] = [FacetKind::MinLength.iri(), FacetKind::MaxLength.iri()];
    /// assert_eq!(LENGTHS[0], "http://www.w3.org/2001/XMLSchema#minLength");
    /// ```
    #[must_use]
    pub const fn iri(self) -> Iri<&'static str> {
        self.name_and_iri().1
    }

    /// The facet with this name, such as `minLength`. Names are case-sensitive and take no prefix.
    ///
    /// ```
    /// use xsd_rs::facet::FacetKind;
    ///
    /// assert_eq!(
    ///     FacetKind::from_name("minLength"),
    ///     Some(FacetKind::MinLength)
    /// );
    /// assert_eq!(FacetKind::from_name("minlength"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<FacetKind> {
        FacetKind::all().into_iter().find(|facet| facet.name() == name)
    }

    /// The facet with this IRI. `None` for every other text, which includes the IRI of a datatype and that of the use of a facet
    /// in a datatype.
    ///
    /// The text can be a `&str`, a `String` or an [`Iri`] of any storage. The comparison is exact.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::FacetKind};
    ///
    /// let iri = "http://www.w3.org/2001/XMLSchema#pattern";
    /// assert_eq!(FacetKind::from_iri(iri), Some(FacetKind::Pattern));
    /// assert_eq!(FacetKind::from_iri(Datatype::Date.iri()), None);
    /// ```
    #[must_use]
    pub fn from_iri(iri: impl AsRef<str>) -> Option<FacetKind> {
        let iri = iri.as_ref();
        FacetKind::all().into_iter().find(|facet| facet.iri().as_str() == iri)
    }

    /// The name of the facet and its IRI, which ends in the name.
    const fn name_and_iri(self) -> (&'static str, Iri<&'static str>) {
        /// The pair for one name.
        macro_rules! named {
            ($name:literal) => {
                ($name, iri!(concat!("http://www.w3.org/2001/XMLSchema#", $name)))
            };
        }
        match self {
            FacetKind::Length => named!("length"),
            FacetKind::MinLength => named!("minLength"),
            FacetKind::MaxLength => named!("maxLength"),
            FacetKind::Pattern => named!("pattern"),
            FacetKind::Enumeration => named!("enumeration"),
            FacetKind::WhiteSpace => named!("whiteSpace"),
            FacetKind::MaxInclusive => named!("maxInclusive"),
            FacetKind::MaxExclusive => named!("maxExclusive"),
            FacetKind::MinExclusive => named!("minExclusive"),
            FacetKind::MinInclusive => named!("minInclusive"),
            FacetKind::TotalDigits => named!("totalDigits"),
            FacetKind::FractionDigits => named!("fractionDigits"),
            FacetKind::Assertions => named!("assertions"),
            FacetKind::ExplicitTimezone => named!("explicitTimezone"),
        }
    }
}

/// Writes the [name](FacetKind::name).
impl fmt::Display for FacetKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}
