//! Literals of the datatypes that hold a name of XML, and lists of them.

use crate::{draw::Draw, literals::Spelling};

/// The letters of ASCII.
pub(crate) const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// What a name can have behind its first letter, without the colon.
const NAME: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-.";

/// A name of `length` characters.
pub(crate) fn of_length(draw: &mut Draw, length: u64) -> String {
    draw.text(LETTERS, 1) + &draw.text(NAME, length - 1)
}

/// A name of 6 to 20 characters.
pub(crate) fn name(draw: &mut Draw, _spelling: Spelling) -> String {
    let length = draw.number(6, 20);
    of_length(draw, length)
}

/// A name with a prefix in seven of ten cases.
pub(crate) fn qualified(draw: &mut Draw, _spelling: Spelling) -> String {
    let length = draw.number(4, 16);
    let local = of_length(draw, length);
    if draw.chance(70) { format!("{}:{local}", of_length(draw, 3)) } else { local }
}

/// `count` names of 4 to 10 characters.
pub(crate) fn list_of(draw: &mut Draw, count: u64) -> String {
    let names = (0..count).map(|_| {
        let length = draw.number(4, 10);
        of_length(draw, length)
    });
    names.collect::<Vec<_>>().join(" ")
}

/// 2 to 6 names.
pub(crate) fn list(draw: &mut Draw, _spelling: Spelling) -> String {
    let count = draw.number(2, 6);
    list_of(draw, count)
}
