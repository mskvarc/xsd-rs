//! The memory for compiling a regular expression, against the documentation of `Limits::pattern_size`.
//!
//! The crate adds up what the parts of an expression take, by numbers that were measured with one version of the crate
//! `regex`. These tests count every byte, so they fail when another version takes more.
//!
//! The allocator of `allocation-counter` cannot grow an allocation in place. It allocates, copies and frees, so a vector that
//! grows counts with its old and its new memory at once. No allocator is asked for more than that, and a bound that holds
//! here holds with every other one.

mod appending;

use allocation_counter::{AllocationInfo, measure};
use xsd_rs::{Datatype, definition::Limits};

/// The limit for the size of a pattern in most of these tests, in bytes. A repeated `ab?` is the worst expression, and it
/// uses this limit up just after the vectors of its syntax tree have doubled.
const SIZE: u64 = 400 << 10;

/// How many times the limit the memory can be at most, as `Limits::pattern_size` says.
const FACTOR: u64 = 7;

/// The bytes that the tables for a character class can take in addition, whatever the limit is, as `Limits::pattern_size`
/// says.
const TABLES: u64 = 320_000;

/// The bytes that the crate charges for a character, which is the cheapest part. It bounds the number of parts within a
/// limit.
const SMALLEST_PART: u64 = 128;

/// Expressions that XSD has, one for each kind of part. Some have a character next to the part. The crate `regex` joins
/// characters in a row to one node of its syntax tree, and it cannot do that when another part stands between them.
const PATTERNS: [&str; 41] = [
    "a",
    "é",
    "[a-c]",
    "[^a-c]",
    ".",
    r"\s",
    r"\S",
    r"\i",
    r"\I",
    r"\c",
    r"\C",
    r"\d",
    r"\D",
    r"\w",
    r"\W",
    r"\p{Lu}",
    r"\P{L}",
    r"\p{Cn}",
    r"\p{IsGreek}",
    r"\P{IsGreek}",
    "()",
    "(a)",
    "|",
    "a|",
    "a*",
    "a?",
    "a{2}",
    "a{0}",
    "()*",
    "(a|b)?",
    "[a-[b]]",
    "[a-z-[aeiou]]",
    "a[bc]",
    "a()",
    "a(b)",
    "a(b|)",
    "ab?",
    "éb*",
    "ab{2,3}",
    "ab?|",
    "a()*",
];

/// Expressions that are compiled in another way for XPath, each with its flags. Most have a part that only XPath has.
const XPATH_EXPRESSIONS: [(&str, &str); 23] = [
    ("^", ""),
    ("$", ""),
    ("^", "m"),
    ("$", "m"),
    ("^$", ""),
    ("a^", ""),
    ("a$", ""),
    ("a^", "m"),
    ("a$", "m"),
    ("a^*", ""),
    ("()", ""),
    ("(a)", ""),
    ("()^", ""),
    ("a()", ""),
    ("a(b)", ""),
    ("a(b|)", ""),
    ("a()*", ""),
    ("a*?", ""),
    ("ab?", ""),
    ("ab??", ""),
    ("éb*?", ""),
    ("k", "i"),
    ("[a-z]", "i"),
];

/// Expressions that are short and compile to something large. The `N` stands for a number of repetitions.
const REPETITIONS: [&str; 8] = ["a{N}", r"\w{N}", "(a?){N}", "[a-z]{N}", ".{N}", "(ab|c){N}", "(a|b*){N}", "a{0,N}"];

/// Counts the memory for compiling a pattern under a limit, whether it is accepted or not.
fn compile(pattern: &str, size: u64) -> AllocationInfo {
    let restriction = Datatype::String.restrict().pattern(pattern).limits(Limits::new().pattern_size(size));
    measure(|| drop(restriction.build()))
}

/// Counts the memory for compiling an expression of XPath under a limit, whether it is accepted or not.
fn compile_xpath(expression: &str, flags: &str, size: u64) -> AllocationInfo {
    let test = format!("matches($value, '{expression}', '{flags}')");
    let restriction = Datatype::String.restrict().assertion(test.as_str()).limits(Limits::new().pattern_size(size));
    measure(|| drop(restriction.build()))
}

/// The most memory that an expression takes which repeats a unit any number of times. `compile` gets the number.
///
/// The memory for the syntax tree is largest for the longest expression that the crate hands to `regex`. That one is found by
/// the number of allocations, since a syntax tree has at least one for each unit. A shorter expression leaves more memory for
/// the compiled form, so some of them are tried too.
fn peak(size: u64, compile: impl Fn(usize) -> AllocationInfo) -> u64 {
    let (mut longest, mut too_long) = (0, usize::try_from(FACTOR * size / SMALLEST_PART).unwrap());
    while too_long - longest > 1 {
        let count = longest.midpoint(too_long);
        if compile(count).count_total > count as u64 {
            longest = count;
        } else {
            too_long = count;
        }
    }
    let counts = (1..=8).map(|eighth| (longest * eighth).div_ceil(8));
    counts.map(|count| compile(count).bytes_max).max().unwrap()
}

#[test]
fn a_pattern_of_any_parts_takes_at_most_seven_times_the_limit() {
    for unit in PATTERNS {
        let peak = peak(SIZE, |count| compile(&unit.repeat(count), SIZE));
        assert!(peak <= FACTOR * SIZE, "{unit}: {peak} bytes");
    }
    // The members of one class, none of which is next to another one.
    let class = |count: u32| (0..count).filter_map(|index| char::from_u32(0x4e00 + 2 * index)).collect::<String>();
    let peak = peak(SIZE, |count| compile(&format!("[{}]", class(count.try_into().unwrap())), SIZE));
    assert!(peak <= FACTOR * SIZE, "a class of many ranges: {peak} bytes");
}

#[test]
fn an_expression_of_xpath_takes_at_most_seven_times_the_limit() {
    let mut most = 0;
    for (unit, flags) in XPATH_EXPRESSIONS {
        let peak = peak(SIZE, |count| compile_xpath(&unit.repeat(count), flags, SIZE));
        assert!(peak <= FACTOR * SIZE, "{unit} with the flags {flags:?}: {peak} bytes");
        most = most.max(peak);
    }
    // A syntax tree is smaller where a pointer has 32 bits, and no expression comes close to the bound there.
    assert!(
        cfg!(target_pointer_width = "32") || most > (FACTOR - 1) * SIZE,
        "the documentation can promise less than {FACTOR} times the limit, for {most} bytes"
    );
}

#[test]
fn a_repetition_takes_at_most_seven_times_the_limit() {
    for expression in REPETITIONS {
        let (mut accepted, mut refused) = (0, 100_000);
        // The memory is largest close to the largest number that fits, which these steps approach from both sides.
        while refused - accepted > 1 {
            let count = u32::midpoint(accepted, refused);
            let restriction = Datatype::String
                .restrict()
                .pattern(&expression.replace('N', &count.to_string()))
                .limits(Limits::new().pattern_size(SIZE));
            let mut is_accepted = false;
            let memory = measure(|| is_accepted = restriction.build().is_ok());
            assert!(memory.bytes_max <= FACTOR * SIZE, "{expression} for {count}: {memory:?}");
            if is_accepted {
                accepted = count;
            } else {
                refused = count;
            }
        }
    }
}

#[test]
fn a_small_limit_adds_only_the_tables_for_a_character_class() {
    let size = 4 << 10;
    for unit in PATTERNS {
        let peak = peak(size, |count| compile(&unit.repeat(count), size));
        assert!(peak <= FACTOR * size + TABLES, "{unit}: {peak} bytes");
    }
}
