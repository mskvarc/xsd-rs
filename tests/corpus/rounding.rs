//! Whether the canonical representations of `float` and `double` are rounded as XSD 1.1 Part 2 section E.1 rounds.

use crate::{collection::Collection, rulings::Rulings};

/// The digits of a number without its sign, its point and its exponent, and without zeros at the end.
fn digits(numeral: &str) -> String {
    let mantissa = numeral.split(['e', 'E']).next().unwrap_or_default();
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    digits.trim_end_matches('0').to_owned()
}

/// Whether a canonical representation has the digits below the middle that the number lies in.
fn is_rounded_down(number: f64, canonical: &str) -> bool {
    // No finite `f64` has more than 1,074 digits behind the point, so the numeral is exact.
    digits(&format!("{number:.1074e}")) == format!("{}5", digits(canonical))
}

#[test]
fn a_number_in_the_middle_between_two_texts_is_rounded_up() {
    let collection = Collection::load().unwrap();
    let rulings = Rulings::load().unwrap();
    let mut wrong = Vec::new();
    for datatype in ["float", "double"] {
        for (subject, literal, entry) in collection.literals_of(datatype) {
            let ruled = rulings.canonical(subject, Some(literal));
            for canonical in ruled.into_iter().chain(entry.canonical.keys().map(String::as_str).filter(|_| ruled.is_none())) {
                // `f32::from_str` rounds once. A number that goes through `f64` first would be rounded twice.
                let number = if datatype == "float" {
                    literal.parse::<f32>().map(f64::from)
                } else {
                    literal.parse()
                };
                if number.is_ok_and(|number: f64| number.is_finite() && is_rounded_down(number, canonical)) {
                    wrong.push(format!("{canonical} for the {datatype} {literal}"));
                }
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn a_text_that_is_rounded_down_is_noticed() {
    assert!(is_rounded_down(1_155_804.25, "1.1558042E6"));
    assert!(!is_rounded_down(1_155_804.25, "1.1558043E6"));
    assert!(!is_rounded_down(0.5, "5.0E-1"));
}
