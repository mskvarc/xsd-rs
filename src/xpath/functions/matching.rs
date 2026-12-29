//! The functions that match regular expressions (XQuery 1.0 and XPath 2.0 Functions and Operators section 7.6).

use crate::{
    regular_expression::{
        dialect::Flags,
        fault::Refusal,
        search::{Haystack, Search, reach::Reach},
    },
    xpath::{
        error_code::ErrorCode,
        evaluator::{Evaluation, Outcome},
        failure::Failure,
        functions::{
            Function,
            OPTIONAL_STRING,
            PatternArguments,
            STRING,
            four,
            strings::{copied, unchanged},
            three,
            two,
        },
        item::Item,
        patterns,
        sequence::Sequence,
        tree::Expr,
    },
};
use alloc::{string::String, sync::Arc, vec::Vec};
use core::{mem, ops::Range};

/// The flags of a regular expression have an unknown letter (XQuery 1.0 and XPath 2.0 Functions and Operators appendix C).
const INVALID_FLAGS: ErrorCode = ErrorCode::new(*b"FORX0001");
/// A text is not a regular expression.
const INVALID_PATTERN: ErrorCode = ErrorCode::new(*b"FORX0002");
/// The regular expression of `fn:replace` or `fn:tokenize` matches the empty text.
const MATCHES_EMPTY: ErrorCode = ErrorCode::new(*b"FORX0003");
/// The replacement text has a dollar sign or a backslash without a meaning.
const INVALID_REPLACEMENT: ErrorCode = ErrorCode::new(*b"FORX0004");

/// The functions of this file.
pub(super) const FUNCTIONS: &[Function] = &[
    two("matches", [OPTIONAL_STRING, STRING], |evaluation, input, pattern| {
        matches(evaluation, &input, &pattern, "")
    })
    .with_pattern(1, None),
    three("matches", [OPTIONAL_STRING, STRING, STRING], |evaluation, input, pattern, flags| {
        matches(evaluation, &input, &pattern, flags.text())
    })
    .with_pattern(1, Some(2)),
    three("replace", [OPTIONAL_STRING, STRING, STRING], |evaluation, input, pattern, replacement| {
        replace(evaluation, input, &pattern, &replacement, "")
    })
    .with_pattern(1, None),
    four(
        "replace",
        [OPTIONAL_STRING, STRING, STRING, STRING],
        |evaluation, input, pattern, replacement, flags| replace(evaluation, input, &pattern, &replacement, flags.text()),
    )
    .with_pattern(1, Some(3)),
    two("tokenize", [OPTIONAL_STRING, STRING], |evaluation, input, pattern| {
        tokenize(evaluation, &input, &pattern, "")
    })
    .with_pattern(1, None),
    three("tokenize", [OPTIONAL_STRING, STRING, STRING], |evaluation, input, pattern, flags| {
        tokenize(evaluation, &input, &pattern, flags.text())
    })
    .with_pattern(1, Some(2)),
];

/// The regular expression and the flags of a call when string literals give both. `None` for every other call.
pub(in crate::xpath) fn literal_pattern<'e>(function: &Function, arguments: &'e [Expr]) -> Option<(&'e str, &'e str)> {
    let PatternArguments { pattern, flags } = function.pattern?;
    let literal = |position: usize| {
        if let Expr::Constant(item) = arguments.get(position)? {
            item.as_text()
        } else {
            None
        }
    };
    Some((literal(pattern)?, flags.map_or(Some(""), literal)?))
}

