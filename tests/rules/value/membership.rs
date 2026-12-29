//! Which values a datatype has, and how it writes them.

use crate::value::{context, read};
use xsd_rs::{
    Context,
    Datatype,
    Error,
    List,
    SimpleType,
    TypedValue,
    Value,
    error::ErrorKind,
    name::{NcName, Notation, QName},
    text::XmlString,
};

/// No datatype.
const NONE: [Datatype; 0] = [];

/// The value of a text.
fn text(text: &str) -> Value {
    Value::from(XmlString::try_from(text).unwrap())
}

/// The kind and the datatype of an error.
fn refusal<T>(result: Result<T, Error>) -> Option<(ErrorKind, SimpleType)> {
    result.err().map(|error| (error.kind(), error.simple_type().clone()))
}

/// The datatypes among `candidates` that have the value.
fn among(candidates: &[Datatype], value: &Value) -> Vec<Datatype> {
    let is_in = |datatype: &Datatype| match datatype.contains(value) {
        Ok(is_in) => {
            let refused = refusal(TypedValue::new(*datatype, value.clone()));
            assert_eq!(
                refused,
                (!is_in).then(|| (ErrorKind::ValueSpace, SimpleType::from(*datatype))),
                "{value} as {datatype}"
            );
            assert_eq!(datatype.canonical_text(value).is_ok(), is_in, "{value} as {datatype}");
            is_in
        }
        Err(error) => panic!("{value} is {error}"),
    };
    candidates.iter().copied().filter(is_in).collect()
}

#[test]
fn a_number_is_in_every_datatype_whose_range_has_it() {
    let numbers = Datatype::all()
        .into_iter()
        .filter(|datatype| datatype.primitive() == Some(Datatype::Decimal.primitive().unwrap()));
    let numbers = numbers.collect::<Vec<_>>();
    assert_eq!(numbers.len(), 14);
    for literal in [
        "0",
        "-1",
        "1",
        "127",
        "128",
        "300",
        "-129",
        "65536",
        "4294967296",
        "-9223372036854775809",
        "18446744073709551616",
    ] {
        let value = read(Datatype::Integer, literal);
        let expected = numbers
            .iter()
            .copied()
            .filter(|datatype| datatype.validate(literal).is_ok())
            .collect::<Vec<_>>();
        assert_eq!(among(&numbers, &value), expected, "{literal}");
    }
    assert_eq!(among(&numbers, &read(Datatype::Decimal, "0.5")), [Datatype::Decimal]);
    assert_eq!(among(&numbers, &read(Datatype::Double, "1")), NONE);
    assert_eq!(among(&numbers, &text("1")), NONE);
}

/// A text has no other literal than itself, so a datatype that refuses the literal has no such value.
#[test]
fn a_text_is_in_every_datatype_that_has_it_as_a_literal() {
    let texts = Datatype::all()
        .into_iter()
        .filter(|datatype| datatype.validate("a").is_ok() && datatype.primitive() == Datatype::String.primitive());
    let texts = texts.filter(|datatype| *datatype != Datatype::Entity).collect::<Vec<_>>();
    assert_eq!(texts.len(), 9);
    for literal in ["", " ", "a", "1", "a:b", "a b", "a  b", "a\tb", "en-US", "abcdefghi", "\u{e9}"] {
        let expected = texts.iter().copied().filter(|datatype| datatype.validate(literal).is_ok()).collect::<Vec<_>>();
        assert_eq!(among(&texts, &text(literal)), expected, "{literal:?}");
    }
    assert_eq!(among(&texts, &read(Datatype::AnyUri, "a")), NONE);
}

#[test]
fn a_duration_is_in_the_datatype_that_has_its_fields() {
    let durations = [Datatype::Duration, Datatype::YearMonthDuration, Datatype::DayTimeDuration];
    for (literal, expected) in [
        ("P1M", &durations[..2]),
        ("PT1S", &[Datatype::Duration, Datatype::DayTimeDuration]),
        ("P1MT1S", &durations[..1]),
        ("PT0S", &durations[..]),
    ] {
        assert_eq!(among(&durations, &read(Datatype::Duration, literal)), expected, "{literal}");
    }
    let stamps = [Datatype::DateTime, Datatype::DateTimeStamp];
    assert_eq!(among(&stamps, &read(Datatype::DateTime, "2002-10-10T12:00:00Z")), stamps);
    assert_eq!(among(&stamps, &read(Datatype::DateTime, "2002-10-10T12:00:00")), stamps[..1]);
}

