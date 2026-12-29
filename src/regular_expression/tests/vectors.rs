//! The patterns of other projects, from the test vectors of the repository.

use crate::{
    error::Limit,
    regular_expression::{
        RegularExpression,
        dialect::UnknownBlocks,
        fault::Refusal,
        tests::{SIZE, matches},
    },
};
use serde_json::Value;
use std::{
    borrow::ToOwned,
    collections::{BTreeMap, BTreeSet},
    env,
    fs,
    io::{Write, stderr},
    path::Path,
    string::{String, ToString},
    vec::Vec,
};

/// A definition in the notation of the vectors, and a literal. Without a literal the question is whether the definition is
/// valid.
type Question = (String, Option<String>);

/// The patterns of a definition, grouped by derivation step. `None` when the definition has another facet than `pattern`.
fn steps(definition: &Value) -> Option<Vec<Vec<String>>> {
    let Some(base) = definition.get("base") else {
        return definition.is_string().then(Vec::new);
    };
    let pattern = |facet: &Value| (facet.get(0)? == "pattern").then(|| facet.get(1)?.as_str().map(ToOwned::to_owned))?;
    let step = definition.get("facets")?.as_array()?.iter().map(pattern).collect::<Option<Vec<_>>>()?;
    let mut steps = steps(base)?;
    steps.push(step);
    Some(steps)
}

/// The answer of this crate to a question, or the limit that keeps it from answering.
fn answer(steps: &[Vec<String>], literal: Option<&str>) -> Result<bool, Limit> {
    let mut is_valid = true;
    for step in steps {
        match RegularExpression::new(step.iter().map(String::as_str), UnknownBlocks::MatchEverything, SIZE) {
            Ok((expression, _)) => is_valid &= literal.is_none_or(|literal| matches(&expression, literal)),
            Err(Refusal::Fault { .. }) => is_valid = false,
            Err(Refusal::Limit(limit)) => return Err(limit),
        }
    }
    Ok(is_valid)
}

/// The answers of `rulings.toml` that follow from a rule about regular expressions. They overrule those of the vectors.
fn rulings(directory: &Path) -> BTreeMap<Question, bool> {
    let table = fs::read_to_string(directory.join("rulings.toml")).unwrap().parse::<toml::Table>().unwrap();
    let normalized = |definition: &str| serde_json::from_str::<Value>(definition).unwrap().to_string();
    let mut answers = BTreeMap::new();
    for ruling in table["ruling"].as_array().unwrap() {
        if !ruling["rule"].as_str().unwrap().starts_with("RX-") {
            continue;
        }
        for definition in ruling.get("valid_definitions").and_then(toml::Value::as_array).into_iter().flatten() {
            answers.insert((normalized(definition.as_str().unwrap()), None), true);
        }
        for (definition, literals) in ruling.get("invalid").and_then(toml::Value::as_table).into_iter().flatten() {
            for literal in literals.as_array().unwrap() {
                answers.insert((normalized(definition), literal.as_str().map(ToOwned::to_owned)), false);
            }
        }
    }
    answers
}

#[test]
fn the_patterns_of_other_projects_agree_or_are_ruled() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let Ok(files) = fs::read_dir(directory.join("vectors")) else {
        writeln!(stderr(), "the vectors are in the repository and not in the package").unwrap();
        return;
    };
    let rulings = rulings(&directory);
    let (mut agreed, mut limits, mut ruled) = (0, Vec::new(), BTreeSet::new());
    for file in files {
        for line in fs::read_to_string(file.unwrap().path()).unwrap().lines() {
            let vector = serde_json::from_str::<Value>(line).unwrap();
            let Some(steps) = vector.get("definition").and_then(steps) else { continue };
            let literal = vector.get("literal").and_then(Value::as_str);
            let question = (vector["definition"].to_string(), literal.map(ToOwned::to_owned));
            match answer(&steps, literal) {
                Ok(answer) if vector["valid"] == answer => agreed += 1,
                Ok(answer) => {
                    assert_eq!(rulings.get(&question), Some(&answer), "{vector}");
                    ruled.insert(question);
                }
                Err(limit) => limits.push((steps.concat().concat(), limit)),
            }
        }
    }
    limits.sort_by(|one, other| one.0.cmp(&other.0));
    // The ruling on the second one says that it is a regular expression. A limit does not contradict that.
    let beyond = [".{2147483647}", ".{2147483648}"].map(|pattern| (String::from(pattern), Limit::PatternSize));
    assert_eq!(limits, beyond);
    assert_eq!((agreed, ruled.len()), (365, 4));
}
