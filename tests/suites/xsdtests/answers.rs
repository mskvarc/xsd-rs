//! What the crate says about the cases of the sets that are about datatypes.

use super::{
    DATATYPE_SETS,
    cases::{Case, Content},
    cases_of_set,
    expected_differences::differences,
    instance::TypedText,
};
use crate::{
    construction::{Refusal, Surroundings, declared, make},
    definition::{Definition, ExpandedName},
};
use std::collections::{BTreeMap, BTreeSet};
use xsd_rs::{Context, Error, SimpleType, Value, error::ErrorKind};

/// The answer to one case.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    /// Every definition can be made and every text is valid.
    Valid,
    /// Something is refused, for this reason.
    Invalid(String),
    /// The crate cannot tell, for this reason.
    Open(String),
}

impl From<Refusal> for Answer {
    fn from(refusal: Refusal) -> Answer {
        match refusal {
            Refusal::Invalid(reason) => Answer::Invalid(reason),
            Refusal::Open(reason) => Answer::Open(reason),
        }
    }
}

impl From<Error> for Answer {
    fn from(error: Error) -> Answer {
        // A text cannot be valid against `xs:NOTATION` itself (XSD 1.1 Part 2 section 3.3.19).
        if error.is_violation() || error.kind() == ErrorKind::NotationNotEnumerated {
            Answer::Invalid(error.to_string())
        } else {
            Answer::Open(error.to_string())
        }
    }
}

/// The definitions that are made already, because the instances of a schema share them.
type Made = BTreeMap<Definition, Result<SimpleType, Refusal>>;

/// The value of a text as a schema processor reads it. `None` for a literal whose value is beyond a limit, and for one of
/// `xs:anySimpleType` or `xs:anyAtomicType`, which stands for several values.
fn read(simple_type: &SimpleType, text: &str, context: &Context<'_>) -> Result<Option<Value>, Error> {
    let literal = simple_type.normalize_white_space_in(text, context);
    simple_type.validate_in(&literal, context)?;
    match simple_type.parse_in(&literal, context) {
        Ok(value) => Ok(Some(value)),
        Err(error) if [ErrorKind::Unsupported, ErrorKind::NoSingleValue].contains(&error.kind()) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether a text is valid and has the value that is fixed for it (XSD 1.1 Part 1 section 3.3.4.3).
fn check(text: &TypedText, notations: &[ExpandedName], made: &mut Made) -> Result<(), Answer> {
    let around = Surroundings {
        namespaces: Some(&text.namespaces),
        notations,
    };
    let simple_type = made.entry(text.definition.clone()).or_insert_with(|| make(&text.definition, around)).clone()?;
    let context = declared(&text.namespaces, notations);
    // Where nothing says which entities there are, each word names one.
    let words = text.text.split_whitespace().filter(|_| text.entities.is_none());
    let entities = text.entities.iter().flatten().map(String::as_str);
    let context = entities.chain(words).fold(context, Context::unparsed_entity);
    let value = read(&simple_type, &text.text, &context)?;
    let Some(fixed) = text.fixed.as_deref().filter(|fixed| *fixed != text.text) else {
        return Ok(());
    };
    let fixed = read(&simple_type, fixed, &context)?;
    match value.zip(fixed) {
        Some((value, fixed)) if value == fixed || value.identical(&fixed) => Ok(()),
        Some((value, fixed)) => Err(Answer::Invalid(format!("{value} is not the fixed value {fixed}"))),
        None => Err(Answer::Open("a literal has no value to compare".to_owned())),
    }
}

/// What the crate says about a case. `None` for one that asks nothing about a datatype.
fn answer(case: &Case, made: &mut Made) -> Option<Answer> {
    let (definitions, texts, notations) = match &case.content {
        Content::Definitions {
            definitions,
            constraints,
            notations,
        } => (definitions.as_slice(), constraints, notations),
        Content::Values { texts, notations } => (&[][..], texts, notations),
        Content::Refused(_) | Content::NotRun(_) => return None,
    };
    let notations = notations.iter().cloned().collect::<Vec<_>>();
    let around = Surroundings {
        namespaces: None,
        notations: &notations,
    };
    let of_definitions = definitions.iter().filter_map(|definition| make(definition, around).err().map(Answer::from));
    let of_texts = texts.iter().filter_map(|text| check(text, &notations, made).err());
    // One refusal decides, whatever else is open.
    let answers = of_definitions.chain(of_texts).collect::<Vec<_>>();
    let refusal = answers.iter().find(|answer| matches!(answer, Answer::Invalid(_)));
    Some(refusal.or(answers.first()).cloned().unwrap_or(Answer::Valid))
}

#[test]
fn every_case_about_a_datatype_passes_or_is_a_known_difference() {
    let differences = differences();
    let (mut passed, mut open, mut faults) = (0, Vec::new(), Vec::new());
    let mut different = BTreeSet::new();
    for (file, _) in DATATYPE_SETS {
        let Some(cases) = cases_of_set(file) else { return };
        let mut made = Made::new();
        for case in &cases {
            let Some(answer) = answer(case, &mut made) else { continue };
            let is_valid = match &answer {
                Answer::Valid => true,
                Answer::Invalid(_) => false,
                Answer::Open(reason) => {
                    open.push(format!("{file} {}: {reason}", case.name));
                    continue;
                }
            };
            let is_different = differences.iter().any(|row| (row.set, row.test) == (file, case.name.as_str()));
            if is_valid == case.is_valid && !is_different {
                passed += 1;
            } else if is_valid != case.is_valid && is_different {
                different.insert((file, case.name.clone()));
            } else {
                faults.push(format!("{file} {}: {answer:?}, and the suite says {}", case.name, case.is_valid));
            }
        }
    }
    println!("{passed} passed, {} differ, {} open", different.len(), open.len());
    assert!(open.is_empty(), "{} cases are open:\n{}", open.len(), open.join("\n"));
    assert!(faults.is_empty(), "{} cases are wrong:\n{}", faults.len(), faults.join("\n"));
    assert_eq!((passed, different.len()), (31_817, 25));
}
