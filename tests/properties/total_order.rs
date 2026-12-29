//! That `total_cmp` puts all values of a type, and all values of any type, in one order.

use crate::generator::Random;
use std::cmp::Ordering;
use xsd_rs::{
    Context,
    List,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The offsets that the literals of dates and times end with. Two of them differ by whole hours, so many values are equal.
const OFFSETS: [&str; 9] = ["", "", "Z", "+01:00", "-01:00", "+13:00", "-11:00", "+14:00", "-14:00"];

/// The names of which the texts consist. In UTF-16 the last one comes before the one in front of it.
const NAMES: [&str; 8] = ["a", "B", "ab", "a-b", "a.b", "\u{e9}", "\u{ff21}", "\u{10000}"];

/// One of the entries.
fn pick<'a>(random: &mut Random, entries: &[&'a str]) -> &'a str {
    entries[random.below(entries.len())]
}

/// The values of about 100 literals of `T`, where a text that is not a literal of it is left out.
fn read<T: XsdType>(random: &mut Random, literal: impl Fn(&mut Random) -> String) -> Vec<T> {
    let context = Context::new().namespace("p", "http://example.org/a").namespace("q", "http://example.org/B");
    let context = NAMES.iter().fold(context, |context, name| context.unparsed_entity(name));
    let values = (0..100).filter_map(|_| xsd_rs::parse_in(&literal(random), &context).ok()).collect::<Vec<_>>();
    assert!(values.len() > 10, "{} has only {} values", T::DATATYPE, values.len());
    values
}

/// Asserts that every two of the values have an order, which holds in both directions, agrees with `<` and with that of a
/// `Value`, and is `Equal` for identical values alone. Returns the values, and the number of pairs that `<` leaves open.
///
/// The values are sorted at the end, and each one is compared with every later one. An order that is not transitive has no such
/// sequence.
fn assert_ordered<T: XsdType>(mut typed: Vec<T>) -> (Vec<Value>, usize) {
    let values = typed.iter().cloned().map(Into::into).collect::<Vec<Value>>();
    let mut open = 0;
    for (one, value) in typed.iter().zip(&values) {
        for (other, other_value) in typed.iter().zip(&values) {
            let order = one.total_cmp(other);
            assert_eq!(order.is_eq(), one.identical(other), "{one} and {other}");
            assert_eq!(other.total_cmp(one), order.reverse(), "{one} and {other}");
            assert_eq!(value.total_cmp(other_value), order, "{one} and {other}");
            match value.partial_cmp(other_value) {
                Some(Ordering::Equal) => {}
                Some(decided) => assert_eq!(order, decided, "{one} and {other}"),
                None => open += 1,
            }
        }
    }
    typed.sort_by(T::total_cmp);
    for (index, one) in typed.iter().enumerate() {
        for other in typed.iter().skip(index) {
            assert!(one.total_cmp(other).is_le(), "{one} is before {other}");
        }
    }
    (values, open)
}

/// The values of the numeric datatypes.
fn numbers(random: &mut Random) -> Vec<Value> {
    let number = |random: &mut Random| {
        let digits = pick(
            random,
            &["0", "1", "9", "10", "127", "128", "255", "123456789012345678901234567890123456789012345"],
        );
        format!("{}{digits}", pick(random, &["", "-"]))
    };
    let decimal = |random: &mut Random| {
        format!(
            "{}{}",
            number(random),
            pick(random, &["", ".5", ".05", ".000000000000000000000000000000000000000000001"])
        )
    };
    let mut values = vec![
        assert_ordered(read::<Decimal>(random, decimal)),
        assert_ordered(read::<Integer>(random, number)),
        assert_ordered(read::<NonPositiveInteger>(random, number)),
        assert_ordered(read::<NegativeInteger>(random, number)),
        assert_ordered(read::<NonNegativeInteger>(random, number)),
        assert_ordered(read::<PositiveInteger>(random, number)),
        assert_ordered(read::<i8>(random, number)),
        assert_ordered(read::<i16>(random, number)),
        assert_ordered(read::<i32>(random, number)),
        assert_ordered(read::<i64>(random, number)),
        assert_ordered(read::<u8>(random, number)),
        assert_ordered(read::<u16>(random, number)),
        assert_ordered(read::<u32>(random, number)),
        assert_ordered(read::<u64>(random, number)),
    ];
    assert!(values.iter().all(|(_, open)| *open == 0));

    let special = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -f64::NAN,
        f64::MIN_POSITIVE,
        5e-324,
    ];
    let mut bits = || random.number_below(u64::MAX);
    let doubles = special.into_iter().chain((0..100).map(|_| f64::from_bits(bits()))).map(Double::new);
    let doubles = assert_ordered(doubles.collect());
    let special = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        -f32::NAN,
        f32::MIN_POSITIVE,
        1e-45,
    ];
    let floats = special
        .into_iter()
        .chain((0..100).map(|_| f32::from_bits((bits() >> 32) as u32)))
        .map(Float::new);
    let floats = assert_ordered(floats.collect());
    assert!(doubles.1 > 0 && floats.1 > 0, "NaN has no order");
    values.extend([doubles, floats]);
    values.into_iter().flat_map(|(values, _)| values).collect()
}

