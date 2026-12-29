//! The vectors of the datatypes that a source defines itself, and every ordinary built-in datatype made once more.

use crate::{
    collection::Collection,
    construction::{Refusal, Surroundings, declared, make},
    definition::Definition,
    rulings::Rulings,
    validity::declarations,
    vector::Context,
};
use std::collections::BTreeSet;
use xsd_rs::{
    Context as Declarations,
    Datatype,
    SimpleType,
    definition::{DefinitionError, Restriction},
    error::ErrorKind,
    facet::{ExplicitTimezone, WhiteSpace},
};

/// Whether a literal has a value where these declarations are in scope, or is a literal where the vector declares nothing.
/// `None` beyond a limit of the crate.
fn is_valid(simple_type: &SimpleType, literal: &str, context: &Context) -> Option<bool> {
    let answer = simple_type.validate(literal);
    let error = match &context.namespaces {
        Some(namespaces) => {
            let context = declared(namespaces, context.notations.iter().flatten());
            simple_type.parse_in(literal, &context).err()
        }
        None if context.entities.is_some() => simple_type.parse_in(literal, &declarations(context)).err(),
        None => answer.err(),
    };
    match error {
        None => Some(true),
        Some(error) if error.is_violation() => Some(false),
        Some(error) => {
            println!("{literal:?} is open: {error}");
            None
        }
    }
}

