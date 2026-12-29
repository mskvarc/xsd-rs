//! `xs:hexBinary` and `xs:base64Binary` (XSD 1.1 Part 2 sections 3.3.15 and 3.3.16).

use crate::{generator::sequences, lexical_spaces::assert_lexical_space, round_trips::read_as_checked};
use xsd_rs::{
    Context,
    binary::{Base64Binary, HexBinary},
    literal::Lexical,
};

#[test]
fn hex_binary() {
    let texts = sequences(&["0", "a", "F", "g", "00", " ", "ff", "-", "0123456789abcdefABCDEF"], 5, 20_000, 10);
    assert_lexical_space::<HexBinary>("([0-9a-fA-F]{2})*", &texts);
    for text in &texts {
        read_as_checked::<HexBinary>(text, &Context::partial());
    }
}

#[test]
fn base64_binary() {
    let expression = "((([A-Za-z0-9+/] ?){4})*(([A-Za-z0-9+/] ?){3}[A-Za-z0-9+/]|([A-Za-z0-9+/] ?){2}[AEIMQUYcgkosw048] ?=|[A-Za-z0-9+/] ?[AQgw] ?= ?=))?";
    let fragments = ["A", "Q", "B", "w", "x", "0", "+", "/", "=", "==", " ", "Zm9v", "-", "é"];
    let texts = sequences(&fragments, 4, 100_000, 12);
    assert_lexical_space::<Base64Binary>(expression, &texts);
    for text in &texts {
        read_as_checked::<Base64Binary>(text, &Context::partial());
    }
}

/// The last character before the padding holds bits that belong to no octet, and only those where they are zero are allowed
/// (productions 36 and 38).
#[test]
fn every_character_before_the_padding_of_base64() {
    let alphabet = ('A'..='Z').chain('a'..='z').chain('0'..='9').chain(['+', '/']).collect::<Vec<_>>();
    assert_eq!(alphabet.len(), 64);
    for (start, padding, allowed) in [("A", "==", "AQgw"), ("AA", "=", "AEIMQUYcgkosw048")] {
        for last in &alphabet {
            for space in ["", " "] {
                for group in ["", "Zm9v", "Zm9v "] {
                    let literal = format!("{group}{start}{last}{space}{padding}");
                    let error = Lexical::<Base64Binary>::new(&literal).err();
                    let place = (!allowed.contains(*last)).then(|| literal.len() - padding.len());
                    assert_eq!(error.map(|error| error.position()), place.map(Some), "{literal:?}");
                }
            }
        }
    }
}