/// The values of the nine datatypes of dates and times.
fn dates_and_times(random: &mut Random) -> Vec<Value> {
    let day = |random: &mut Random| pick(random, &["1999-12-31", "2000-01-01", "2000-01-02", "-2147483648-01-01", "2147483647-12-31"]).to_owned();
    let time = |random: &mut Random| format!("{:02}:00:00{}", random.below(24), pick(random, &["", "", ".5", ".000000001"]));
    let ended = |random: &mut Random, local: String| format!("{local}{}", pick(random, &OFFSETS));
    let instant = |random: &mut Random| {
        let local = format!("{}T{}", day(random), time(random));
        ended(random, local)
    };
    let one_of = |entries: &'static [&'static str]| {
        move |random: &mut Random| {
            let local = pick(random, entries).to_owned();
            ended(random, local)
        }
    };
    let values = [
        assert_ordered(read::<DateTime>(random, instant)),
        assert_ordered(read::<Time>(random, |random| {
            let local = time(random);
            ended(random, local)
        })),
        assert_ordered(read::<Date>(random, |random| {
            let local = day(random);
            ended(random, local)
        })),
        assert_ordered(read::<GYearMonth>(random, one_of(&["1999-12", "2000-01", "-0001-12", "2147483647-12"]))),
        assert_ordered(read::<GYear>(random, one_of(&["-0001", "0000", "1999", "2000"]))),
        assert_ordered(read::<GMonthDay>(random, one_of(&["--01-01", "--02-28", "--02-29", "--12-31"]))),
        assert_ordered(read::<GDay>(random, one_of(&["---01", "---15", "---16", "---31"]))),
        assert_ordered(read::<GMonth>(random, one_of(&["--01", "--02", "--12"]))),
    ];
    assert!(
        values.iter().all(|(_, open)| *open > 0),
        "a value without an offset has no order to one that is near"
    );
    let (stamps, open) = assert_ordered(read::<DateTimeStamp>(random, instant));
    assert_eq!(open, 0);
    values.into_iter().flat_map(|(values, _)| values).chain(stamps).collect()
}

/// The literal of a duration that is about as long as others are. Some of its months are written as days.
fn duration(random: &mut Random) -> String {
    let sign = pick(random, &["", "-"]);
    let (months, most) = [(1, 1), (2, 2), (13, 13), (4_800, 4_800), (u64::MAX, 4_800)][random.below(5)];
    let moved = [0, 1.min(most), most][random.below(3)];
    let days = moved * 146_097 / 4_800 + random.number_below(3);
    format!("{sign}P{}M{days}DT{}S", months - moved, pick(random, &["0", "0", "0.5", "0.00000000000001"]))
}

/// The values of the three datatypes of durations.
fn durations(random: &mut Random) -> Vec<Value> {
    // From a month of 30 days the first one leads as far as the third one, and the second one beyond 2^128 seconds.
    let long = [
        "P1MT340282366920938463463374607431765619455S",
        "P1MT340282366920938463463374607431765619456S",
        "PT340282366920938463463374607431768211455S",
        "P400Y",
        "P146097D",
    ];
    let long = long.into_iter().flat_map(|literal| [literal.to_owned(), format!("-{literal}")]);
    let long = long.map(|literal| xsd_rs::parse::<Duration>(&literal).unwrap());
    let all = long.chain(read(random, duration)).chain(read(random, duration)).collect::<Vec<_>>();
    let (values, open) = assert_ordered(all);
    assert!(open > 1_000, "only {open} pairs of durations have no order");
    let months = read::<YearMonthDuration>(random, |random| format!("{}P{}M", pick(random, &["", "-"]), random.below(20)));
    let seconds = read::<DayTimeDuration>(random, |random| {
        format!("{}PT{}.{}S", pick(random, &["", "-"]), random.below(20), random.below(10))
    });
    values.into_iter().chain(assert_ordered(months).0).chain(assert_ordered(seconds).0).collect()
}

