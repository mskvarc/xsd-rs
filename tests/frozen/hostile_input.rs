//! That no text harms the program that reads it.

use std::{
    hint::black_box,
    thread,
    time::{Duration, Instant},
};
use xsd_rs::{Context, Datatype, Value};

/// Runs every operation of a datatype on a text, and those on its value where it has one.
fn run_all(datatype: Datatype, text: &str, context: &Context<'_>) {
    let checked = datatype.validate(text).is_ok();
    let canonical = datatype.canonicalize(text).is_ok();
    assert!(checked || !canonical, "{datatype}");
    black_box(datatype.normalize_white_space(text));
    if let Ok(typed) = datatype.parse_typed_in(text, context) {
        assert!(checked, "{datatype}");
        let value = typed.value();
        black_box((typed.to_string(), value.to_string(), value.identity_key(), value.equality_key()));
        let again = value.clone();
        black_box((*value == again, *value <= again, value.identical(&again)));
        black_box((datatype.contains(value).is_ok(), datatype.canonical_text(value).is_ok()));
    }
    if let Err(error) = datatype.parse_in(text, context) {
        assert!(error.position().is_none_or(|position| position <= text.len()), "{datatype}");
        black_box((error.to_string(), format!("{error:?}")));
    }
}

/// Texts that start as literals of many datatypes do and go wrong, or go on for long.
fn texts() -> Vec<String> {
    let starts = [
        "",
        "-",
        "+",
        ".",
        "1",
        "-1",
        "1.5E3",
        "1E-",
        "INF",
        "2002-10-10",
        "2002-10-10T12:00:00",
        "24:00:00",
        "P1Y2M3DT4H5M6.7S",
        "PT",
        "--02-29",
        "---31",
        "p:a",
        "a b",
        "AQ==",
        "0F",
        "true",
        "en-US",
    ];
    let ends = ["", "\0", " ", "\u{e9}", "\u{10ffff}", ":", "Z", "+14:00", "+14:01", "."];
    let short = starts.iter().flat_map(|start| ends.iter().map(move |end| format!("{start}{end}")));
    let parts = ["0", "9", "-", " ", "a ", "a:", ".", "E9", "P1", "(", "\u{e9}", "\u{ffff}", "AQID "];
    let long = parts.iter().map(|part| part.repeat(20_000));
    let zeros = "0".repeat(20_000);
    let numbers = [
        "1E{}1",
        "1E-{}1",
        "{}9",
        "0.{}1",
        "1.{}",
        "P{}1Y",
        "PT0.{}1S",
        "12:00:00.{}1",
        "2002-10-10T12:00:00.{}Z",
        "1{}-01-01",
    ];
    short.chain(long).chain(numbers.iter().map(|number| number.replace("{}", &zeros))).collect()
}

#[test]
fn no_text_panics_or_overflows_a_stack_of_one_megabyte() {
    let run = || {
        let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
        for text in texts() {
            for datatype in Datatype::all() {
                run_all(datatype, &text, &context);
            }
        }
    };
    thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}

/// Makes a literal of about this length.
type Literal = fn(usize) -> String;

/// Literals of any length for one datatype of each kind.
const LITERALS: &[(Datatype, Literal)] = &[
    (Datatype::String, |length| "a\t".repeat(length / 2)),
    (Datatype::Token, |length| "ab".repeat(length / 2)),
    (Datatype::Decimal, |length| format!("0.{}", "9".repeat(length))),
    (Datatype::Integer, |length| "9".repeat(length)),
    (Datatype::UnsignedByte, |length| format!("{}7", "0".repeat(length))),
    (Datatype::Double, |length| format!("{}E-5", "9".repeat(length))),
    (Datatype::DateTime, |length| format!("2002-10-10T12:00:00.5{}", "0".repeat(length))),
    (Datatype::Duration, |length| format!("P{}1M", "0".repeat(length))),
    (Datatype::HexBinary, |length| "0f".repeat(length / 2)),
    (Datatype::Base64Binary, |length| "AQID".repeat(length / 4)),
    (Datatype::AnyUri, |length| "a b".repeat(length / 3)),
    (Datatype::NmTokens, |length| format!("a{}", " b".repeat(length / 2))),
];

/// The time of the shortest of several runs. Other work on the machine can only slow a run down.
fn shortest(operation: &dyn Fn()) -> Duration {
    let run = || {
        let start = Instant::now();
        operation();
        start.elapsed()
    };
    (0..7).map(|_| run()).min().unwrap().max(Duration::from_nanos(1))
}

/// Asserts that an operation takes about as long for one input as for eight inputs of an eighth of its length.
///
/// Linear work gives 1 and quadratic work 8. The two runs are about as long, so other work on the machine interrupts one as
/// often as the other. A bad ratio is measured again.
fn assert_linear<I>(name: &str, prepare: impl Fn(usize) -> I, operation: impl Fn(&I)) {
    let (short, long) = (prepare(1 << 13), prepare(1 << 16));
    let one = || operation(black_box(&long));
    let eight = || (0..8).for_each(|_| operation(black_box(&short)));
    let ratio = || shortest(&one).as_secs_f64() / shortest(&eight).as_secs_f64();
    assert!((0..20).any(|_| ratio() < 3.0), "{name}");
}

#[test]
fn the_time_of_an_operation_is_linear_in_the_length_of_the_literal() {
    for (datatype, literal) in LITERALS {
        assert_linear(&format!("validate for {datatype}"), literal, |text| assert!(datatype.validate(text).is_ok()));
        assert_linear(&format!("parse for {datatype}"), literal, |text| assert!(datatype.parse(text).is_ok()));
        assert_linear(&format!("canonicalize for {datatype}"), literal, |text| {
            assert!(datatype.canonicalize(text).is_ok());
        });
        let refused = |length| format!("{}\0", literal(length));
        assert_linear(&format!("a refusal for {datatype}"), refused, |text| assert!(datatype.validate(text).is_err()));
        let pair = |length| [literal(length), literal(length)].map(|text| datatype.parse(&text).unwrap());
        let relate = |[one, other]: &[Value; 2]| assert!(one == other && one.identical(other) && one <= other);
        assert_linear(&format!("the relations for {datatype}"), pair, relate);
        let write = |[one, other]: &[Value; 2]| assert!(one.to_string() == other.to_string() && one.equality_key() == other.equality_key());
        assert_linear(&format!("a text and a key for {datatype}"), pair, write);
    }
}
