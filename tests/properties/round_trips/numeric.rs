//! The numbers.

use crate::round_trips::round_trip;
use xsd_rs::{
    Datatype,
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
};

const SIGNS: &[&str] = &["", "+", "-"];
const INTEGERS: &[&str] = &[
    "0",
    "00",
    "1",
    "0012",
    "127",
    "128",
    "255",
    "256",
    "0065535",
    "2147483648",
    "9223372036854775808",
    "18446744073709551615",
];
const MANTISSAS: &[&str] = &[
    "0",
    "1",
    "1.",
    ".5",
    "1.4",
    "7",
    "2.4",
    "4.9",
    "3.4028235",
    "3.40282357",
    "1.7976931348623157",
    "1.8",
    "123456789012345678901234567890",
    "340282366920938463463374607431768211455",
    "340282366920938463463374607431768211456",
    "0.00000000000000000000000000000000000001",
    "0.000000000000000000000000000000000000001",
    "100.00",
    "INF",
    "NaN",
];
const EXPONENTS: &[&str] = &[
    "",
    "E0",
    "e5",
    "e+05",
    "E-1",
    "E38",
    "E39",
    "E-45",
    "E-46",
    "E308",
    "E309",
    "E-324",
    "E-325",
    "E99999999999999999999",
    "E-99999999999999999999",
];

/// The round trip of each datatype.
pub(super) fn round_trips() -> Vec<(Datatype, usize)> {
    let (digits, numbers) = ("0123456789+-. ", "0123456789+-.EeINFaf ");
    let (integer, decimal, float) = (&[SIGNS, INTEGERS][..], &[SIGNS, MANTISSAS][..], &[SIGNS, MANTISSAS, EXPONENTS][..]);
    let negative = &[&["-"][..], &["0", "1", "12345678901234567890", "340282366920938463463374607431768211456"]][..];
    vec![
        round_trip::<i8>(integer, digits),
        round_trip::<i16>(integer, digits),
        round_trip::<i32>(integer, digits),
        round_trip::<i64>(integer, digits),
        round_trip::<u8>(integer, digits),
        round_trip::<u16>(integer, digits),
        round_trip::<u32>(integer, digits),
        round_trip::<u64>(integer, digits),
        round_trip::<Integer>(integer, digits),
        round_trip::<NonNegativeInteger>(integer, digits),
        round_trip::<PositiveInteger>(integer, digits),
        round_trip::<NonPositiveInteger>(negative, digits),
        round_trip::<NegativeInteger>(negative, digits),
        round_trip::<Decimal>(decimal, digits),
        round_trip::<Float>(float, numbers),
        round_trip::<Double>(float, numbers),
    ]
}