/// The compiled form of a regular expression. It comes from the parser, from an earlier call, or is compiled now.
fn search(evaluation: &mut Evaluation<'_>, pattern: &Sequence<'_>, letters: &str) -> Result<Arc<Search>, Failure> {
    let pattern = pattern.text();
    evaluation.budget().read(letters.len().saturating_add(pattern.len()))?;
    let flags = letters.parse::<Flags>().map_err(|_| INVALID_FLAGS)?;
    let prepared = evaluation.expression.patterns.find(pattern, flags);
    if let Some(search) = prepared.or_else(|| evaluation.patterns.find(pattern, flags)) {
        return Ok(search);
    }
    let limit = evaluation.context.limits.pattern_size;
    let length = pattern.len();
    let budget = evaluation.budget();
    let compiled = patterns::compile(pattern, flags, limit, patterns::MAX_NESTING_WHILE_EVALUATED, |size| {
        budget.read(usize::try_from(size).unwrap_or(usize::MAX).saturating_add(length))
    });
    match compiled {
        Ok(search) => Ok(evaluation.patterns.add(pattern, flags, search, limit)),
        Err(Refusal::Fault { .. }) => Err(INVALID_PATTERN.into()),
        Err(Refusal::Limit(limit)) => Err(limit.into()),
    }
}

/// The compiled form of a regular expression for `fn:replace` or `fn:tokenize`. An expression that matches the empty text is
/// an error, so no match is ever empty.
fn separator(evaluation: &mut Evaluation<'_>, pattern: &Sequence<'_>, letters: &str) -> Result<Arc<Search>, Failure> {
    let search = search(evaluation, pattern, letters)?;
    if is_found(evaluation, &search, "")? {
        Err(MATCHES_EMPTY.into())
    } else {
        Ok(search)
    }
}

/// Prepares a text for searches, and pays for one search through all of it.
fn haystack<'t>(evaluation: &mut Evaluation<'_>, search: &Search, text: &'t str) -> Result<Haystack<'t>, Failure> {
    evaluation.budget().search(text.len(), search.size())?;
    if search.copies(text) {
        evaluation.budget().build_text(text.len())?;
    }
    Ok(search.haystack(text))
}

/// Whether a regular expression matches anywhere in a text.
fn is_found(evaluation: &mut Evaluation<'_>, search: &Search, text: &str) -> Result<bool, Failure> {
    let haystack = haystack(evaluation, search, text)?;
    Ok(search.is_match(&haystack, evaluation.budget().backtracking())?)
}

/// `fn:matches` (section 7.6.2).
fn matches<'a>(evaluation: &mut Evaluation<'a>, input: &Sequence<'a>, pattern: &Sequence<'a>, flags: &str) -> Outcome<'a> {
    let search = search(evaluation, pattern, flags)?;
    is_found(evaluation, &search, input.text()).map(Sequence::from)
}

/// A series of searches through a text, each of which starts at the end of the last match.
struct Matches<'t> {
    /// The text.
    text: &'t str,
    /// The text, prepared for the search.
    haystack: Haystack<'t>,
    /// The compiled regular expression.
    search: Arc<Search>,
    /// The end of the last match, as a byte offset.
    from: usize,
}

impl<'t> Matches<'t> {
    /// A series of searches that has not found a match yet.
    fn new(evaluation: &mut Evaluation<'_>, search: Arc<Search>, text: &'t str) -> Result<Matches<'t>, Failure> {
        Ok(Matches {
            haystack: haystack(evaluation, &search, text)?,
            text,
            search,
            from: 0,
        })
    }

    /// The number of bytes that the next search has to pay for. These are the ones that it can read past the end of its
    /// match, and that a later search then reads again.
    fn unpaid(&self) -> usize {
        let rest = self.rest().len();
        match self.search.reach() {
            Reach::Bytes(bytes) => bytes.min(rest),
            Reach::RestOfText => rest,
        }
    }

    /// Moves to the end of a match that has been found. Returns the text between the last match and this one.
    fn advance_to(&mut self, found: &Range<usize>) -> &'t str {
        let before = self.text.get(self.from..found.start).unwrap_or_default();
        self.from = found.end;
        before
    }

    /// The text after the last match.
    fn rest(&self) -> &'t str {
        self.text.get(self.from..).unwrap_or_default()
    }
}

