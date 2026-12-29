//! The functions on strings (XQuery 1.0 and XPath 2.0 Functions and Operators sections 7.2 to 7.4.9).
//!
//! Lengths and positions are counted in characters.

use crate::{
    Datatype,
    facet::WhiteSpace,
    numeric::Decimal,
    xml_chars::is_char,
    xpath::{
        casts,
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{DOUBLE, Function, OPTIONAL_STRING, OPTIONAL_VALUE, STRING, STRINGS, accessors, collation, one, positions, three, two, variadic, zero},
        item::{AtomicType, Item},
        operators::numeric::Number,
        sequence::Sequence,
        sequence_type::{ItemType, SequenceType},
    },
};
use alloc::{borrow::Cow, string::String, vec::Vec};
use core::{cmp::Ordering, iter};
use unicode_normalization::{UnicodeNormalization, is_nfc};

/// `xs:integer*`.
const INTEGERS: SequenceType = SequenceType::any(ItemType::of(Datatype::Integer));

/// A code point does not stand for a character that XML allows (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const NO_CHARACTER: ErrorCode = ErrorCode::new(*b"FOCH0001");
/// A normalization form is not supported.
const NO_NORMALIZATION: ErrorCode = ErrorCode::new(*b"FOCH0003");

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    one("codepoints-to-string", [INTEGERS], codepoints_to_string),
    one("string-to-codepoints", [OPTIONAL_STRING], |evaluation, argument| {
        string_to_codepoints(evaluation, &argument)
    }),
    two("compare", [OPTIONAL_STRING, OPTIONAL_STRING], |evaluation, left, right| {
        compare(evaluation, &left, &right)
    }),
    three("compare", [OPTIONAL_STRING, OPTIONAL_STRING, STRING], |evaluation, left, right, collation| {
        collation::check(evaluation, &collation)?;
        compare(evaluation, &left, &right)
    }),
    two("codepoint-equal", [OPTIONAL_STRING, OPTIONAL_STRING], |evaluation, left, right| {
        let order = compared(evaluation, &left, &right)?;
        Ok(order.map_or(Sequence::EMPTY, |order| order.is_eq().into()))
    }),
    variadic("concat", &[OPTIONAL_VALUE, OPTIONAL_VALUE], concat),
    two("string-join", [STRINGS, STRING], |evaluation, members, separator| {
        string_join(evaluation, &members, &separator)
    }),
    two("substring", [OPTIONAL_STRING, DOUBLE], |evaluation, source, start| {
        substring(evaluation, &source, &start, None)
    }),
    three("substring", [OPTIONAL_STRING, DOUBLE, DOUBLE], |evaluation, source, start, length| {
        substring(evaluation, &source, &start, Some(&length))
    }),
    zero("string-length", |evaluation| {
        let text = accessors::context_string(evaluation)?;
        string_length(evaluation, &text)
    }),
    one("string-length", [OPTIONAL_STRING], |evaluation, argument| string_length(evaluation, &argument)),
    zero("normalize-space", |evaluation| {
        let text = accessors::context_string(evaluation)?;
        normalize_space(evaluation, text)
    }),
    one("normalize-space", [OPTIONAL_STRING], normalize_space),
    one("normalize-unicode", [OPTIONAL_STRING], |evaluation, argument| {
        normalize_unicode(evaluation, argument, "NFC")
    }),
    two("normalize-unicode", [OPTIONAL_STRING, STRING], |evaluation, argument, form| {
        let form = form.text();
        // The upper case of a character has at most three characters.
        evaluation.budget().build_text(form.len().saturating_mul(3))?;
        normalize_unicode(evaluation, argument, &WhiteSpace::Collapse.normalize(form).to_uppercase())
    }),
    one("upper-case", [OPTIONAL_STRING], |evaluation, argument| {
        change_case(evaluation, &argument, char::to_uppercase, str::to_uppercase)
    }),
    one("lower-case", [OPTIONAL_STRING], |evaluation, argument| {
        change_case(evaluation, &argument, char::to_lowercase, str::to_lowercase)
    }),
    three("translate", [OPTIONAL_STRING, STRING, STRING], |evaluation, argument, map, replacements| {
        translate(evaluation, argument, &map, &replacements)
    }),
];

