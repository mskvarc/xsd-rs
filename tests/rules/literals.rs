//! The literals that keep their spelling, and how one is read.

use std::{collections::HashMap, str::FromStr};
use xsd_rs::{
    Context,
    Datatype,
    TypedValue,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    error::{ErrorKind, Rejected},
    literal::{Lexical, LexicalBuf},
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The place of the first byte that a literal of `T` does not go on with, or `None` for a literal.
///
/// The check of the literal comes before any question to the context, so reading it reports the same error.
pub(crate) fn fault<T: XsdType>(text: &str) -> Option<usize> {
    let error = Lexical::<T>::new(text).err()?;
    assert_eq!(
        (error.kind(), error.simple_type().nearest_built_in()),
        (ErrorKind::Lexical, T::DATATYPE),
        "{text:?}"
    );
    assert_eq!(xsd_rs::parse::<T>(text).unwrap_err(), error);
    error.position()
}

/// The same for a type whose texts are their own literals. A conversion refuses a text at the same place, as a value.
pub(crate) fn fault_of_text<T: XsdType + TryFrom<String, Error = Rejected>>(text: &str) -> Option<usize> {
    let place = fault::<T>(text);
    let value = T::try_from(text.to_owned()).err().map(|rejected| {
        assert_eq!(rejected.input(), text);
        let error = rejected.error();
        (error.kind(), error.position(), error.simple_type().nearest_built_in())
    });
    assert_eq!(value, place.map(|_| (ErrorKind::ValueSpace, place, T::DATATYPE)), "{text:?}");
    place
}

#[test]
fn gen_2_a_literal_is_compared_as_its_text() {
    let literal = |text| Lexical::<Decimal>::new(text).unwrap();
    assert_ne!(literal("1.0"), literal("1"));
    assert_eq!(literal("1.0"), literal("1.0"));
    let owned = ["2", "10", "1.0", "1"].map(|text| LexicalBuf::<Decimal>::new(text.to_owned()).unwrap());
    let map = owned.iter().cloned().zip(0..).collect::<HashMap<_, _>>();
    assert_eq!(map.len(), 4);
    assert_eq!((map.get("1.0"), map.get("1.00"), map.get("10")), (Some(&2), None, Some(&1)));
}

/// Asserts that `FromStr` gives what `parse` gives.
fn assert_same_reading<T: XsdType + FromStr<Err = xsd_rs::Error>>(literals: &[&str]) {
    for literal in literals {
        assert_eq!(literal.parse::<T>(), xsd_rs::parse::<T>(literal), "{literal:?} as {}", T::DATATYPE);
    }
}

#[test]
fn gen_6_a_text_is_read_in_one_way() {
    assert_same_reading::<NcName>(&["colour", "ex:colour", ""]);
    assert_same_reading::<Id>(&["a1", "1a"]);
    assert_same_reading::<AnyUri>(&["../a b", "\u{0}"]);
    assert_same_reading::<NmTokens>(&["10-inch 12-inch", "a  b"]);
    assert_same_reading::<Token>(&["a  b"]);
    assert_same_reading::<HexBinary>(&["0"]);
}

/// Asserts that each value appends the text that `to_string` returns, as its Rust type, as a `Value` and as a `TypedValue`.
fn assert_appended<T: XsdType>(literals: &[&str]) {
    let mut text = String::new();
    let mut expected = String::new();
    for literal in literals {
        let value = xsd_rs::parse::<T>(literal).unwrap();
        expected += &value.to_string().repeat(3);
        value.append_to(&mut text);
        Into::<Value>::into(value.clone()).append_to(&mut text);
        Into::<TypedValue>::into(value).append_to(&mut text);
        assert_eq!(text, expected, "{literal:?} as {}", T::DATATYPE);
    }
}

#[test]
fn gen_7_a_value_appends_the_text_that_to_string_returns() {
    // Numbers on both sides of each count of digits that is written in another way.
    let powers = (0..45).map(|count| format!("1{}", "0".repeat(count))).collect::<Vec<_>>();
    let nines = (1..45).map(|count| "9".repeat(count)).collect::<Vec<_>>();
    let magnitudes = powers.iter().chain(&nines).map(String::as_str).collect::<Vec<_>>();
    let negatives = magnitudes.iter().map(|digits| format!("-{digits}")).collect::<Vec<_>>();
    let negatives = negatives.iter().map(String::as_str).collect::<Vec<_>>();
    assert_appended::<NonNegativeInteger>(&magnitudes);
    assert_appended::<NegativeInteger>(&negatives);
    for places in 1..45 {
        let split = |digits: &&str| format!("{}.{digits:0>places$}", digits.len());
        let decimals = magnitudes.iter().filter(|digits| digits.len() <= places).map(split).collect::<Vec<_>>();
        assert_appended::<Decimal>(&decimals.iter().map(String::as_str).collect::<Vec<_>>());
    }
    let doubles = [
        "0",
        "-0",
        "1",
        "-1.5",
        "1024",
        "0.1",
        "123456.789",
        "4503599627370497.5",
        "1E23",
        "5E-324",
        "1.7976931348623157E308",
        "INF",
        "NaN",
    ];
    assert_appended::<Double>(&doubles);
    assert_appended::<Float>(&doubles);
    assert_appended::<i64>(&["0", "-1", "-99999999999999", "100000000000000", "9223372036854775807", "-9223372036854775808"]);
    assert_appended::<u64>(&["18446744073709551615", "99999999999999"]);
    assert_appended::<i8>(&["-128", "127"]);
    assert_appended::<YearMonthDuration>(&["P1Y2M"]);
    assert_appended::<NmTokens>(&["a b c"]);
}

#[test]
fn a_refused_text_keeps_the_place_of_the_fault() {
    let error = Token::try_from("New  York").unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, Some(4)));
    let rejected = NcName::try_from("ex:colour".to_owned()).unwrap_err();
    assert_eq!((rejected.error().position(), rejected.input()), (Some(2), "ex:colour"));
}