/// The values of the datatypes without an order in the Recommendation.
fn values_without_an_order(random: &mut Random) -> Vec<Value> {
    let name = |random: &mut Random| pick(random, &NAMES).to_owned();
    let names = |random: &mut Random| (0..=random.below(3)).map(|_| pick(random, &NAMES)).collect::<Vec<_>>().join(" ");
    let qualified = |random: &mut Random| format!("{}{}", pick(random, &["", "p:", "q:"]), name(random));
    let octets = |random: &mut Random| (0..random.below(4)).map(|_| [0, 1, 0x7f, 0x80, 0xff][random.below(5)]).collect::<Vec<u8>>();
    let qualified_names = read::<QName>(random, qualified);
    let notations = qualified_names.iter().cloned().map(Notation::assume_declared).collect();
    let hexadecimal = (0..100).map(|_| HexBinary::from(octets(random))).collect();
    let base64 = (0..100).map(|_| Base64Binary::from(octets(random))).collect();
    let values = [
        assert_ordered(vec![true, false, true]),
        assert_ordered(read::<XmlString>(random, names)),
        assert_ordered(read::<NormalizedString>(random, names)),
        assert_ordered(read::<Token>(random, names)),
        assert_ordered(read::<Language>(random, |random| {
            pick(random, &["a", "B", "en", "EN", "en-US", "en-u", "e-n"]).to_owned()
        })),
        assert_ordered(read::<AnyUri>(random, names)),
        assert_ordered(read::<NmToken>(random, name)),
        assert_ordered(read::<Name>(random, name)),
        assert_ordered(read::<NcName>(random, name)),
        assert_ordered(read::<Id>(random, name)),
        assert_ordered(read::<IdRef>(random, name)),
        assert_ordered(read::<Entity>(random, name)),
        assert_ordered(read::<NmTokens>(random, names)),
        assert_ordered(read::<IdRefs>(random, names)),
        assert_ordered(read::<Entities>(random, names)),
        assert_ordered(qualified_names),
        assert_ordered(notations),
        assert_ordered::<HexBinary>(hexadecimal),
        assert_ordered::<Base64Binary>(base64),
    ];
    values.into_iter().flat_map(|(values, _)| values).collect()
}

#[test]
fn numbers_have_one_order() {
    numbers(&mut Random::new(0x9e37_79b9_7f4a_7c15));
}

#[test]
fn dates_and_times_have_one_order() {
    dates_and_times(&mut Random::new(0x9e37_79b9_7f4a_7c15));
}

#[test]
fn durations_have_one_order() {
    durations(&mut Random::new(0x9e37_79b9_7f4a_7c15));
}

#[test]
fn texts_octets_and_names_have_one_order() {
    values_without_an_order(&mut Random::new(0x9e37_79b9_7f4a_7c15));
}

#[test]
fn a_mixed_list_of_1000_values_has_one_order() {
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    let atomic = [
        numbers(&mut random),
        dates_and_times(&mut random),
        durations(&mut random),
        values_without_an_order(&mut random),
    ]
    .concat();
    let mut mixed = (0..1_000)
        .map(|_| match random.below(3) {
            0 => {
                let items = (0..random.below(4)).map(|_| atomic[random.below(atomic.len())].clone());
                Value::from(items.collect::<List>())
            }
            _other => atomic[random.below(atomic.len())].clone(),
        })
        .collect::<Vec<_>>();
    mixed.sort_by(Value::total_cmp);
    for (index, one) in mixed.iter().enumerate() {
        for other in mixed.iter().skip(index) {
            let order = one.total_cmp(other);
            assert!(order.is_le(), "{one} is before {other}");
            assert_eq!(other.total_cmp(one), order.reverse(), "{one} and {other}");
            assert_eq!(order.is_eq(), one.identical(other), "{one} and {other}");
            assert_ne!(one.partial_cmp(other), Some(Ordering::Greater), "{one} and {other}");
        }
    }
}
