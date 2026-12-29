//! The operations of the 49 datatypes that are named when the program runs.

use crate::value::{context, read};
use std::borrow::Cow;
use xsd_rs::{Context, Datatype, Error, SimpleType, TypedValue, Value, error::ErrorKind};

/// A datatype with a literal, the canonical representation of its value, and a text that is no literal with the place of
/// its fault.
struct Row {
    /// The datatype.
    datatype: Datatype,
    /// A literal.
    literal: &'static str,
    /// The canonical representation of its value.
    canonical: &'static str,
    /// A text that is no literal.
    refused: &'static str,
    /// The place of its fault.
    position: Option<usize>,
}

/// Every datatype whose values have a canonical representation.
const ROWS: [Row; 45] = [
    row(Datatype::String, " a\t", " a\t", "a\0", Some(1)),
    row(Datatype::Boolean, "1", "true", "yes", Some(0)),
    row(Datatype::Decimal, "+01.50", "1.5", "1e3", Some(1)),
    row(Datatype::Float, "1.50", "1.5E0", "nan", Some(0)),
    row(Datatype::Double, "100", "1.0E2", "1e", Some(2)),
    row(Datatype::Duration, "P12M", "P1Y", "P1", Some(2)),
    row(Datatype::DateTime, "1999-12-31T24:00:00", "2000-01-01T00:00:00", "1999-12-31", Some(10)),
    row(Datatype::Time, "12:00:00.50+00:00", "12:00:00.5Z", "12:00", Some(5)),
    row(Datatype::Date, "2002-10-10-00:00", "2002-10-10Z", "2002-02-30", Some(8)),
    row(Datatype::GYearMonth, "-0000-10", "0000-10", "2002-13", Some(6)),
    row(Datatype::GYear, "2002-00:00", "2002Z", "200", Some(3)),
    row(Datatype::GMonthDay, "--10-10+00:00", "--10-10Z", "--02-30", Some(5)),
    row(Datatype::GDay, "---10+00:00", "---10Z", "---32", Some(4)),
    row(Datatype::GMonth, "--10+00:00", "--10Z", "--13", Some(3)),
    row(Datatype::HexBinary, "0fb7", "0FB7", "0F B7", Some(2)),
    row(Datatype::Base64Binary, "A Q I D", "AQID", "AQ", Some(2)),
    row(Datatype::AnyUri, " a", " a", "\u{1}", Some(0)),
    row(Datatype::NormalizedString, " a", " a", "a\tb", Some(1)),
    row(Datatype::Token, "a b", "a b", "a  b", Some(2)),
    row(Datatype::Language, "en-US", "en-US", "en_US", Some(2)),
    row(Datatype::NmToken, "-a", "-a", "a b", Some(1)),
    row(Datatype::NmTokens, "-a b", "-a b", "a  b", Some(2)),
    row(Datatype::Name, "a:b", "a:b", "1a", Some(0)),
    row(Datatype::NcName, "a", "a", "a:b", Some(1)),
    row(Datatype::Id, "a", "a", "a:b", Some(1)),
    row(Datatype::IdRef, "a", "a", "a:b", Some(1)),
    row(Datatype::IdRefs, "a b", "a b", "a 1", Some(2)),
    row(Datatype::Entity, "a", "a", "a:b", Some(1)),
    row(Datatype::Entities, "a b", "a b", "a 1", Some(2)),
    row(Datatype::Integer, "+007", "7", "7.0", Some(1)),
    row(Datatype::NonPositiveInteger, "-0", "0", "1", None),
    row(Datatype::NegativeInteger, "-07", "-7", "-0", None),
    row(Datatype::Long, "+7", "7", "9223372036854775808", None),
    row(Datatype::Int, "-07", "-7", "2147483648", None),
    row(Datatype::Short, "-0", "0", "32768", None),
    row(Datatype::Byte, "07", "7", "128", None),
    row(Datatype::NonNegativeInteger, "-0", "0", "-1", None),
    row(Datatype::UnsignedLong, "+7", "7", "18446744073709551616", None),
    row(Datatype::UnsignedInt, "07", "7", "4294967296", None),
    row(Datatype::UnsignedShort, "-0", "0", "65536", None),
    row(Datatype::UnsignedByte, "+0", "0", "256", None),
    row(Datatype::PositiveInteger, "+1", "1", "0", None),
    row(Datatype::YearMonthDuration, "P0Y", "P0M", "P1Y2D", Some(4)),
    row(Datatype::DayTimeDuration, "PT24H", "P1D", "P1Y", Some(2)),
    row(
        Datatype::DateTimeStamp,
        "2002-10-10T12:00:00-00:00",
        "2002-10-10T12:00:00Z",
        "2002-10-10T12:00:00",
        Some(19),
    ),
];

