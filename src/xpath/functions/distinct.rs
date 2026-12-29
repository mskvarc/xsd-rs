//! `fn:distinct-values` (XQuery 1.0 and XPath 2.0 Functions and Operators section 15.1.6).

use crate::{
    Primitive,
    Value,
    numeric::Decimal,
    temporal::TimezoneOffset,
    xpath::{
        budget::Budget,
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        item::Item,
        operators::{
            numeric::{self, Number},
            temporal,
        },
        sequence::Sequence,
    },
};
use alloc::{collections::BTreeSet, vec::Vec};

/// A key for a set of values. Two values have the same key exactly when they are equal by the operator `eq`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key<'v> {
    /// The characters of a text.
    Text(&'v str),
    /// A value of `xs:decimal`.
    Exact(&'v Decimal),
    /// The bits of an `xs:float`, or of a decimal that is promoted to one. Both zeros have the same bits here.
    Float(NumericType, u32),
    /// The bits of an `xs:double`, or of another number that is promoted to one. Both zeros have the same bits here.
    Double(NumericType, u64),
    /// NaN, which `fn:distinct-values` treats as equal to itself.
    NaN,
    /// A boolean.
    Truth(bool),
    /// The octets of `xs:hexBinary`.
    Hex(&'v [u8]),
    /// The octets of `xs:base64Binary`.
    Base64(&'v [u8]),
    /// The namespace name and the local part of an `xs:QName`.
    Name(Option<&'v str>, &'v str),
    /// The namespace name and the local part of an `xs:NOTATION`.
    Notation(Option<&'v str>, &'v str),
    /// The months and the seconds of a duration.
    Duration(i128, Decimal),
    /// The primitive datatype of a date or time as a number, and its position on the timeline in seconds and nanoseconds.
    Place(u8, (i64, u32)),
}

/// The primitive datatype of a number before any promotion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum NumericType {
    /// `xs:decimal`.
    Decimal,
    /// `xs:float`.
    Float,
    /// `xs:double`.
    Double,
}

/// A number together with its promotions to the types in which the operator `eq` can compare it (XPath 2.0 appendix B.1).
struct PromotedNumber<'v> {
    /// The primitive datatype of the number.
    numeric_type: NumericType,
    /// The value, if the number is an `xs:decimal`.
    exact: Option<&'v Decimal>,
    /// The value as an `xs:float`. `None` for an `xs:double`, which is never promoted to one.
    float: Option<f32>,
    /// The value as an `xs:double`.
    double: f64,
}

impl<'v> PromotedNumber<'v> {
    /// Promotes a number to each of the types.
    fn of(number: Number<'v>, budget: &mut Budget) -> Result<PromotedNumber<'v>, Failure> {
        Ok(match number {
            Number::Integer(number) | Number::Decimal(number) => PromotedNumber {
                numeric_type: NumericType::Decimal,
                exact: Some(number),
                float: Some(numeric::to_f32(number, budget)?),
                double: numeric::to_f64(number, budget)?,
            },
            Number::Float(number) => PromotedNumber {
                numeric_type: NumericType::Float,
                exact: None,
                float: Some(number),
                double: number.into(),
            },
            Number::Double(number) => PromotedNumber {
                numeric_type: NumericType::Double,
                exact: None,
                float: None,
                double: number,
            },
        })
    }

    /// The keys to store for this number, one for each type in which a later number can be compared with it.
    fn own(&self) -> impl Iterator<Item = Key<'v>> {
        let keys = [
            self.exact.map(Key::Exact),
            self.float.map(|number| Key::of_float(self.numeric_type, number)),
            Some(Key::of_double(self.numeric_type, self.double)),
        ];
        keys.into_iter().flatten()
    }

    /// The keys to look up for this number, one for each type of an earlier number. Two numbers are compared in the later one
    /// of their types, by the order decimal, float, double.
    fn equal(&self) -> [Key<'v>; 3] {
        let of_decimal = match (self.exact, self.float) {
            (Some(number), _) => Key::Exact(number),
            (None, Some(number)) => Key::of_float(NumericType::Decimal, number),
            (None, None) => Key::of_double(NumericType::Decimal, self.double),
        };
        let of_float = self.float.map_or_else(
            || Key::of_double(NumericType::Float, self.double),
            |number| Key::of_float(NumericType::Float, number),
        );
        [of_decimal, of_float, Key::of_double(NumericType::Double, self.double)]
    }
}

/// Whether a sequence has numbers of different primitive datatypes.
///
/// The operator `eq` promotes numbers in that case. A decimal can then be equal to a float and to a double that are not equal
/// to each other, so a single key is not enough for it.
fn has_mixed_numbers(items: &[Item<'_>]) -> bool {
    let types = items.iter().filter_map(|item| item.value().primitive());
    let mut numbers = types.filter(|primitive| [Primitive::Decimal, Primitive::Float, Primitive::Double].contains(primitive));
    let first = numbers.next();
    numbers.any(|primitive| Some(primitive) != first)
}

impl<'v> Key<'v> {
    /// The key of a value in a sequence whose numbers all have one type. A date or time without an offset is treated as if it
    /// had the implicit one.
    fn of(item: &'v Item<'_>, implicit_timezone: TimezoneOffset) -> Result<Key<'v>, Failure> {
        if is_nan(item) {
            return Ok(Key::NaN);
        }
        let value = item.value();
        Ok(match value {
            Value::String(text) => Key::Text(text),
            Value::AnyUri(uri) => Key::Text(uri),
            Value::Decimal(number) => Key::Exact(number),
            Value::Float(number) => Key::of_float(NumericType::Float, number.get()),
            Value::Double(number) => Key::of_double(NumericType::Double, number.get()),
            Value::Boolean(truth) => Key::Truth(*truth),
            Value::HexBinary(octets) => Key::Hex(octets),
            Value::Base64Binary(octets) => Key::Base64(octets),
            Value::QName(name) => Key::Name(name.namespace(), name.local_part()),
            Value::Notation(name) => Key::Notation(name.name().namespace(), name.name().local_part()),
            Value::Duration(duration) => Key::Duration(duration.total_months(), duration.total_seconds()),
            Value::DateTime(_)
            | Value::Time(_)
            | Value::Date(_)
            | Value::GYearMonth(_)
            | Value::GYear(_)
            | Value::GMonthDay(_)
            | Value::GDay(_)
            | Value::GMonth(_)
            | Value::List(_) => {
                let place = temporal::place(value, implicit_timezone).ok_or(ErrorCode::TYPE)?;
                let primitive = value.primitive().ok_or(ErrorCode::TYPE)?;
                Key::Place(primitive as u8, place.instant())
            }
        })
    }

    /// The key of an `xs:float` that is not NaN. Adding 0 turns the negative zero into the positive one.
    fn of_float(numeric_type: NumericType, number: f32) -> Key<'v> {
        Key::Float(numeric_type, (number + 0.0).to_bits())
    }

    /// The key of an `xs:double` that is not NaN. Adding 0 turns the negative zero into the positive one.
    fn of_double(numeric_type: NumericType, number: f64) -> Key<'v> {
        Key::Double(numeric_type, (number + 0.0).to_bits())
    }

    /// The largest number of bytes that a comparison with this key reads.
    fn len(&self) -> usize {
        match self {
            Key::Text(text) => text.len(),
            Key::Exact(number) => numeric::digits(number),
            Key::Hex(octets) | Key::Base64(octets) => octets.len(),
            Key::Name(namespace, local_part) | Key::Notation(namespace, local_part) => namespace.map_or(0, str::len) + local_part.len(),
            Key::Float(_, _) | Key::Double(_, _) | Key::NaN | Key::Truth(_) | Key::Duration(_, _) | Key::Place(_, _) => 0,
        }
    }
}

