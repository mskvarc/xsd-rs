use crate::{
    kernel::duration::Duration as Written,
    temporal::duration::{
        sign,
        usual_form::{Numbers, append_to, fault_of, is_canonical, read, write},
    },
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::{
    fmt::{self, Debug, Display},
    str::FromStr,
};
use tempora::{
    Decimal,
    xsd::{self, ParseError},
};

/// What the tests need of a duration of `tempora`.
trait Duration: Numbers + Debug + Display + FromStr<Err = ParseError> + PartialEq {}

impl<V: Numbers + Debug + Display + FromStr<Err = ParseError> + PartialEq> Duration for V {}

/// The value of a literal in the usual form.
fn value<V: Duration>(literal: &str) -> Option<V> {
    read(literal, |value| value)
}

/// Asserts that the usual form says the same as `tempora`, or that it does not know.
fn assert_agrees<V: Duration>(text: &str) {
    if let Some(value) = value::<V>(text) {
        assert_eq!(text.parse().ok(), Some(value), "{text:?}");
    }
    assert_eq!(is_canonical::<V>(text).is_some(), value::<V>(text).is_some(), "{text:?}");
    assert_fault::<V>(text);
}

/// Asserts that a fault that the kernel is sure of stands where `tempora` finds it.
fn assert_fault<V: Duration>(text: &str) {
    if let Some(position) = fault_of::<V>(text) {
        match text.parse::<V>() {
            Err(ParseError::Syntax(refusal)) => assert_eq!(position, refusal.position(), "{text:?}"),
            other => panic!("{text:?} is {other:?} and refused at {position}"),
        }
    }
}

/// Asserts that a literal has the usual form when `tempora` takes it, and that nothing else has. The fault of every other text is
/// known without `tempora`.
fn assert_known<V: Duration>(text: &str) {
    let expected = text.parse::<V>().ok();
    assert_eq!(value::<V>(text), expected, "{text:?}");
    let position = match text.parse::<V>() {
        Err(ParseError::Syntax(refusal)) => Some(refusal.position()),
        Ok(_) | Err(ParseError::OutOfRange(_)) => None,
    };
    assert_eq!(fault_of::<V>(text), position, "{text:?}");
    // The answer leaves zero open.
    let is_shortest = expected.is_some_and(|value| value.to_string() == text && value.parts() != V::from_literal(ZERO).unwrap().parts());
    assert_eq!(is_canonical::<V>(text) == Some(true), is_shortest, "{text:?}");
}

/// The numbers of a duration of nothing.
const ZERO: Written = Written {
    is_negative: false,
    months: 0,
    seconds: 0,
    fraction: 0,
    places: 0,
    is_shortest: true,
};

/// Asserts the same for each of the three datatypes.
fn assert_known_to_all(text: &str) {
    assert_known::<xsd::Duration>(text);
    assert_known::<xsd::YearMonthDuration>(text);
    assert_known::<xsd::DayTimeDuration>(text);
}

/// The numbers that stand before a designator, or none.
const NUMBERS: [&str; 9] = ["", "0", "1", "9", "12", "05", "59", "60", "365"];

#[test]
fn every_choice_of_parts_is_read() {
    let part = |number: &str, designator: char| if number.is_empty() { String::new() } else { format!("{number}{designator}") };
    for number in 0..NUMBERS.len().pow(6) {
        // A debug build takes a sample. The step has no factor in common with the count of the numbers.
        if cfg!(debug_assertions) && number % 101 != 0 {
            continue;
        }
        let at = |place: u32| NUMBERS[number / NUMBERS.len().pow(place) % NUMBERS.len()];
        let date = [part(at(0), 'Y'), part(at(1), 'M'), part(at(2), 'D')].concat();
        let time = [part(at(3), 'H'), part(at(4), 'M'), part(at(5), 'S')].concat();
        let sign = if number % 2 == 0 { "" } else { "-" };
        let separator = if time.is_empty() { "" } else { "T" };
        assert_known_to_all(&format!("{sign}P{date}{separator}{time}"));
    }
}

#[test]
fn a_fraction_has_one_to_nine_digits() {
    for whole in ["0", "00", "7", "07", "59", "60", "3600"] {
        for digits in [
            "5",
            "0",
            "50",
            "000",
            "123",
            "120",
            "000001",
            "12345678",
            "00000001",
            "10000000",
            "123456789",
            "000000001",
            "123456780",
        ] {
            assert_known_to_all(&format!("PT{whole}.{digits}S"));
            assert_known_to_all(&format!("-P1DT2M{whole}.{digits}S"));
            assert_known_to_all(&format!("P1Y{whole}.{digits}S"));
        }
    }
    for text in [
        "PT1.S", "PT.5S", "PT1.5", "PT1.5M", "PT1.5SS", "PT1.5S1M", "P1.5D", "P1.5S", "PT1.x5S", "PT1. 5S", "PT1.5s",
    ] {
        assert_known_to_all(text);
    }
}

#[test]
fn a_text_near_a_literal_is_read_as_tempora_reads_it() {
    let literals = [
        "P1Y2M3DT4H5M6.7S",
        "-P1Y",
        "P10M",
        "P12DT13H",
        "PT14M15.125S",
        "PT16S",
        "P1YT1S",
        "PT0S",
        "P0M",
        "-PT36H",
    ];
    for literal in literals {
        for place in 0..=literal.len() {
            let (before, behind) = literal.split_at(place);
            let texts = [String::from(before), String::from(behind)];
            let changed = ('\0'..='\u{80}').flat_map(|character| {
                let rest = behind.get(1..).unwrap_or_default();
                [format!("{before}{character}{behind}"), format!("{before}{character}{rest}")]
            });
            let without = behind.get(1..).map(|rest| format!("{before}{rest}"));
            for text in texts.into_iter().chain(changed).chain(without) {
                assert_known_to_all(&text);
            }
        }
    }
}

#[test]
fn long_numbers_are_left_to_tempora() {
    for number in ["99999999", "00000009"] {
        assert_known_to_all(&format!("P{number}Y{number}M{number}DT{number}H{number}M{number}S"));
        assert_known_to_all(&format!("P{number}Y{number}M"));
        assert_known_to_all(&format!("PT{number}.999999999S"));
    }
    for text in [
        "P100000000Y",
        "P000000001Y",
        "PT100000000S",
        "PT000000000.5S",
        "PT1.0000000000S",
        "PT1.1234567891S",
        "P99999999999999999999999Y",
    ] {
        assert_eq!(value::<xsd::Duration>(text), None, "{text}");
        assert_agrees::<xsd::YearMonthDuration>(text);
    }
}

/// Asserts that a value has the text that `tempora` writes.
fn assert_text<V: Duration>(value: &V) {
    assert_eq!(format!("{}", fmt::from_fn(|f| write(value, f).unwrap())), format!("{value}"), "{value:?}");
    let mut appended = String::from("x");
    append_to(value, &mut appended).unwrap();
    assert_eq!(appended, format!("x{value}"), "{value:?}");
}

#[test]
fn a_value_has_the_text_that_tempora_writes() {
    let months = [0, 1, 11, 12, 13, 120, 1200, 12_005, 119_999];
    let days = [0, 1, 9, 10, 99, 100, 1000, 9999].map(|days| days * 86_400_u64);
    let times = [0, 1, 59, 60, 61, 3599, 3600, 3661, 36_000, 86_399];
    let fractions = [
        (0, 0),
        (5, 1),
        (25, 2),
        (125, 3),
        (1, 6),
        (1_234_567, 7),
        (12_345_678, 8),
        (999_999_999, 9),
        (1, 9),
    ];
    let seconds = days
        .iter()
        .flat_map(|days| times.map(|time| days + time))
        .flat_map(|seconds| {
            fractions.map(|(digits, places)| Decimal::new(u128::from(seconds) * 10_u128.pow(places) + digits, places.try_into().unwrap()).unwrap())
        })
        .collect::<Vec<_>>();
    for is_negative in [false, true] {
        let sign = sign(is_negative);
        for months in months {
            for seconds in &seconds {
                if months > 0 || !seconds.is_zero() {
                    assert_text(&xsd::Duration::new(sign, months, *seconds));
                }
            }
            if months > 0 {
                assert_text(&xsd::YearMonthDuration::new(sign, months));
            }
        }
        for seconds in seconds.iter().filter(|seconds| !seconds.is_zero()) {
            assert_text(&xsd::DayTimeDuration::new(sign, *seconds));
        }
    }
}

#[test]
fn a_large_value_has_the_text_that_tempora_writes() {
    let powers = (0..39).map(|power| 10_u128.pow(power));
    let seconds = powers.flat_map(|power| [power - 1, power, power + 1, power.saturating_mul(3)]).chain([
        u32::MAX.into(),
        u64::MAX.into(),
        (1 << 64) + 1,
        u128::MAX,
        864_000_000,
        863_999_999,
        86_400 * NANOSECONDS_OF_A_DAY,
    ]);
    let months = [0, 7, 119_999, 120_000, 1_199_999_999, 1_200_000_000, u64::MAX - 3, u64::MAX];
    for seconds in seconds {
        for scale in 0..=9 {
            let seconds = Decimal::new(seconds, scale).unwrap();
            for months in months.into_iter().filter(|months| *months > 0 || !seconds.is_zero()) {
                assert_text(&xsd::Duration::new(sign(true), months, seconds));
            }
            if !seconds.is_zero() {
                assert_text(&xsd::DayTimeDuration::new(sign(false), seconds));
            }
        }
    }
    months
        .iter()
        .skip(1)
        .for_each(|months| assert_text(&xsd::YearMonthDuration::new(sign(false), *months)));
}

/// The nanoseconds of a day, a number whose lowest digits are zeros.
const NANOSECONDS_OF_A_DAY: u128 = 86_400_000_000_000;

#[test]
fn zero_and_more_than_nine_digits_of_a_second_are_left_to_tempora() {
    let sign = sign(false);
    let second = |seconds: u128, scale| Decimal::new(seconds, scale).unwrap();
    for seconds in [Decimal::ZERO, second(1, 10), second(u128::MAX, 38)] {
        assert!(append_to(&xsd::Duration::new(sign, 0, seconds), &mut String::new()).is_none(), "{seconds}");
    }
    assert!(append_to(&xsd::YearMonthDuration::new(sign, 0), &mut String::new()).is_none());
}