/// A row of the table.
const fn row(datatype: Datatype, literal: &'static str, canonical: &'static str, refused: &'static str, position: Option<usize>) -> Row {
    Row {
        datatype,
        literal,
        canonical,
        refused,
        position,
    }
}

/// The errors of the five operations on a literal, each through the datatype and through its handle.
fn errors(datatype: Datatype, literal: &str, context: &Context<'_>) -> [Option<Error>; 10] {
    let handle = SimpleType::from(datatype);
    [
        datatype.validate(literal).err(),
        handle.validate_in(literal, context).err(),
        datatype.parse_in(literal, context).err(),
        handle.parse_in(literal, context).err(),
        datatype.parse_typed_in(literal, context).err(),
        handle.parse_typed_in(literal, context).err(),
        handle.assess_in(literal, context).err(),
        handle.assess(literal).err(),
        datatype.canonicalize(literal).err(),
        handle.canonicalize_in(literal, context).err(),
    ]
}

/// The kind of an error.
fn kind<T>(result: Result<T, Error>) -> Option<ErrorKind> {
    result.err().map(|error| error.kind())
}

#[test]
fn type_7_a_datatype_and_its_handle_answer_alike() {
    let context = context();
    for Row {
        datatype, literal, canonical, ..
    } in ROWS
    {
        let handle = SimpleType::from(datatype);
        assert_eq!((datatype.validate(literal), handle.validate(literal)), (Ok(()), Ok(())), "{datatype}");
        let value = read(datatype, literal);
        assert!(handle.parse_in(literal, &context).unwrap().identical(&value));
        let assessment = handle.assess_in(literal, &context).unwrap();
        assert_eq!(*assessment.member_type(), datatype);
        assert!(assessment.into_value().identical(&value), "{datatype}");
        for typed in [
            datatype.parse_typed_in(literal, &context),
            handle.parse_typed_in(literal, &context),
            TypedValue::new_in(datatype, value.clone(), &context),
            TypedValue::new_in(&handle, value.clone(), &context),
        ] {
            let typed = typed.unwrap();
            assert_eq!((typed.nearest_built_in(), typed.to_string().as_str()), (datatype, canonical));
            assert_eq!(*typed.simple_type(), datatype);
            assert!(typed.into_value().identical(&value), "{datatype}");
        }
        assert_eq!(
            (datatype.contains_in(&value, &context), handle.contains_in(&value, &context)),
            (Ok(true), Ok(true)),
            "{datatype}"
        );
        assert_eq!(datatype.canonical_text(&value).as_deref(), Ok(canonical));
        assert_eq!(handle.canonical_text_in(&value, &context).as_deref(), Ok(canonical));
    }
}

#[test]
fn val_9_every_operation_refuses_a_text_that_is_no_literal() {
    let context = context();
    for Row {
        datatype, refused, position, ..
    } in ROWS
    {
        let errors = errors(datatype, refused, &context).map(|error| error.unwrap_or_else(|| panic!("{refused:?} is a literal of {datatype}")));
        assert_eq!((errors[0].kind(), errors[0].position()), (ErrorKind::Lexical, position), "{datatype}");
        let item_type = datatype.item_type().filter(|_| refused == "a 1");
        assert_eq!(*errors[0].simple_type(), item_type.unwrap_or(datatype));
        assert!(errors.iter().all(|error| *error == errors[0]), "{datatype}: {errors:?}");
    }
}

#[test]
fn val_10_a_literal_is_read_as_a_value_of_the_primitive_datatype() {
    for Row { datatype, literal, .. } in ROWS {
        let value = read(datatype, literal);
        assert_eq!(value.primitive(), datatype.primitive(), "{datatype}");
        if let Value::List(list) = value {
            assert_eq!((datatype.item_type().is_some(), list.len()), (true, 2), "{datatype}");
        }
    }
    assert!(matches!(read(Datatype::QName, "p:a"), Value::QName(_)));
}

