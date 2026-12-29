//! The checks of a literal and of a value against the facets of a restriction.
//!
//! The facets of a restriction are those that it gives and those of its base type that it does not replace. So one pass over them
//! checks every derivation step.

#[cfg(feature = "assertions")]
use crate::facet::assertions::Assertions;
use crate::{
    Error,
    Primitive,
    SimpleType,
    Value,
    assess::call::Call,
    error::{ErrorKind, cause::Cause},
    facet::{
        ExplicitTimezone,
        FacetKind,
        Facets,
        Variety,
        WhiteSpace,
        bounds::check::BoundsCheck,
        derivation::GivenFacets,
        enumeration::Enumeration,
        length::{self, Lengths},
        pattern::Patterns,
        value_check::ValueCheck,
    },
    value::assessed::Assessed,
};
use alloc::{sync::Arc, vec::Vec};

/// What a restriction checks beyond the facets of its built-in datatype, which the scanner of that datatype checks.
#[derive(Clone)]
pub(super) struct Checks {
    /// The strictest `whiteSpace` among those that a restriction made stricter than in its base type. A valid literal is one that
    /// it does not change.
    white_space: Option<WhiteSpace>,
    /// `enumeration`.
    pub(super) enumeration: Option<Arc<Enumeration>>,
    /// The part that the length and the enumeration check.
    checked_part: CheckedPart,
    /// Whether a facet has to check the literal.
    literal_check: LiteralCheck,
    /// The checks of a value without `assertions`. An error names the first facet that refuses the value, in this order.
    on_value: Vec<ValueCheck>,
    /// What these checks and the assertions need.
    subject: Subject,
    /// The height of the highest test among the assertions. It is 0 without assertions.
    height_of_assertions: usize,
    /// `assertions`, which are checked after all other facets. `None` when there are none.
    #[cfg(feature = "assertions")]
    pub(super) assertions: Option<Arc<Assertions>>,
}

/// Whether a facet of a restriction has to check the literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LiteralCheck {
    /// The checks of the value are enough.
    NotNeeded,
    /// At least one facet checks the literal.
    Needed,
}

/// What the checks of a value need to give their answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Subject {
    /// Nothing, because there are none.
    Nothing,
    /// The form of the literal, without its value.
    Form,
    /// The value.
    Value,
}

/// The part that the length and the enumeration of a datatype check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CheckedPart {
    /// The literal of a text. Each text has one literal, which is the text itself.
    Literal,
    /// The name of a value of `xs:QName` or `xs:NOTATION`. Every length is valid for it.
    Name,
    /// The atomic value.
    Atomic,
    /// The items of a list, or the value of a union.
    Items,
}

impl Checks {
    /// No checks, for a datatype that is not a restriction.
    pub(super) const NONE: Checks = Checks {
        white_space: None,
        enumeration: None,
        checked_part: CheckedPart::Items,
        literal_check: LiteralCheck::NotNeeded,
        on_value: Vec::new(),
        subject: Subject::Nothing,
        height_of_assertions: 0,
        #[cfg(feature = "assertions")]
        assertions: None,
    };

    /// The checks of a restriction of `base_type`. `whole` has the facets that it gives and those that it inherits.
    pub(super) fn of_restriction(base_type: &SimpleType, mut given: GivenFacets, whole: &Facets) -> Checks {
        let base = base_type.facets();
        let checked_part = CheckedPart::of(base_type);
        let is_stricter = |given: &WhiteSpace| base.white_space().is_none_or(|base| given.is_stricter_than(base));
        let white_space = given.fixable.white_space.filter(is_stricter).or(base.checks.white_space);
        let checks_literal = white_space.is_some() || whole.has_given_pattern() || checked_part == CheckedPart::Literal;
        let enumeration = given.enumeration.take().map(|values| Arc::new(checked_part.enumeration_of(values)));
        let enumeration = enumeration.or_else(|| base.checks.enumeration.clone());
        let on_value = checked_part.value_checks(&base.checks.on_value, &given, whole, enumeration.as_ref());
        #[cfg(feature = "assertions")]
        let assertions = given.assertions.behind(base.checks.assertions.as_ref());
        #[cfg(feature = "assertions")]
        let height_of_assertions = assertions.as_deref().map_or(0, Assertions::height);
        #[cfg(not(feature = "assertions"))]
        let height_of_assertions = 0;
        Checks {
            subject: if height_of_assertions > 0 { Subject::Value } else { Subject::of(&on_value) },
            height_of_assertions,
            white_space,
            checked_part,
            literal_check: if checks_literal { LiteralCheck::Needed } else { LiteralCheck::NotNeeded },
            on_value,
            enumeration,
            #[cfg(feature = "assertions")]
            assertions,
        }
    }
}

