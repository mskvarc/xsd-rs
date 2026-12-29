//! That the work on a literal and on a pattern grows no faster than its length.

mod binary;
#[cfg(feature = "assertions")]
mod definition;
mod dispatch;
mod floating_point;
mod numeric;
#[cfg(feature = "patterns")]
mod pattern;
#[cfg(feature = "serde")]
mod serialization;
mod temporal;
mod text;

use std::{
    hint::black_box,
    time::{Duration, Instant},
};
use xsd_rs::{XsdType, literal::Lexical};

/// The bytes of the short text. The long one has eight times as many.
const LENGTH: usize = 1 << 13;

/// Asserts that `operation` takes about as long for the input that `prepare` makes of eight times a length as for eight inputs
/// of that length.
///
/// Linear work gives 1 and quadratic work 8, so the bound of 3 is far from both. Both runs are about as long, so other work on
/// the machine meets both alike. A bad ratio is measured again.
fn assert_linear<I>(name: &str, operation: impl Fn(&I), prepare: impl Fn(usize) -> I) {
    let (short, long) = (prepare(LENGTH), prepare(8 * LENGTH));
    let eight_times = |short: &I| (0..8).for_each(|_| operation(black_box(short)));
    let mut ratios = Vec::new();
    for _ in 0..20 {
        let ratio = shortest(&operation, &long).as_secs_f64() / shortest(&eight_times, &short).as_secs_f64();
        if ratio < 3.0 {
            return;
        }
        ratios.push(ratio);
    }
    panic!("{name} takes {ratios:.1?} times as long for one input as for eight of an eighth of its length");
}

/// The time of the shortest of several runs. Other work on the machine can only slow a run down.
fn shortest<I: ?Sized>(operation: &impl Fn(&I), input: &I) -> Duration {
    let run = || {
        let start = Instant::now();
        operation(black_box(input));
        start.elapsed()
    };
    (0..7).map(|_| run()).min().unwrap_or_default().max(Duration::from_nanos(1))
}

/// Asserts that `operation` takes about as long for two literals of one length.
fn assert_alike(operation: &dyn Fn(&str), literal: &str, other: &str) {
    let many = |literal: &str| (0..200).for_each(|_| operation(black_box(literal)));
    let ratios = (0..20).map(|_| shortest(&many, literal).as_secs_f64() / shortest(&many, other).as_secs_f64());
    let ratios = ratios.take_while(|ratio| *ratio > 3.0).collect::<Vec<_>>();
    assert!(ratios.len() < 20, "{literal:?} takes {ratios:.1?} times as long as {other:?}");
}

/// Asserts the cost of the check of a literal of `T`, which `text` makes valid at any length.
fn assert_check<T: XsdType>(text: impl Fn(usize) -> String) {
    let operation = |text: &String| assert!(Lexical::<T>::new(text).is_ok());
    assert_linear(&format!("a check for {}", T::DATATYPE), operation, text);
}

/// So many digits.
fn digits(length: usize) -> String {
    "1234567890".chars().cycle().take(length).collect()
}
