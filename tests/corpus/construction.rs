//! Datatypes of the crate, made from the definitions of the vectors and of the schema suite.

use crate::definition::{Definition, ExpandedName, Facet};
use std::collections::BTreeMap;
use xsd_rs::{
    Context,
    Datatype,
    SimpleType,
    definition::{Assertion, DefinitionError, Restriction},
    facet::{ExplicitTimezone, FacetKind, WhiteSpace},
    name::QName,
};

/// Why a definition is not made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The definition breaks a rule of the standard.
    Invalid(String),
    /// The crate cannot tell whether the definition is valid.
    Open(String),
}

impl From<DefinitionError> for Refusal {
    fn from(error: DefinitionError) -> Refusal {
        if error.is_violation() {
            Refusal::Invalid(error.to_string())
        } else {
            Refusal::Open(error.to_string())
        }
    }
}

/// What a source declares around a definition.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Surroundings<'a> {
    /// The namespace names by prefix, for a facet that has no declarations of its own. Without them nothing is known.
    pub(crate) namespaces: Option<&'a BTreeMap<String, String>>,
    /// The notations.
    pub(crate) notations: &'a [ExpandedName],
}

/// Makes the datatype.
pub(crate) fn make(definition: &Definition, around: Surroundings<'_>) -> Result<SimpleType, Refusal> {
    match definition {
        Definition::BuiltIn(name) => {
            let datatype = Datatype::from_name(name).ok_or_else(|| Refusal::Invalid(format!("no datatype {name}")))?;
            Ok(datatype.into())
        }
        Definition::List(item) => Ok(SimpleType::list_of(make(item, around)?)?),
        Definition::Union(members) => {
            let members = members.iter().map(|member| make(member, around));
            Ok(SimpleType::union_of(members.collect::<Result<Vec<_>, _>>()?)?)
        }
        Definition::Restriction { base, facets } => restricted(&make(base, around)?, facets, around),
    }
}

/// The declarations of a schema or of a document.
pub(crate) fn declared<'c, 'n>(namespaces: &'c BTreeMap<String, String>, notations: impl IntoIterator<Item = &'n ExpandedName>) -> Context<'c> {
    let context = namespaces
        .iter()
        .fold(Context::new(), |context, (prefix, name)| context.namespace(prefix, name));
    let name = |notation: &ExpandedName| QName::new(notation.namespace.as_deref().unwrap_or_default(), &notation.local).unwrap();
    notations.into_iter().map(name).fold(context, Context::notation)
}

/// Makes a restriction in one step.
fn restricted(base: &SimpleType, facets: &[Facet], around: Surroundings<'_>) -> Result<SimpleType, Refusal> {
    let mut own = BTreeMap::new();
    // An assertion has its declarations for itself.
    let scopes = facets.iter().filter(|facet| facet.name != "assertion").filter_map(|facet| facet.scope.as_ref());
    for (prefix, name) in scopes.clone().flat_map(|scope| &scope.namespaces) {
        let earlier = own.insert(prefix.clone(), name.clone());
        assert!(
            earlier.is_none_or(|earlier| earlier == *name),
            "the facets of one step give {prefix:?} two meanings"
        );
    }
    let namespaces = if scopes.count() == 0 { around.namespaces } else { Some(&own) };
    let context = namespaces.map_or_else(Context::partial, |namespaces| declared(namespaces, around.notations));
    let step = facets
        .iter()
        .try_fold(base.restrict_in(&context), |step, facet| with(step, base, facet, &context, around))?;
    Ok(step.build()?)
}

/// The step with one facet more. The value of a facet is read as a schema document gives it.
fn with<'c>(step: Restriction<'c>, base: &SimpleType, facet: &Facet, context: &Context<'_>, around: Surroundings<'_>) -> Result<Restriction<'c>, Refusal> {
    let text = facet.value.as_str();
    let value = || base.normalize_white_space_in(text, context).into_owned();
    let word = text.trim_matches([' ', '\t', '\n', '\r']);
    let (kind, step) = match facet.name.as_str() {
        "length" => (FacetKind::Length, step.length(number(word)?)),
        "minLength" => (FacetKind::MinLength, step.min_length(number(word)?)),
        "maxLength" => (FacetKind::MaxLength, step.max_length(number(word)?)),
        "pattern" => (FacetKind::Pattern, step.pattern(text)),
        "enumeration" => (FacetKind::Enumeration, step.enumeration([value()])),
        "whiteSpace" => {
            let white_space = match word {
                "preserve" => WhiteSpace::Preserve,
                "replace" => WhiteSpace::Replace,
                "collapse" => WhiteSpace::Collapse,
                other => return Err(Refusal::Invalid(format!("no whiteSpace {other:?}"))),
            };
            (FacetKind::WhiteSpace, step.white_space(white_space))
        }
        "maxInclusive" => (FacetKind::MaxInclusive, step.max_inclusive(value())),
        "maxExclusive" => (FacetKind::MaxExclusive, step.max_exclusive(value())),
        "minExclusive" => (FacetKind::MinExclusive, step.min_exclusive(value())),
        "minInclusive" => (FacetKind::MinInclusive, step.min_inclusive(value())),
        "totalDigits" => (FacetKind::TotalDigits, step.total_digits(number(word)?)),
        "fractionDigits" => (FacetKind::FractionDigits, step.fraction_digits(number(word)?)),
        "explicitTimezone" => {
            let explicit_timezone = match word {
                "optional" => ExplicitTimezone::Optional,
                "required" => ExplicitTimezone::Required,
                "prohibited" => ExplicitTimezone::Prohibited,
                other => return Err(Refusal::Invalid(format!("no explicitTimezone {other:?}"))),
            };
            (FacetKind::ExplicitTimezone, step.explicit_timezone(explicit_timezone))
        }
        "assertion" => (FacetKind::Assertions, step.assertion(assertion(facet, around))),
        other => return Err(Refusal::Invalid(format!("no facet {other:?}"))),
    };
    Ok(if facet.is_fixed { step.fix(kind) } else { step })
}

/// The assertion of a facet with the declarations at its place, or with those around the definition where the place has none
/// (XSD 1.1 Part 1 section 3.13.2).
fn assertion(facet: &Facet, around: Surroundings<'_>) -> Assertion {
    let scope = facet.scope.as_ref();
    let namespaces = scope.map(|scope| &scope.namespaces).or(around.namespaces);
    let prefixes = namespaces.into_iter().flatten().filter(|(prefix, _)| !prefix.is_empty());
    let test = prefixes.fold(Assertion::new(&facet.value), |test, (prefix, name)| test.namespace(prefix, name));
    match scope.and_then(|scope| scope.xpath_default_namespace.as_ref()) {
        Some(name) => test.default_namespace(name),
        None => test,
    }
}

/// The value of a facet of length or of digits.
fn number(text: &str) -> Result<u64, Refusal> {
    let number = Datatype::NonNegativeInteger
        .canonicalize(text)
        .map_err(|error| Refusal::Invalid(error.to_string()))?;
    number
        .parse()
        .map_err(|_beyond| Refusal::Open(format!("{number} is more than the crate counts")))
}
