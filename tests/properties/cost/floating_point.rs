//! The floating-point numbers, whose checks are beside those of the other numbers.

use crate::cost::{assert_linear, digits};
use xsd_rs::{
    XsdType,
    numeric::{Double, Float},
};

/// Asserts the cost of reading a literal of `T` that has most of its characters in each of its parts.
fn assert_reading<T: XsdType>() {
    let literals: [fn(usize) -> String; 6] = [
        digits,
        |length| format!("-.{}", digits(length)),
        |length| format!("0.{}1", "0".repeat(length)),
        |length| format!("1E-{}5", "0".repeat(length)),
        // The exponent undoes the zeros.
        |length| format!("1{zeros}E-{zeros}{}", length / 2, zeros = "0".repeat(length / 2)),
        |length| format!("{0}E+{0}", digits(length / 2)),
    ];
    for literal in literals {
        let operation = |text: &String| assert!(xsd_rs::parse::<T>(text).is_ok());
        assert_linear(&format!("reading a literal of {}", T::DATATYPE), operation, literal);
    }
}

#[test]
fn reading_a_floating_point_number_is_linear() {
    assert_reading::<Float>();
    assert_reading::<Double>();
}
