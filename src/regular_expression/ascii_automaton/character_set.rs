//! The characters of ASCII in the classes of an expression, one bit of a number for each.

use crate::regular_expression::parts::{Members, Part, Set, Sign};
use alloc::vec::Vec;

/// The digits of ASCII, which are the only ones of the category `Nd` there.
const DIGITS: u128 = 0x3FF << b'0';

/// The characters of ASCII from the first to the last one.
fn range(first: char, last: char) -> u128 {
    let up_to = |end: u32| if end >= 128 { u128::MAX } else { (1 << end) - 1 };
    up_to(u32::from(last) + 1) & !up_to(u32::from(first))
}

/// The characters of ASCII in a set. `None` for a general category that is not known here.
fn set(Set { members, sign }: Set) -> Option<u128> {
    let listed = match members {
        Members::Ranges(ranges) => ranges.iter().fold(0, |all, (first, last)| all | range(*first, *last)),
        Members::Categories(["Nd"]) => DIGITS,
        Members::Categories(_) => return None,
    };
    Some(signed(listed, sign))
}

/// The characters, or all others.
fn signed(characters: u128, sign: Sign) -> u128 {
    match sign {
        Sign::Positive => characters,
        Sign::Negative => !characters,
    }
}

/// A character class expression that is read up to some part of it.
pub(super) struct OpenClass {
    /// Whether the group has its members or all others.
    sign: Sign,
    /// The members so far. Behind the group they are those of the class.
    characters: u128,
}

/// The classes that are open, the innermost one last. A class inside another one is subtracted from it.
pub(super) type OpenClasses = Vec<OpenClass>;

/// What a part says about characters.
pub(super) enum Reading {
    /// The part is a set of characters of its own, or it ends one.
    Characters(u128),
    /// The part belongs to a class that goes on.
    Inside,
    /// The part says nothing about characters.
    Other,
}

/// Reads a part of an expression. `None` for a general category that is not known here.
pub(super) fn read(part: &Part, classes: &mut OpenClasses) -> Option<Reading> {
    let characters = match *part {
        Part::Character(character) => return Some(Reading::Characters(range(character, character))),
        Part::Set(members) => match classes.last_mut() {
            None => return Some(Reading::Characters(set(members)?)),
            Some(class) => {
                class.characters |= set(members)?;
                return Some(Reading::Inside);
            }
        },
        Part::StartClass(sign) => {
            classes.push(OpenClass { sign, characters: 0 });
            return Some(Reading::Inside);
        }
        Part::Range(first, last) => {
            classes.last_mut()?.characters |= range(first, last);
            return Some(Reading::Inside);
        }
        Part::EndCharacterGroup => {
            let class = classes.last_mut()?;
            class.characters = signed(class.characters, class.sign);
            return Some(Reading::Inside);
        }
        Part::Subtraction => return Some(Reading::Inside),
        Part::EndClass => classes.pop()?.characters,
        Part::StartGroup(_)
        | Part::EndGroup
        | Part::Alternation
        | Part::Quantifier(_)
        | Part::StartOfText
        | Part::EndOfText
        | Part::StartOfLine
        | Part::EndOfLine
        | Part::BackReference(_, _) => return Some(Reading::Other),
    };
    match classes.last_mut() {
        None => Some(Reading::Characters(characters)),
        Some(outer) => {
            outer.characters &= !characters;
            Some(Reading::Inside)
        }
    }
}
