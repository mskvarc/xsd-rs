//! That every operation of a datatype that a caller defines tells the same about a literal and its value.

use crate::{
    agreement::assert_agreement,
    any_definition::{Definitions, PATTERNS},
    generator::Random,
};
use xsd_rs::Context;

/// Literals of several datatypes each, which the member types of a union give different values.
const LITERALS: [&str; 30] = [
    "",
    "0",
    "1",
    "01",
    "-0",
    "+1",
    "1.0",
    "1.50",
    "1e0",
    "true",
    "NaN",
    "0F",
    "0f",
    "AQ==",
    "AQ ==",
    "P0M",
    "PT0S",
    "P12M",
    "PT60S",
    "a",
    "p:a",
    "q:a",
    "xml:a",
    "a b",
    "a  b",
    " a",
    "2002-10-10",
    "2002-10-10+00:00",
    "24:00:00",
    "2147483648-01-01",
];

/// One literal of the table, or a few with a space between two.
fn literal(random: &mut Random) -> String {
    let literals = (0..=random.below(3)).map(|_| LITERALS[random.below(LITERALS.len())]);
    literals.collect::<Vec<_>>().join(" ")
}

#[test]
fn val_21_the_operations_of_a_definition_agree_about_a_literal_and_its_value() {
    let declared = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
    let unknown = Context::partial();
    let mut random = Random::new(0x9e37_79b9_7f4a_7c15);
    let (mut values, mut written) = (0, 0);
    for _ in 0..3_000 {
        let mut definitions = Definitions {
            choose: &mut |bound| random.below(bound),
            literals: &LITERALS,
            patterns: &PATTERNS,
        };
        let simple_type = definitions.datatype(3);
        let context = [&declared, &unknown][random.below(2)];
        let literals = (0..12).map(|_| literal(&mut random)).collect::<Vec<_>>();
        let read = literals.iter().filter_map(|literal| assert_agreement(&simple_type, literal, context));
        let read = read.collect::<Vec<_>>();
        for (one, other) in read.iter().flat_map(|one| read.iter().map(move |other| (one, other))) {
            if one.value().identical(other.value()) && simple_type.canonical_text_in(one.value(), context).is_ok() {
                assert_eq!(one.to_string(), other.to_string());
                written += 1;
            }
        }
        values += read.len();
    }
    assert!(values > 5_000 && written > values, "{values} values and {written} pairs");
}
