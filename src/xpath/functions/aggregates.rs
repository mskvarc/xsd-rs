//! The functions that add up or compare the items of a sequence (XQuery 1.0 and XPath 2.0 Functions and Operators section
//! 15.4).
//!
//! All items have to be of one [`Kind`]. An `xs:untypedAtomic` is cast to `xs:double`. Among numbers of several types, the
//! ones of the lower types are promoted. An item that needs no conversion keeps its type.

use crate::{
    Datatype,
    xpath::{
        casts,
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{Function, ITEMS, OPTIONAL_VALUE, STRING, VALUES, collation, one, two},
        item::{AtomicType, Item},
        operators::{ArithmeticOperator, Relation, numeric::Number},
        sequence::Sequence,
    },
};

/// The items are of different kinds, or of a kind that the function does not support.
const WRONG_KIND: ErrorCode = ErrorCode::new(*b"FORG0006");

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    one("count", [ITEMS], |_, argument| Ok(Item::count(argument.len()).into())),
    one("avg", [VALUES], |evaluation, argument| {
        let count = Item::count(argument.len());
        let Some(sum) = sum(evaluation, argument)? else { return Ok(Sequence::EMPTY) };
        evaluation.calculate(ArithmeticOperator::Divide, &sum, &count).map(Sequence::from)
    }),
    one("max", [VALUES], |evaluation, argument| extreme(evaluation, argument, Relation::Greater, None)),
    two("max", [VALUES, STRING], |evaluation, argument, collation| {
        extreme(evaluation, argument, Relation::Greater, Some(&collation))
    }),
    one("min", [VALUES], |evaluation, argument| extreme(evaluation, argument, Relation::Less, None)),
    two("min", [VALUES, STRING], |evaluation, argument, collation| {
        extreme(evaluation, argument, Relation::Less, Some(&collation))
    }),
    one("sum", [VALUES], |evaluation, argument| {
        Ok(sum(evaluation, argument)?.unwrap_or(Item::count(0)).into())
    }),
    two("sum", [VALUES, OPTIONAL_VALUE], |evaluation, argument, zero| {
        Ok(sum(evaluation, argument)?.map_or(zero, Sequence::from))
    }),
];

/// The common type of the items of a sequence. Every kind has an order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Values of `xs:decimal`, including `xs:integer`.
    Exact,
    /// Numbers with at least one `xs:float` and no `xs:double`.
    Float,
    /// Numbers with at least one `xs:double`.
    Double,
    /// Values of `xs:yearMonthDuration`.
    Months,
    /// Values of `xs:dayTimeDuration`.
    Seconds,
    /// Values of `xs:string` or `xs:anyURI`. The latter are promoted.
    Text,
    /// Values of `xs:boolean`, `xs:dateTime`, `xs:date` or `xs:time`.
    Other(Datatype),
}

impl Kind {
    /// The kind of an item with this type. `None` for a type without an order.
    fn of(atomic_type: AtomicType) -> Option<Kind> {
        let AtomicType::BuiltIn(datatype) = atomic_type else {
            return Some(Kind::Double);
        };
        let kinds = [
            (Datatype::Decimal, Kind::Exact),
            (Datatype::Float, Kind::Float),
            (Datatype::Double, Kind::Double),
            (Datatype::YearMonthDuration, Kind::Months),
            (Datatype::DayTimeDuration, Kind::Seconds),
            (Datatype::String, Kind::Text),
            (Datatype::AnyUri, Kind::Text),
            (Datatype::Boolean, Kind::Other(Datatype::Boolean)),
            (Datatype::DateTime, Kind::Other(Datatype::DateTime)),
            (Datatype::Date, Kind::Other(Datatype::Date)),
            (Datatype::Time, Kind::Other(Datatype::Time)),
        ];
        let kind = kinds.iter().find(|(above, _)| datatype == *above || datatype.is_derived_from(*above));
        kind.map(|(_, kind)| *kind)
    }

