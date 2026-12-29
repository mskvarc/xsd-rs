//! The casts between the atomic types (XQuery 1.0 and XPath 2.0 Functions and Operators section 17).

use crate::{
    Context,
    Datatype,
    Error,
    Value,
    context::PARTIAL,
    name::{NcName, QName},
    parse_in,
    temporal::YearMonthDuration,
    text::XmlString,
    value::built_in,
    xml_chars::names,
    xpath::{
        budget::Budget,
        error_code::ErrorCode,
        failure::Failure,
        item::{AtomicType, Item},
        operators::numeric,
    },
};
use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
};

mod calendar;
pub(super) mod numbers;
mod table;

/// The `xs:QName` for a literal, with the prefix of the literal (section 5.3).
///
/// # Errors
///
/// The kind is `Lexical` for a text that is not a literal of `xs:QName`, and another one for a prefix that is not bound.
pub(super) fn name(literal: &str, namespaces: &Context<'_>) -> Result<Item<'static>, Error> {
    let literal = normalized(literal, Datatype::QName);
    let name = parse_in::<QName>(&literal, namespaces)?;
    let prefix = names::q_name(&literal).ok().and_then(|(prefix, _)| prefix);
    Ok(Item::name(prefix.map(|prefix| NcName::from_checked(prefix.into())), name))
}

/// Casts an item to another type (section 17).
///
/// A value of `xs:string` or of a type derived from it is read as a literal of the target type. Its whitespace is processed
/// as for any literal, even when the target is another type derived from `xs:string`.
pub(super) fn cast<'a>(item: Item<'a>, target: AtomicType, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    if item.atomic_type().is(target) {
        return Ok(item.with_type(target));
    }
    match (item.value(), target, item.atomic_type()) {
        (Value::String(_), AtomicType::UntypedAtomic | AtomicType::STRING, _) => Ok(item.with_type(target)),
        (_, AtomicType::UntypedAtomic | AtomicType::STRING, _) => Ok(Item::new(XmlString::from_checked(text(&item, budget)?), target)),
        (Value::String(text), AtomicType::BuiltIn(datatype), _) => read(text, datatype, budget),
        (_, AtomicType::BuiltIn(target), AtomicType::BuiltIn(source)) => convert(item, source, target, budget),
        (_, AtomicType::BuiltIn(_), AtomicType::UntypedAtomic) => Err(ErrorCode::TYPE.into()),
    }
}

/// Casts an item of the type `source`, which is not a string, to another built-in datatype (sections 17.2 to 17.5).
///
/// The cast has three steps. It goes up from the source to a type of the table, across to a type of the table that the target
/// is derived from, and down to the target. The value has to satisfy the facets of the target.
fn convert<'a>(item: Item<'a>, source: Datatype, target: Datatype, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    let (row, column) = (table::row(source), table::row(target));
    let converted = if row == column {
        item
    } else if column == Datatype::String {
        Item::text(text(&item, budget)?)
    } else {
        Item::new(table::conversion(row, column)?(item.value(), budget)?, AtomicType::BuiltIn(column))
    };
    // Among the values that are not strings, only a number can be so long that checking it has to be paid for.
    if let Value::Decimal(number) = converted.value() {
        budget.read(numeric::digits(number))?;
    }
    built_in::check_value(target, converted.value())?;
    Ok(converted.with_type(AtomicType::BuiltIn(target)))
}

/// The characters of an item, as an owned text.
fn text(item: &Item<'_>, budget: &mut Budget) -> Result<String, Failure> {
    match string_value(item, budget)? {
        Cow::Borrowed(text) => {
            budget.build_text(text.len())?;
            Ok(text.into())
        }
        Cow::Owned(text) => Ok(text),
    }
}