/// Texts that are literals of some datatypes and not of others, some with a value beyond a limit of the crate.
const TEXTS: [&str; 40] = [
    "",
    " ",
    " a",
    "a",
    "a b",
    "a:b",
    "1a",
    "\0",
    "true",
    "0",
    "-0",
    "+1",
    "128",
    "-129",
    "1.5",
    "1e3",
    "NaN",
    "INF",
    "0F",
    "0f0",
    "AQID",
    "A QID",
    "P1Y",
    "PT1S",
    "P1",
    "P18446744073709551616M",
    "2002",
    "2147483648",
    "2002-10",
    "2002-10-10",
    "2002-02-30",
    "2147483648-10-10",
    "2002-10-10T12:00:00",
    "2002-10-10T12:00:00Z",
    "12:00:00",
    "12:00:00.0123456789",
    "--10-10",
    "--10",
    "---10",
    "9999999999999999999999",
];

/// Asserts for each type that a literal is what its datatype validates, and that the value of a literal is missing only for
/// one of three reasons. Returns the datatypes.
macro_rules! assert_literals {
    ($($type:ty),* $(,)?) => {
        [$({
            for text in TEXTS {
                let literal = Lexical::<$type>::new(text);
                assert_eq!(literal.as_ref().err(), <$type>::DATATYPE.validate(text).as_ref().err(), "{text:?} as {}", <$type>::DATATYPE);
                let Ok(literal) = literal else { continue };
                assert_eq!(literal.as_str(), text);
                if let Err(error) = literal.to_value() {
                    assert!(matches!(error.kind(), ErrorKind::Unsupported | ErrorKind::NeedsContext), "{text:?} is {error}");
                }
                if let Err(error) = literal.to_value_in(&Context::new()) {
                    assert!(matches!(error.kind(), ErrorKind::Unsupported | ErrorKind::Undeclared), "{text:?} is {error}");
                }
            }
            <$type>::DATATYPE
        }),*]
    };
}

#[test]
fn gen_1_a_literal_is_what_the_datatype_validates() {
    let datatypes = assert_literals![
        XmlString,
        bool,
        Decimal,
        Float,
        Double,
        Duration,
        DateTime,
        Time,
        Date,
        GYearMonth,
        GYear,
        GMonthDay,
        GDay,
        GMonth,
        HexBinary,
        Base64Binary,
        AnyUri,
        QName,
        Notation,
        NormalizedString,
        Token,
        Language,
        NmToken,
        NmTokens,
        Name,
        NcName,
        Id,
        IdRef,
        IdRefs,
        Entity,
        Entities,
        Integer,
        NonPositiveInteger,
        NegativeInteger,
        i64,
        i32,
        i16,
        i8,
        NonNegativeInteger,
        u64,
        u32,
        u16,
        u8,
        PositiveInteger,
        YearMonthDuration,
        DayTimeDuration,
        DateTimeStamp,
    ];
    assert!(datatypes.into_iter().eq(Datatype::all().into_iter().filter(|datatype| !datatype.is_special())));
}

#[test]
fn gen_3_a_literal_has_a_value_or_one_of_three_reasons_for_none() {
    let kind = |result: Result<(), xsd_rs::Error>| result.map_err(|error| error.kind());
    let year = Lexical::<Date>::new("2147483648-10-10").unwrap();
    assert_eq!(kind(year.to_value().map(|_| ())), Err(ErrorKind::Unsupported));
    let name = Lexical::<QName>::new("p:a").unwrap();
    assert_eq!(kind(name.to_value().map(|_| ())), Err(ErrorKind::NeedsContext));
    assert_eq!(kind(name.to_value_in(&Context::new()).map(|_| ())), Err(ErrorKind::Undeclared));
    let owned = name.into_owned();
    assert_eq!(kind(owned.to_value().map(|_| ())), Err(ErrorKind::NeedsContext));
    assert_eq!(kind(owned.to_value_in(&Context::new()).map(|_| ())), Err(ErrorKind::Undeclared));
    assert_eq!(kind(Lexical::<Token>::new("a").unwrap().to_value().map(|_| ())), Ok(()));
}

#[test]
fn gen_1_a_kept_literal_gives_its_text_away() {
    let literal = LexicalBuf::<Decimal>::new(String::from("+01.50")).unwrap();
    assert_eq!(String::from(literal), "+01.50");
}