impl Facets {
    /// The most levels that the evaluation of an assertion adds to the stack. It is 0 exactly when the datatype has no assertions.
    pub(crate) fn height_of_assertions(&self) -> usize {
        self.checks.height_of_assertions
    }

    /// Whether the datatype has assertions, those of its base type included.
    pub(crate) fn has_assertions(&self) -> bool {
        self.checks.height_of_assertions > 0
    }

    /// Whether a facet of a restriction needs the value and not only the form of the literal. If none does, no value is built to
    /// check a literal, and [`check_form`](Facets::check_form) does the rest.
    #[inline]
    pub(crate) fn constrain_values(&self) -> bool {
        self.checks.subject == Subject::Value
    }

    /// Whether a restriction gave a pattern. The patterns of the built-in datatypes accept every canonical representation, so no
    /// value has to be written for them.
    pub(crate) fn has_given_pattern(&self) -> bool {
        matches!(self.patterns, Patterns::Shared(_))
    }

    /// Checks a literal against `pattern` and against a `whiteSpace` that a restriction made stricter. For a datatype whose
    /// literals are its values it checks the length and the enumeration too.
    ///
    /// The literal is already one of the built-in datatype, the list or the union below the restrictions. The error has the first
    /// facet that refuses it, in the order that [`Error::facet`](crate::Error::facet) names, and the first pattern that does.
    #[inline]
    pub(crate) fn check_literal(&self, literal: &str) -> Result<(), Cause> {
        match self.checks.literal_check {
            LiteralCheck::NotNeeded => Ok(()),
            LiteralCheck::Needed => self.check_needed_literal(literal),
        }
    }

    /// Checks a literal for [`check_literal`](Facets::check_literal) when at least one facet needs it.
    fn check_needed_literal(&self, literal: &str) -> Result<(), Cause> {
        if self.checks.white_space.is_some_and(|white_space| !white_space.keeps(literal)) {
            return Err(FacetKind::WhiteSpace.into());
        }
        #[cfg(feature = "patterns")]
        self.patterns.check(literal)?;
        if self.checks.checked_part == CheckedPart::Literal {
            let lengths = &self.fixable.lengths;
            if lengths.is_given() {
                lengths.check(length::of_text(literal))?;
            }
            if self.checks.enumeration.as_ref().is_some_and(|enumeration| !enumeration.has_text(literal)) {
                return Err(FacetKind::Enumeration.into());
            }
        }
        Ok(())
    }

    /// Checks what the form of a literal shows about its value, which are the number of items in a list and the time zone offset.
    ///
    /// The literal is already one of the built-in datatype, the list or the union below the restrictions. Its value can be unknown,
    /// because it is beyond a limit or depends on a context.
    #[inline]
    pub(crate) fn check_form(&self, literal: &str) -> Result<(), FacetKind> {
        match self.checks.subject {
            Subject::Nothing => Ok(()),
            Subject::Form | Subject::Value => self.checks.on_value.iter().try_for_each(|check| check.check_form(literal)),
        }
    }