/// An `xs:string` with a copy of this part of a text.
pub(super) fn copied<'a>(evaluation: &mut Evaluation<'a>, part: &str) -> Result<Item<'a>, Failure> {
    evaluation.budget().build_text(part.len())?;
    Ok(Item::text(part.into()))
}

/// An argument of the type `xs:string?` as an `xs:string`. The empty sequence becomes the empty string.
pub(super) fn unchanged(argument: Sequence<'_>) -> Sequence<'_> {
    let item = argument.into_item(0);
    item.map_or_else(|| Item::text(String::new()), |item| item.with_type(AtomicType::STRING)).into()
}

/// `fn:codepoints-to-string` (section 7.2.1).
fn codepoints_to_string<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>) -> Outcome<'a> {
    let mut text = String::new();
    // Each character is paid for, so the budget bounds the loop.
    for codepoint in argument {
        let codepoint = Number::of(&codepoint).and_then(Number::as_integer);
        let character = codepoint
            .and_then(|codepoint| char::from_u32(codepoint.try_into().ok()?))
            .filter(|character| is_char(*character));
        let character = character.ok_or(NO_CHARACTER)?;
        evaluation.budget().append(&mut text, character.encode_utf8(&mut [0; 4]))?;
    }
    Ok(Item::text(text).into())
}

/// `fn:string-to-codepoints` (section 7.2.2).
fn string_to_codepoints<'a>(evaluation: &mut Evaluation<'a>, argument: &Sequence<'a>) -> Outcome<'a> {
    let text = argument.text();
    evaluation.budget().read(text.len())?;
    evaluation.budget().allocate_items(text.chars().count() as u128)?;
    let codepoints = text.chars().map(|character| Item::integer(Decimal::from(u32::from(character))));
    Ok(Sequence::Owned(codepoints.collect()))
}

/// The order of two strings by their code points. `None` when at least one of the arguments is empty.
fn compared(evaluation: &mut Evaluation<'_>, left: &Sequence<'_>, right: &Sequence<'_>) -> Result<Option<Ordering>, Failure> {
    if left.is_empty() || right.is_empty() {
        return Ok(None);
    }
    let (left, right) = (left.text(), right.text());
    evaluation.budget().read(left.len().max(right.len()))?;
    // The bytes of UTF-8 have the same order as the code points.
    Ok(Some(left.cmp(right)))
}

/// `fn:compare` (section 7.3.2).
fn compare<'a>(evaluation: &mut Evaluation<'a>, left: &Sequence<'_>, right: &Sequence<'_>) -> Outcome<'a> {
    let order = compared(evaluation, left, right)?;
    Ok(order.map_or(Sequence::EMPTY, |order| {
        Item::integer(Decimal::from_integer(order.is_lt(), order.is_ne().into())).into()
    }))
}

/// `fn:concat` (section 7.4.1).
fn concat<'a>(evaluation: &mut Evaluation<'a>, arguments: Vec<Sequence<'a>>) -> Outcome<'a> {
    let mut result = String::new();
    for item in arguments.into_iter().flatten() {
        let text = casts::string_value(&item, evaluation.budget())?;
        evaluation.budget().append(&mut result, &text)?;
    }
    Ok(Item::text(result).into())
}

/// `fn:string-join` (section 7.4.2).
fn string_join<'a>(evaluation: &mut Evaluation<'a>, members: &Sequence<'a>, separator: &Sequence<'a>) -> Outcome<'a> {
    let mut result = String::new();
    for (member, position) in members.iter().zip(0_u128..) {
        evaluation.budget().step()?;
        if position > 0 {
            evaluation.budget().append(&mut result, separator.text())?;
        }
        evaluation.budget().append(&mut result, member.as_text().unwrap_or_default())?;
    }
    Ok(Item::text(result).into())
}

/// `fn:substring` (section 7.4.3).
fn substring<'a>(evaluation: &mut Evaluation<'a>, source: &Sequence<'a>, start: &Sequence<'a>, length: Option<&Sequence<'a>>) -> Outcome<'a> {
    let positions = positions::selected(start, length);
    let text = source.text();
    evaluation.budget().read(text.len())?;
    let count = |number: u128| usize::try_from(number).unwrap_or(usize::MAX);
    let mut characters = text.chars();
    if let Some(before_start) = count(positions.start).checked_sub(1) {
        characters.nth(before_start);
    }
    let rest = characters.as_str();
    if let Some(before_end) = count(positions.end.saturating_sub(positions.start)).checked_sub(1) {
        characters.nth(before_end);
    }
    let part = rest.strip_suffix(characters.as_str()).unwrap_or(rest);
    copied(evaluation, part).map(Sequence::from)
}

