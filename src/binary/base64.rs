//! `xs:base64Binary`.

use crate::{
    binary::octets::{BLOCK, octets, write_text},
    canonical_text::debug_as_text,
    kernel::{
        base64,
        byte_class::{ByteClass, is_member},
        byte_count::byte_count,
        class_run::{class_run, is_run},
    },
    scan::{
        Scanner,
        fault::{Expected, Fault},
    },
    xsd_type::{read_from_str, total_cmp},
};
use alloc::vec::Vec;
use base64_simd::{Base64, STANDARD, STANDARD_NO_PAD};
use core::fmt;

/// A value of `xs:base64Binary`, a sequence of octets (XSD 1.1 Part 2 section 3.3.16).
///
/// A literal has padding and may have single spaces between its characters. The canonical representation has no spaces.
///
/// ```
/// use xsd_rs::binary::Base64Binary;
///
/// let key: Base64Binary = xsd_rs::parse("AQ ID")?;
/// assert_eq!(key[..], [1, 2, 3]);
/// assert_eq!(key.to_string(), "AQID");
/// assert!(xsd_rs::parse::<Base64Binary>("AQ").is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias = "bytes")]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Base64Binary(Vec<u8>);

/// The number of characters that are read at once when their spaces are taken out.
const CHARACTERS: usize = 1024;

/// The number of bytes among which the next space of a literal is looked for.
const WINDOW: usize = size_of::<u64>();

/// The alphabet without the padding.
struct Alphabet;

impl ByteClass for Alphabet {
    const RANGES: &'static [(u8, u8)] = &[(b'+', b'+'), (b'/', b'9'), (b'A', b'Z'), (b'a', b'z')];
}

/// The alphabet without the padding, and single spaces.
struct AlphabetWithSpaces;

impl ByteClass for AlphabetWithSpaces {
    const RANGES: &'static [(u8, u8)] = &[(b' ', b' '), (b'+', b'+'), (b'/', b'9'), (b'A', b'Z'), (b'a', b'z')];
    const PAIRS: &'static [(u8, (u8, u8))] = &[(b' ', (b' ', b' '))];
}

/// Checks a literal (productions 27 to 38).
fn check(literal: &str) -> Result<(), Fault> {
    if is_canonical(literal) || is_literal_with_spaces(literal) {
        Ok(())
    } else {
        Err(fault(literal))
    }
}

/// Whether the text is a literal without spaces.
fn is_canonical(text: &str) -> bool {
    let (characters, padding): (&[u8], &[u8]) = match text.as_bytes() {
        [characters @ .., b'=', b'='] => (characters, b"=="),
        [characters @ .., b'='] => (characters, b"="),
        characters => (characters, b""),
    };
    is_end(characters.len(), characters.last(), padding) && is_run::<Alphabet>(characters)
}

/// Whether the text is a literal, with or without spaces. A single one can stand behind each character but the last.
fn is_literal_with_spaces(text: &str) -> bool {
    let (body, padding) = text.as_bytes().split_at(class_run::<AlphabetWithSpaces>(text.as_bytes()));
    let last = match body {
        [b' ', ..] => return false,
        // A space that nothing follows is behind the last character.
        [.., b' '] if padding.is_empty() => return false,
        [.., last, b' '] | [.., last] => Some(last),
        [] => None,
    };
    let padding = if padding == b"= =" { b"==" } else { padding };
    is_end(body.len() - byte_count(body, b' '), last, padding)
}

/// Whether this padding goes behind so many characters of the alphabet with this last one (productions 32 to 38).
///
/// The last character before the padding has zeros in the bits that no octet takes.
fn is_end(characters: usize, last: Option<&u8>, padding: &[u8]) -> bool {
    match (characters % 4, padding) {
        (0, b"") => true,
        (2, b"==") => last.is_some_and(|last| is_member::<BeforeTwo>(*last)),
        (3, b"=") => last.is_some_and(|last| is_member::<BeforeOne>(*last)),
        _ => false,
    }
}

/// The characters before two padding characters (production 38).
struct BeforeTwo;

impl ByteClass for BeforeTwo {
    const RANGES: &'static [(u8, u8)] = &[(b'A', b'A'), (b'Q', b'Q'), (b'g', b'g'), (b'w', b'w')];
}

/// The characters before one padding character (production 36).
struct BeforeOne;

impl ByteClass for BeforeOne {
    const RANGES: &'static [(u8, u8)] = &single_bytes(b"048AEIMQUYcgkosw");
}

