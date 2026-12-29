//! `xs:float` and `xs:double` against the canonical mappings of the Recommendation in exact arithmetic.

use crate::{
    canonical_map::{DOUBLE, Decade, FLOAT},
    middle::Middles,
    random::random,
    share::share,
};
use std::{borrow::Cow, fmt::Write};
use xsd_rs::{
    Datatype,
    XsdType,
    numeric::{Double, Float},
};

/// The significands of one exponent that a run takes. Those of a debug build are a sample.
const STEP: usize = if cfg!(debug_assertions) { 4_093 } else { 1 };

/// The random doubles of one part, and the parts.
const RANDOM: (u32, u32) = if cfg!(debug_assertions) { (50, 100) } else { (10_000, 1_000) };

/// The values of one exponent beside whose middles a run reads literals.
const MIDDLES: u32 = if cfg!(debug_assertions) { 20 } else { 2_000 };

/// Asserts that a value and its negative print as `expected`, and that the text reads as the value.
fn assert_text<T: Copy + XsdType>(value: T, negative: T, expected: &str, text: &mut String) {
    text.clear();
    write!(text, "{negative}").unwrap();
    assert_eq!(text.strip_prefix('-'), Some(expected), "{negative:?}");
    assert!(xsd_rs::parse::<T>(text).is_ok_and(|read| read.identical(&negative)), "{text}");
    text.clear();
    write!(text, "{value}").unwrap();
    assert_eq!(text, expected, "{value:?}");
    assert!(xsd_rs::parse::<T>(text).is_ok_and(|read| read.identical(&value)), "{text}");
}

/// Asserts the texts of a finite double above zero and of its negative.
fn assert_double(number: f64) {
    let fraction = number.to_bits() % (1 << 52);
    let (significand, exponent) = match i32::try_from(number.to_bits() >> 52).unwrap() {
        0 => (fraction, DOUBLE.least_exponent),
        biased => (fraction + (1 << 52), DOUBLE.least_exponent - 1 + biased),
    };
    let mut expected = String::new();
    Decade::<13>::of(&DOUBLE, significand, exponent).write(significand, &mut expected);
    assert_text(Double::new(number), Double::new(-number), &expected, &mut String::new());
}

#[test]
fn every_float_has_the_text_of_the_recommendation_and_reads_back() {
    share("every float", 255, |biased| {
        let (mut expected, mut text) = (String::new(), String::new());
        // Those without an exponent of their own are the zeros and the subnormal values.
        let (first, implied) = if biased == 0 { (1, 0) } else { (0, 1 << 23) };
        let exponent = FLOAT.least_exponent - 1 + biased.max(1).cast_signed();
        let mut decade = Decade::<3>::of(&FLOAT, u64::from(implied + first), exponent);
        for fraction in (first..1 << 23).step_by(STEP) {
            let significand = u64::from(implied + fraction);
            if !decade.holds(significand) {
                decade = Decade::of(&FLOAT, significand, exponent);
            }
            decade.write(significand, &mut expected);
            let number = f32::from_bits(biased << 23 | fraction);
            assert_text(Float::new(number), Float::new(-number), &expected, &mut text);
        }
    });
}

#[test]
fn every_float_without_a_magnitude_has_one_text() {
    assert_text(Float::new(0.0), Float::new(-0.0), "0.0E0", &mut String::new());
    assert_text(Float::new(f32::INFINITY), Float::new(f32::NEG_INFINITY), "INF", &mut String::new());
    let nan: Float = xsd_rs::parse("NaN").unwrap();
    share("every NaN", 2, |sign| {
        for fraction in (1..1 << 23).step_by(STEP) {
            let number = Float::new(f32::from_bits(sign << 31 | 0xFF << 23 | fraction));
            assert!(number.to_string() == "NaN" && number.identical(&nan), "{fraction:x}");
        }
    });
}

/// Asserts that the canonical spelling of a literal is `canonical`, and that it is borrowed exactly when it is the literal.
fn assert_canonicalized(literal: &str, canonical: &str) {
    let is_expected = match Datatype::Float.canonicalize(literal) {
        Ok(Cow::Borrowed(text)) => text == literal && literal == canonical,
        Ok(Cow::Owned(text)) => text == canonical && literal != canonical,
        Err(_) => false,
    };
    assert!(is_expected, "{literal} for {canonical}");
}

#[test]
fn canonicalize_borrows_the_text_of_every_float_and_no_other_literal_of_it() {
    // A part has the sign and the exponent field of its values.
    share("canonicalize every float", 512, |part| {
        let (mut text, mut other) = (String::new(), String::new());
        for fraction in (0..1 << 23).step_by(STEP) {
            // Another test compares this text with that of the Recommendation.
            let number = f32::from_bits(part << 23 | fraction);
            text.clear();
            write!(text, "{}", Float::new(number)).unwrap();
            assert_canonicalized(&text, &text);
            let Some((significand, exponent)) = text.split_once('E') else { continue };
            // The other literals of the value differ from the text in one thing alone.
            other.clear();
            match fraction % 6 {
                // Rust writes a single digit without a point, and a digit less for three powers of two.
                0 => write!(other, "{number:E}"),
                1 => write!(other, "{significand}0E{exponent}"),
                2 => write!(other, "{significand}e{exponent}"),
                3 => write!(other, "{significand}000000000000E{exponent}"),
                4 => match exponent.strip_prefix('-') {
                    Some(exponent) => write!(other, "{significand}E-0{exponent}"),
                    None => write!(other, "{significand}E+{exponent}"),
                },
                _ => match significand.strip_prefix('-') {
                    Some(significand) => write!(other, "-0{significand}E{exponent}"),
                    None => write!(other, "+{significand}E{exponent}"),
                },
            }
            .unwrap();
            assert_canonicalized(&other, &text);
        }
    });
}

