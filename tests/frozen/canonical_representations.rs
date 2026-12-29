//! The text of every value (XSD 1.1 Part 2 section 2.3.1 and appendix E).

use serde_json::Number;
use std::borrow::Cow;
use xsd_rs::{
    Context,
    Datatype,
    List,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    error::ErrorKind,
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// A datatype with literals and the canonical representation of the value of each.
type Row = (Datatype, &'static [(&'static str, &'static str)]);

/// The literals of every datatype that has canonical representations.
const CANONICAL: &[Row] = &[
    (Datatype::String, &[("", ""), (" a\t b ", " a\t b "), ("e\u{301}", "e\u{301}")]),
    (Datatype::Boolean, &[("true", "true"), ("1", "true"), ("false", "false"), ("0", "false")]),
    (
        Datatype::Decimal,
        &[
            ("+007.50", "7.5"),
            ("100", "100"),
            ("5.", "5"),
            (".5", "0.5"),
            ("1.0", "1"),
            ("-0", "0"),
            ("-0.10", "-0.1"),
            ("0340282366920938463463374607431768211456.10", "340282366920938463463374607431768211456.1"),
        ],
    ),
    (
        Datatype::Float,
        &[
            ("1", "1.0E0"),
            ("100", "1.0E2"),
            ("0.1", "1.0E-1"),
            ("1234.5", "1.2345E3"),
            ("0", "0.0E0"),
            ("-0", "-0.0E0"),
            ("16777217", "1.6777216E7"),
            ("154742504910672534362390528", "1.54742505E26"),
            ("1E-45", "1.0E-45"),
            ("1E39", "INF"),
            ("+INF", "INF"),
            ("-INF", "-INF"),
            ("NaN", "NaN"),
        ],
    ),
    (
        Datatype::Double,
        &[
            ("1", "1.0E0"),
            ("-1234.50", "-1.2345E3"),
            ("0.1", "1.0E-1"),
            ("0.30000000000000004", "3.0000000000000004E-1"),
            ("0", "0.0E0"),
            ("-1E-400", "-0.0E0"),
            ("5.6843418860808015E-14", "5.6843418860808015E-14"),
            ("4.9E-324", "5.0E-324"),
            ("17976931348623157E292", "1.7976931348623157E308"),
            ("1E400", "INF"),
            ("+INF", "INF"),
            ("-INF", "-INF"),
            ("NaN", "NaN"),
        ],
    ),
    (
        Datatype::Duration,
        &[
            ("P1Y2M3DT4H5M6.70S", "P1Y2M3DT4H5M6.7S"),
            ("P14M", "P1Y2M"),
            ("P12M", "P1Y"),
            ("PT36H", "P1DT12H"),
            ("PT90M", "PT1H30M"),
            ("PT3661.1S", "PT1H1M1.1S"),
            ("-P1DT24H", "-P2D"),
            ("P12MT60S", "P1YT1M"),
            ("PT0.50S", "PT0.5S"),
            ("P0Y", "PT0S"),
            ("-PT0S", "PT0S"),
        ],
    ),
    (
        Datatype::YearMonthDuration,
        &[("P24M", "P2Y"), ("-P13M", "-P1Y1M"), ("P0Y", "P0M"), ("-P0M", "P0M")],
    ),
    (Datatype::DayTimeDuration, &[("PT24H", "P1D"), ("-PT61.0S", "-PT1M1S"), ("P0D", "PT0S")]),
    (
        Datatype::DateTime,
        &[
            ("2002-10-10T12:00:00", "2002-10-10T12:00:00"),
            ("2002-10-10T12:00:00.500", "2002-10-10T12:00:00.5"),
            ("2002-10-10T12:00:00+00:00", "2002-10-10T12:00:00Z"),
            ("2002-10-10T12:00:00-00:00", "2002-10-10T12:00:00Z"),
            ("2002-10-10T12:00:00+05:30", "2002-10-10T12:00:00+05:30"),
            ("1999-12-31T24:00:00", "2000-01-01T00:00:00"),
            ("-0001-12-31T24:00:00Z", "0000-01-01T00:00:00Z"),
            ("-0000-01-01T00:00:00", "0000-01-01T00:00:00"),
            ("-0044-03-15T00:00:00", "-0044-03-15T00:00:00"),
            ("9999-12-31T24:00:00", "10000-01-01T00:00:00"),
        ],
    ),
    (
        Datatype::DateTimeStamp,
        &[
            ("1999-12-31T24:00:00-00:00", "2000-01-01T00:00:00Z"),
            ("2002-10-10T12:00:00-14:00", "2002-10-10T12:00:00-14:00"),
        ],
    ),
    (
        Datatype::Time,
        &[
            ("24:00:00", "00:00:00"),
            ("12:00:00.10+00:00", "12:00:00.1Z"),
            ("23:59:59.999999999", "23:59:59.999999999"),
        ],
    ),
    (Datatype::Date, &[("2002-10-10-00:00", "2002-10-10Z"), ("2002-10-10+13:00", "2002-10-10+13:00")]),
    (Datatype::GYearMonth, &[("2002-10+00:00", "2002-10Z"), ("-0044-03", "-0044-03")]),
    (Datatype::GYear, &[("-0000", "0000"), ("12345", "12345"), ("2002-05:00", "2002-05:00")]),
    (Datatype::GMonthDay, &[("--02-29", "--02-29"), ("--12-31-00:00", "--12-31Z")]),
    (Datatype::GDay, &[("---31", "---31"), ("---01+00:00", "---01Z")]),
    (Datatype::GMonth, &[("--02", "--02"), ("--12+00:00", "--12Z")]),
    (Datatype::HexBinary, &[("", ""), ("0fb7", "0FB7")]),
    (
        Datatype::Base64Binary,
        &[("", ""), ("A Q I D", "AQID"), ("AQ= =", "AQ=="), ("AQID AQI =", "AQIDAQI=")],
    ),
    (Datatype::AnyUri, &[("HTTP://example.org/%7e a", "HTTP://example.org/%7e a")]),
    (Datatype::NormalizedString, &[(" a  b ", " a  b ")]),
    (Datatype::Token, &[("a b", "a b")]),
    (Datatype::Language, &[("EN-us", "EN-us")]),
    (Datatype::NmToken, &[("-1", "-1")]),
    (Datatype::NmTokens, &[("b a", "b a")]),
    (Datatype::Name, &[(":a", ":a")]),
    (Datatype::NcName, &[("a", "a")]),
    (Datatype::Id, &[("a", "a")]),
    (Datatype::IdRef, &[("a", "a")]),
    (Datatype::IdRefs, &[("b a", "b a")]),
    (Datatype::Entity, &[("a", "a")]),
    (Datatype::Entities, &[("b a", "b a")]),
    (Datatype::Integer, &[("+007", "7"), ("-0", "0"), ("-00100", "-100")]),
    (Datatype::NonPositiveInteger, &[("+0", "0"), ("-07", "-7")]),
    (Datatype::NegativeInteger, &[("-07", "-7")]),
    (Datatype::Long, &[("+07", "7")]),
    (Datatype::Int, &[("+07", "7")]),
    (Datatype::Short, &[("+07", "7")]),
    (Datatype::Byte, &[("-0128", "-128")]),
    (Datatype::NonNegativeInteger, &[("-0", "0"), ("+07", "7")]),
    (Datatype::UnsignedLong, &[("+07", "7")]),
    (Datatype::UnsignedInt, &[("+07", "7")]),
    (Datatype::UnsignedShort, &[("+07", "7")]),
    (Datatype::UnsignedByte, &[("-0", "0"), ("+07", "7")]),
    (Datatype::PositiveInteger, &[("+07", "7")]),
];

#[test]
fn every_value_has_its_canonical_text() {
    let context = Context::new().unparsed_entity("a").unparsed_entity("b");
    for (datatype, literals) in CANONICAL {
        for (literal, canonical) in *literals {
            assert_eq!(datatype.canonicalize(literal).as_deref(), Ok(*canonical), "{literal:?} as {datatype}");
            let typed = datatype.parse_typed_in(literal, &context).unwrap();
            assert_eq!(typed.to_string(), *canonical, "{literal:?} as {datatype}");
            assert_eq!(datatype.canonical_text(typed.value()).as_deref(), Ok(*canonical), "{literal:?} as {datatype}");
            let again = datatype.parse_in(canonical, &context).unwrap();
            assert!(again.identical(typed.value()), "{canonical:?} as {datatype}");
        }
    }
    let tested = CANONICAL.iter().map(|(datatype, _)| *datatype).collect::<Vec<_>>();
    let missing = Datatype::all().into_iter().filter(|datatype| !tested.contains(datatype));
    assert_eq!(
        missing.collect::<Vec<_>>(),
        [Datatype::AnySimpleType, Datatype::AnyAtomicType, Datatype::QName, Datatype::Notation]
    );
}

/// Asserts that a value appends what it is written as, behind the text that is there already.
fn assert_appended<T: XsdType>(value: &T) {
    let mut text = String::from("|");
    value.append_to(&mut text);
    assert_eq!(text, format!("|{value}"), "{}", T::DATATYPE);
}

/// Asserts it for a type and each of these literals of its datatype.
fn assert_literals_appended<T: XsdType>(literals: &[&str], context: &Context<'_>) {
    for literal in literals {
        assert_appended(&xsd_rs::parse_in::<T>(literal, context).unwrap());
    }
}

#[test]
fn append_to_appends_what_to_string_returns() {
    let context = Context::new().unparsed_entity("a").unparsed_entity("b");
    for (datatype, literals) in CANONICAL {
        let mut row = String::new();
        let mut expected = String::new();
        for (literal, _) in *literals {
            let typed = datatype.parse_typed_in(literal, &context).unwrap();
            typed.append_to(&mut row);
            typed.value().append_to(&mut row);
            expected.extend([typed.to_string(), typed.value().to_string()]);
        }
        assert_eq!(row, expected, "{datatype}");
        let literals = literals.iter().map(|(literal, _)| *literal).collect::<Vec<_>>();
        /// Has the Rust type of each datatype that has canonical representations.
        macro_rules! of_type {
            ($($name:ident $type:ty;)*) => {
                match datatype {
                    $(Datatype::$name => assert_literals_appended::<$type>(&literals, &context),)*
                    other => panic!("{other} has no type here"),
                }
            };
        }
        of_type! {
            String XmlString; Boolean bool; Decimal Decimal; Float Float; Double Double; Duration Duration; DateTime DateTime;
            Time Time; Date Date; GYearMonth GYearMonth; GYear GYear; GMonthDay GMonthDay; GDay GDay; GMonth GMonth;
            HexBinary HexBinary; Base64Binary Base64Binary; AnyUri AnyUri; NormalizedString NormalizedString; Token Token;
            Language Language; NmToken NmToken; NmTokens NmTokens; Name Name; NcName NcName; Id Id; IdRef IdRef; IdRefs IdRefs;
            Entity Entity; Entities Entities; Integer Integer; NonPositiveInteger NonPositiveInteger;
            NegativeInteger NegativeInteger; Long i64; Int i32; Short i16; Byte i8; NonNegativeInteger NonNegativeInteger;
            UnsignedLong u64; UnsignedInt u32; UnsignedShort u16; UnsignedByte u8; PositiveInteger PositiveInteger;
            YearMonthDuration YearMonthDuration; DayTimeDuration DayTimeDuration; DateTimeStamp DateTimeStamp;
        }
    }
    let name = QName::new("http://example.org/", "a").unwrap();
    assert_appended(&name);
    let items = [Value::from(name), Value::from(Double::new(1.0)), Value::from(true)];
    let list = Value::from(items.into_iter().collect::<List>());
    let mut text = String::new();
    list.append_to(&mut text);
    assert_eq!(text, "{http://example.org/}a 1.0E0 true");
}

#[test]
fn canonicalize_lends_a_literal_that_is_canonical() {
    for (datatype, literals) in CANONICAL {
        for (_, canonical) in *literals {
            assert!(matches!(datatype.canonicalize(canonical), Ok(Cow::Borrowed(_))), "{canonical:?} as {datatype}");
        }
    }
}

#[test]
fn four_datatypes_have_no_canonical_representation() {
    for datatype in [Datatype::AnySimpleType, Datatype::AnyAtomicType, Datatype::QName] {
        let kind = datatype.canonicalize("a").map_err(|error| error.kind());
        assert_eq!(kind, Err(ErrorKind::NoCanonicalForm), "{datatype}");
    }
    assert!(Datatype::Notation.canonicalize("a").is_err());
    let name = Value::from(QName::new("http://example.org/", "a").unwrap());
    assert_eq!(
        Datatype::QName.canonical_text(&name).map_err(|error| error.kind()),
        Err(ErrorKind::NoCanonicalForm)
    );
}

#[test]
fn a_qualified_name_is_written_with_its_namespace_in_braces() {
    let name = QName::new("http://example.org/", "a").unwrap();
    assert_eq!(name.to_string(), "{http://example.org/}a");
    assert_eq!(Value::from(name).to_string(), "{http://example.org/}a");
    assert_eq!(QName::new("", "a").map(|name| name.to_string()).as_deref(), Ok("a"));
}

#[test]
fn a_value_is_written_under_its_primitive_datatype_and_a_typed_value_under_its_own() {
    let zero = Datatype::YearMonthDuration.parse_typed("P0M").unwrap();
    assert_eq!((zero.to_string(), zero.value().to_string()), (String::from("P0M"), String::from("PT0S")));
    let items = [Value::from(Decimal::from(1)), Value::from(Double::new(1.0)), Value::from(true)];
    assert_eq!(Value::from(items.into_iter().collect::<List>()).to_string(), "1 1.0E0 true");
}

#[test]
fn a_finite_number_is_written_as_a_json_number() {
    for (datatype, literals) in CANONICAL.iter().filter(|(datatype, _)| datatype.numeric() == Some(true)) {
        for (literal, _) in *literals {
            let canonical = datatype.canonicalize(literal).unwrap();
            let is_finite = !["INF", "-INF", "NaN"].contains(&&*canonical);
            assert_eq!(serde_json::from_str::<Number>(&canonical).is_ok(), is_finite, "{canonical:?} as {datatype}");
        }
    }
}

#[test]
fn a_precision_cuts_no_text_but_that_of_a_text_type() {
    let decimal: Decimal = xsd_rs::parse("12.345").unwrap();
    let integer: Integer = xsd_rs::parse("12345").unwrap();
    let date: Date = xsd_rs::parse("2002-10-10Z").unwrap();
    let duration: Duration = xsd_rs::parse("P1DT12H").unwrap();
    let hex: HexBinary = xsd_rs::parse("0FB7").unwrap();
    let base64: Base64Binary = xsd_rs::parse("AQID").unwrap();
    let list: NmTokens = xsd_rs::parse("abc def").unwrap();
    let name = QName::new("http://example.org/", "abc").unwrap();
    assert_eq!(
        (format!("{decimal:.1}"), format!("{integer:.1}")),
        (String::from("12.345"), String::from("12345"))
    );
    assert_eq!(format!("{:.1}", Double::new(1.25)), "1.25E0");
    assert_eq!(
        (format!("{date:.4}"), format!("{duration:.2}")),
        (String::from("2002-10-10Z"), String::from("P1DT12H"))
    );
    assert_eq!(format!("{:.1}", TimezoneOffset::UTC), "Z");
    assert_eq!((format!("{hex:.2}"), format!("{base64:.2}")), (String::from("0FB7"), String::from("AQID")));
    assert_eq!(
        (format!("{list:.2}"), format!("{name:.2}")),
        (String::from("abc def"), String::from("{http://example.org/}abc"))
    );
    assert_eq!(format!("{:.4}", Value::from(date)), "2002-10-10Z");

    let text: Token = xsd_rs::parse("abc").unwrap();
    assert_eq!(
        (format!("{text:.2}"), format!("{:.2}", Value::from(text))),
        (String::from("ab"), String::from("ab"))
    );
}

#[test]
fn a_width_and_a_fill_pad_the_whole_text() {
    let decimal: Decimal = xsd_rs::parse("1.50").unwrap();
    let date: Date = xsd_rs::parse("2002-10-10").unwrap();
    let list: NmTokens = xsd_rs::parse("a b").unwrap();
    assert_eq!(format!("{decimal:>5}|{decimal:*<5}|{date:>12}|{list:^5}"), "  1.5|1.5**|  2002-10-10| a b ");
}

#[test]
fn is_canonical_agrees_with_canonicalize() {
    for (datatype, literals) in CANONICAL {
        for (literal, canonical) in *literals {
            assert_eq!(datatype.is_canonical(canonical), Ok(true), "{canonical:?} as {datatype}");
            assert_eq!(datatype.is_canonical(literal), Ok(literal == canonical), "{literal:?} as {datatype}");
        }
    }
    for (datatype, text) in [(Datatype::Decimal, "1e3"), (Datatype::QName, "a"), (Datatype::AnySimpleType, "a")] {
        assert_eq!(datatype.is_canonical(text).err(), datatype.canonicalize(text).err(), "{text:?} as {datatype}");
        assert!(datatype.is_canonical(text).is_err(), "{text:?} as {datatype}");
    }
}