#[test]
fn val_11_a_canonical_literal_is_borrowed_and_every_other_one_is_not() {
    for Row {
        datatype, literal, canonical, ..
    } in ROWS
    {
        let text = datatype.canonicalize(literal).unwrap();
        assert_eq!(text, canonical);
        assert_eq!(matches!(text, Cow::Borrowed(_)), literal == canonical, "{literal:?} as {datatype}");
        assert!(
            matches!(datatype.canonicalize(canonical), Ok(Cow::Borrowed(text)) if text == canonical),
            "{canonical:?} as {datatype}"
        );
    }
}

#[test]
fn ds_12_every_literal_has_one_value_and_every_value_has_a_literal() {
    for Row {
        datatype, literal, canonical, ..
    } in ROWS
    {
        assert!(read(datatype, literal).identical(&read(datatype, canonical)), "{datatype}");
    }
    // A name has a value where the context knows its prefix, its notation or its entity.
    for (datatype, literal) in [
        (Datatype::QName, "p:a"),
        (Datatype::QName, "a"),
        (Datatype::Entity, "a"),
        (Datatype::Entities, "a b"),
    ] {
        assert_eq!(datatype.validate(literal), Ok(()));
        assert_eq!(kind(datatype.parse(literal)), Some(ErrorKind::NeedsContext), "{datatype}");
    }
    assert_eq!(kind(Datatype::QName.parse_in("p:a", &Context::new())), Some(ErrorKind::Undeclared));
    assert_eq!(kind(Datatype::Entity.parse_in("a", &Context::new())), Some(ErrorKind::Undeclared));
}

#[test]
fn ds_14_every_text_of_xml_is_a_literal_of_the_two_special_datatypes() {
    for datatype in [Datatype::AnySimpleType, Datatype::AnyAtomicType] {
        for literal in ["", " ", "1", "a\t\u{85}\u{10ffff}"] {
            assert_eq!(datatype.validate(literal), Ok(()), "{literal:?}");
        }
        for (text, position) in [("\0", 0), ("a\u{b}", 1), ("\u{fffe}", 0)] {
            let error = datatype.validate(text).unwrap_err();
            assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, Some(position)), "{text:?}");
            assert_eq!(*error.simple_type(), datatype);
            assert!(errors(datatype, text, &context()).iter().all(|other| other.as_ref() == Some(&error)));
        }
    }
}

#[test]
fn ds_17_a_literal_of_a_special_datatype_has_no_single_value() {
    for datatype in [Datatype::AnySimpleType, Datatype::AnyAtomicType] {
        for literal in ["", "1", "a b"] {
            let kinds = errors(datatype, literal, &context()).map(|error| error.map(|error| error.kind()));
            let (none, value, form) = (None, Some(ErrorKind::NoSingleValue), Some(ErrorKind::NoCanonicalForm));
            assert_eq!(kinds, [none, none, value, value, value, value, value, value, form, form], "{literal:?}");
        }
    }
}

#[test]
fn val_8_a_special_datatype_has_the_values_of_the_others() {
    let list = read(Datatype::NmTokens, "a b");
    for Row { datatype, literal, .. } in ROWS {
        let value = read(datatype, literal);
        assert_eq!(Datatype::AnySimpleType.contains(&value), Ok(true), "{datatype}");
        assert_eq!(Datatype::AnyAtomicType.contains(&value), Ok(value.items().len() == 1), "{datatype}");
        assert_eq!(kind(Datatype::AnySimpleType.canonical_text(&value)), Some(ErrorKind::NoCanonicalForm));
    }
    assert_eq!(kind(TypedValue::new(Datatype::AnyAtomicType, list.clone())), Some(ErrorKind::ValueSpace));
    let typed = TypedValue::new(Datatype::AnySimpleType, list).unwrap();
    assert_eq!((typed.nearest_built_in(), typed.to_string().as_str()), (Datatype::AnySimpleType, "a b"));
}

#[test]
fn err_5_a_name_in_a_namespace_has_no_canonical_representation() {
    let name = read(Datatype::QName, "p:a");
    assert_eq!(kind(Datatype::QName.canonical_text(&name)), Some(ErrorKind::NoCanonicalForm));
    assert_eq!(kind(Datatype::QName.canonicalize("p:a")), Some(ErrorKind::NoCanonicalForm));
    assert_eq!(kind(Datatype::Notation.canonicalize("p:a")), Some(ErrorKind::NoCanonicalForm));
    assert_eq!(kind(Datatype::QName.canonicalize("p:")), Some(ErrorKind::Lexical));
}

