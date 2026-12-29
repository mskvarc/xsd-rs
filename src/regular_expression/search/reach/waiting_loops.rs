//! The unbounded loops of an expression that wait for something after them, and the loops among them that are delimited.

use crate::regular_expression::parts::{Members, Part, Set, Sign};

/// The largest number of delimited loops that a match may be able to bypass.
///
/// For each such loop, all searches through a text together can read the whole text one more time, and nobody pays for that.
/// So only a few are allowed.
const MAX_BYPASSED_LOOPS: u64 = 4;

/// The unbounded loops of a fragment that wait for something after them. An iteration of each one is a single character.
///
/// The loop of `[^"]*"` is an example. A thread in it waits for the closing quotation mark, and it lives up to the end of the
/// text when none comes. In a series of searches this can happen every time. The time for the whole series is still linear
/// when every match goes through the loop, or when the loop is delimited.
///
/// # Delimited loops
///
/// The loop of `"[^"]*"` is delimited by the quotation mark in front of it. A loop is delimited under two conditions. It does
/// not match the delimiter, and the delimiter comes after the same number of characters in every match.
///
/// Then no two searches read the same byte in the loop. A thread that outlives a match started no later than that match. The
/// next search starts at the end of the match, so each of its threads starts later. The same number of characters comes
/// before the delimiter in both threads, so the later thread meets its delimiter further on in the text. The earlier thread
/// cannot read past that place, because the loop does not match the delimiter. So it has died before the later thread enters
/// the loop.
///
/// `<[^>]*>|a` breaks the first condition. In the text `<a<a<a` each search starts a thread at a `<`, and the loop matches
/// everything after it up to the end. `a{0,9}"[^"]*"|a` breaks the second condition. The searches can start at nine letters
/// in a row, and a thread of each one enters the loop at the same quotation mark.
///
/// A thread goes through at most one delimited loop. The number of iterations differs from match to match, so no delimiter
/// after the loop fulfils the second condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WaitingLoops<'p> {
    /// No loop waits.
    None,
    /// One loop over this character, set or class waits, and the fragment starts with it. What precedes the fragment can turn
    /// out to be its delimiter.
    AtStart(&'p [Part]),
    /// One delimited loop waits. It stays delimited as long as everything in front of the fragment has a fixed length.
    Delimited,
    /// This many delimited loops wait, and a match can bypass each of them. They are in different branches, or in groups that
    /// can be left out.
    Bypassed(u64),
    /// Any other loops wait. Every later match has to go through all of them.
    Mandatory,
}

impl WaitingLoops<'_> {
    /// The number of waiting loops, provided that all of them are delimited. Only then a match may bypass them. `None` when
    /// at least one is not delimited.
    pub(super) fn delimited(self) -> Option<u64> {
        match self {
            WaitingLoops::None => Some(0),
            WaitingLoops::Delimited => Some(1),
            WaitingLoops::Bypassed(count) => Some(count),
            WaitingLoops::AtStart(_) | WaitingLoops::Mandatory => None,
        }
    }

    /// This many delimited loops, each of which a match can bypass. `None` when there are too many of them.
    pub(super) fn bypassed(count: u64) -> Option<WaitingLoops<'static>> {
        match count {
            0 => Some(WaitingLoops::None),
            1..=MAX_BYPASSED_LOOPS => Some(WaitingLoops::Bypassed(count)),
            _more => None,
        }
    }
}

/// Whether `candidate` is a single literal character that a loop over `repeated` does not match. Each of the two is the parts
/// of one character, set or class.
pub(super) fn is_delimiter(candidate: &[Part], repeated: &[Part]) -> bool {
    matches!(candidate, [Part::Character(character)] if contains(repeated, *character) == Some(false))
}

/// Whether a character, a set or a class contains this character. `None` when the answer depends on a general category, whose
/// characters are not known here.
///
/// Whatever is subtracted from a class is ignored. So `Some(false)` is always right, and `Some(true)` can be wrong for a
/// class with a subtraction.
fn contains(class: &[Part], character: char) -> Option<bool> {
    let (sign, members) = match class {
        [Part::StartClass(sign), members @ ..] => (*sign, members),
        alone => (Sign::Positive, alone),
    };
    let is_in = |ranges: &[(char, char)]| ranges.iter().any(|(first, last)| (*first..=*last).contains(&character));
    let is_member = members
        .iter()
        .take_while(|part| **part != Part::EndCharacterGroup)
        .map(|part| match *part {
            Part::Character(other) => Some(other == character),
            Part::Range(first, last) => Some(is_in(&[(first, last)])),
            Part::Set(Set {
                members: Members::Ranges(ranges),
                sign,
            }) => Some(is_in(ranges) == (sign == Sign::Positive)),
            Part::Set(Set {
                members: Members::Categories(_),
                ..
            })
            | Part::StartGroup(_)
            | Part::EndGroup
            | Part::Alternation
            | Part::StartClass(_)
            | Part::EndCharacterGroup
            | Part::Subtraction
            | Part::EndClass
            | Part::Quantifier(_)
            | Part::StartOfText
            | Part::EndOfText
            | Part::StartOfLine
            | Part::EndOfLine
            | Part::BackReference(_, _) => None,
        })
        .reduce(|one, other| match (one, other) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (None, _) | (_, None) => None,
            (Some(false), Some(false)) => Some(false),
        })?;
    is_member.map(|is_member| is_member == (sign == Sign::Positive))
}
