//! The constraining facets that hold for one datatype.

use crate::{
    Value,
    facet::{
        ExplicitTimezone,
        FacetKind,
        Pattern,
        WhiteSpace,
        bounds::{Bound, BoundValue},
        checks::Checks,
        enumeration::Enumeration,
        fixable_facets::{FixableFacets, SingleValue},
        pattern::Patterns,
    },
};
#[cfg(feature = "assertions")]
use crate::{definition::Assertion, facet::assertions::Assertions};
use core::fmt;

/// The constraining facets of a datatype, those that it inherits included (XSD 1.1 Part 2 section 4.3).
///
/// [`Datatype::facets`](crate::Datatype::facets) and [`SimpleType::facets`](crate::SimpleType::facets) return it. There is one method for each facet, and it answers
/// `None`, or an empty slice, where the datatype has no such facet.
///
/// ```
/// use xsd_rs::{Datatype, Value, facet::FacetKind};
///
/// let percentage = Datatype::UnsignedByte
///     .restrict()
///     .max_inclusive(100)
///     .build()?;
/// let facets = percentage.facets();
/// assert_eq!(facets.max_inclusive(), Some(&Value::from(100_u8)));
/// assert_eq!(facets.min_inclusive(), Some(&Value::from(0_u8)));
/// assert!(facets.is_fixed(FacetKind::WhiteSpace));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone)]
pub struct Facets {
    /// The facets that have a single value.
    pub(super) fixable: FixableFacets<BoundValue>,
    /// `pattern`, with the patterns of the base types first.
    pub(super) patterns: Patterns,
    /// The checks of a restriction, and in them `enumeration` and `assertions`, which no built-in datatype has.
    pub(super) checks: Checks,
}

/// The facets of a list that is not a restriction of another list. It has `whiteSpace` alone (XSD 1.1 Part 2 section 4.1.1).
pub(crate) static LIST: Facets = Facets::built_in(None, WhiteSpace::Collapse, &[]);

impl Facets {
    /// No facet, as `xs:anySimpleType`, `xs:anyAtomicType` and a union that is not a restriction of another union have it (XSD
    /// 1.1 Part 2 sections 4.1.1 and 4.1.6).
    pub(crate) const NONE: Facets = Facets {
        fixable: FixableFacets::NONE,
        patterns: Patterns::BuiltIn(&[]),
        checks: Checks::NONE,
    };

    /// The facets of a list that is not a restriction of another list.
    pub(crate) fn of_list() -> Facets {
        LIST.clone()
    }