#[test]
fn gen_5_every_datatype_with_a_canonical_mapping_has_it() {
    let without = Datatype::all().into_iter().filter(|datatype| ROWS.iter().all(|row| row.datatype != *datatype));
    assert!(without.eq([Datatype::AnySimpleType, Datatype::AnyAtomicType, Datatype::QName, Datatype::Notation]));
    for Row { datatype, literal, .. } in ROWS {
        assert!(datatype.canonicalize(literal).is_ok(), "{datatype}");
    }
}

/// A literal of an integer datatype is one of `xs:decimal`, matches the pattern without a point, and has a value within the
/// bounds.
#[test]
fn ds_13_a_literal_is_valid_when_the_pattern_and_the_value_are() {
    let integers = Datatype::all().into_iter().filter(|datatype| datatype.is_derived_from(Datatype::Decimal));
    for datatype in integers {
        for literal in [
            "0",
            "-0",
            "+1",
            "-1",
            "7.0",
            "7.",
            "0.5",
            "128",
            "-129",
            "007",
            "65536",
            "9223372036854775808",
            "",
            "1e3",
            " 1",
        ] {
            let is_valid = Datatype::Decimal
                .parse(literal)
                .is_ok_and(|value| !literal.contains('.') && datatype.contains(&value) == Ok(true));
            assert_eq!(datatype.validate(literal).is_ok(), is_valid, "{literal:?} as {datatype}");
        }
    }
    for (datatype, literal, is_valid) in [
        (Datatype::DateTimeStamp, "2002-10-10T12:00:00", false),
        (Datatype::DateTimeStamp, "2002-10-10T12:00:00Z", true),
        (Datatype::YearMonthDuration, "P0D", false),
        (Datatype::YearMonthDuration, "P0M", true),
        (Datatype::DayTimeDuration, "P0M", false),
        (Datatype::NmTokens, "", false),
    ] {
        assert_eq!(datatype.validate(literal).is_ok(), is_valid, "{literal:?} as {datatype}");
    }
}

#[test]
fn val_23_a_literal_is_canonical_when_canonicalize_returns_it() {
    for Row {
        datatype,
        literal,
        canonical,
        refused,
        position,
    } in ROWS
    {
        assert_eq!(datatype.is_canonical(canonical), Ok(true), "{canonical:?} as {datatype}");
        assert_eq!(datatype.is_canonical(literal), Ok(literal == canonical), "{literal:?} as {datatype}");
        let error = datatype.is_canonical(refused).unwrap_err();
        assert_eq!((error.kind(), error.position()), (ErrorKind::Lexical, position), "{refused:?} as {datatype}");
        assert_eq!(SimpleType::from(datatype).is_canonical(literal), datatype.is_canonical(literal), "{datatype}");
    }
    for datatype in [Datatype::AnySimpleType, Datatype::AnyAtomicType, Datatype::QName] {
        assert_eq!(kind(datatype.is_canonical("a")), Some(ErrorKind::NoCanonicalForm), "{datatype}");
    }
    assert_eq!(kind(Datatype::Notation.is_canonical("a")), Some(ErrorKind::NoCanonicalForm));
    // The canonical form of a value beyond a limit is not known.
    assert_eq!(kind(Datatype::Date.is_canonical("9999999999-01-01")), Some(ErrorKind::Unsupported));
}

#[test]
fn val_23_a_literal_with_one_needless_part_is_not_canonical() {
    for (datatype, literal, canonical) in [
        (Datatype::Decimal, "+1.5", "1.5"),
        (Datatype::Time, "12:00:00.0", "12:00:00"),
        (Datatype::Time, "12:00:00.00", "12:00:00"),
        (Datatype::DateTime, "2002-10-10T12:00:00.0Z", "2002-10-10T12:00:00Z"),
        // The exponent is 2^32 + 1, which is 1 when only 32 bits of it are kept.
        (Datatype::Double, "1.0E4294967297", "INF"),
        (Datatype::Float, "-1.0E4294967297", "-INF"),
    ] {
        assert_eq!(datatype.canonicalize(literal).as_deref(), Ok(canonical), "{literal:?} as {datatype}");
        assert_eq!(datatype.is_canonical(literal), Ok(false), "{literal:?} as {datatype}");
        assert_eq!(datatype.is_canonical(canonical), Ok(true), "{canonical:?} as {datatype}");
    }
    // The seconds of a duration have at most 38 digits behind the point, and these have one more.
    let literal = format!("PT0.{}1S", "0".repeat(38));
    assert_eq!(kind(Datatype::Duration.canonicalize(&literal)), Some(ErrorKind::Unsupported));
}