/// Reads a text as a literal of a datatype (section 17.1.1).
fn read<'a>(text: &str, datatype: Datatype, budget: &mut Budget) -> Result<Item<'a>, Failure> {
    budget.build_text(text.len())?;
    // Only a string literal can be cast to a name, and the parser has done that already. Here the prefixes are not known.
    if [Datatype::QName, Datatype::Notation].contains(&datatype) {
        return Err(ErrorCode::TYPE.into());
    }
    // A cast does not check whether an entity is declared (section 17.4.1).
    let read_as = if datatype == Datatype::Entity { Datatype::NcName } else { datatype };
    let value = built_in::read(read_as, &normalized(text, datatype), &PARTIAL)?;
    Ok(Item::new(value, AtomicType::BuiltIn(datatype)))
}

/// A text after the whitespace processing of a datatype.
fn normalized(text: &str, datatype: Datatype) -> Cow<'_, str> {
    datatype
        .facets()
        .white_space()
        .map_or(Cow::Borrowed(text), |white_space| white_space.normalize(text))
}

/// The value of an item as an `xs:string` (section 17.1.2). A text that the item stores is borrowed and costs nothing.
///
/// A text whose length depends on the value is paid for before it is built. Any other text has a few dozen characters.
pub(super) fn string_value<'v>(item: &'v Item<'_>, budget: &mut Budget) -> Result<Cow<'v, str>, Failure> {
    let text = match item.value() {
        Value::String(text) => return Ok(Cow::Borrowed(text)),
        Value::AnyUri(uri) => return Ok(Cow::Borrowed(uri)),
        Value::Boolean(truth) => return Ok(Cow::Borrowed(if *truth { "true" } else { "false" })),
        Value::Float(number) => {
            let value = number.get();
            if is_written_as_decimal(value.into()) {
                value.to_string()
            } else {
                number.to_string()
            }
        }
        Value::Double(number) => {
            let value = number.get();
            if is_written_as_decimal(value) {
                value.to_string()
            } else {
                number.to_string()
            }
        }
        Value::QName(name) => {
            let prefix_length = item.prefix().map_or(0, |prefix| prefix.len() + 1);
            budget.build_text(prefix_length + name.local_part().len())?;
            return Ok(Cow::Owned(match item.prefix() {
                Some(prefix) => format!("{prefix}:{}", name.local_part()),
                None => name.local_part().into(),
            }));
        }
        Value::Notation(name) => {
            budget.build_text(name.name().local_part().len())?;
            return Ok(Cow::Owned(name.name().local_part().into()));
        }
        Value::Decimal(value) => {
            budget.build_text(numeric::text_length(value))?;
            return Ok(Cow::Owned(value.to_string()));
        }
        Value::HexBinary(value) => {
            budget.build_text(value.len().saturating_mul(2))?;
            return Ok(Cow::Owned(value.to_text()));
        }
        Value::Base64Binary(value) => {
            budget.build_text(value.len().div_ceil(3).saturating_mul(4))?;
            return Ok(Cow::Owned(value.to_text()));
        }
        // A duration of zero months is the same value as one of zero seconds, so the type decides between `P0M` and `PT0S`.
        Value::Duration(value) => match YearMonthDuration::try_from(*value) {
            Ok(months) if item.atomic_type() == AtomicType::BuiltIn(Datatype::YearMonthDuration) => months.to_string(),
            Ok(_) | Err(_) => value.to_string(),
        },
        Value::DateTime(value) => value.to_string(),
        Value::Time(value) => value.to_string(),
        Value::Date(value) => value.to_string(),
        Value::GYearMonth(value) => value.to_string(),
        Value::GYear(value) => value.to_string(),
        Value::GMonthDay(value) => value.to_string(),
        Value::GDay(value) => value.to_string(),
        Value::GMonth(value) => value.to_string(),
        Value::List(_) => return Err(ErrorCode::TYPE.into()),
    };
    budget.build_text(text.len())?;
    Ok(Cow::Owned(text))
}

/// Whether the text of a floating-point number is written without an exponent. It then has the fewest digits that read as the
/// same number, and the `Display` of Rust writes exactly these.
fn is_written_as_decimal(number: f64) -> bool {
    number == 0.0 || (1e-6..1e6).contains(&number.abs())
}
