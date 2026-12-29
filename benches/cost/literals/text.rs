//! Literals of the datatypes that hold a text, and of `anyURI`.

use crate::{
    draw::Draw,
    literals::{Spelling, name::LETTERS, number::digits},
};

/// Words with a single space between them, `length` characters in all. One word in 20 has a letter beyond ASCII.
pub(crate) fn words(draw: &mut Draw, length: u64) -> String {
    let mut text = String::new();
    let mut left = length;
    while left > 0 {
        if !text.is_empty() {
            text.push(' ');
            left -= 1;
        }
        // A space at the end would make the text no `token`, so the last word takes what is left.
        let size = draw.number(2, 9);
        let size = if left < size + 2 { left } else { size };
        if draw.chance(5) {
            text.push_str(draw.pick(&["é", "ß", "č", "Ω", "水"]));
            text.push_str(&draw.text(LETTERS, size - 1));
        } else {
            text.push_str(&draw.text(LETTERS, size));
        }
        left -= size;
    }
    text
}

/// A text of 5 to 60 characters.
pub(crate) fn sentence(draw: &mut Draw, _spelling: Spelling) -> String {
    let length = draw.number(5, 60);
    words(draw, length)
}

/// The tag of a language.
pub(crate) fn language(draw: &mut Draw, _spelling: Spelling) -> String {
    draw.pick(&["en", "en-GB", "sk-SK", "zh-Hant-TW", "de-CH-1996", "sr-Latn"]).to_owned()
}

/// An `https` address of about `length` characters.
pub(crate) fn address(draw: &mut Draw, length: usize) -> String {
    let mut text = String::from("https://example.org");
    while text.len() < length {
        text.push(match text.len() * 3 > length * 2 {
            false => '/',
            true if text.contains('?') => '&',
            true => '?',
        });
        let size = draw.number(3, 9);
        text.push_str(&draw.text("abcdefghijklmnopqrstuvwxyz0123456789-_.~", size));
    }
    text.truncate(length);
    text
}

/// A URN in two of five cases, and an `https` address of 30 to 60 characters in the others.
pub(crate) fn uri(draw: &mut Draw, _spelling: Spelling) -> String {
    if draw.chance(40) {
        return format!("urn:example:{}:{}", draw.text(LETTERS, 8), digits(draw, 6));
    }
    let length = 30 + draw.index(31);
    address(draw, length)
}
