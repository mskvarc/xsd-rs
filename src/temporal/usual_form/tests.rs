use crate::temporal::{
    TimezoneOffset,
    model::Properties,
    representation::{self, date_time_stamp},
    usual_form::{self, Spelling},
};
use alloc::{format, string::String, vec::Vec};

/// The local date and time that a literal writes, and its offset.
type Fields = (Properties, Option<TimezoneOffset>);

/// What a literal writes, or `None` for a text that is not one.
type Reader = fn(&str) -> Option<Fields>;

/// A datatype with its two readers and its literals without an offset.
struct Type {
    /// The reader of the usual form.
    usual: Reader,
    /// How the usual form says that a literal is written.
    spelling: fn(&str) -> Option<Spelling>,
    /// The scanner, which reads every form.
    scanner: Reader,
    /// Some literals in the usual form.
    literals: &'static [&'static str],
}

/// The datatype whose readers have this name.
macro_rules! named {
    ($name:ident, $($literal:literal)*) => {
        Type {
            usual: |literal| usual_form::$name(literal, |written, offset, _| (written, offset)),
            spelling: |literal| usual_form::$name(literal, |_, _, spelling| spelling),
            scanner: |literal| representation::$name(literal, |written, offset| (written.ok(), offset)).ok().and_then(|(written, offset)| Some((written?, offset))),
            literals: &[$($literal),*],
        }
    };
}

/// Every datatype. That of `dateTimeStamp` reads as `dateTime` does.
const TYPES: [Type; 8] = [
    named!(date_time, "2002-10-10T12:00:59" "2000-02-29T23:59:00.5" "0000-12-31T09:08:07.123" "9999-01-01T00:00:00.123456" "1985-04-12T23:20:50.123456789"),
    named!(time, "12:00:59" "23:59:00.5" "09:08:07.123" "00:00:00.1234567" "23:20:50.12345678" "23:20:50.000000001"),
    named!(date, "2002-10-10" "2000-02-29" "1900-02-28" "0001-12-31"),
    named!(g_year_month, "2002-10" "0000-01" "9999-12"),
    named!(g_year, "2002" "0000" "9999"),
    named!(g_month_day, "--10-10" "--02-29" "--12-31"),
    named!(g_day, "---10" "---01" "---31"),
    named!(g_month, "--10" "--01" "--12"),
];

/// Asserts that the usual form says the same as the scanner, or that it does not know.
fn assert_agrees(Type { usual, spelling, scanner, .. }: &Type, text: &str) {
    if let Some((written, offset)) = usual(text) {
        assert_eq!(scanner(text), Some((written, offset)), "{text:?}");
        let is_canonical = written.is_canonical(text, offset);
        assert_eq!(spelling(text) == Some(Spelling::Canonical), is_canonical, "{text:?}");
    }
}

/// Asserts that a literal has the usual form and that the scanner reads the same.
fn assert_usual(of: &Type, literal: &str) {
    assert!((of.usual)(literal).is_some(), "{literal:?}");
    assert_agrees(of, literal);
}

/// The literals of a datatype without an offset and with one of each kind.
fn literals(of: &Type) -> Vec<String> {
    let offsets = ["", "Z", "+00:00", "-00:00", "+05:30", "-13:59", "+14:00", "-14:00"];
    of.literals
        .iter()
        .flat_map(|literal| offsets.map(|offset| format!("{literal}{offset}")))
        .collect()
}

#[test]
fn the_usual_form_needs_no_scanner() {
    for of in &TYPES {
        for literal in literals(of) {
            assert_usual(of, &literal);
        }
    }
}

#[test]
fn a_text_near_a_literal_is_read_as_the_scanner_reads_it() {
    for of in &TYPES {
        for literal in literals(of) {
            for place in 0..=literal.len() {
                let (before, behind) = literal.split_at(place);
                assert_agrees(of, before);
                assert_agrees(of, behind);
                for character in '\0'..='\u{80}' {
                    assert_agrees(of, &format!("{before}{character}{behind}"));
                    if let Some(rest) = behind.get(1..) {
                        assert_agrees(of, &format!("{before}{rest}"));
                        assert_agrees(of, &format!("{before}{character}{rest}"));
                    }
                }
            }
        }
    }
}