    /// The common kind of items of two kinds. `None` when they have none.
    fn joined_with(self, other: Kind) -> Option<Kind> {
        match (self, other) {
            (kind, other) if kind == other => Some(kind),
            (Kind::Exact | Kind::Float, Kind::Double) | (Kind::Double, Kind::Exact | Kind::Float) => Some(Kind::Double),
            (Kind::Exact, Kind::Float) | (Kind::Float, Kind::Exact) => Some(Kind::Float),
            (_, _) => None,
        }
    }

    /// The common kind of all items of a sequence. `None` for the empty sequence.
    fn of_all(evaluation: &mut Evaluation<'_>, items: &Sequence<'_>) -> Result<Option<Kind>, Failure> {
        evaluation.budget().visit(items)?;
        // The items of a range are all integers.
        let count = if matches!(items, Sequence::Range(_)) { 1 } else { usize::MAX };
        let mut common = None;
        for item in items.iter().take(count) {
            let kind = Kind::of(item.atomic_type()).ok_or(WRONG_KIND)?;
            common = Some(common.map_or(Some(kind), |common: Kind| common.joined_with(kind)).ok_or(WRONG_KIND)?);
        }
        Ok(common)
    }

    /// Whether values of the kind can be added.
    fn has_sums(self) -> bool {
        match self {
            Kind::Exact | Kind::Float | Kind::Double | Kind::Months | Kind::Seconds => true,
            Kind::Text | Kind::Other(_) => false,
        }
    }

    /// The type that the items are converted to, unless they are of the type already. `None` when no item needs a conversion.
    fn target(self) -> Option<AtomicType> {
        match self {
            Kind::Float => Some(AtomicType::FLOAT),
            Kind::Double => Some(AtomicType::DOUBLE),
            Kind::Text => Some(AtomicType::STRING),
            Kind::Exact | Kind::Months | Kind::Seconds | Kind::Other(_) => None,
        }
    }
}

/// Converts an item to the common type of a kind. This costs a step.
fn converted<'a>(evaluation: &mut Evaluation<'a>, item: Item<'a>, kind: Kind) -> Result<Item<'a>, Failure> {
    evaluation.budget().step()?;
    match kind.target() {
        Some(target) if !item.atomic_type().is(target) => casts::cast(item, target, evaluation.budget()),
        Some(_) | None => Ok(item),
    }
}

/// The sum of the items (section 15.4.5). `None` for the empty sequence.
fn sum<'a>(evaluation: &mut Evaluation<'a>, items: Sequence<'a>) -> Result<Option<Item<'a>>, Failure> {
    let Some(kind) = Kind::of_all(evaluation, &items)? else { return Ok(None) };
    if !kind.has_sums() {
        return Err(WRONG_KIND.into());
    }
    let mut sum = None;
    for item in items {
        let item = converted(evaluation, item, kind)?;
        sum = Some(match sum {
            Some(sum) => evaluation.calculate(ArithmeticOperator::Add, &sum, &item)?,
            None => item,
        });
    }
    Ok(sum)
}

/// `fn:max` with the relation `Greater`, and `fn:min` with `Less` (sections 15.4.3 and 15.4.4). The first of several equal
/// items is returned, or NaN when any item is NaN.
fn extreme<'a>(evaluation: &mut Evaluation<'a>, items: Sequence<'a>, relation: Relation, collation: Option<&Sequence<'_>>) -> Outcome<'a> {
    let Some(kind) = Kind::of_all(evaluation, &items)? else {
        return Ok(Sequence::EMPTY);
    };
    if let (Kind::Text, Some(collation)) = (kind, collation) {
        collation::check(evaluation, collation)?;
    }
    let mut extreme: Option<Item<'a>> = None;
    for item in items {
        let item = converted(evaluation, item, kind)?;
        // No relation holds with NaN, so it stays once it is found. The loop goes on, because a later item can still be an
        // error.
        let is_more_extreme = match &extreme {
            Some(extreme) => Number::of(&item).is_some_and(Number::is_nan) || evaluation.compare(relation, &item, extreme)?,
            None => true,
        };
        if is_more_extreme {
            extreme = Some(item);
        }
    }
    Ok(Sequence::AtMostOne(extreme))
}