    /// The value of a facet that has a single value. `None` for one that the datatype does not have, and for `pattern`,
    /// `enumeration` and `assertions`.
    pub(crate) fn single_value(&self, facet: FacetKind) -> Option<SingleValue<'_>> {
        self.fixable.value(facet)
    }

    /// The value of a bound.
    fn bound(&self, bound: Bound) -> Option<&Value> {
        self.fixable.bounds.get(bound).map(BoundValue::get)
    }

    /// The exact length, in characters for a text, in octets for binary data and in items for a list.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let digest = Datatype::HexBinary.restrict().length(32).build()?;
    /// assert_eq!(digest.facets().length(), Some(32));
    /// assert_eq!(digest.facets().max_length(), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn length(&self) -> Option<u64> {
        self.fixable.lengths.length
    }

    /// The smallest length, in the unit of [`length`](Facets::length).
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::NmTokens.facets().min_length(), Some(1));
    /// assert_eq!(Datatype::NmTokens.facets().max_length(), None);
    /// ```
    #[must_use]
    pub fn min_length(&self) -> Option<u64> {
        self.fixable.lengths.min_length
    }

    /// The largest length, in the unit of [`length`](Facets::length).
    #[must_use]
    pub fn max_length(&self) -> Option<u64> {
        self.fixable.lengths.max_length
    }

    /// The regular expressions, one for each derivation step that has a pattern. A literal matches all of them.
    #[must_use]
    pub fn patterns(&self) -> &[Pattern] {
        self.patterns.as_slice()
    }

    /// The only values allowed. They are those of the last derivation step that enumerates values. An empty slice allows
    /// no value, and `None` says that no step enumerates any.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Value};
    ///
    /// let size = Datatype::Integer
    ///     .restrict()
    ///     .enumeration([8, 10, 12])
    ///     .build()?;
    /// let sizes = size.facets().enumeration().unwrap_or_default();
    /// assert_eq!(sizes.first(), Some(&Value::from(8)));
    /// assert_eq!(Datatype::Integer.facets().enumeration(), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn enumeration(&self) -> Option<&[Value]> {
        self.checks.enumeration.as_deref().map(Enumeration::values)
    }

    /// What normalization does to the whitespace of a literal. `None` for `xs:anySimpleType`, `xs:anyAtomicType` and a
    /// union.
    #[must_use]
    pub fn white_space(&self) -> Option<WhiteSpace> {
        self.fixable.white_space
    }

    /// The largest value, as a value of the primitive datatype. It can be given to another definition as it is.
    #[must_use]
    pub fn max_inclusive(&self) -> Option<&Value> {
        self.bound(Bound::MaxInclusive)
    }

    /// A value above every value allowed.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Value};
    ///
    /// let share = Datatype::Decimal
    ///     .restrict()
    ///     .min_exclusive(0)
    ///     .max_exclusive(1)
    ///     .build()?;
    /// let bounds = (
    ///     share.facets().min_exclusive(),
    ///     share.facets().max_exclusive(),
    /// );
    /// assert_eq!(bounds, (Some(&Value::from(0_u8)), Some(&Value::from(1_u8))));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn max_exclusive(&self) -> Option<&Value> {
        self.bound(Bound::MaxExclusive)
    }

    /// A value below every value allowed.
    #[must_use]
    pub fn min_exclusive(&self) -> Option<&Value> {
        self.bound(Bound::MinExclusive)
    }

    /// The smallest value, as a value of the primitive datatype. It can be given to another definition as it is.
    #[must_use]
    pub fn min_inclusive(&self) -> Option<&Value> {
        self.bound(Bound::MinInclusive)
    }

    /// The largest number of digits of a decimal, as [`Decimal::total_digits`](crate::numeric::Decimal::total_digits)
    /// counts them.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// // The column type `NUMERIC(8, 2)` of a database.
    /// let price = Datatype::Decimal
    ///     .restrict()
    ///     .total_digits(8)
    ///     .fraction_digits(2)
    ///     .build()?;
    /// let facets = price.facets();
    /// assert_eq!(
    ///     (facets.total_digits(), facets.fraction_digits()),
    ///     (Some(8), Some(2))
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn total_digits(&self) -> Option<u64> {
        self.fixable.digits.total
    }

    /// The largest number of digits after the point of a decimal. It is 0 for `xs:integer`.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::Integer.facets().fraction_digits(), Some(0));
    /// assert_eq!(Datatype::Decimal.facets().fraction_digits(), None);
    /// ```
    #[must_use]
    pub fn fraction_digits(&self) -> Option<u64> {
        self.fixable.digits.fraction
    }

    /// The XPath tests, those of the base type first. A value passes all of them.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let even = Datatype::Integer
    ///     .restrict()
    ///     .assertion("$value mod 2 = 0")
    ///     .build()?;
    /// let tests = even
    ///     .facets()
    ///     .assertions()
    ///     .iter()
    ///     .map(|assertion| assertion.test())
    ///     .collect::<Vec<_>>();
    /// assert_eq!(tests, ["$value mod 2 = 0"]);
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    #[cfg(feature = "assertions")]
    #[must_use]
    pub fn assertions(&self) -> &[Assertion] {
        self.checks.assertions.as_deref().map_or(&[], Assertions::written)
    }

    /// Whether a date or time value has a time zone offset. `None` for a datatype whose values are not dates or times.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::ExplicitTimezone};
    ///
    /// let explicit_timezone = |datatype: Datatype| datatype.facets().explicit_timezone();
    /// assert_eq!(
    ///     explicit_timezone(Datatype::DateTimeStamp),
    ///     Some(ExplicitTimezone::Required)
    /// );
    /// assert_eq!(
    ///     explicit_timezone(Datatype::Date),
    ///     Some(ExplicitTimezone::Optional)
    /// );
    /// assert_eq!(explicit_timezone(Datatype::Duration), None);
    /// ```
    #[must_use]
    pub fn explicit_timezone(&self) -> Option<ExplicitTimezone> {
        self.fixable.explicit_timezone
    }

    /// Whether the datatype has the facet and forbids a restriction to change it.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::FacetKind};
    ///
    /// assert!(Datatype::Date.facets().is_fixed(FacetKind::WhiteSpace));
    /// assert!(!Datatype::Token.facets().is_fixed(FacetKind::WhiteSpace));
    /// ```
    #[must_use]
    pub fn is_fixed(&self, facet: FacetKind) -> bool {
        self.fixable.fixed.contains(facet)
    }
}

/// Shows each facet that the datatype has, by the name of its method.
// By hand, because most datatypes have few of the facets.
impl fmt::Debug for Facets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// Adds a facet that is there.
        fn show(shown: &mut fmt::DebugStruct<'_, '_>, name: &str, facet: Option<impl fmt::Debug>) {
            if let Some(facet) = facet {
                shown.field(name, &facet);
            }
        }

        let mut shown = f.debug_struct("Facets");
        show(&mut shown, "length", self.length());
        show(&mut shown, "min_length", self.min_length());
        show(&mut shown, "max_length", self.max_length());
        show(&mut shown, "patterns", Some(self.patterns()).filter(|patterns| !patterns.is_empty()));
        show(&mut shown, "enumeration", self.enumeration());
        show(&mut shown, "white_space", self.white_space());
        show(&mut shown, "max_inclusive", self.max_inclusive());
        show(&mut shown, "max_exclusive", self.max_exclusive());
        show(&mut shown, "min_exclusive", self.min_exclusive());
        show(&mut shown, "min_inclusive", self.min_inclusive());
        show(&mut shown, "total_digits", self.total_digits());
        show(&mut shown, "fraction_digits", self.fraction_digits());
        #[cfg(feature = "assertions")]
        show(&mut shown, "assertions", Some(self.assertions()).filter(|assertions| !assertions.is_empty()));
        show(&mut shown, "explicit_timezone", self.explicit_timezone());
        shown.finish()
    }
}
