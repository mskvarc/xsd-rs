//! Which literals each datatype accepts (XSD 1.1 Part 2 sections 3.3, 3.4 and G, and the productions that they name).

use xsd_rs::{
    Datatype,
    error::ErrorKind,
    literal::{Lexical, LexicalBuf},
    numeric::Integer,
    temporal::{Date, TimezoneOffset},
    text::Token,
};

/// A datatype with literals of its lexical space and with texts outside it.
type Row = (Datatype, &'static [&'static str], &'static [&'static str]);

/// The literals of every datatype but `xs:NOTATION`, which validates none.
const LITERALS: &[Row] = &[
    (Datatype::AnySimpleType, &["", " a\t\n", "1", "\u{e9}"], &["\0", "a\u{b}", "\u{ffff}"]),
    (Datatype::AnyAtomicType, &["", " a\t\n", "1", "\u{e9}"], &["\0", "a\u{b}", "\u{ffff}"]),
    (
        Datatype::String,
        &["", " a  b ", "\t\n\r", "\u{7f}", "\u{d7ff}", "\u{e000}", "\u{fffd}", "\u{10ffff}"],
        &["\0", "a\u{8}", "\u{b}", "\u{c}", "\u{1f}", "\u{fffe}", "\u{ffff}"],
    ),
    (Datatype::Boolean, &["true", "false", "1", "0"], &["", "TRUE", "True", "yes", "01", " 1", "1 "]),
    (
        Datatype::Decimal,
        &[
            "0",
            "-0",
            "+1",
            "1.",
            ".5",
            "-1.50",
            "0001",
            "+.0",
            "123456789012345678901234567890123456789012345.6",
        ],
        &[
            "", "+", "-", ".", "-.", "1e3", "1E3", "INF", "NaN", "1,000", "\u{661}", "1 ", "--1", "1.2.3", "0x1",
        ],
    ),
    (
        Datatype::Float,
        &["1", "-1.5E3", "1.e2", ".5E-2", "INF", "+INF", "-INF", "NaN", "1E400", "1e-400", "+0", "1E+007"],
        &[
            "", "inf", "Infinity", "nan", "+NaN", "-NaN", "1E", "E1", "1e1.5", ".", "1E 2", "1e+", "++INF", "0x1p3",
        ],
    ),
    (
        Datatype::Double,
        &["1", "-1.5E3", "1.e2", ".5E-2", "INF", "+INF", "-INF", "NaN", "1E400", "1e-400", "+0", "1E+007"],
        &[
            "", "inf", "Infinity", "nan", "+NaN", "-NaN", "1E", "E1", "1e1.5", ".", "1E 2", "1e+", "++INF", "0x1p3",
        ],
    ),
    (
        Datatype::Duration,
        &[
            "P1Y2M3DT4H5M6.7S",
            "-P1D",
            "PT0S",
            "P0Y",
            "PT36H",
            "P13M",
            "P00001Y",
            "PT1.50S",
            "P1Y3D",
            "P99999999999999999999Y",
        ],
        &[
            "", "P", "PT", "-P", "P1YT", "1Y", "P1S", "P1W", "PT.5S", "PT1.S", "P-1Y", "P1.5Y", "+P1D", "P1M1Y", "p1y", "PT1H1H", "PT1M1H",
        ],
    ),
    (
        Datatype::YearMonthDuration,
        &["P1Y", "P0M", "-P1Y13M"],
        &["", "P", "P1D", "PT0S", "P1YT1H", "P1Y1D"],
    ),
    (
        Datatype::DayTimeDuration,
        &["P1D", "PT0S", "-P1DT25H", "PT0.5S"],
        &["", "P", "P1M", "P0Y", "P1Y1D", "P1DT"],
    ),
    (
        Datatype::DateTime,
        &[
            "2002-10-10T12:00:00",
            "2002-10-10T12:00:00.5-05:00",
            "0000-01-01T00:00:00Z",
            "-0001-12-31T23:59:59+14:00",
            "-0000-01-01T00:00:00-14:00",
            "12345-10-10T12:00:00+13:59",
            "1999-12-31T24:00:00",
            "1999-12-31T24:00:00.000Z",
            "2000-02-29T00:00:00-00:00",
            "2002-10-10T12:00:00.0123456789",
            "99999999999-01-01T00:00:00",
        ],
        &[
            "",
            "2002-10-10",
            "2002-10-10 12:00:00",
            "2002-10-10t12:00:00",
            "2002-10-10T12:00:00z",
            "+2002-10-10T12:00:00",
            "02002-10-10T12:00:00",
            "202-10-10T12:00:00",
            "2001-02-29T00:00:00",
            "1900-02-29T00:00:00",
            "1999-02-29T24:00:00",
            "2002-10-10T24:00:01",
            "2002-10-10T24:01:00",
            "2002-10-10T24:00:00.1",
            "2002-10-10T12:00:60",
            "2002-10-10T12:60:00",
            "2002-10-10T25:00:00",
            "2002-10-10T12:00",
            "2002-10-10T12:00:00.",
            "2002-10-10T12:00:00+14:01",
            "2002-10-10T12:00:00+15:00",
            "2002-10-10T12:00:00+0100",
            "2002-10-10T12:00:00+01",
        ],
    ),
    (
        Datatype::DateTimeStamp,
        &["2002-10-10T12:00:00Z", "2002-10-10T24:00:00-05:00"],
        &["2002-10-10T12:00:00", "2002-10-10Z", "2002-10-10T12:00:00+14:01"],
    ),
    (
        Datatype::Time,
        &["12:00:00", "24:00:00", "24:00:00.0Z", "00:00:00-14:00", "23:59:59.999"],
        &["", "12:00", "24:00:01", "1:00:00", "12:00:60", "12:00:00.", "12:00:00+14:01", "T12:00:00"],
    ),
    (
        Datatype::Date,
        &[
            "2002-10-10",
            "2002-10-10Z",
            "2002-10-10+13:00",
            "2000-02-29",
            "0000-02-29",
            "-0004-02-29",
            "3000000000-01-01",
        ],
        &[
            "",
            "2001-02-29",
            "2100-02-29",
            "2002-13-01",
            "2002-00-01",
            "2002-10-32",
            "2002-10-00",
            "2002-1-1",
            "20021010",
            "2002-04-31",
            "-2002",
        ],
    ),
    (
        Datatype::GYearMonth,
        &["2002-10", "-0044-03", "2002-10Z"],
        &["", "2002", "2002-13", "2002-00", "2002-1", "2002-10-10"],
    ),
    (
        Datatype::GYear,
        &["2002", "-0044", "0000", "12345", "2002Z", "2002-05:00"],
        &["", "200", "02002", "+2002", "2002-14:01", "2002-10"],
    ),
    (
        Datatype::GMonthDay,
        &["--02-29", "--12-31Z", "--04-30"],
        &["", "--02-30", "--04-31", "-02-29", "02-29", "--2-29"],
    ),
    (Datatype::GDay, &["---01", "---31", "---31-14:00"], &["", "---00", "---32", "--01", "---1"]),
    (Datatype::GMonth, &["--01", "--12", "--12+01:00"], &["", "--00", "--13", "--1", "-01", "--01--"]),
    (Datatype::HexBinary, &["", "0fB7", "00"], &["0", "0FB", "0x00", "0g", "00 00", " 00"]),
    (
        Datatype::Base64Binary,
        &["", "AQID", "A Q I D", "AQ==", "AQ ==", "AQ= =", "AQI=", "+/+/ +/+/"],
        &[
            "A", "AQ", "AQ=", "AQID ", " AQID", "AQ  ID", "AQ\nID", "AR==", "AQJ=", "====", "AQI=AQID", "A-ID",
        ],
    ),
    (
        Datatype::AnyUri,
        &["", "http://example.org/", " a b  ", "%zz", "\u{e9}", "a\tb", "::"],
        &["\0", "a\u{fffe}"],
    ),
    (
        Datatype::QName,
        &["a", "p:a", "_a", "\u{e9}:b", "xml:lang", "a-1.b"],
        &["", ":a", "a:", "a:b:c", "1a", "p:1", "a b", " a"],
    ),
    (Datatype::NormalizedString, &["", " a  b "], &["a\tb", "a\nb", "a\rb", "\0"]),
    (Datatype::Token, &["", "a b", "a\u{a0}\u{a0}b"], &[" ", " a", "a ", "a  b", "a\tb", "\0"]),
    (
        Datatype::Language,
        &["en", "en-US", "zh-Hant-TW", "x-klingon", "abcdefgh-12345678"],
        &["", "en_US", "en-", "-en", "abcdefghi", "e1", "en--US", "en-123456789", " en"],
    ),
    (Datatype::NmToken, &["a", "1", "-1", ".a", "a:b", "\u{b7}"], &["", "a b", "a,b", "\u{d7}", "a "]),
    (Datatype::NmTokens, &["a", "a b 1"], &["", " ", " a", "a ", "a  b", "a\tb", "a ,"]),
    (
        Datatype::Name,
        &["a", "_a", ":a", "a:b:c", "a-1", "\u{e9}"],
        &["", "1a", "-a", ".a", "a b", "\u{b7}a"],
    ),
    (Datatype::NcName, &["a", "_a", "a-1.b"], &["", ":a", "a:b", "1a", "a "]),
    (Datatype::Id, &["a", "_a", "a-1.b"], &["", ":a", "a:b", "1a", "a "]),
    (Datatype::IdRef, &["a", "_a", "a-1.b"], &["", ":a", "a:b", "1a", "a "]),
    (Datatype::IdRefs, &["a", "a b"], &["", "a:b", "a  b", "a 1"]),
    (Datatype::Entity, &["a", "_a", "a-1.b"], &["", ":a", "a:b", "1a", "a "]),
    (Datatype::Entities, &["a", "a b"], &["", "a:b", "a  b", "a 1"]),
    (
        Datatype::Integer,
        &["0", "-0", "+1", "007", "-123456789012345678901234567890123456789012345"],
        &["", "+", "1.0", "1.", ".0", "1e0", " 1", "1_000"],
    ),
    (Datatype::NonPositiveInteger, &["0", "+0", "-0", "-000", "-5"], &["5", "+5", "-", "-1.0"]),
    (Datatype::NegativeInteger, &["-1", "-001"], &["0", "-0", "1", "+1"]),
    (Datatype::NonNegativeInteger, &["0", "+0", "-0", "1", "+100000"], &["-1", "-001", ""]),
    (Datatype::PositiveInteger, &["1", "+1", "001"], &["0", "+0", "-0", "-1"]),
    (
        Datatype::Long,
        &["9223372036854775807", "-9223372036854775808", "+0"],
        &["9223372036854775808", "-9223372036854775809", "1.0"],
    ),
    (Datatype::Int, &["2147483647", "-2147483648"], &["2147483648", "-2147483649"]),
    (Datatype::Short, &["32767", "-32768"], &["32768", "-32769"]),
    (
        Datatype::Byte,
        &["+127", "0127", "-128", "0000000000000000000000000000127"],
        &["128", "-129", "1000000000000000000000000000000"],
    ),
    (Datatype::UnsignedLong, &["18446744073709551615", "-0"], &["18446744073709551616", "-1"]),
    (Datatype::UnsignedInt, &["4294967295", "-0"], &["4294967296", "-1"]),
    (Datatype::UnsignedShort, &["65535", "-0"], &["65536", "-1"]),
    (Datatype::UnsignedByte, &["+255", "-0", "0"], &["256", "-1", "0.0"]),
];

