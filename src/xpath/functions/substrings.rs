//! The functions that search for one string in another one (XQuery 1.0 and XPath 2.0 Functions and Operators section 7.5).
//!
//! By the collation of code points a string contains another one when the same characters occur in it in a row.

use crate::xpath::{
    evaluator::{Evaluation, Outcome},
    functions::{Function, OPTIONAL_STRING, STRING, collation, strings::copied, three, two},
    sequence::Sequence,
    sequence_type::SequenceType,
};

/// The parameters of each function without a collation.
const WITHOUT_COLLATION: [SequenceType; 2] = [OPTIONAL_STRING, OPTIONAL_STRING];

/// The parameters of each function with a collation.
const WITH_COLLATION: [SequenceType; 3] = [OPTIONAL_STRING, OPTIONAL_STRING, STRING];

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    two("contains", WITHOUT_COLLATION, |evaluation, text, part| contains(evaluation, &text, &part)),
    three("contains", WITH_COLLATION, |evaluation, text, part, collation| {
        collation::check(evaluation, &collation)?;
        contains(evaluation, &text, &part)
    }),
    two("starts-with", WITHOUT_COLLATION, |evaluation, text, part| starts_with(evaluation, &text, &part)),
    three("starts-with", WITH_COLLATION, |evaluation, text, part, collation| {
        collation::check(evaluation, &collation)?;
        starts_with(evaluation, &text, &part)
    }),
    two("ends-with", WITHOUT_COLLATION, |evaluation, text, part| ends_with(evaluation, &text, &part)),
    three("ends-with", WITH_COLLATION, |evaluation, text, part, collation| {
        collation::check(evaluation, &collation)?;
        ends_with(evaluation, &text, &part)
    }),
    two("substring-before", WITHOUT_COLLATION, |evaluation, text, part| {
        substring_before(evaluation, &text, &part)
    }),
    three("substring-before", WITH_COLLATION, |evaluation, text, part, collation| {
        collation::check(evaluation, &collation)?;
        substring_before(evaluation, &text, &part)
    }),
    two("substring-after", WITHOUT_COLLATION, |evaluation, text, part| {
        substring_after(evaluation, &text, &part)
    }),
    three("substring-after", WITH_COLLATION, |evaluation, text, part, collation| {
        collation::check(evaluation, &collation)?;
        substring_after(evaluation, &text, &part)
    }),
];

/// `fn:contains` (section 7.5.1).
fn contains<'a>(evaluation: &mut Evaluation<'a>, text: &Sequence<'a>, part: &Sequence<'a>) -> Outcome<'a> {
    let (text, part) = (text.text(), part.text());
    evaluation.budget().read(text.len().saturating_add(part.len()))?;
    Ok(text.contains(part).into())
}

/// `fn:starts-with` (section 7.5.2).
fn starts_with<'a>(evaluation: &mut Evaluation<'a>, text: &Sequence<'a>, part: &Sequence<'a>) -> Outcome<'a> {
    let (text, part) = (text.text(), part.text());
    evaluation.budget().read(part.len())?;
    Ok(text.starts_with(part).into())
}

/// `fn:ends-with` (section 7.5.3).
fn ends_with<'a>(evaluation: &mut Evaluation<'a>, text: &Sequence<'a>, part: &Sequence<'a>) -> Outcome<'a> {
    let (text, part) = (text.text(), part.text());
    evaluation.budget().read(part.len())?;
    Ok(text.ends_with(part).into())
}

/// `fn:substring-before` (section 7.5.4).
fn substring_before<'a>(evaluation: &mut Evaluation<'a>, text: &Sequence<'a>, part: &Sequence<'a>) -> Outcome<'a> {
    let (text, part) = (text.text(), part.text());
    evaluation.budget().read(text.len().saturating_add(part.len()))?;
    let before = text.split_once(part).map_or("", |(before, _)| before);
    copied(evaluation, before).map(Sequence::from)
}

/// `fn:substring-after` (section 7.5.5).
fn substring_after<'a>(evaluation: &mut Evaluation<'a>, text: &Sequence<'a>, part: &Sequence<'a>) -> Outcome<'a> {
    let (text, part) = (text.text(), part.text());
    evaluation.budget().read(text.len().saturating_add(part.len()))?;
    let after = text.split_once(part).map_or("", |(_, after)| after);
    copied(evaluation, after).map(Sequence::from)
}
