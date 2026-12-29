//! The case-variants of every character of Unicode, against the definition.

use crate::regular_expression::case_variant::{CASED, are_variants, variants};
use std::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

/// The case-variants of each character that has one, computed directly from the definition. All characters with the same
/// lower case or the same upper case are variants of each other.
fn by_definition() -> BTreeMap<char, BTreeSet<char>> {
    let (mut of_lower, mut of_upper) = (BTreeMap::<String, Vec<char>>::new(), BTreeMap::<String, Vec<char>>::new());
    for character in '\0'..=char::MAX {
        of_lower.entry(character.to_lowercase().collect()).or_default().push(character);
        of_upper.entry(character.to_uppercase().collect()).or_default().push(character);
    }
    let mut variants = BTreeMap::<char, BTreeSet<char>>::new();
    for group in of_lower.into_values().chain(of_upper.into_values()).filter(|group| group.len() > 1) {
        for character in &group {
            let others = group.iter().filter(|other| *other != character);
            variants.entry(*character).or_default().extend(others);
        }
    }
    variants
}

/// The characters in these ranges.
fn characters(ranges: Vec<(char, char)>) -> BTreeSet<char> {
    ranges.into_iter().flat_map(|(first, last)| first..=last).collect()
}

#[test]
fn every_character_has_the_variants_of_the_definition() {
    let expected = by_definition();
    assert!(expected.len() > 2_800);
    for (character, expected) in &expected {
        assert!(CASED.iter().any(|(first, last)| (first..=last).contains(&character)), "{character:?}");
        assert_eq!(characters(variants(*character, *character)), *expected, "{character:?}");
        assert!(expected.iter().all(|variant| are_variants(*character, *variant)));
    }
    for character in ['0', ' ', '\u{130}', '\u{4e00}', char::MAX] {
        assert!(variants(character, character).is_empty(), "{character:?}");
    }
}

#[test]
fn a_range_has_the_variants_of_its_characters() {
    let expected = by_definition();
    for (first, last) in [
        ('A', 'Z'),
        ('a', 'z'),
        ('\u{3b1}', '\u{3c9}'),
        ('\u{100}', '\u{24f}'),
        ('\u{10a0}', '\u{1fff}'),
        ('\0', char::MAX),
        ('z', 'a'),
    ] {
        let inside = expected.iter().filter(|(character, _)| (first..=last).contains(character));
        let outside = inside.flat_map(|(_, variants)| variants).filter(|variant| !(first..=last).contains(variant));
        assert_eq!(characters(variants(first, last)), outside.copied().collect(), "{first:?} to {last:?}");
    }
    // The dotless i, the long s and the Kelvin sign are variants of letters of ASCII.
    assert_eq!(
        variants('A', 'Z'),
        [('a', 'z'), ('\u{131}', '\u{131}'), ('\u{17f}', '\u{17f}'), ('\u{212a}', '\u{212a}')]
    );
}
