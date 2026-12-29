//! The numbers.

use crate::cost::{assert_check, assert_linear, digits};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
use xsd_rs::numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger};

#[test]
fn checking_a_number_is_linear() {
    assert_check::<Decimal>(|length| format!("-{0}.{0}", digits(length / 2)));
    assert_check::<Integer>(digits);
    assert_check::<NonNegativeInteger>(digits);
    assert_check::<PositiveInteger>(digits);
    assert_check::<NonPositiveInteger>(|length| format!("-{}", digits(length)));
    assert_check::<NegativeInteger>(|length| format!("-{}", digits(length)));
    assert_check::<u8>(|length| format!("{}255", "0".repeat(length)));
    assert_check::<i64>(|length| format!("-{}9223372036854775808", "0".repeat(length)));
    assert_check::<Float>(|length| format!("{}E-{}", digits(length / 2), digits(length / 2)));
    assert_check::<Double>(|length| format!(".{}E+{}", digits(length / 2), digits(length / 2)));
}

/// Two decimals that differ in their last digit alone.
struct Pair {
    /// The one that ends in 4.
    smaller: Decimal,
    /// The one that ends in 5.
    larger: Decimal,
}

impl Pair {
    /// The two decimals whose literals start with `start`.
    fn new(start: &str) -> Pair {
        let read = |last| xsd_rs::parse(&format!("{start}{last}")).unwrap();
        Pair {
            smaller: read(4),
            larger: read(5),
        }
    }
}

/// The hash of a value under fixed keys.
fn hash(value: &Decimal) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(value)
}

#[test]
fn dec_17_every_operation_is_linear_in_the_digits() {
    let literals: [fn(usize) -> String; 4] = [
        digits,
        |length| format!("0.{}", digits(length)),
        |length| format!("0.{}1", "0".repeat(length)),
        |length| format!("-{0}.{0}", digits(length / 2)),
    ];
    for literal in literals {
        assert_linear("reading a decimal", |text: &String| assert!(xsd_rs::parse::<Decimal>(text).is_ok()), literal);
        let pair = |length| Pair::new(&literal(length));
        assert_linear("the equality", |pair: &Pair| assert_ne!(pair.smaller, pair.larger), pair);
        assert_linear("the order", |pair: &Pair| assert!(pair.smaller.cmp(&pair.larger).is_ne()), pair);
        assert_linear("a hash", |pair: &Pair| assert_ne!(hash(&pair.smaller), hash(&pair.larger)), pair);
        assert_linear("printing", |pair: &Pair| assert!(pair.larger.to_string().ends_with('5')), pair);
        assert_linear("counting digits", |pair: &Pair| assert!(pair.larger.total_digits() > 1), pair);
        assert_linear("the nearest `f64`", |pair: &Pair| assert!(!pair.larger.to_f64_nearest().is_nan()), pair);
    }
    assert_linear("reading an integer", |text: &String| assert!(xsd_rs::parse::<Integer>(text).is_ok()), digits);
    let zeros = |length| format!("-{}7", "0".repeat(length));
    assert_linear("reading zeros", |text: &String| assert_eq!(xsd_rs::parse::<i8>(text), Ok(-7)), zeros);
}

#[test]
fn dec_17_ten_million_digits_are_read_compared_hashed_and_printed() {
    let start = digits(9_999_999);
    let pair = Pair::new(&start);
    assert_eq!(pair.smaller.total_digits(), 10_000_000);
    assert!(pair.smaller < pair.larger && pair.smaller != pair.larger);
    assert!(pair.larger.to_string().strip_suffix('5').is_some_and(|digits| digits == start));
    let again = xsd_rs::parse::<Decimal>(&format!("+00{start}5.000")).unwrap();
    assert!(again == pair.larger && hash(&again) == hash(&pair.larger));
}
