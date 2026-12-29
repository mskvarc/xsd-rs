//! The least that is supported. A later release can support more.

use std::thread;
use xsd_rs::{
    Datatype,
    SimpleType,
    error::{ErrorKind, Limit},
    numeric::Decimal,
    temporal::{Date, DateTime, DayTimeDuration, Duration, GYear, Time},
};

#[test]
fn a_decimal_or_an_integer_can_have_a_million_digits() {
    let digits = "1234567890".repeat(100_000);
    let integer = Datatype::Integer.parse(&digits).unwrap();
    assert_eq!(integer.to_string().len(), 1_000_000);
    let fraction = format!("0.{digits}1");
    assert_eq!(Datatype::Decimal.canonicalize(&fraction).as_deref(), Ok(fraction.as_str()));
}

#[test]
fn a_year_that_fits_32_bits_is_supported() {
    for (literal, year) in [("2147483647-12-31", 2_147_483_647_i64), ("-2147483648-01-01", -2_147_483_648)] {
        let date: Date = xsd_rs::parse(literal).unwrap();
        assert_eq!((date.year(), date.to_string().as_str()), (year, literal));
        assert_eq!(GYear::new(year).map(GYear::year), Ok(year));
    }
}

#[test]
fn a_literal_beyond_the_years_and_the_digits_of_a_second_is_checked_all_the_same() {
    for (datatype, valid, invalid) in [
        (Datatype::Date, "99999999999999999996-02-29", "99999999999999999997-02-29"),
        (Datatype::DateTime, "2002-10-10T12:00:00.0123456789", "2002-10-10T12:00:60.0123456789"),
    ] {
        assert_eq!(datatype.validate(valid), Ok(()));
        assert_eq!(datatype.validate(invalid).map_err(|error| error.kind()), Err(ErrorKind::Lexical));
    }
}

#[test]
fn a_second_has_nine_fraction_digits_and_no_more() {
    let time: Time = xsd_rs::parse("12:00:00.123456789000").unwrap();
    assert_eq!(time.nanosecond(), 123_456_789);
    let stamp: DateTime = xsd_rs::parse("2002-10-10T12:00:00.000000001").unwrap();
    assert_eq!(stamp.nanosecond(), 1);
    let error = xsd_rs::parse::<Time>("12:00:00.1234567891").unwrap_err();
    assert_eq!((error.kind(), error.limit()), (ErrorKind::Unsupported, Some(Limit::SecondFraction)));
}

#[test]
fn a_duration_has_64_bits_of_months_and_128_bits_of_digits_in_its_seconds() {
    for literal in ["P18446744073709551615M", "-P18446744073709551615M"] {
        let duration: Duration = xsd_rs::parse(literal).unwrap();
        assert_eq!(duration.total_months().unsigned_abs(), 18_446_744_073_709_551_615);
    }
    let digits = "340282366920938463463374607431768211455";
    let seconds = |literal: String| xsd_rs::parse::<DayTimeDuration>(&literal).map(|duration| duration.total_seconds().to_string());
    assert_eq!(seconds(format!("PT{digits}S")).as_deref(), Ok(digits));
    let fraction = format!("0.{}1", "0".repeat(37));
    assert_eq!(seconds(format!("PT{fraction}S")), Ok(fraction));
}

#[test]
fn an_exponent_may_add_131072_zeros() {
    let number = Decimal::new(1, 131_072).unwrap();
    assert_eq!(number.to_string(), format!("0.{}1", "0".repeat(131_071)));
}

#[test]
fn nesting_of_24_levels_is_no_reason_to_refuse_a_pattern() {
    let pattern = format!("{}a{}", "(".repeat(24), ")".repeat(24));
    let datatype = Datatype::String.restrict().pattern(&pattern).build().unwrap();
    assert_eq!((datatype.validate("a").is_ok(), datatype.validate("b").is_ok()), (true, false));
}

#[test]
fn a_definition_can_stand_on_256_others_below_each_other() {
    let run = || {
        let mut restriction = SimpleType::from(Datatype::Integer);
        let mut union = SimpleType::from(Datatype::Integer);
        for _ in 0..256 {
            restriction = restriction.restrict().max_inclusive(100).build().unwrap();
            union = SimpleType::union_of([&union]).unwrap();
        }
        for datatype in [&restriction, &union] {
            assert_eq!(datatype.canonicalize("+7").as_deref(), Ok("7"));
            assert!(datatype.validate("many").is_err());
        }
    };
    thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}

#[test]
fn the_levels_of_a_test_and_of_the_unions_around_it_add_up_to_64() {
    // The number is a level, and so is each `not`.
    let test = |levels: usize| format!("{}1{}", "not(".repeat(levels - 1), ")".repeat(levels - 1));
    let unions = |base: SimpleType, count: usize| (0..count).fold(base, |inner, _| SimpleType::union_of([inner]).unwrap());
    let asserted = move |base: SimpleType, levels: usize| base.restrict().assertion(test(levels)).build().unwrap();
    let run = move || {
        for (levels, count) in [(64, 0), (44, 20), (1, 63)] {
            // An odd number of levels has an even number of `not`, so that the test holds.
            let holds = levels % 2 == 1;
            for datatype in [
                asserted(unions(Datatype::Integer.into(), count), levels),
                unions(asserted(Datatype::Integer.into(), levels), count),
            ] {
                assert_eq!(datatype.validate("7").is_ok(), holds, "{levels} and {count}");
                assert_eq!(datatype.contains(&Datatype::Integer.parse("7").unwrap()), Ok(holds), "{levels} and {count}");
            }
        }
    };
    thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}

#[test]
fn a_union_can_have_4096_member_types() {
    let mut member_types = vec![Datatype::Boolean; 4_095];
    member_types.push(Datatype::Date);
    let union = SimpleType::union_of(member_types).unwrap();
    assert!(union.validate("2002-10-10").is_ok());
    // The inner union counts as well as its member types.
    let inner = SimpleType::union_of([Datatype::Boolean; 2_046]).unwrap();
    let day = SimpleType::from(Datatype::Date);
    let union = SimpleType::union_of([&inner, &inner, &day, &day]).unwrap();
    assert!(union.validate("2002-10-10").is_ok());
}

#[test]
fn one_step_can_enumerate_a_million_values() {
    let numbers = Datatype::Integer.restrict().enumeration(0..1_000_000).build().unwrap();
    assert_eq!(numbers.validate("999999"), Ok(()));
    assert!(numbers.validate("1000000").is_err());
}