/// The definitions with a pattern that is beyond the limit of its size.
const TOO_LARGE: [&str; 2] = [r#"string[pattern ".{2147483647}"]"#, r#"string[pattern ".{2147483648}"]"#];

#[test]
fn every_vector_of_a_defined_datatype_passes_or_is_ruled() {
    let (collection, rulings) = (Collection::load().unwrap(), Rulings::load().unwrap());
    let (mut definitions, mut literals, mut ruled) = (0, 0, 0);
    let (mut too_large, mut faults) = (BTreeSet::new(), Vec::new());
    for ((subject, literal), entry) in &collection.entries {
        if matches!(subject.datatype, Definition::BuiltIn(_)) {
            continue;
        }
        assert!(entry.canonical.is_empty() && entry.relations.is_empty(), "{subject} has more than a validity");
        let made = make(
            &subject.datatype,
            Surroundings {
                namespaces: subject.context.namespaces.as_ref(),
                notations: subject.context.notations.as_deref().unwrap_or_default(),
            },
        );
        let answer = match (&made, literal) {
            (Ok(_), None) => Some(true),
            (Ok(simple_type), Some(literal)) => is_valid(simple_type, literal, &subject.context),
            (Err(Refusal::Invalid(_)), _) => Some(false),
            (Err(Refusal::Open(_)), _) if TOO_LARGE.contains(&subject.to_string().as_str()) => {
                too_large.insert(subject.to_string());
                continue;
            }
            (Err(Refusal::Open(_)), _) => None,
        };
        let ruling = rulings.validity(subject, literal.as_deref());
        for (expected, tests) in &entry.validity {
            let right = ruling.unwrap_or(*expected);
            if answer != Some(right) {
                faults.push(format!("{literal:?} of {subject}: {answer:?} and not {right}, {made:?} ({})", tests.join(", ")));
            } else if right != *expected {
                ruled += 1;
            } else if literal.is_some() {
                literals += 1;
            } else {
                definitions += 1;
            }
        }
    }
    println!("{definitions} definitions, {literals} literals, {ruled} ruled");
    assert!(faults.is_empty(), "{} answers are wrong:\n{}", faults.len(), faults.join("\n"));
    assert_eq!(too_large.len(), TOO_LARGE.len());
    assert!(definitions >= 150 && literals >= 400, "{definitions} definitions and {literals} literals");
}

/// The step that makes a built-in datatype from its base type, as its section in XSD 1.1 Part 2 section 3.4 gives the facets.
type Step = fn(Restriction<'static>) -> Restriction<'static>;

/// The ordinary atomic datatypes, each below its base type.
const ATOMIC: [(Datatype, Datatype, Step); 25] = [
    (Datatype::NormalizedString, Datatype::String, |step| step.white_space(WhiteSpace::Replace)),
    (Datatype::Token, Datatype::NormalizedString, |step| step.white_space(WhiteSpace::Collapse)),
    (Datatype::Language, Datatype::Token, |step| step.pattern("[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*")),
    (Datatype::NmToken, Datatype::Token, |step| step.pattern(r"\c+")),
    (Datatype::Name, Datatype::Token, |step| step.pattern(r"\i\c*")),
    (Datatype::NcName, Datatype::Name, |step| step.pattern(r"[\i-[:]][\c-[:]]*")),
    (Datatype::Id, Datatype::NcName, |step| step),
    (Datatype::IdRef, Datatype::NcName, |step| step),
    (Datatype::Integer, Datatype::Decimal, |step| step.fraction_digits(0).pattern(r"[\-+]?[0-9]+")),
    (Datatype::NonPositiveInteger, Datatype::Integer, |step| step.max_inclusive(0)),
    (Datatype::NegativeInteger, Datatype::NonPositiveInteger, |step| step.max_inclusive(-1)),
    (Datatype::Long, Datatype::Integer, |step| {
        step.min_inclusive("-9223372036854775808").max_inclusive("9223372036854775807")
    }),
    (Datatype::Int, Datatype::Long, |step| {
        step.min_inclusive("-2147483648").max_inclusive("2147483647")
    }),
    (Datatype::Short, Datatype::Int, |step| step.min_inclusive("-32768").max_inclusive("32767")),
    (Datatype::Byte, Datatype::Short, |step| step.min_inclusive("-128").max_inclusive("127")),
    (Datatype::NonNegativeInteger, Datatype::Integer, |step| step.min_inclusive(0)),
    (Datatype::UnsignedLong, Datatype::NonNegativeInteger, |step| {
        step.max_inclusive("18446744073709551615")
    }),
    (Datatype::UnsignedInt, Datatype::UnsignedLong, |step| step.max_inclusive("4294967295")),
    (Datatype::UnsignedShort, Datatype::UnsignedInt, |step| step.max_inclusive("65535")),
    (Datatype::UnsignedByte, Datatype::UnsignedShort, |step| step.max_inclusive("255")),
    (Datatype::PositiveInteger, Datatype::NonNegativeInteger, |step| step.min_inclusive(1)),
    (Datatype::YearMonthDuration, Datatype::Duration, |step| step.pattern("[^DT]*")),
    (Datatype::DayTimeDuration, Datatype::Duration, |step| step.pattern("[^YM]*(T.*)?")),
    (Datatype::DateTimeStamp, Datatype::DateTime, |step| {
        step.explicit_timezone(ExplicitTimezone::Required)
    }),
    // Its declared names are no facet, so this one starts from the datatype itself.
    (Datatype::Entity, Datatype::Entity, |step| step.pattern(r"\i\c*").pattern(r"[\i-[:]][\c-[:]]*")),
];

/// Every ordinary datatype, made from the ones that are made before it.
fn rebuilt() -> Result<Vec<(Datatype, SimpleType)>, DefinitionError> {
    let mut made = Vec::<(Datatype, SimpleType)>::new();
    let find = |made: &[(Datatype, SimpleType)], datatype| {
        let found = made.iter().find(|(earlier, _)| *earlier == datatype);
        found.map_or_else(|| SimpleType::from(datatype), |(_, simple_type)| simple_type.clone())
    };
    for (datatype, base_type, step) in ATOMIC {
        let simple_type = step(find(&made, base_type).restrict()).build()?;
        made.push((datatype, simple_type));
    }
    for (datatype, item_type) in [
        (Datatype::NmTokens, Datatype::NmToken),
        (Datatype::IdRefs, Datatype::IdRef),
        (Datatype::Entities, Datatype::Entity),
    ] {
        let list = SimpleType::list_of(find(&made, item_type))?;
        made.push((datatype, list.restrict().min_length(1).build()?));
    }
    Ok(made)
}

#[test]
fn an_ordinary_datatype_that_is_made_again_agrees_on_its_whole_corpus() {
    let collection = Collection::load().unwrap();
    let made = rebuilt().unwrap();
    assert_eq!(made.len(), 28);
    let (mut asked, mut without_text) = (0, Vec::new());
    for (datatype, simple_type) in &made {
        for (subject, literal, _) in collection.literals_of(datatype.name()) {
            asked += 1;
            let is_literal = datatype.validate(literal).is_ok();
            assert_eq!(simple_type.validate(literal).is_ok(), is_literal, "{literal:?} as {datatype}");
            // Where a vector says nothing about entities, the names in the literal are declared.
            let mut context = declarations(&subject.context);
            if subject.context.entities.is_none() {
                context = literal.split(' ').fold(context, Declarations::unparsed_entity);
            }
            let (read, built_in) = (simple_type.parse_in(literal, &context), datatype.parse_in(literal, &context));
            let (value, expected) = match (read, built_in) {
                (Ok(value), Ok(expected)) => (value, expected),
                (Err(error), Err(expected)) => {
                    assert_eq!(error.is_violation(), expected.is_violation(), "{literal:?} as {datatype}");
                    continue;
                }
                (read, built_in) => panic!("{literal:?} as {datatype} is {read:?} and not {built_in:?}"),
            };
            assert!(value.identical(&expected), "{literal:?} as {datatype}");
            assert_ne!(simple_type.contains_in(&value, &context), Ok(false), "{literal:?} as {datatype}");
            match simple_type.canonicalize(literal) {
                Ok(text) => assert_eq!(Ok(text), datatype.canonicalize(literal), "{literal:?} as {datatype}"),
                Err(error) => {
                    assert_eq!(error.kind(), ErrorKind::NoCanonicalForm, "{literal:?} as {datatype}");
                    without_text.push((*datatype, datatype.canonicalize(literal).unwrap().into_owned()));
                }
            }
        }
    }
    assert!(asked >= 15_000, "only {asked} literals");
    // `xs:duration` writes no months as `PT0S`, which the pattern refuses.
    assert_ne!(without_text, []);
    let is_zero = |(datatype, text): &(Datatype, String)| (*datatype, text.as_str()) == (Datatype::YearMonthDuration, "P0M");
    assert!(without_text.iter().all(is_zero), "{without_text:?}");
}