/// `fn:tokenize` (section 7.6.4).
fn tokenize<'a>(evaluation: &mut Evaluation<'a>, input: &Sequence<'a>, pattern: &Sequence<'a>, flags: &str) -> Outcome<'a> {
    let search = separator(evaluation, pattern, flags)?;
    let text = input.text();
    if text.is_empty() {
        return Ok(Sequence::EMPTY);
    }
    let mut matches = Matches::new(evaluation, search, text)?;
    let mut tokens = Vec::new();
    loop {
        evaluation.budget().search(matches.unpaid(), matches.search.size())?;
        let found = matches.search.find(&matches.haystack, matches.from, evaluation.budget().backtracking())?;
        evaluation.budget().allocate_items(1)?;
        let Some(found) = found else {
            tokens.push(copied(evaluation, matches.rest())?);
            return Ok(Sequence::Owned(tokens));
        };
        tokens.push(copied(evaluation, matches.advance_to(&found))?);
    }
}

/// A part of a replacement text.
#[derive(Debug, PartialEq, Eq)]
enum Piece {
    /// These characters.
    Text(String),
    /// The text that the group with this number has captured. The whole match has the number 0.
    Group(usize),
}

/// Parses a replacement text for an expression with this many groups. `None` for a text with a syntax error.
fn pieces(replacement: &str, groups: usize) -> Option<Vec<Piece>> {
    let mut pieces = Vec::new();
    let mut text = String::new();
    let mut characters = replacement.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => text.push(characters.next().filter(|next| ['\\', '$'].contains(next))?),
            '$' => {
                let mut number = usize::try_from(characters.next()?.to_digit(10)?).ok()?;
                // Another digit belongs to the number only when a group with that number exists.
                while let Some(digit) = characters.clone().next().and_then(|next| next.to_digit(10)) {
                    let longer = number.checked_mul(10).and_then(|number| number.checked_add(usize::try_from(digit).ok()?));
                    let Some(longer) = longer.filter(|longer| *longer <= groups.max(9)) else {
                        break;
                    };
                    number = longer;
                    characters.next();
                }
                if !text.is_empty() {
                    pieces.push(Piece::Text(mem::take(&mut text)));
                }
                pieces.push(Piece::Group(number));
            }
            other => text.push(other),
        }
    }
    pieces.push(Piece::Text(text));
    Some(pieces)
}

/// `fn:replace` (section 7.6.3).
fn replace<'a>(evaluation: &mut Evaluation<'a>, input: Sequence<'a>, pattern: &Sequence<'a>, replacement: &Sequence<'a>, flags: &str) -> Outcome<'a> {
    let search = separator(evaluation, pattern, flags)?;
    let replacement = replacement.text();
    evaluation.budget().build_text(replacement.len())?;
    // Each variable is one piece, and so is the text before it.
    evaluation.budget().allocate_items(2 * replacement.matches('$').count() as u128)?;
    let pieces = pieces(replacement, search.groups()).ok_or(INVALID_REPLACEMENT)?;
    let mut matches = Matches::new(evaluation, search, input.text())?;
    let mut result = String::new();
    loop {
        evaluation.budget().search(matches.unpaid(), matches.search.size())?;
        let captures = matches.search.captures(&matches.haystack, matches.from, evaluation.budget().backtracking())?;
        let Some((captures, found)) = captures.and_then(|captures| captures.first().cloned().flatten().map(|found| (captures, found))) else {
            break;
        };
        let before = matches.advance_to(&found);
        evaluation.budget().append(&mut result, before)?;
        for piece in &pieces {
            // A group that has captured nothing adds no text, so the step is paid here.
            evaluation.budget().step()?;
            let part = match piece {
                Piece::Text(text) => text,
                Piece::Group(number) => {
                    let range = captures.get(*number).cloned().flatten();
                    range.and_then(|range| matches.text.get(range)).unwrap_or_default()
                }
            };
            evaluation.budget().append(&mut result, part)?;
        }
    }
    if matches.from == 0 {
        return Ok(unchanged(input));
    }
    evaluation.budget().append(&mut result, matches.rest())?;
    Ok(Item::text(result).into())
}
