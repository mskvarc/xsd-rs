//! Any text, and valid literals with a few characters changed, as literals of all 49 datatypes.
//!
//! The readers and the writers take many bytes at once, in another way for each set of vector instructions. A build runs the best
//! way of its CPU. The other ways are covered by building the target with one of them, as in
//! `RUSTFLAGS='--cfg xsd_level="portable"' cargo +nightly-2026-09-25 fuzz run literals`. The values of `xsd_level` are `portable`
//! for every target, and `sse2`, `ssse3` and `avx2` for x86-64.
#![no_main]

#[path = "../../tests/properties/agreement.rs"]
mod agreement;

use agreement::assert_agreement;
use libfuzzer_sys::{
    arbitrary::{Arbitrary, Unstructured},
    fuzz_target,
};
use std::{borrow::Cow, cmp::Ordering, iter::repeat_n};
use xsd_rs::{Context, Datatype, Error, SimpleType, Value, error::ErrorKind};

/// Literals of all kinds and lengths. Nearly all of them are valid for at least one datatype.
const LITERALS: [&str; 78] = [
    "0",
    "7",
    "-128",
    "255",
    "65535",
    "-32768",
    "2147483647",
    "-9223372036854775808",
    "18446744073709551615",
    "+000123456789",
    "340282366920938463463374607431768211455",
    "-99999999999999999999999999999999999999999999",
    ".5",
    "5.",
    "12.50",
    "-1234.99",
    "123456789.987654321",
    "0.0000000000000000001",
    "1.5E3",
    "-1.25e-2",
    "5.6843418860808015E-14",
    "17976931348623157E292",
    "1.17549435E-38",
    "3.0000000000000004E-1",
    "NaN",
    "INF",
    "-INF",
    "true",
    "false",
    "P1Y2M3DT4H5M6.7S",
    "-P14M",
    "PT36H",
    "P2DT12H",
    "PT0S",
    "2002-10-10T12:00:00.123-05:00",
    "2004-02-29T24:00:00Z",
    "-0044-03-15T00:00:00",
    "12002-12-31T23:59:59.999999999+14:00",
    "2002-10-10",
    "2002-10-10+14:00",
    "13:20:00.5Z",
    "24:00:00",
    "2002-10",
    "2002Z",
    "--02-29",
    "---31-14:00",
    "--12",
    "0FB8",
    "0fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb80fb8",
    "SGVsbG8=",
    "SGVs bG8g d29y bGQ=",
    "TG9yZW0gaXBzdW0gZG9sb3Igc2l0IGFtZXQsIGNvbnNlY3RldHVyIGFkaXBpc2NpbmcgZWxpdCwgc2VkIGRvIGVpdXNtb2Q=",
    "http://example.org/a/b?c=d&e=f#g",
    "http://example.org/caf\u{e9} \u{6c34}/%C3%A9",
    "//[2001:db8::1]:8080/",
    "urn:isbn:0451450523",
    "../a%20b",
    "p:name",
    "name",
    "xmlns:a",
    "_a-1.b",
    "\u{e9}lan\u{b7}\u{301}",
    "a-name-that-has-more-characters-than-two-blocks-of-the-widest-vectors-hold-together",
    "-1 .2 :3",
    "one two three four",
    "en",
    "en-GB-x-private1",
    "",
    " ",
    "a b",
    " a  b ",
    "a\tb\r\nc",
    "\u{10ffff}\u{fffd}",
    "a\u{0}b",
    "The quick brown fox jumps over the lazy dog, and it does so again and again.",
    "\u{6c34}\u{706b}\u{6728}\u{91d1}\u{571f}\u{6c34}\u{706b}\u{6728}\u{91d1}\u{571f}\u{6c34}\u{706b}",
    "+",
    "P",
];

/// Characters that end a run or have a meaning of their own in some grammar.
const CHARACTERS: [char; 36] = [
    '0', '1', '5', '9', '/', ':', ';', '+', '-', '.', ',', 'E', 'e', 'T', 'Z', 'P', 'Y', 'M', 'S', 'a', 'f', 'g', 'A', 'F', '=', '%', '#', '[', '_', ' ', '\t',
    '\n', '\u{0}', '\u{7f}', '\u{80}', '\u{e9}',
];

/// The literal with up to four changes that the input chooses.
fn changed(input: &mut Unstructured<'_>, literal: &str) -> String {
    let mut characters = literal.chars().collect::<Vec<_>>();
    for _ in 0..input.int_in_range(0..=4).unwrap_or_default() {
        let place = input.choose_index(characters.len() + 1).unwrap_or_default();
        let new = input.choose(&CHARACTERS).copied().unwrap_or('0');
        let end = characters.len().min(place + 1);
        match input.int_in_range(0..=4).unwrap_or_default() {
            0 => characters.splice(place..end, [new]).for_each(drop),
            1 => characters.insert(place, new),
            2 => characters.splice(place..end, []).for_each(drop),
            // A long run reaches the kernels that take several blocks at once.
            3 => {
                let count = input.int_in_range(0..=140).unwrap_or_default();
                let same = characters.get(place).copied().unwrap_or(new);
                characters.splice(place..place, repeat_n(same, count)).for_each(drop);
            }
            _ => {
                let any = input.arbitrary::<char>().unwrap_or(new);
                characters.splice(place..end, [any]).for_each(drop);
            }
        }
    }
    characters.into_iter().collect()
}

/// Whether an operation that makes a value can fail so for a literal that the check accepts.
fn is_beyond_the_check(error: &Error, literal: &str) -> bool {
    // The reader knows that no name can have the prefix `xmlns`, and the check does not ask.
    let is_reserved = error.kind() == ErrorKind::Undeclared && literal.contains("xmlns:");
    is_reserved || matches!(error.kind(), ErrorKind::Unsupported | ErrorKind::NeedsContext | ErrorKind::NoSingleValue)
}