#[test]
fn every_datatype_accepts_the_literals_of_its_lexical_space_and_no_others() {
    for (datatype, valid, invalid) in LITERALS {
        for literal in *valid {
            assert_eq!(datatype.validate(literal), Ok(()), "{literal:?} as {datatype}");
            // A limit, a missing fact and a datatype without a single value never call the literal invalid.
            let error = datatype.parse(literal).err();
            assert!(error.is_none_or(|error| !error.is_violation()), "{literal:?} as {datatype}");
        }
        for literal in *invalid {
            let errors = [
                datatype.validate(literal).err(),
                datatype.parse(literal).err(),
                datatype.parse_typed(literal).err(),
            ];
            for error in errors {
                assert_eq!(error.map(|error| error.kind()), Some(ErrorKind::Lexical), "{literal:?} as {datatype}");
            }
            assert!(datatype.canonicalize(literal).is_err(), "{literal:?} as {datatype}");
        }
    }
    let tested = LITERALS.iter().map(|(datatype, ..)| *datatype).collect::<Vec<_>>();
    let missing = Datatype::all().into_iter().filter(|datatype| !tested.contains(datatype));
    assert_eq!(missing.collect::<Vec<_>>(), [Datatype::Notation]);
}

#[test]
fn an_offset_is_read_from_the_text_that_ends_a_literal() {
    for (text, minutes, canonical) in [
        ("Z", 0, "Z"),
        ("+00:00", 0, "Z"),
        ("-00:00", 0, "Z"),
        ("+02:00", 120, "+02:00"),
        ("-05:30", -330, "-05:30"),
        ("+14:00", 840, "+14:00"),
        ("-14:00", -840, "-14:00"),
    ] {
        let offset: TimezoneOffset = text.parse().unwrap();
        assert_eq!((offset.minutes(), offset.to_string().as_str()), (minutes, canonical), "{text}");
    }
    for text in ["", "z", "02:00", "+2:00", "+0200", "+02", "+14:01", "-15:00", "+01:60", "Z ", " Z", "ZZ"] {
        let error = text.parse::<TimezoneOffset>().unwrap_err();
        assert_eq!((error.kind(), error.is_violation()), (ErrorKind::Lexical, true), "{text}");
    }
}