#[test]
fn two_digits_have_the_range_of_their_field() {
    // A number in place of each other pair of digits.
    for of in &TYPES {
        for literal in literals(of) {
            for place in 0..literal.len() - 1 {
                let (before, rest) = literal.split_at(place);
                let (pair, behind) = rest.split_at(2);
                for number in (0..100).filter(|_| pair.bytes().all(|byte| byte.is_ascii_digit())) {
                    assert_agrees(of, &format!("{before}{number:02}{behind}"));
                }
            }
        }
    }
}

#[test]
fn every_day_of_the_calendar_is_read() {
    let [date_time, _, date, ..] = &TYPES;
    for year in [0, 1, 4, 100, 400, 1900, 1999, 2000, 2001, 2004, 2100, 9999] {
        for month in 0..14 {
            for day in 0..33 {
                let text = format!("{year:04}-{month:02}-{day:02}");
                assert_eq!((date.usual)(&text), (date.scanner)(&text), "{text}");
                let text = format!("{text}T24:00:00");
                assert_eq!((date_time.usual)(&text), None, "{text}");
                let text = text.replace("24", "17");
                assert_eq!((date_time.usual)(&text), (date_time.scanner)(&text), "{text}");
            }
        }
    }
}

#[test]
fn every_offset_is_read() {
    for of in &TYPES {
        let [literal, ..] = of.literals else { continue };
        for (sign, hour, minute) in ['+', '-']
            .into_iter()
            .flat_map(|sign| (0..16).flat_map(move |hour| (0..61).map(move |minute| (sign, hour, minute))))
        {
            let text = format!("{literal}{sign}{hour:02}:{minute:02}");
            assert_eq!((of.usual)(&text), (of.scanner)(&text), "{text}");
        }
    }
}

#[test]
fn a_fraction_has_one_to_nine_digits() {
    let [date_time, time, ..] = &TYPES;
    for digits in ["987654321", "000000001", "100000000", "909090909"] {
        for places in 1..=9 {
            for offset in ["", "Z", "+01:00"] {
                let text = format!("12:34:56.{}{offset}", digits.split_at(places).0);
                assert_usual(time, &text);
                assert_usual(date_time, &format!("2002-10-10T{text}"));
            }
        }
    }
    for text in ["12:34:56.", "12:34:56.Z", "12:34:56.+01:00", "12:34:56.0000000000", "12:34:56.1234567890Z"] {
        assert_eq!((time.usual)(text), None, "{text}");
    }
}

#[test]
fn the_rarer_forms_are_left_to_the_scanner() {
    let [date_time, ..] = &TYPES;
    for text in [
        "12002-10-10T12:00:00",
        "-2002-10-10T12:00:00",
        "2002-10-10T24:00:00",
        "2002-10-10T12:00:00.0000000000",
    ] {
        assert_eq!((date_time.usual)(text), None, "{text}");
        assert!((date_time.scanner)(text).is_some(), "{text}");
    }
}

#[test]
fn a_date_time_stamp_is_a_date_time_with_an_offset() {
    let read = |literal: &str| usual_form::date_time_stamp(literal, |written, offset, _| (written, offset));
    assert_eq!(read("2002-10-10T12:00:00"), None);
    for literal in ["2002-10-10T12:00:00Z", "2002-10-10T12:00:00.5-05:00"] {
        let scanned: Result<(Result<Properties, _>, TimezoneOffset), _> = date_time_stamp(literal, |written, offset| (written, offset));
        assert_eq!(read(literal).map(|(written, offset)| Ok((Ok(written), offset))), Some(scanned), "{literal}");
    }
}
