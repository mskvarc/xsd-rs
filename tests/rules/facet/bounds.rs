//! `maxInclusive`, `maxExclusive`, `minExclusive` and `minInclusive`.

use crate::facet::{assert_breaks, assert_refused_by, assert_valid, built, refusal, source};
use xsd_rs::{
    Datatype,
    SimpleType,
    Value,
    definition::{
        DefinitionErrorKind::{FacetConflict, FacetFixed, FacetTooWide, FacetValue as RefusedValue},
        FacetValue,
        Restriction,
    },
    error::ErrorKind,
    facet::FacetKind,
    numeric::{Decimal, Double},
};

/// The restriction with one more bound.
fn with(restriction: Restriction<'_>, facet: FacetKind, bound: impl Into<FacetValue>) -> Restriction<'_> {
    match facet {
        FacetKind::MaxInclusive => restriction.max_inclusive(bound),
        FacetKind::MaxExclusive => restriction.max_exclusive(bound),
        FacetKind::MinExclusive => restriction.min_exclusive(bound),
        FacetKind::MinInclusive => restriction.min_inclusive(bound),
        FacetKind::Length
        | FacetKind::MinLength
        | FacetKind::MaxLength
        | FacetKind::Pattern
        | FacetKind::Enumeration
        | FacetKind::WhiteSpace
        | FacetKind::TotalDigits
        | FacetKind::FractionDigits
        | FacetKind::Assertions
        | FacetKind::ExplicitTimezone => panic!("{facet} is no bound"),
    }
}

/// A datatype with one bound.
fn bounded(base_type: impl Into<SimpleType>, facet: FacetKind, bound: &str) -> SimpleType {
    built(with(base_type.into().restrict(), facet, bound))
}

#[test]
fn bnd_1_a_bound_is_compared_by_the_order_of_the_datatype() {
    // Three literals of each datatype in their order, with an equal one of the second in between.
    let cases = [
        (Datatype::Decimal, "9.99", "10", "+10.0", "10.01"),
        (Datatype::Byte, "-1", "0", "-0", "1"),
        (Datatype::Float, "-INF", "-0", "0E9", "1E-45"),
        (Datatype::Double, "1E300", "INF", "+INF", "INF"),
        (Datatype::Duration, "P1M27D", "P2M", "P0Y2M", "P63D"),
        (Datatype::YearMonthDuration, "-P1M", "P0M", "P0Y", "P1Y"),
        (Datatype::DayTimeDuration, "PT23H", "P1D", "PT24H", "P1DT0.001S"),
        (
            Datatype::DateTime,
            "2002-10-10T11:59:59.999Z",
            "2002-10-10T12:00:00Z",
            "2002-10-10T13:00:00+01:00",
            "2002-10-10T12:00:01Z",
        ),
        (
            Datatype::DateTimeStamp,
            "2002-10-10T00:00:00+14:00",
            "2002-10-10T00:00:00Z",
            "2002-10-09T24:00:00-00:00",
            "2002-10-10T00:00:00-14:00",
        ),
        (Datatype::Time, "11:59:59Z", "12:00:00Z", "13:00:00+01:00", "12:00:00-01:00"),
        (Datatype::Date, "2002-10-09", "2002-10-10", "2002-10-10", "2002-10-11"),
        (Datatype::GYearMonth, "-0001-12", "0000-01", "0000-01", "0000-02"),
        (Datatype::GYear, "-0001", "0000", "0000", "0001"),
        (Datatype::GMonthDay, "--02-28", "--02-29", "--02-29", "--03-01"),
        (Datatype::GDay, "---09", "---10", "---10", "---11"),
        (Datatype::GMonth, "--01", "--02", "--02", "--12"),
    ];
    for (datatype, below, bound, same, above) in cases {
        let largest = bounded(datatype, FacetKind::MaxInclusive, bound);
        assert_valid(&largest, &[below, bound, same]);
        let end = bounded(datatype, FacetKind::MaxExclusive, bound);
        assert_valid(&end, &[below]);
        assert_refused_by(&end, FacetKind::MaxExclusive, &[bound, same, above]);
        let start = bounded(datatype, FacetKind::MinExclusive, bound);
        assert_refused_by(&start, FacetKind::MinExclusive, &[below, bound, same]);
        let smallest = bounded(datatype, FacetKind::MinInclusive, bound);
        assert_valid(&smallest, &[bound, same, above]);
        assert_refused_by(&smallest, FacetKind::MinInclusive, &[below]);
        if above != bound && bound != "INF" {
            assert_refused_by(&largest, FacetKind::MaxInclusive, &[above]);
            assert_valid(&start, &[above]);
        }
    }
}

#[test]
fn bnd_2_a_value_that_cannot_be_compared_with_a_bound_is_refused() {
    let all = [
        FacetKind::MaxInclusive,
        FacetKind::MaxExclusive,
        FacetKind::MinExclusive,
        FacetKind::MinInclusive,
    ];
    let cases = [
        (Datatype::Double, "0", "NaN"),
        (Datatype::Float, "INF", "NaN"),
        (Datatype::Duration, "P1M", "P30D"),
        (Datatype::DateTime, "2002-10-10T12:00:00Z", "2002-10-10T12:00:00"),
        (Datatype::Date, "2002-10-10", "2002-10-10Z"),
        (Datatype::Time, "12:00:00", "12:00:00Z"),
        (Datatype::GDay, "---10Z", "---10"),
    ];
    for (datatype, bound, literal) in cases {
        for facet in all {
            assert_refused_by(&bounded(datatype, facet, bound), facet, &[literal]);
        }
    }
}

#[test]
fn flt_18_a_bound_refuses_nan_and_nan_refuses_everything() {
    for datatype in [Datatype::Float, Datatype::Double] {
        for facet in [
            FacetKind::MaxInclusive,
            FacetKind::MaxExclusive,
            FacetKind::MinExclusive,
            FacetKind::MinInclusive,
        ] {
            assert_refused_by(&bounded(datatype, facet, "1"), facet, &["NaN"]);
            assert_refused_by(&bounded(datatype, facet, "NaN"), facet, &["NaN", "0", "INF", "-INF"]);
        }
    }
}

/// Asserts that the value is none of the base type, for a reason that has nothing to do with the bounds of that type.
#[track_caller]
fn assert_no_value(base_type: &SimpleType, facet: FacetKind, bound: impl Into<FacetValue>) {
    let error = refusal(with(base_type.restrict(), facet, bound));
    assert_eq!((error.kind(), error.facet()), (RefusedValue, Some(facet)), "{error:?}");
    assert_eq!((error.code(), error.index()), (None, None), "{error:?}");
    assert!(error.is_violation(), "{error:?}");
    assert!(source(&error).is_violation(), "{error:?}");
}

/// Asserts that the bound allows more than the one of the base type on the same side.
#[track_caller]
fn assert_too_wide(base_type: &SimpleType, facet: FacetKind, bound: impl Into<FacetValue>) {
    assert_breaks(
        &format!("{facet}-valid-restriction"),
        FacetTooWide,
        facet,
        with(base_type.restrict(), facet, bound),
    );
}

/// Asserts that the bound leaves no value beside the one of the base type on the other side.
#[track_caller]
fn assert_leaves_nothing(base_type: &SimpleType, facet: FacetKind, bound: impl Into<FacetValue>) {
    assert_breaks(
        &format!("{facet}-valid-restriction"),
        FacetConflict,
        facet,
        with(base_type.restrict(), facet, bound),
    );
}

#[test]
fn bnd_3_an_inclusive_bound_is_a_value_of_the_base_type() {
    let integer = SimpleType::from(Datatype::Integer);
    for (facet, bound) in [
        (FacetKind::MaxInclusive, "1.5"),
        (FacetKind::MinInclusive, "many"),
        (FacetKind::MinInclusive, " 1"),
    ] {
        assert_no_value(&integer, facet, bound);
    }
    let byte = SimpleType::from(Datatype::Byte);
    assert_too_wide(&byte, FacetKind::MaxInclusive, 128);
    assert_too_wide(&byte, FacetKind::MinInclusive, -129);
    // A facet that is no bound can refuse the value too.
    let tenths = built(Datatype::Decimal.restrict().fraction_digits(1));
    assert_no_value(&tenths, FacetKind::MaxInclusive, "1.25");
    assert_no_value(&tenths, FacetKind::MaxInclusive, Decimal::new(125, 2).unwrap());
    assert_eq!(built(tenths.restrict().max_inclusive("1.5")).validate("1.4"), Ok(()));
    let few = built(Datatype::Integer.restrict().enumeration([1, 5]));
    assert_no_value(&few, FacetKind::MaxInclusive, 4);
    let even = built(Datatype::Integer.restrict().assertion("$value mod 2 = 0"));
    assert_no_value(&even, FacetKind::MaxInclusive, 5);
    assert!(even.restrict().max_inclusive(6).build().is_ok());
}

#[test]
fn bnd_3_a_pattern_of_the_base_type_says_nothing_about_a_bound() {
    let price = built(Datatype::Decimal.restrict().min_inclusive(0).fraction_digits(2).pattern(r"[0-9]+\.[0-9]{2}"));
    let hundred = Value::from(100);
    let cheap = [
        price.restrict().max_inclusive(100),
        price.restrict().max_inclusive("100"),
        price.restrict().max_inclusive("100.00"),
        price.restrict().max_inclusive(Decimal::from(100)),
        price.restrict().max_inclusive(price.parse("100.00").unwrap()),
    ];
    for step in cheap {
        let cheap = built(step);
        assert_eq!(cheap.facets().max_inclusive(), Some(&hundred));
        assert_valid(&cheap, &["100.00", "0.00"]);
        assert_refused_by(&cheap, FacetKind::MaxInclusive, &["100.01"]);
        assert_refused_by(&cheap, FacetKind::Pattern, &["100", "7.5"]);
    }
    let positive = built(price.restrict().min_exclusive(0).max_exclusive(100));
    assert_valid(&positive, &["0.01", "99.99"]);
    // The facets about values are asked all the same, and so is the built-in datatype.
    assert_no_value(&price, FacetKind::MaxInclusive, "1.125");
    assert_no_value(&price, FacetKind::MaxInclusive, " 1");
    assert_no_value(&price, FacetKind::MaxInclusive, Double::new(1.0));
    assert_leaves_nothing(&price, FacetKind::MaxInclusive, -1);
    let digit = built(Datatype::Integer.restrict().pattern("[0-9]"));
    assert_no_value(&digit, FacetKind::MaxInclusive, "5.0");
    assert!(digit.restrict().max_inclusive(10).build().is_ok());
    // Section 4.3.5.3 wants a literal of the base type for an enumerated value.
    assert_eq!(refusal(price.restrict().enumeration([100])).kind(), RefusedValue);
}

#[test]
fn bnd_4_an_exclusive_bound_may_repeat_that_of_the_base_type() {
    let base = built(Datatype::Decimal.restrict().min_exclusive(0).max_exclusive(100));
    let same = built(base.restrict().min_exclusive("0.0").max_exclusive(Decimal::from(100)));
    assert_valid(&same, &["0.1", "99.9"]);
    assert_refused_by(&same, FacetKind::MaxExclusive, &["100"]);
    assert_too_wide(&base, FacetKind::MaxInclusive, 100);
    assert_too_wide(&base, FacetKind::MinInclusive, 0);
    assert_too_wide(&base, FacetKind::MaxExclusive, "100.1");
    assert_too_wide(&base, FacetKind::MinExclusive, "-0.1");
    // The bound on the other side is no value either, and the facet has another one.
    assert_leaves_nothing(&base, FacetKind::MaxExclusive, 0);
    let nothing = built(Datatype::Double.restrict().max_exclusive("NaN"));
    assert!(nothing.restrict().max_exclusive("NaN").build().is_ok());
}

#[test]
fn bnd_5_a_bound_has_the_primitive_datatype_of_the_base_type() {
    let decimal = SimpleType::from(Datatype::Decimal);
    let one = Double::new(1.0);
    assert_no_value(&decimal, FacetKind::MaxInclusive, one);
    assert_no_value(&SimpleType::from(Datatype::Float), FacetKind::MinExclusive, one);
    assert_no_value(&decimal, FacetKind::MinInclusive, Datatype::NmTokens.parse("1 2").unwrap());
    let error = refusal(decimal.restrict().max_inclusive(one));
    assert_eq!(source(&error).kind(), ErrorKind::ValueSpace);
}

#[test]
fn bnd_6_the_bounds_of_a_datatype_leave_room_between_them() {
    let decimal = || Datatype::Decimal.restrict();
    let conflict = |code, facet, restriction| assert_breaks(code, FacetConflict, facet, restriction);
    let code = "minInclusive-less-than-equal-to-maxInclusive";
    conflict(code, FacetKind::MaxInclusive, decimal().min_inclusive(2).max_inclusive(1));
    assert_valid(&built(decimal().min_inclusive(1).max_inclusive(1)), &["1"]);
    let code = "minExclusive-less-than-equal-to-maxExclusive";
    conflict(code, FacetKind::MaxExclusive, decimal().min_exclusive(2).max_exclusive(1));
    assert_refused_by(&built(decimal().min_exclusive(1).max_exclusive(1)), FacetKind::MaxExclusive, &["1"]);
    let code = "minExclusive-less-than-maxInclusive";
    conflict(code, FacetKind::MinExclusive, decimal().min_exclusive(1).max_inclusive(1));
    conflict(code, FacetKind::MinExclusive, decimal().min_exclusive(2).max_inclusive(1));
    let code = "minInclusive-less-than-maxExclusive";
    conflict(code, FacetKind::MinInclusive, decimal().min_inclusive(1).max_exclusive(1));
    conflict(code, FacetKind::MinInclusive, decimal().min_inclusive(2).max_exclusive(1));
    conflict(
        "maxInclusive-maxExclusive",
        FacetKind::MaxExclusive,
        decimal().max_inclusive(1).max_exclusive(2),
    );
    conflict(
        "minInclusive-minExclusive",
        FacetKind::MinExclusive,
        decimal().min_exclusive(1).min_inclusive(2),
    );
    // Two steps may give the two facets, and both of them hold.
    let base = built(decimal().max_exclusive(10));
    let both = built(base.restrict().max_inclusive(5));
    assert_eq!(both.facets().max_exclusive(), Some(&Value::from(10_u8)));
    assert_refused_by(&both, FacetKind::MaxInclusive, &["6", "10"]);
}

#[test]
fn bnd_7_a_largest_value_is_between_the_bounds_of_the_base_type() {
    let closed = built(Datatype::Integer.restrict().min_inclusive(1).max_inclusive(9));
    let open = built(Datatype::Integer.restrict().min_exclusive(0).max_exclusive(10));
    for base in [&closed, &open] {
        assert_too_wide(base, FacetKind::MaxInclusive, 10);
        assert_leaves_nothing(base, FacetKind::MaxInclusive, 0);
        for bound in [1, 9] {
            assert!(base.restrict().max_inclusive(bound).build().is_ok());
        }
    }
}

#[test]
fn bnd_8_an_end_is_between_the_bounds_of_the_base_type() {
    let closed = built(Datatype::Integer.restrict().min_inclusive(1).max_inclusive(9));
    let open = built(Datatype::Integer.restrict().min_exclusive(0).max_exclusive(10));
    assert_too_wide(&closed, FacetKind::MaxExclusive, 10);
    assert_too_wide(&open, FacetKind::MaxExclusive, 11);
    assert_leaves_nothing(&open, FacetKind::MaxExclusive, 0);
    assert_leaves_nothing(&closed, FacetKind::MaxExclusive, 0);
    // The smallest value is one of the base type, and nothing would be left below it.
    assert_leaves_nothing(&closed, FacetKind::MaxExclusive, 1);
    assert!(closed.restrict().max_exclusive(9).build().is_ok());
    assert!(open.restrict().max_exclusive(10).build().is_ok());
}

#[test]
fn bnd_9_a_start_is_between_the_bounds_of_the_base_type() {
    let closed = built(Datatype::Integer.restrict().min_inclusive(1).max_inclusive(9));
    let open = built(Datatype::Integer.restrict().min_exclusive(0).max_exclusive(10));
    assert_too_wide(&closed, FacetKind::MinExclusive, 0);
    assert_too_wide(&open, FacetKind::MinExclusive, -1);
    assert_leaves_nothing(&open, FacetKind::MinExclusive, 10);
    assert_leaves_nothing(&closed, FacetKind::MinExclusive, 10);
    assert_leaves_nothing(&closed, FacetKind::MinExclusive, 9);
    assert!(closed.restrict().min_exclusive(1).build().is_ok());
    assert!(open.restrict().min_exclusive(0).build().is_ok());
}

#[test]
fn bnd_10_a_smallest_value_is_between_the_bounds_of_the_base_type() {
    let closed = built(Datatype::Integer.restrict().min_inclusive(1).max_inclusive(9));
    let open = built(Datatype::Integer.restrict().min_exclusive(0).max_exclusive(10));
    for base in [&closed, &open] {
        assert_too_wide(base, FacetKind::MinInclusive, 0);
        assert_leaves_nothing(base, FacetKind::MinInclusive, 10);
        for bound in [1, 9] {
            assert!(base.restrict().min_inclusive(bound).build().is_ok());
        }
    }
}

#[test]
fn a_bound_beyond_both_sides_of_the_base_type_is_measured_by_its_own_side() {
    // No number is above 5 and below 5, and 5 itself breaks the rule about each of the two.
    let without_values = built(Datatype::Decimal.restrict().min_exclusive(5).max_exclusive(5));
    assert_too_wide(&without_values, FacetKind::MaxInclusive, 5);
    assert_too_wide(&without_values, FacetKind::MinInclusive, 5);
}

#[test]
fn bnd_12_bounds_that_cannot_be_compared_contradict_nothing() {
    let term = built(Datatype::Duration.restrict().min_inclusive("P1M").max_inclusive("P30D"));
    assert_refused_by(&term, FacetKind::MaxInclusive, &["P1M"]);
    assert_refused_by(&term, FacetKind::MinInclusive, &["P30D"]);
    let duration = || Datatype::Duration.restrict();
    assert!(duration().min_exclusive("P1M").max_exclusive("P30D").build().is_ok());
    assert!(duration().min_exclusive("P1M").max_inclusive("P30D").build().is_ok());
    assert!(duration().min_inclusive("P1M").max_exclusive("P30D").build().is_ok());
    assert!(Datatype::Double.restrict().min_inclusive("NaN").max_inclusive("0").build().is_ok());
    // A bound of the base type refuses what cannot be compared with it, so no restriction has such a bound.
    let month = built(duration().max_exclusive("P1M"));
    assert_no_value(&month, FacetKind::MaxInclusive, "P30D");
    assert!(month.restrict().max_inclusive("P27D").build().is_ok());
}

#[test]
fn a_bound_and_a_length_beyond_those_of_the_base_type_are_of_one_kind() {
    let text = built(Datatype::Token.restrict().max_length(5));
    assert_eq!(refusal(text.restrict().max_length(9)).kind(), FacetTooWide);
    let number = built(Datatype::Integer.restrict().max_inclusive(100));
    assert_eq!(refusal(number.restrict().max_inclusive(200)).kind(), FacetTooWide);
    // Fixed, the facet has one value, whether another one is less or more or belongs to the base type at all.
    let fixed = built(number.restrict().max_inclusive(100).fix(FacetKind::MaxInclusive));
    for bound in ["50", "200", "50.5"] {
        let error = refusal(fixed.restrict().max_inclusive(bound));
        assert_eq!((error.kind(), error.code()), (FacetFixed, None), "{bound}");
    }
    assert_eq!(refusal(fixed.restrict().max_inclusive("many")).kind(), RefusedValue);
    let open = built(Datatype::Decimal.restrict().max_exclusive(100).fix(FacetKind::MaxExclusive));
    assert!(open.restrict().max_exclusive("100.0").build().is_ok());
    assert_eq!(refusal(open.restrict().max_exclusive(101)).kind(), FacetFixed);
}

#[test]
fn a_bound_beyond_both_ends_of_the_base_type_is_told_of_the_one_on_its_side() {
    // The base type has no value, so each bound is beyond both of its bounds.
    let empty = built(Datatype::Decimal.restrict().min_exclusive(5).max_exclusive(5));
    for facet in [FacetKind::MaxInclusive, FacetKind::MinInclusive] {
        assert_eq!(refusal(with(empty.restrict(), facet, 5)).kind(), FacetTooWide, "{facet}");
    }
}

#[test]
fn bounds_of_integers_hold_at_both_ends_of_128_bits() {
    let of = |facet, bound: i128| bounded(Datatype::Integer, facet, &bound.to_string());
    let (least, greatest) = (i128::MIN.to_string(), i128::MAX.to_string());
    let (below, above) = ("-170141183460469231731687303715884105729", "170141183460469231731687303715884105728");
    // Each bound with a literal that it allows and one that it refuses, both next to the bound.
    for (facet, bound, allowed, refused) in [
        (FacetKind::MaxInclusive, i128::MAX, greatest.as_str(), above),
        (FacetKind::MaxInclusive, i128::MIN, &least, "-170141183460469231731687303715884105727"),
        (FacetKind::MaxExclusive, i128::MIN, below, &least),
        (FacetKind::MaxExclusive, i128::MAX, "170141183460469231731687303715884105726", &greatest),
        (FacetKind::MinExclusive, i128::MAX, above, &greatest),
        (FacetKind::MinExclusive, i128::MIN, "-170141183460469231731687303715884105727", &least),
        (FacetKind::MinInclusive, i128::MIN, &least, below),
        (FacetKind::MinInclusive, i128::MAX, &greatest, "170141183460469231731687303715884105726"),
    ] {
        let simple_type = of(facet, bound);
        assert_valid(&simple_type, &[allowed]);
        assert_refused_by(&simple_type, facet, &[refused]);
    }
    // Two bounds on one side, a bound with more digits than 128 bits hold, and a number with a fraction.
    let steps = built(of(FacetKind::MaxInclusive, 100).restrict().max_exclusive(50));
    assert_refused_by(&steps, FacetKind::MaxExclusive, &["50", "100"]);
    assert_refused_by(&steps, FacetKind::MaxInclusive, &["101"]);
    let large = "9".repeat(50);
    let large = built(Datatype::Integer.restrict().min_inclusive(0).max_inclusive(&large));
    assert_valid(&large, &["0", &"9".repeat(50)]);
    assert_refused_by(&large, FacetKind::MinInclusive, &["-1"]);
    let whole = built(Datatype::Decimal.restrict().fraction_digits(0).min_inclusive(1).max_inclusive(9));
    assert_refused_by(&whole, FacetKind::MaxInclusive, &["9.5"]);
    assert_refused_by(&whole, FacetKind::FractionDigits, &["1.5"]);
    assert_valid(&whole, &["1.0", "9"]);
}

#[test]
fn a_message_says_that_a_value_cannot_be_compared_with_a_bound() {
    for (datatype, bound, literal) in [
        (Datatype::Date, "2030-12-31", "2030-12-31Z"),
        (Datatype::Duration, "P1M", "P30D"),
        (Datatype::Double, "0", "NaN"),
    ] {
        let simple_type = bounded(datatype, FacetKind::MaxInclusive, bound);
        assert_refused_by(&simple_type, FacetKind::MaxInclusive, &[literal]);
        let error = simple_type.validate(literal).unwrap_err();
        let reason = format!(
            "the largest value is {}, which cannot be compared with the value",
            simple_type.parse(bound).unwrap()
        );
        assert_eq!(error.reason().to_string(), reason, "{literal:?}");
    }
}
