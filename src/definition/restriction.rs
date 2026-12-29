//! A new datatype made from a base type and facets.

#[cfg(feature = "patterns")]
use crate::definition::restriction::expressions::Expressions;
use crate::{
    Context,
    SimpleType,
    definition::FacetValue,
    facet::{ExplicitTimezone, FacetKind, WhiteSpace, bounds::Bound, enumeration::MOST_VALUES, fixable_facets::FixableFacets},
};
use alloc::vec::Vec;

mod build;
#[cfg(feature = "patterns")]
mod expressions;

/// The facets of a new datatype, from [`SimpleType::restrict`] to [`build`](Restriction::build).
///
/// There is one method for each constraining facet. A bound and an enumerated value are given as a literal, as a number
/// of Rust or as a value of this crate, all of which convert into a [`FacetValue`].
///
/// Every step narrows the base type. A facet given here replaces the same facet of the base type, except that patterns
/// and assertions add up. `build` checks the whole step and reports one of the faults.
///
/// ```
/// use xsd_rs::Datatype;
///
/// let percentage = Datatype::Decimal
///     .restrict()
///     .min_inclusive(0)
///     .max_inclusive(100)
///     .fraction_digits(2)
///     .build()?;
/// assert!(percentage.validate("99.95").is_ok());
/// assert!(percentage.validate("99.955").is_err());
///
/// let size = Datatype::Token
///     .restrict()
///     .enumeration(["S", "M", "L"])
///     .build()?;
/// assert!(size.validate("XL").is_err());
/// # Ok::<(), xsd_rs::definition::DefinitionError>(())
/// ```
#[derive(Clone, Debug)]
#[must_use = "a restriction is no datatype before `build`"]
pub struct Restriction<'c> {
    /// The base type.
    base: SimpleType,
    /// What resolves the names in the literals of facets.
    context: &'c Context<'c>,
    /// The facets that have a single value. The bounds are not read yet, and no facet is marked as fixed before [`build`].
    ///
    /// [`build`]: Restriction::build
    fixable: FixableFacets<FacetValue>,
    /// The enumerated values. An empty vector allows none, and `None` allows every value.
    enumeration: Option<Vec<FacetValue>>,
    /// The facets that [`fix`](Restriction::fix) names, in the order of the calls. One can be named before it is given.
    fixed: Vec<FacetKind>,
    /// The first facet that is given a second time.
    repeated: Option<FacetKind>,
    /// The patterns and the assertions.
    #[cfg(feature = "patterns")]
    expressions: Expressions,
}

impl<'c> Restriction<'c> {
    /// The restriction of `base` without any facet yet, whose literals are read in `context`.
    pub(crate) fn new(base: SimpleType, context: &'c Context<'c>) -> Restriction<'c> {
        Restriction {
            base,
            context,
            fixable: FixableFacets::NONE,
            enumeration: None,
            fixed: Vec::new(),
            repeated: None,
            #[cfg(feature = "patterns")]
            expressions: Expressions::new(),
        }
    }
}