/// Whether the value is NaN.
pub(super) fn is_nan(item: &Item<'_>) -> bool {
    Number::of(item).is_some_and(Number::is_nan)
}

/// `fn:distinct-values`. The first of several equal values is kept, and the order of the argument as well.
pub(super) fn distinct_values<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>) -> Outcome<'a> {
    if argument.len() <= 1 || matches!(argument, Sequence::Range(_)) {
        return Ok(argument);
    }
    evaluation.budget().allocate_items(argument.len())?;
    let items = argument.into_iter().collect::<Vec<_>>();
    let are_kept = without_duplicates(evaluation, &items)?;
    let distinct = items.into_iter().zip(are_kept).filter_map(|(item, is_kept)| is_kept.then_some(item));
    Ok(Sequence::Owned(distinct.collect()))
}

/// Says for each item whether it is kept. An item is kept when it is not equal to any item that is kept before it.
///
/// With numbers of several types equality is not transitive. So an item is only compared with those that are kept, and not
/// with a dropped one that it may be equal to. Each stored key is paid for as an item, because it takes about as much memory.
fn without_duplicates(evaluation: &mut Evaluation<'_>, items: &[Item<'_>]) -> Result<Vec<bool>, Failure> {
    let is_mixed = has_mixed_numbers(items);
    let implicit_timezone = evaluation.context.clock.implicit_timezone;
    let budget = evaluation.budget();
    // A lookup in the set compares a key with about log2 of the number of items.
    let comparisons = usize::try_from(items.len().ilog2()).unwrap_or(usize::MAX);
    let mut keys = BTreeSet::new();
    let mut are_kept = Vec::with_capacity(items.len());
    for item in items {
        budget.step()?;
        let number = Number::of(item).filter(|number| is_mixed && !number.is_nan());
        are_kept.push(if let Some(number) = number {
            let number = PromotedNumber::of(number, budget)?;
            let equal = number.equal();
            for key in &equal {
                budget.read(key.len().saturating_mul(comparisons))?;
            }
            let is_kept = !equal.iter().any(|key| keys.contains(key));
            if is_kept {
                budget.allocate_items(number.own().count() as u128)?;
                keys.extend(number.own());
            }
            is_kept
        } else {
            let key = Key::of(item, implicit_timezone)?;
            budget.read(key.len().saturating_mul(comparisons))?;
            let is_kept = !keys.contains(&key);
            if is_kept {
                budget.allocate_items(1)?;
                keys.insert(key);
            }
            is_kept
        });
    }
    Ok(are_kept)
}
