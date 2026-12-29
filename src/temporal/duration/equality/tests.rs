use crate::{
    numeric::Decimal,
    temporal::{DayTimeDuration, Duration},
};
use alloc::{string::ToString, vec::Vec};
use core::{
    fmt::{Debug, Display},
    hash::{Hash, Hasher},
};
use std::hash::DefaultHasher;

/// The hash of a value.
fn hash_of(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Asserts for each pair that the two are equal exactly when they have one canonical representation, and that equal ones have one
/// hash. Returns the number of equal pairs of different values in the list.
fn equal_pairs<V: PartialEq + Hash + Debug + Display>(values: &[V]) -> usize {
    let mut count = 0;
    for (place, one) in values.iter().enumerate() {
        for (other_place, other) in values.iter().enumerate() {
            let are_equal = one.to_string() == other.to_string();
            assert_eq!(one == other, are_equal, "{one} and {other}");
            if are_equal {
                assert_eq!(hash_of(one), hash_of(other), "{one} and {other}");
                count += usize::from(place < other_place);
            }
        }
    }
    count
}

#[test]
fn equal_durations_have_one_hash_however_they_are_made() {
    // Zero of either sign, the same seconds with other zeros and in other units, and neighbours that differ in one part.
    let of_seconds = [
        "PT0S",
        "-PT0S",
        "P0D",
        "-PT0.000S",
        "PT1.5S",
        "PT1.50S",
        "PT1.500000000000S",
        "-PT1.5S",
        "PT15S",
        "PT0.15S",
        "P1D",
        "PT24H",
        "PT86400.0S",
        "-P1D",
        "PT86401S",
        "PT18446744073709551616S",
        "PT18446744073709551616.0S",
        "PT18446744073709551617S",
        "PT0.18446744073709551616S",
    ];
    let mut values = of_seconds.map(|literal| literal.parse::<DayTimeDuration>().unwrap()).to_vec();
    // The constructors take a number that has a sign and zeros of its own.
    for seconds in ["0", "-0", "0.00", "1.5", "1.50", "-1.500", "86400", "86400.00"] {
        values.push(DayTimeDuration::from_seconds(seconds.parse::<Decimal>().unwrap()).unwrap());
    }
    assert!(equal_pairs(&values) > 20);

    let mut durations = values.into_iter().map(Duration::from).collect::<Vec<_>>();
    let with_months = [
        "P0M",
        "-P0M",
        "P0Y0M0DT0S",
        "P1Y",
        "P12M",
        "P12MT0S",
        "P12MT0.0S",
        "-P12M",
        "P12MT1S",
        "P12MT1.0S",
        "P12MT0.1S",
        "P13M",
        "P268435456M",
        "P1Y1M",
        "-P1Y1M",
    ];
    durations.extend(with_months.map(|literal| literal.parse::<Duration>().unwrap()));
    for (months, seconds) in [(0, "0"), (0, "-0.0"), (12, "0"), (12, "1.00"), (-12, "0")] {
        durations.push(Duration::from_months_and_seconds(months, seconds.parse::<Decimal>().unwrap()).unwrap());
    }
    assert!(equal_pairs(&durations) > 50);
}