/// Asserts that the operations on a literal without a context agree, and returns its value if there is one.
fn assert_operations(datatype: Datatype, literal: &str) -> Option<Value> {
    let (checked, read, typed) = (datatype.validate(literal), datatype.parse(literal), datatype.parse_typed(literal));
    let written = datatype.canonicalize(literal);
    assert_eq!(read.as_ref().err(), typed.as_ref().err(), "{literal:?} as {datatype}");
    match (&checked, &read) {
        (Ok(()), Ok(_)) => {}
        (Ok(()), Err(error)) => assert!(is_beyond_the_check(error, literal), "{literal:?} as {datatype} is {error}"),
        (Err(fault), read) => assert_eq!(Some(fault), read.as_ref().err(), "{literal:?} as {datatype}"),
    }
    match (&read, &written) {
        (Ok(_), Ok(_)) => {}
        (Ok(_), Err(error)) => assert_eq!(error.kind(), ErrorKind::NoCanonicalForm, "{literal:?} as {datatype}"),
        // The text of an entity is the same whether a document declares it or not.
        (Err(fault), Ok(_)) => assert_eq!(fault.kind(), ErrorKind::NeedsContext, "{literal:?} as {datatype}"),
        (Err(fault), Err(error)) => {
            // A datatype without canonical representations says so of every literal that is not certainly invalid.
            let is_certain = fault.is_violation() && checked.is_err();
            let has_no_form = !is_certain && error.kind() == ErrorKind::NoCanonicalForm;
            assert!(has_no_form || error == fault, "{literal:?} as {datatype} is {fault} and {error}");
        }
    }
    let (value, typed) = (read.ok()?, typed.ok()?);
    assert!(typed.value().identical(&value), "{literal:?} as {datatype}");
    if let Ok(canonical) = written {
        assert_canonical(datatype, literal, &value, &canonical);
        assert_eq!(typed.to_string(), canonical, "{literal:?} as {datatype}");
        assert_eq!(appended(|text| typed.append_to(text)), canonical, "{literal:?} as {datatype}");
    }
    assert_eq!(appended(|text| value.append_to(text)), value.to_string(), "{literal:?} as {datatype}");
    Some(value)
}

/// Asserts that a canonical text is a literal of the same value and its own canonical text.
fn assert_canonical(datatype: Datatype, literal: &str, value: &Value, canonical: &str) {
    assert_eq!(datatype.validate(canonical), Ok(()), "{literal:?} as {datatype}");
    assert_eq!(datatype.is_canonical(canonical), Ok(true), "{literal:?} as {datatype}");
    assert_eq!(datatype.is_canonical(literal), Ok(literal == canonical), "{literal:?} as {datatype}");
    assert!(
        matches!(datatype.canonicalize(canonical), Ok(Cow::Borrowed(text)) if text == canonical),
        "{literal:?} as {datatype}"
    );
    let same = datatype.parse(canonical);
    assert!(
        same.as_ref().is_ok_and(|same| same.identical(value)),
        "{literal:?} as {datatype} is {canonical:?} and then {same:?}"
    );
    if let Ok(same) = same {
        assert_related(value, &same);
    }
}

/// What a writer appends to a text that ends in the middle of a line.
fn appended(append: impl FnOnce(&mut String)) -> String {
    const BEFORE: &str = "before\u{e9}";
    let mut text = String::from(BEFORE);
    append(&mut text);
    let behind = text.strip_prefix(BEFORE);
    assert!(behind.is_some(), "{text:?}");
    behind.unwrap_or_default().to_owned()
}

/// Asserts that the relations of two values agree with their keys and with each other.
fn assert_related(one: &Value, other: &Value) {
    let (is_equal, order) = (one == other, one.partial_cmp(other));
    let (key, other_key) = (one.equality_key(), other.equality_key());
    assert_eq!(key.is_some() && key == other_key, is_equal, "{one} and {other}");
    assert_eq!(one.identity_key() == other.identity_key(), one.identical(other), "{one} and {other}");
    assert_eq!(order == Some(Ordering::Equal), is_equal, "{one} and {other}");
    assert_eq!(order, other.partial_cmp(one).map(Ordering::reverse), "{one} and {other}");
    assert_eq!(
        (one < other, one > other),
        (order == Some(Ordering::Less), order == Some(Ordering::Greater)),
        "{one} and {other}"
    );
    // Only NaN differs from itself, and a value that holds it has no key for its equality.
    assert!(!one.identical(other) || is_equal == key.is_some(), "{one} and {other}");
}

fuzz_target!(|bytes: &[u8]| {
    let mut input = Unstructured::new(bytes);
    let mut texts = Vec::new();
    for _ in 0..2 {
        let literal = input.choose(&LITERALS).copied().unwrap_or_default();
        texts.push(changed(&mut input, literal));
    }
    texts.push(<&str>::arbitrary_take_rest(input).unwrap_or_default().to_owned());
    let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("name");
    for datatype in Datatype::all() {
        let simple_type = SimpleType::from(datatype);
        let mut values = Vec::new();
        for text in &texts {
            // A literal of the two special datatypes stands for several values.
            if !datatype.is_special() {
                assert_agreement(&simple_type, text, &context);
            }
            values.extend(assert_operations(datatype, text));
        }
        for (index, one) in values.iter().enumerate() {
            for other in values.iter().skip(index + 1) {
                assert_related(one, other);
            }
        }
    }
});