    /// Checks a value against every facet that [`check_literal`](Facets::check_literal) does not check. The assertions come last,
    /// so nothing is evaluated for a value that another facet refuses.
    ///
    /// # Errors
    ///
    /// Returns [`Facet`](ErrorKind::Facet) with the datatype of `assessed` and the first facet that refuses the value. An
    /// assertion that cannot be decided gives an error that is not a violation.
    pub(crate) fn check_value(&self, assessed: Assessed<'_>, call: &Call<'_>) -> Result<(), Error> {
        let items = assessed.items();
        for check in &self.checks.on_value {
            if let Err(cause) = check.check(items) {
                return Err(Error::because(ErrorKind::Facet, assessed.simple_type(), cause));
            }
        }
        #[cfg(feature = "assertions")]
        if let Some(assertions) = &self.checks.assertions {
            return assertions.check(assessed, call);
        }
        // Only an assertion needs the current time.
        #[cfg(not(feature = "assertions"))]
        let _ = call;
        Ok(())
    }
}

impl Subject {
    /// What these checks need.
    fn of(checks: &[ValueCheck]) -> Subject {
        if checks.is_empty() {
            Subject::Nothing
        } else if checks.iter().all(ValueCheck::is_about_form) {
            Subject::Form
        } else {
            Subject::Value
        }
    }
}

impl CheckedPart {
    /// The part that the length and the enumeration check in a restriction of `base_type`.
    fn of(base_type: &SimpleType) -> CheckedPart {
        match (base_type.variety(), base_type.primitive()) {
            (Some(Variety::Atomic), Some(Primitive::String | Primitive::AnyUri)) => CheckedPart::Literal,
            (Some(Variety::Atomic), Some(Primitive::QName | Primitive::Notation)) => CheckedPart::Name,
            (Some(Variety::Atomic), Some(_)) => CheckedPart::Atomic,
            (Some(Variety::Atomic), None) | (Some(Variety::List | Variety::Union) | None, _) => CheckedPart::Items,
        }
    }

    /// The enumerated values, prepared for the search that this part needs.
    fn enumeration_of(self, values: Vec<Value>) -> Enumeration {
        match self {
            CheckedPart::Literal => Enumeration::of_texts(values),
            CheckedPart::Name | CheckedPart::Atomic | CheckedPart::Items => Enumeration::of_values(values),
        }
    }

    /// The check of the length of a value. `None` for a text, whose literal is checked instead, and for a name, for which every
    /// length is valid.
    fn length_check(self, lengths: Lengths) -> Option<ValueCheck> {
        match self {
            CheckedPart::Literal | CheckedPart::Name => None,
            CheckedPart::Atomic => Some(ValueCheck::Octets(lengths)),
            CheckedPart::Items => Some(ValueCheck::Items(lengths)),
        }
    }

    /// The checks of a value, in the order in which an error names their facets. `of_base` are those of the base type.
    ///
    /// Each value is already one of the built-in datatype. So the facets of that datatype are checked again only when a restriction
    /// gives a facet of the same section.
    fn value_checks(self, of_base: &[ValueCheck], given: &GivenFacets, whole: &Facets, enumeration: Option<&Arc<Enumeration>>) -> Vec<ValueCheck> {
        let of_timezone = whole.explicit_timezone().filter(|value| *value != ExplicitTimezone::Optional);
        let mut checks = Vec::from_iter(of_timezone.map(ValueCheck::ExplicitTimezone));
        if self == CheckedPart::Literal {
            return checks;
        }
        let has_length = |check: &ValueCheck| matches!(check, ValueCheck::Items(_) | ValueCheck::Octets(_));
        if given.fixable.lengths.is_given() || of_base.iter().any(has_length) {
            checks.extend(self.length_check(whole.fixable.lengths));
        }
        checks.extend(enumeration.cloned().map(ValueCheck::Enumeration));
        let bounds = whole.fixable.bounds.of_restrictions();
        if !bounds.is_empty() {
            checks.push(ValueCheck::Bounds(BoundsCheck::new(bounds)));
        }
        if given.fixable.digits.is_given() || of_base.iter().any(|check| matches!(check, ValueCheck::Digits(_))) {
            checks.push(ValueCheck::Digits(whole.fixable.digits));
        }
        checks
    }
}