/// Each of these bytes as a range.
const fn single_bytes(bytes: &[u8; 16]) -> [(u8, u8); 16] {
    let mut ranges = [(0, 0); 16];
    let (mut left, mut places) = (bytes.as_slice(), ranges.as_mut_slice());
    while let ([byte, other_bytes @ ..], [place, others @ ..]) = (left, places) {
        *place = (*byte, *byte);
        (left, places) = (other_bytes, others);
    }
    ranges
}

/// The octets of a literal, which the codec checks while it reads them.
fn octets_of(literal: &str) -> Result<Vec<u8>, Fault> {
    // The codec asks for memory before it looks at the text.
    if !literal.bytes().next().is_none_or(is_member::<Alphabet>) {
        return Err(fault(literal));
    }
    if let Ok(octets) = STANDARD.decode_to_vec(literal) {
        return Ok(octets);
    }
    if !is_literal_with_spaces(literal) {
        return Err(fault(literal));
    }
    let mut octets = Vec::with_capacity(STANDARD.estimated_decoded_length(literal.len()));
    match between_spaces(literal, |encoding, characters| encoding.decode_append(characters, &mut octets)) {
        Ok(()) => {
            // The estimate counts the spaces. Those between lines are few, and giving their memory back costs more than it
            // is worth.
            if octets.len() < octets.capacity() / 8 * 7 {
                octets.shrink_to_fit();
            }
            Ok(octets)
        }
        Err(Refused) => Err(fault(literal)),
    }
}

/// The text is not a literal, for a reason that [`fault`] finds.
struct Refused;

/// Gives `read` the characters of a literal without its spaces, block by block, each with the encoding that it is held to.
///
/// A single space can stand between any two characters, those of the padding included. Every block but the last one consists
/// of whole groups without padding.
fn between_spaces(literal: &str, mut read: impl FnMut(&Base64, &[u8]) -> Result<(), base64_simd::Error>) -> Result<(), Refused> {
    let mut block = [0; CHARACTERS + WINDOW];
    let mut length = 0;
    let mut is_behind_character = false;
    let mut rest = literal.as_bytes();
    while !rest.is_empty() {
        if length >= CHARACTERS {
            let whole = length / 4 * 4;
            read(&STANDARD_NO_PAD, block.split_at(whole).0).map_err(|_| Refused)?;
            block.copy_within(whole..length, 0);
            length -= whole;
        }
        let window = first_window(rest);
        let run = characters_before_space(window);
        // What stands behind the run is overwritten by the next one.
        if let Some(place) = block.split_at_mut(length).1.first_chunk_mut() {
            *place = window;
        }
        length += run;
        rest = rest.split_at(run).1;
        is_behind_character |= run > 0;
        if run < WINDOW {
            match rest.split_first() {
                Some((_, after)) if is_behind_character && !after.is_empty() => rest = after,
                Some(_) => return Err(Refused),
                None => break,
            }
            is_behind_character = false;
        }
    }
    read(&STANDARD, block.split_at(length).0).map_err(|_| Refused)
}

/// The first bytes of `rest`, with spaces behind them where there are too few.
#[inline]
fn first_window(rest: &[u8]) -> [u8; WINDOW] {
    rest.first_chunk().copied().unwrap_or_else(|| {
        let mut window = [b' '; WINDOW];
        window.iter_mut().zip(rest).for_each(|(place, byte)| *place = *byte);
        window
    })
}

/// The number of bytes in front of the first space.
#[inline]
fn characters_before_space(window: [u8; WINDOW]) -> usize {
    const ONES: u64 = u64::from_le_bytes([0x01; WINDOW]);
    const HIGH: u64 = u64::from_le_bytes([0x80; WINDOW]);
    // Each space becomes a zero, and the subtraction sets the high bit of the first zero and of no byte before it.
    let zeros = u64::from_le_bytes(window) ^ u64::from_le_bytes([b' '; WINDOW]);
    let marks = zeros.wrapping_sub(ONES) & !zeros & HIGH;
    marks.trailing_zeros() as usize / 8
}

/// The fault of a text that is not a literal, so the text is not empty.
#[cold]
fn fault(text: &str) -> Fault {
    let mut characters = 0;
    let mut rest = text.as_bytes();
    loop {
        let run = class_run::<Alphabet>(rest);
        let position = text.len() - rest.len() + run;
        characters += run;
        rest = rest.split_at(run).1;
        let reason = match rest.split_first() {
            Some((b' ', after)) if run > 0 => {
                rest = after;
                continue;
            }
            Some((b'=', _)) => return padding_fault(text, position, characters),
            None if run > 0 => Expected::Base64Group,
            // The text is not empty, so it ends with the space that was read last.
            None => Expected::WhiteSpace,
            Some(_) => Expected::Base64Character,
        };
        return Fault { position, reason }.within(text);
    }
}