#[test]
fn no_operation_normalizes_whitespace_on_its_own() {
    for literal in [" 2002-10-10", "2002-10-10\n", "\t2002-10-10"] {
        assert!(Datatype::Date.validate(literal).is_err());
        assert!(Datatype::Date.parse(literal).is_err());
        assert!(Datatype::Date.parse_typed(literal).is_err());
        assert!(Datatype::Date.canonicalize(literal).is_err());
        assert!(xsd_rs::parse::<Date>(literal).is_err());
        assert!(literal.parse::<Date>().is_err());
        assert!(Lexical::<Date>::new(literal).is_err());
        assert!(LexicalBuf::<Date>::new(literal.to_owned()).is_err());
    }
    assert!(xsd_rs::parse::<Integer>("1 ").is_err());
    assert!(Token::try_from("a  b").is_err());
    let spaced = Datatype::String.parse(" a\t").map(|value| value.to_string());
    assert_eq!(spaced.as_deref(), Ok(" a\t"));
}

#[test]
fn normalize_white_space_changes_a_text_as_the_facet_says() {
    let text = "\t a \r\n b\u{a0} ";
    let others: &[(Datatype, &str)] = &[
        (Datatype::AnySimpleType, text),
        (Datatype::AnyAtomicType, text),
        (Datatype::String, text),
        (Datatype::NormalizedString, "  a    b\u{a0} "),
    ];
    for datatype in Datatype::all() {
        let other = others.iter().find(|(other, _)| *other == datatype);
        let expected = other.map_or("a b\u{a0}", |(_, expected)| *expected);
        assert_eq!(datatype.normalize_white_space(text), expected, "{datatype}");
    }
    assert_eq!(Datatype::Token.normalize_white_space(" \n\t"), "");
}
