//! The functions on URIs (XQuery 1.0 and XPath 2.0 Functions and Operators sections 7.4.10 to 7.4.12, 8 and 16.8).

use crate::{
    error::Limit,
    uri::{AnyUri, percent_encoding::percent_encoded},
    xpath::{
        budget::Budget,
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{Function, OPTIONAL_STRING, STRING, one, strings::unchanged, two, zero},
        item::{AtomicType, Item},
        sequence::Sequence,
    },
};
use alloc::string::String;
use iri_rs::{Iri, IriRef};

/// The static context has no base URI (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const NO_BASE_URI: ErrorCode = ErrorCode::new(*b"FONS0005");
/// A text is not a URI reference, or the base is not a URI against which a reference can be resolved.
const INVALID_URI: ErrorCode = ErrorCode::new(*b"FORG0002");

/// The largest number of bytes that a base URI and a reference may have together. The crate `iri-rs` cannot hold a URI of 4
/// GiB.
const LONGEST_URI: usize = 1 << 31;

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    one("encode-for-uri", [OPTIONAL_STRING], |evaluation, argument| {
        escaped(evaluation, argument, is_unreserved)
    }),
    one("iri-to-uri", [OPTIONAL_STRING], |evaluation, argument| {
        escaped(evaluation, argument, is_allowed_in_uri)
    }),
    one("escape-html-uri", [OPTIONAL_STRING], |evaluation, argument| {
        escaped(evaluation, argument, |character| matches!(character, ' '..='~'))
    }),
    one("resolve-uri", [OPTIONAL_STRING], |evaluation, relative| {
        let base = evaluation.expression.base_uri.as_deref();
        resolve_uri(evaluation, &relative, base)
    }),
    two("resolve-uri", [OPTIONAL_STRING, STRING], |evaluation, relative, base| {
        resolve_uri(evaluation, &relative, Some(base.text()))
    }),
    zero("static-base-uri", |evaluation| {
        let Some(base) = &evaluation.expression.base_uri else {
            return Ok(Sequence::EMPTY);
        };
        evaluation.budget().build_text(base.len())?;
        Ok(uri(AnyUri::try_from(base.as_str()).map_err(|_| INVALID_URI)?))
    }),
];

/// Whether a character is unreserved, so that a URI may contain it anywhere without a special meaning (RFC 3986 section 2.3).
fn is_unreserved(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '-' | '.' | '_' | '~')
}

/// Whether `fn:iri-to-uri` keeps a character, by the notes of section 7.4.11.
fn is_allowed_in_uri(character: char) -> bool {
    character.is_ascii_graphic() && !matches!(character, '<' | '>' | '"' | '{' | '}' | '|' | '\\' | '^' | '`')
}

/// Percent-encodes every character of a text that `is_kept` does not accept.
fn escaped<'a>(evaluation: &mut Evaluation<'a>, argument: Sequence<'a>, is_kept: fn(char) -> bool) -> Outcome<'a> {
    let text = argument.text();
    evaluation.budget().read(text.len())?;
    if text.chars().all(is_kept) {
        return Ok(unchanged(argument));
    }
    let mut result = String::new();
    for part in text.split_inclusive(|character| !is_kept(character)) {
        let kept = part.trim_end_matches(|character| !is_kept(character));
        evaluation.budget().append(&mut result, kept)?;
        for character in part.split_at(kept.len()).1.chars() {
            evaluation.budget().build_text(3 * character.len_utf8())?;
            result.extend(percent_encoded(character));
        }
    }
    Ok(Item::text(result).into())
}

/// An `xs:anyURI` with this value.
fn uri<'a>(value: AnyUri) -> Sequence<'a> {
    Item::new(value, AtomicType::ANY_URI).into()
}

/// `fn:resolve-uri` (section 8.1).
fn resolve_uri<'a>(evaluation: &mut Evaluation<'a>, relative: &Sequence<'_>, base: Option<&str>) -> Outcome<'a> {
    if relative.is_empty() {
        return Ok(Sequence::EMPTY);
    }
    resolved(relative.text(), base, evaluation.budget()).map(uri)
}

/// Resolves a reference against a base URI (RFC 3986 section 5). An absolute reference stays as it is and needs no base.
///
/// A base with a fragment is an error. So is a base without a hierarchy, such as `urn:x`, because a relative path has nothing
/// to start from there.
pub(super) fn resolved(reference: &str, base: Option<&str>, budget: &mut Budget) -> Result<AnyUri, Failure> {
    budget.build_text(reference.len())?;
    let parsed = IriRef::parse(reference).map_err(|_| INVALID_URI)?;
    if parsed.scheme().is_some() {
        return Ok(parsed.into());
    }
    let base = base.ok_or(NO_BASE_URI)?;
    budget.build_text(base.len())?;
    let base = Iri::parse(base).map_err(|_| INVALID_URI)?;
    let is_hierarchic = base.authority().is_some() || base.path().as_str().starts_with('/');
    if base.fragment().is_some() || !is_hierarchic {
        return Err(INVALID_URI.into());
    }
    if reference.len().saturating_add(base.as_str().len()) > LONGEST_URI {
        return Err(Limit::AssertionBudget.into());
    }
    Ok(parsed.resolve_against(&base).into())
}