/// The fault at the first `=` of a text or behind it. There are `characters` before the one at `position`.
///
/// The last character before the padding has two or four bits that belong to no octet, and they are zero (productions 36
/// and 38).
fn padding_fault(text: &str, position: usize, characters: usize) -> Fault {
    let mut end = Scanner::at(text, position);
    let (is_double, may_be_last): (bool, fn(u8) -> bool) = match characters % 4 {
        2 => (true, is_member::<BeforeTwo>),
        3 => (false, is_member::<BeforeOne>),
        _ => return end.fault(Expected::Base64Character),
    };
    let last = text.as_bytes().split_at(position).0.iter().rfind(|byte| **byte != b' ');
    if !last.is_some_and(|last| may_be_last(*last)) {
        return end.fault(Expected::Base64Padding);
    }
    end.eat(b'=');
    if is_double {
        end.eat(b' ');
        if !end.eat(b'=') {
            return end.fault(Expected::Character(b'='));
        }
    }
    end.fault(Expected::End)
}

octets! {
    Base64Binary, check, octets_of, is_canonical, base64::append;
}

read_from_str!(Base64Binary);
debug_as_text!(Base64Binary);

total_cmp! {
    binary::Base64Binary: "/w==", "Cg==";
}

/// Writes the canonical representation, with padding and without spaces. A width and a fill apply, and a precision has no
/// effect.
impl fmt::Display for Base64Binary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_text(self, f, BLOCK / 4 * 3, base64::encode)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        binary::base64::{check, octets_of},
        scan::fault::{Expected, Fault},
    };
    use alloc::format;

    #[test]
    fn a_fault_is_where_no_group_goes_on() {
        let cases = [
            ("A", 1, Expected::Base64Group),
            ("AQI", 3, Expected::Base64Group),
            ("=", 0, Expected::Base64Character),
            ("A=", 1, Expected::Base64Character),
            ("AQID=", 4, Expected::Base64Character),
            (" AQID", 0, Expected::WhiteSpace),
            ("AQID ", 5, Expected::WhiteSpace),
            ("AQ  ID", 3, Expected::Base64Character),
            ("AQ\nID", 2, Expected::Base64Character),
            ("A-I_", 1, Expected::Base64Character),
            ("AQ=", 3, Expected::Character(b'=')),
            ("AQ=D", 3, Expected::Character(b'=')),
            ("AQ=  =", 4, Expected::Character(b'=')),
            ("AR==", 2, Expected::Base64Padding),
            ("AR ==", 3, Expected::Base64Padding),
            ("AQJ=", 3, Expected::Base64Padding),
            ("AQ== ", 4, Expected::WhiteSpace),
            ("AQI=A", 4, Expected::End),
        ];
        for (literal, position, reason) in cases {
            assert_eq!(check(literal), Err(Fault { position, reason }), "{literal:?}");
        }
    }

    #[test]
    fn the_few_spaces_between_lines_are_not_worth_a_second_allocation() {
        // One space stands behind 76 characters, as between the lines of a mail.
        let literal = ["AQID".repeat(19), " ".into()].concat().repeat(100);
        let octets = octets_of(literal.trim_end()).unwrap();
        assert!(octets.capacity() > octets.len(), "{} for {}", octets.capacity(), octets.len());
    }

    #[test]
    fn many_spaces_of_a_literal_take_no_memory_of_its_value() {
        for (group, end) in [
            ("AQID", "AQ=="),
            ("AQID ", "AQ=="),
            ("A Q I D ", "A Q = ="),
            ("AQID ", "AQI="),
            ("AQID ", "AQID"),
        ] {
            let octets = octets_of(&[&group.repeat(5_000), end].concat()).unwrap();
            assert!(octets.capacity() <= octets.len() + 2, "{} for {}", octets.capacity(), octets.len());
        }
    }

    #[test]
    fn the_last_character_before_the_padding_has_zeros_for_the_bits_of_no_octet() {
        let alphabet = ('A'..='Z').chain('a'..='z').chain('0'..='9').chain(['+', '/']);
        for (number, character) in alphabet.enumerate() {
            // Two characters are 12 bits for one octet, and three are 18 bits for two.
            for (literal, is_literal) in [
                (format!("A{character}=="), number % 16 == 0),
                (format!("A {character} = ="), number % 16 == 0),
                (format!("AA{character}="), number % 4 == 0),
                (format!("AA{character} ="), number % 4 == 0),
            ] {
                assert_eq!((check(&literal).is_ok(), octets_of(&literal).is_ok()), (is_literal, is_literal), "{literal:?}");
            }
        }
    }
}