#[test]
fn a_list_has_the_values_whose_items_are_in_the_item_type() {
    let names = read(Datatype::NmTokens, "a 1");
    assert_eq!(Datatype::NmTokens.contains(&names), Ok(true));
    assert_eq!(Datatype::IdRefs.contains(&names), Ok(false));
    assert_eq!(
        refusal(TypedValue::new(Datatype::IdRefs, names.clone())),
        Some((ErrorKind::ValueSpace, SimpleType::from(Datatype::IdRef)))
    );
    assert_eq!(Datatype::NmToken.contains(&names), Ok(false));
    assert_eq!(
        refusal(Datatype::NmToken.canonical_text(&names)),
        Some((ErrorKind::ValueSpace, SimpleType::from(Datatype::NmToken)))
    );

    // An atomic value equals the list of that one item, so both are in the datatypes that have one of them.
    let (name, one) = (read(Datatype::NmToken, "a"), read(Datatype::NmTokens, "a"));
    for value in [&name, &one] {
        for datatype in [Datatype::NmToken, Datatype::NmTokens, Datatype::IdRefs, Datatype::String] {
            assert_eq!(
                (datatype.contains(value), datatype.canonical_text(value).as_deref()),
                (Ok(true), Ok("a")),
                "{datatype}"
            );
        }
    }

    let empty = Value::from(List::from(Vec::new()));
    let anonymous = SimpleType::from(Datatype::NmTokens).base_type().unwrap();
    assert_eq!((Datatype::NmTokens.contains(&empty), anonymous.contains(&empty)), (Ok(false), Ok(true)));
    assert_eq!(
        (anonymous.canonical_text(&empty).as_deref(), anonymous.canonical_text(&names).as_deref()),
        (Ok(""), Ok("a 1"))
    );
    assert_eq!(
        refusal(TypedValue::new(Datatype::NmTokens, empty)),
        Some((ErrorKind::ValueSpace, SimpleType::from(Datatype::NmTokens)))
    );
}

#[test]
fn the_context_says_whether_a_name_is_an_entity() {
    let (declared, unknown, nothing) = (context(), Context::partial(), Context::new());
    for (datatype, value) in [(Datatype::Entity, text("a")), (Datatype::Entities, read(Datatype::NmTokens, "a b"))] {
        let kind = |context: &Context<'_>| TypedValue::new_in(datatype, value.clone(), context).map(|_| ()).map_err(|error| error.kind());
        assert_eq!((datatype.contains_in(&value, &declared), kind(&declared)), (Ok(true), Ok(())));
        assert_eq!(
            (datatype.contains_in(&value, &nothing), kind(&nothing)),
            (Ok(false), Err(ErrorKind::ValueSpace))
        );
        let undecided = datatype.contains_in(&value, &unknown).map_err(|error| error.kind());
        assert_eq!((undecided, kind(&unknown)), (Err(ErrorKind::NeedsContext), Err(ErrorKind::NeedsContext)));
        // The text of a name is the same in every context.
        assert_eq!(datatype.canonical_text(&value), Ok(value.to_string()));
    }
    // No declaration makes these an entity.
    for value in [text("1"), text("a b"), read(Datatype::Decimal, "1"), Value::from(List::from(Vec::new()))] {
        assert_eq!(
            (Datatype::Entity.contains(&value), Datatype::Entities.contains(&value)),
            (Ok(false), Ok(false)),
            "{value}"
        );
    }
    let some = Context::partial().unparsed_entity("a");
    assert_eq!(Datatype::Entity.contains_in(&text("a"), &some), Ok(true));
    let names = read(Datatype::NmTokens, "c 1");
    assert_eq!(Datatype::Entities.contains(&names), Ok(false));
}