impl Restriction<'_> {
    /// Sets the exact length, in characters for a text, in octets for binary data and in items for a list. A name of
    /// `xs:QName` or `xs:NOTATION` has no length, so no facet of length refuses one.
    pub fn length(mut self, length: u64) -> Self {
        let before = self.fixable.lengths.length.replace(length);
        self.after_giving(FacetKind::Length, before)
    }

    /// Sets the smallest length, in the unit of [`length`](Restriction::length).
    pub fn min_length(mut self, length: u64) -> Self {
        let before = self.fixable.lengths.min_length.replace(length);
        self.after_giving(FacetKind::MinLength, before)
    }

    /// Sets the largest length, in the unit of [`length`](Restriction::length).
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let user_name = Datatype::NcName
    ///     .restrict()
    ///     .min_length(3)
    ///     .max_length(16)
    ///     .build()?;
    /// assert!(user_name.validate("ada").is_ok());
    /// assert!(user_name.validate("al").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn max_length(mut self, length: u64) -> Self {
        let before = self.fixable.lengths.max_length.replace(length);
        self.after_giving(FacetKind::MaxLength, before)
    }

    /// Adds the values that are allowed. An empty iterator allows none, so the datatype then accepts no literal.
    ///
    /// Each item of the iterator is one value. A [`List`](crate::List) is an iterator over its items, and so are `NmTokens`,
    /// `IdRefs` and `Entities`. To allow one value that is a list, pass an array with it, as in `enumeration([list])`.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let allowed = |sizes: &[String]| Datatype::Token.restrict().enumeration(sizes).build();
    /// let sizes = allowed(&[String::from("S"), String::from("M")])?;
    /// assert!(sizes.validate("M").is_ok());
    /// assert!(sizes.validate("L").is_err());
    /// assert!(allowed(&[])?.validate("S").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn enumeration(mut self, values: impl IntoIterator<Item: Into<FacetValue>>) -> Self {
        let given = self.enumeration.get_or_insert_default();
        // One value more than the limit shows that it is exceeded, so an endless iterator is never read to its end.
        given.extend(values.into_iter().take(MOST_VALUES + 1 - given.len()).map(Into::into));
        self
    }

    /// Sets what normalization does to whitespace. A restriction can ask for more than its base type and never for less.
    ///
    /// ```
    /// use xsd_rs::{Datatype, facet::WhiteSpace};
    ///
    /// let line = Datatype::String
    ///     .restrict()
    ///     .white_space(WhiteSpace::Replace)
    ///     .build()?;
    /// assert_eq!(line.normalize_white_space("a\tb"), "a b");
    /// assert!(line.validate("a\tb").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn white_space(mut self, white_space: WhiteSpace) -> Self {
        let before = self.fixable.white_space.replace(white_space);
        self.after_giving(FacetKind::WhiteSpace, before)
    }

    /// Sets the largest value, which has to be a value of the base type. A value that cannot be compared with it is
    /// refused too, such as a time with an offset beside a bound without one.
    pub fn max_inclusive(self, bound: impl Into<FacetValue>) -> Self {
        self.with_bound(Bound::MaxInclusive, bound.into())
    }

    /// Sets a value above every value allowed.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let summer = Datatype::Date
    ///     .restrict()
    ///     .min_inclusive("2025-06-01")
    ///     .max_exclusive("2025-09-01")
    ///     .build()?;
    /// assert!(summer.validate("2025-08-31").is_ok());
    /// assert!(summer.validate("2025-09-01").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn max_exclusive(self, bound: impl Into<FacetValue>) -> Self {
        self.with_bound(Bound::MaxExclusive, bound.into())
    }

    /// Sets a value below every value allowed.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let price = Datatype::Decimal
    ///     .restrict()
    ///     .min_exclusive(0)
    ///     .total_digits(8)
    ///     .fraction_digits(2)
    ///     .build()?;
    /// assert!(price.validate("0.01").is_ok());
    /// assert!(price.validate("0").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn min_exclusive(self, bound: impl Into<FacetValue>) -> Self {
        self.with_bound(Bound::MinExclusive, bound.into())
    }

    /// Sets the smallest value, which has to be a value of the base type. A value that cannot be compared with it is
    /// refused too.
    pub fn min_inclusive(self, bound: impl Into<FacetValue>) -> Self {
        self.with_bound(Bound::MinInclusive, bound.into())
    }

    /// Sets the largest number of digits of a decimal, which is at least 1.
    pub fn total_digits(mut self, digits: u64) -> Self {
        let before = self.fixable.digits.total.replace(digits);
        self.after_giving(FacetKind::TotalDigits, before)
    }

    /// Sets the largest number of digits after the point of a decimal.
    pub fn fraction_digits(mut self, digits: u64) -> Self {
        let before = self.fixable.digits.fraction.replace(digits);
        self.after_giving(FacetKind::FractionDigits, before)
    }

    /// Sets whether a date or time value has a time zone offset.
    pub fn explicit_timezone(mut self, explicit_timezone: ExplicitTimezone) -> Self {
        let before = self.fixable.explicit_timezone.replace(explicit_timezone);
        self.after_giving(FacetKind::ExplicitTimezone, before)
    }

    /// Fixes a facet that this step gives. The facets `pattern`, `enumeration` and `assertions` cannot be fixed.
    ///
    /// A restriction of the new datatype cannot give the facet another value. One that says nothing about the facet inherits
    /// it as fixed. One that gives the same value again gives a facet of its own, which is fixed only when that step fixes it
    /// too (XSD 1.1 Part 2 section 4.3.1.2). A further step can narrow it then.
    ///
    /// ```
    /// use xsd_rs::{Datatype, definition::DefinitionErrorKind, facet::FacetKind};
    ///
    /// let code = Datatype::Token
    ///     .restrict()
    ///     .max_length(3)
    ///     .fix(FacetKind::MaxLength)
    ///     .build()?;
    /// let error = code.restrict().max_length(2).build().unwrap_err();
    /// assert_eq!(error.kind(), DefinitionErrorKind::FacetFixed);
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn fix(mut self, facet: FacetKind) -> Self {
        self.fixed.push(facet);
        self
    }

    /// Gives one of the four bounds its value.
    fn with_bound(mut self, bound: Bound, value: FacetValue) -> Self {
        let before = self.fixable.bounds.replace(bound, value);
        self.after_giving(bound.facet(), before)
    }

    /// Notes that the step gives `facet` twice when the facet had a value `before`.
    fn after_giving<T>(mut self, facet: FacetKind, before: Option<T>) -> Self {
        self.repeated = self.repeated.or(before.map(|_| facet));
        self
    }
}
