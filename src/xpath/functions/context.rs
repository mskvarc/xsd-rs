//! The functions that read the context (XQuery 1.0 and XPath 2.0 Functions and Operators section 16).

use crate::{
    Datatype,
    temporal::DateTime,
    xpath::{
        casts,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{Function, collation::BY_CODE_POINTS, dates, zero},
        item::{AtomicType, Item},
        sequence::Sequence,
    },
};

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    zero("position", |evaluation| Ok(Item::count(evaluation.context_position()?).into())),
    zero("last", |evaluation| Ok(Item::count(evaluation.context_size()?).into())),
    zero("current-dateTime", |evaluation| now_as(evaluation, Datatype::DateTime)),
    zero("current-date", |evaluation| now_as(evaluation, Datatype::Date)),
    zero("current-time", |evaluation| now_as(evaluation, Datatype::Time)),
    zero("implicit-timezone", |evaluation| {
        dates::timezone(Some(evaluation.context.clock.implicit_timezone))
    }),
    zero("default-collation", |evaluation| {
        evaluation.budget().build_text(BY_CODE_POINTS.len())?;
        Ok(Item::text(BY_CODE_POINTS.into()).into())
    }),
];

/// The current time, cast to `xs:dateTime`, `xs:date` or `xs:time` (sections 16.3 to 16.5).
fn now_as<'a>(evaluation: &mut Evaluation<'a>, datatype: Datatype) -> Outcome<'a> {
    let now = evaluation.context.clock.now().ok_or(Failure::NoCurrentTime)?;
    let now = Item::new(DateTime::from(now), AtomicType::BuiltIn(Datatype::DateTime));
    casts::cast(now, AtomicType::BuiltIn(datatype), evaluation.budget()).map(Sequence::from)
}