#[test]
fn val_12_a_value_is_written_as_its_datatype_does() {
    let zero = read(Datatype::Duration, "PT0S");
    let texts = [Datatype::Duration, Datatype::YearMonthDuration, Datatype::DayTimeDuration].map(|datatype| datatype.canonical_text(&zero).unwrap());
    assert_eq!(texts, ["PT0S", "P0M", "PT0S"]);
    assert_eq!(
        refusal(Datatype::Byte.canonical_text(&read(Datatype::Integer, "300"))),
        Some((ErrorKind::ValueSpace, SimpleType::from(Datatype::Byte)))
    );
    for (datatype, one, other, is_same) in [
        (Datatype::Decimal, "1.0", "+1", true),
        (Datatype::Double, "0", "-0", false),
        (Datatype::Time, "12:00:00Z", "13:00:00+01:00", false),
        (Datatype::Time, "12:00:00Z", "12:00:00+00:00", true),
        (Datatype::YearMonthDuration, "P1Y", "P12M", true),
    ] {
        assert_eq!(
            datatype.canonicalize(one).unwrap() == datatype.canonicalize(other).unwrap(),
            is_same,
            "{one} and {other}"
        );
        assert_eq!(read(datatype, one).identical(&read(datatype, other)), is_same, "{one} and {other}");
    }
}

#[test]
fn not_7_a_notation_is_no_qualified_name() {
    let name = QName::new("http://example.org/", "a").unwrap();
    let (notation, name) = (Value::from(Notation::assume_declared(name.clone())), Value::from(name));
    assert!(!notation.identical(&name) && notation != name && notation.partial_cmp(&name).is_none());
    assert_eq!(
        (Datatype::Notation.contains(&notation), Datatype::Notation.contains(&name)),
        (Ok(true), Ok(false))
    );
    assert_eq!((Datatype::QName.contains(&notation), Datatype::QName.contains(&name)), (Ok(false), Ok(true)));
    assert_ne!(notation.identity_key(), name.identity_key());
}

#[test]
fn not_5_a_notation_has_no_canonical_representation() {
    let name = QName::without_namespace("a".parse::<NcName>().unwrap());
    let notation = Value::from(Notation::assume_declared(name));
    assert_eq!(
        refusal(Datatype::Notation.canonical_text(&notation)),
        Some((ErrorKind::NoCanonicalForm, SimpleType::from(Datatype::Notation)))
    );
    assert_eq!(
        refusal(Datatype::Notation.canonicalize("a")),
        Some((ErrorKind::NoCanonicalForm, SimpleType::from(Datatype::Notation)))
    );
    let typed = TypedValue::new(Datatype::Notation, notation).unwrap();
    assert_eq!(typed.to_string(), "a");
}

#[test]
fn val_18_the_items_of_a_value_are_atomic() {
    assert_eq!(read(Datatype::NmTokens, "a b").items().len(), 2);
    let one = read(Datatype::Decimal, "1");
    assert!(matches!(one.items(), [Value::Decimal(_)]));
    assert_eq!(Value::from(List::from(Vec::new())).items(), []);
}

#[test]
fn val_18_the_items_of_a_list_take_its_place_in_another_one() {
    let (names, one) = (read(Datatype::NmTokens, "a b"), read(Datatype::NmToken, "c"));
    let items = vec![Value::from(List::from(Vec::new())), names.clone(), one.clone(), names];
    let flat = Value::from(List::from(items.clone()));
    assert_eq!(flat, read(Datatype::NmTokens, "a b c a b"));
    assert_eq!(flat, Value::from(items.iter().cloned().collect::<List>()));
    let mut list = List::from(vec![one]);
    list.extend(items);
    assert_eq!(Value::from(list), read(Datatype::NmTokens, "c a b c a b"));
}

#[test]
fn val_13_a_datatype_has_the_value_of_each_of_its_literals() {
    let literals = [
        "",
        " ",
        "a",
        "a b",
        "1",
        "-1",
        "0",
        "1.5",
        "NaN",
        "true",
        "P1M",
        "PT0S",
        "2002",
        "2002-10-10",
        "12:00:00Z",
        "00",
        "AQID",
        "p:a",
        "--02",
        "---31",
    ];
    for datatype in Datatype::all().into_iter().filter(|datatype| !datatype.is_special()) {
        for literal in literals {
            if let Ok(value) = datatype.parse_in(literal, &context()) {
                assert_eq!(datatype.contains_in(&value, &context()), Ok(true), "{literal:?} as {datatype}");
                assert_ne!(datatype.contains(&value), Ok(false), "{literal:?} as {datatype}");
            }
        }
    }
}
