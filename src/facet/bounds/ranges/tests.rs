use crate::{
    Datatype,
    Value,
    facet::bounds::{Bound, ranges::Ranges},
};
use alloc::vec::Vec;

/// The values of these literals.
fn values(datatype: Datatype, literals: &[&str]) -> Vec<Value> {
    literals.iter().map(|literal| datatype.parse(literal).unwrap()).collect()
}

/// Whether the value is within the bounds by the order of the values.
fn is_within(bounds: &[(Bound, Value)], value: &Value) -> bool {
    let is_kept = |(bound, limit): &(Bound, Value)| value.partial_cmp(limit).is_some_and(|order| bound.allows(order));
    bounds.iter().all(is_kept)
}

/// Goes over every bound, and every two on different sides, with a limit from the literals, and over every value from them. A
/// value in a range is always within the bounds. It returns how many values are within bounds and in no range.
fn left_out(datatype: Datatype, literals: &[&str]) -> usize {
    let values = values(datatype, literals);
    let single = Bound::ALL
        .iter()
        .flat_map(|bound| values.iter().map(|limit| (*bound, limit.clone())))
        .collect::<Vec<_>>();
    let mut left_out = 0;
    for first in &single {
        for second in &single {
            if first.0.is_on_the_side_of(second.0) && first != second {
                continue;
            }
            let bounds = if first == second {
                [first.clone()].to_vec()
            } else {
                [first.clone(), second.clone()].to_vec()
            };
            let ranges = Ranges::between(&bounds);
            for value in &values {
                let is_in_range = ranges.have(value);
                assert!(!is_in_range || is_within(&bounds, value), "{value:?} within {bounds:?}");
                left_out += usize::from(!is_in_range && is_within(&bounds, value));
            }
        }
    }
    left_out
}

#[test]
fn every_decimal_within_the_bounds_is_in_a_range() {
    let literals = [
        "0",
        "1",
        "-1",
        "2",
        "10",
        "99",
        "100",
        "101",
        "-100",
        "0.5",
        "-0.5",
        "0.05",
        "0.51",
        "99.5",
        "99.99",
        "100.01",
        "-99.999",
        "1.000000001",
        "-1.000000001",
        "0.999999999",
        "123456789.123456789",
    ];
    assert_eq!(left_out(Datatype::Decimal, &literals), 0);
    assert_eq!(
        left_out(
            Datatype::Integer,
            &["0", "1", "-1", "2", "255", "256", "18446744073709551615", "-9223372036854775808"]
        ),
        0
    );
}

#[test]
fn a_decimal_of_unusual_size_is_left_to_the_order() {
    let literals = [
        "0.0000000001",
        "-0.0000000001",
        "0",
        "1",
        "170141183460469231731687303715884",
        "170141183460469231731687303715884105727",
        "170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105728",
        "1000000000000000000000000000000000000000000000000",
        "0.00000000000000000000000000000000000000000000001",
    ];
    assert!(left_out(Datatype::Decimal, &literals) > 0);
}

#[test]
fn every_floating_point_number_within_the_bounds_is_in_a_range() {
    let literals = [
        "0", "-0", "1", "-1", "1.5", "1E-45", "-1E-45", "1E30", "-1E30", "3.4E38", "0.1", "INF", "-INF", "NaN",
    ];
    // A bound that excludes an infinite number is left to the order, and nothing is beyond the one with NaN.
    assert!(left_out(Datatype::Double, &literals) > 0);
    assert!(left_out(Datatype::Float, &literals) > 0);
    let finite = literals.split_at(11).0;
    assert_eq!(left_out(Datatype::Double, finite), 0);
    assert_eq!(left_out(Datatype::Float, finite), 0);
}

#[test]
fn a_date_or_time_within_the_bounds_is_in_a_range_when_the_limits_have_no_fraction() {
    let local = [
        "2002-10-10T12:00:00",
        "2002-10-10T12:00:01",
        "2002-10-10T11:59:59.5",
        "2002-10-11T02:00:00",
        "2002-10-11T02:00:01",
        "-0001-01-01T00:00:00",
    ];
    let placed = [
        "2002-10-10T12:00:00Z",
        "2002-10-10T14:00:00+02:00",
        "2002-10-10T12:00:00.5Z",
        "2002-10-09T22:00:00Z",
        "2002-10-09T21:59:59Z",
        "2002-10-11T02:00:01Z",
    ];
    left_out(Datatype::DateTime, &[local, placed].concat());
    let whole = |literals: &[&'static str]| literals.iter().copied().filter(|literal| !literal.contains('.')).collect::<Vec<_>>();
    assert_eq!(left_out(Datatype::DateTime, &whole(&local)), 0);
    assert_eq!(left_out(Datatype::DateTime, &whole(&placed)), 0);
    for (datatype, literals) in [
        (Datatype::Time, ["00:00:00", "12:00:00", "23:59:59", "00:00:01"]),
        (Datatype::Date, ["2002-10-10", "2002-10-11", "1969-12-31", "2100-02-28"]),
        (Datatype::GYearMonth, ["2002-10", "2002-11", "0000-01", "-0001-12"]),
        (Datatype::GYear, ["2002", "2003", "0000", "2147483647"]),
        (Datatype::GMonthDay, ["--02-29", "--03-01", "--12-31", "--01-01"]),
        (Datatype::GDay, ["---01", "---02", "---30", "---31"]),
        (Datatype::GMonth, ["--01", "--02", "--11", "--12"]),
    ] {
        assert_eq!(left_out(datatype, &literals), 0, "{datatype}");
    }
}

#[test]
fn a_duration_in_a_range_is_within_the_bounds() {
    let literals = [
        "PT0S",
        "PT1S",
        "-PT1S",
        "PT0.5S",
        "-PT0.5S",
        "P1D",
        "P28D",
        "P30D",
        "P31D",
        "P32D",
        "P1M",
        "-P1M",
        "P1M1D",
        "P2M",
        "P1Y",
        "P365D",
        "P366D",
        "P367D",
        "P400Y",
        "P146097D",
        "P146100D",
        "P146105D",
        "-P400Y",
        "-P146105D",
        "P4Y",
        "P1461D",
        "P1465D",
        "P1469D",
        "P340282366920938463463374607431768211455D",
    ];
    left_out(
        Datatype::Duration,
        &literals.map(|literal| if literal.len() > 30 { "PT1152921504606846976S" } else { literal }),
    );
    assert_eq!(left_out(Datatype::Duration, &["PT0S", "PT1S", "-PT1S", "P1D", "P28D", "-P400D", "PT36H"]), 0);
}