/// `fn:string-length` (section 7.4.4).
fn string_length<'a>(evaluation: &mut Evaluation<'a>, argument: &Sequence<'a>) -> Outcome<'a> {
    let text = argument.text();
    evaluation.budget().read(text.len())?;
    Ok(Item::count(text.chars().count() as u128).into())
}

/// `fn:normalize-space` (section 7.4.5). The whitespace is that of the facet `whiteSpace`.
fn normalize_space<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>) -> Outcome<'a> {
    let text = argument.text();
    evaluation.budget().build_text(text.len())?;
    let normalized = match WhiteSpace::Collapse.normalize(text) {
        Cow::Borrowed(normalized) if normalized.len() == text.len() => return Ok(unchanged(argument)),
        Cow::Borrowed(normalized) => normalized.into(),
        Cow::Owned(normalized) => normalized,
    };
    Ok(Item::text(normalized).into())
}

/// `fn:normalize-unicode` (section 7.4.6). `form` is the second argument in upper case without surrounding whitespace.
fn normalize_unicode<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>, form: &str) -> Outcome<'a> {
    let text = argument.text();
    // The normalization buffers a character together with all combining characters after it, which can be the whole text.
    evaluation.budget().build_text(text.len())?;
    match form {
        "" => Ok(unchanged(argument)),
        "NFC" if is_nfc(text) => Ok(unchanged(argument)),
        "NFC" => collected(evaluation, text.nfc()),
        "NFD" => collected(evaluation, text.nfd()),
        "NFKC" => collected(evaluation, text.nfkc()),
        "NFKD" => collected(evaluation, text.nfkd()),
        _other => Err(NO_NORMALIZATION.into()),
    }
}

/// An `xs:string` with these characters. Each of them is paid for.
fn collected<'a>(evaluation: &mut Evaluation<'a>, characters: impl Iterator<Item = char>) -> Outcome<'a> {
    let mut text = String::new();
    for character in characters {
        evaluation.budget().append(&mut text, character.encode_utf8(&mut [0; 4]))?;
    }
    Ok(Item::text(text).into())
}

/// `fn:upper-case` and `fn:lower-case` (sections 7.4.7 and 7.4.8). They use the full mapping of Unicode without the rules for
/// single languages.
fn change_case<'a, C: Iterator<Item = char>>(
    evaluation: &mut Evaluation<'a>,
    argument: &Sequence<'a>,
    map_character: fn(char) -> C,
    map: fn(&str) -> String,
) -> Outcome<'a> {
    let text = argument.text();
    evaluation.budget().read(text.len())?;
    // `map` chooses the lower case of a capital sigma by its position in the word. Both forms have the same length.
    let length = text.chars().flat_map(map_character).map(char::len_utf8).sum();
    evaluation.budget().build_text(length)?;
    Ok(Item::text(map(text)).into())
}

/// `fn:translate` (section 7.4.9).
fn translate<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>, map: &Sequence<'a>, replacements: &Sequence<'a>) -> Outcome<'a> {
    let (text, map, replacements) = (argument.text(), map.text(), replacements.text());
    if map.is_empty() {
        return Ok(unchanged(argument));
    }
    evaluation.budget().read(text.len())?;
    evaluation.budget().read(map.len())?;
    evaluation.budget().allocate_items(map.chars().count() as u128)?;
    let replacements = replacements.chars().map(Some).chain(iter::repeat(None));
    let mut pairs = map.chars().zip(replacements).collect::<Vec<_>>();
    // The first pair for a character counts. The sort is stable, so the first one stays in front.
    pairs.sort_by_key(|(character, _)| *character);
    pairs.dedup_by_key(|(character, _)| *character);
    let mut result = String::new();
    for character in text.chars() {
        let place = pairs.binary_search_by_key(&character, |(mapped, _)| *mapped);
        let pair = place.ok().and_then(|place| pairs.get(place));
        if let Some(character) = pair.map_or(Some(character), |(_, replacement)| *replacement) {
            evaluation.budget().append(&mut result, character.encode_utf8(&mut [0; 4]))?;
        }
    }
    Ok(Item::text(result).into())
}