/// The double 2^(`power` − 1074).
fn power_of_two(power: u32) -> f64 {
    f64::from_bits(match power.checked_sub(52) {
        Some(exponent) => u64::from(exponent + 1) << 52,
        None => 1 << power,
    })
}

#[test]
fn every_power_of_two_has_the_text_of_the_recommendation() {
    share("every power of two", 2_098, |power| {
        let number = power_of_two(power);
        assert_double(number);
        assert_double(number.next_up());
        if power > 0 {
            assert_double(number.next_down());
        }
    });
}

#[test]
fn some_powers_of_two_have_more_digits_than_their_shortest_text() {
    let digits = |text: &str| text.split_once('E').unwrap().0.trim_end_matches(".0").len();
    let doubles = (0..2_098).map(power_of_two);
    let doubles = doubles.filter(|number| digits(&Double::new(*number).to_string()) > digits(&format!("{number:E}")));
    let floats = (1..255).map(|biased| f32::from_bits(biased << 23));
    let floats = floats.filter(|number| digits(&Float::new(*number).to_string()) > digits(&format!("{number:E}")));
    assert_eq!((doubles.count(), floats.count()), (45, 3));
}

/// Asserts the texts of random doubles that `number` makes from the state of a generator.
fn assert_random(name: &str, number: impl Fn(&mut u64) -> f64 + Sync) {
    let (count, parts) = RANDOM;
    share(name, parts, |part| {
        let mut state = u64::from(part) << 32;
        for _ in 0..count {
            assert_double(number(&mut state));
        }
    });
}

#[test]
fn random_doubles_have_the_text_of_the_recommendation_and_read_back() {
    assert_random("doubles of random bits", |state| {
        // An exponent field with every bit set belongs to no finite number, and zero has no other text.
        let bits = random(state) % (0x7FF << 52);
        f64::from_bits(bits.max(1))
    });
}

#[test]
fn doubles_next_to_short_decimals_have_the_text_of_the_recommendation() {
    assert_random("doubles of short decimals", |state| {
        let digits = 1 + random(state) % 10_u64.pow(1 + u32::try_from(random(state) % 17).unwrap());
        let literal = format!("{digits}E-{}", random(state) % 25);
        let number = literal.parse::<f64>().unwrap();
        match random(state) % 4 {
            0 => number.next_up(),
            1 => number.next_down(),
            _ => number,
        }
    });
}

#[test]
fn doubles_in_the_middle_between_two_texts_go_up() {
    assert_random("doubles in the middle", |state| {
        // From 2^50 on the values are the multiples of 0.25. Their integer part has 16 digits, so 17 digits are too few for
        // one that ends in .25 or .75, and still tell it from its neighbours.
        f64::from_bits(((1023 + 50) << 52) + ((random(state) % (1 << 52)) | 1))
    });
}

/// Asserts that the literals of the middle above a value, and those next to it, read as the nearest value or as the even one.
fn assert_middle<T: Copy + XsdType, const LIMBS: usize>(middles: &Middles<LIMBS>, significand: u64, value: T, next: T) {
    let even = if significand.is_multiple_of(2) { value } else { next };
    let [below, middle, above] = middles.literals(significand);
    for (literal, expected) in [(below, value), (middle, even), (above, next)] {
        let read = xsd_rs::parse::<T>(&literal);
        assert!(read.is_ok_and(|read| read.identical(&expected)), "{literal} is not {expected}");
    }
}

/// The significand of a value with the number of its exponent field, for a format whose fractions have `width` bits.
fn significand(width: u32, biased: u32, fraction: u64) -> u64 {
    if biased == 0 { fraction } else { fraction + (1 << width) }
}

#[test]
fn a_literal_beside_a_middle_reads_as_the_nearest_float() {
    share("middles of floats", 255, |biased| {
        let middles = Middles::<6>::new(FLOAT.least_exponent - 1 + biased.max(1).cast_signed());
        let mut state = u64::from(biased) << 32;
        // The last value of the exponent is next to the first one of the following exponent, which can be infinity.
        for fraction in (0..MIDDLES).map(|_| random(&mut state) % (1 << 23)).chain([0, (1 << 23) - 1]) {
            let bits = biased << 23 | u32::try_from(fraction).unwrap();
            let (value, next) = (Float::new(f32::from_bits(bits)), Float::new(f32::from_bits(bits + 1)));
            assert_middle(&middles, significand(23, biased, fraction), value, next);
        }
    });
}

#[test]
fn a_literal_beside_a_middle_reads_as_the_nearest_double() {
    share("middles of doubles", 2_047, |biased| {
        let middles = Middles::<40>::new(DOUBLE.least_exponent - 1 + biased.max(1).cast_signed());
        let mut state = u64::from(biased) << 32;
        for fraction in (0..MIDDLES).map(|_| random(&mut state) % (1 << 52)).chain([0, (1 << 52) - 1]) {
            let bits = u64::from(biased) << 52 | fraction;
            let (value, next) = (Double::new(f64::from_bits(bits)), Double::new(f64::from_bits(bits + 1)));
            assert_middle(&middles, significand(52, biased, fraction), value, next);
        }
    });
}
