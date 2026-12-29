//! The names that mean something only where a document declares them.

use crate::{generator::literals, round_trips::read_as_checked};
use xsd_rs::{
    Context,
    Datatype,
    XsdType,
    literal::Lexical,
    name::{Entities, Entity, Notation, QName},
};

const ENTITIES: &[&str] = &["", "a", "-b", "é", ":", " "];
// The prefix `xmlns` is not among them, because no document can declare it.
const PREFIXES: &[&str] = &["", "a", "é.1", "1", "xml", " "];
const LOCAL_PARTS: &[&str] = &["", "b", "-", "é", "c:d", "\u{10000}", "\t"];
const ALPHABET: &str = "aZ09é:-._ \t\n\u{0}\u{fffe}";

/// Asserts that each text made from the slots is read as a value of `T` as it is checked, where the document declares every
/// name in it. The texts with an edit come from literals of `L`. Returns the datatype.
fn declared<T: XsdType, L: XsdType>(slots: &[&[&str]]) -> Datatype {
    for text in literals(slots, ALPHABET, |text| Lexical::<L>::new(text).is_ok()) {
        let prefix = text.split_once(':').map_or("", |(prefix, _)| prefix);
        let context = Context::new().namespace(prefix, "http://example.org/");
        read_as_checked::<T>(&text, &text.split(' ').fold(context, Context::unparsed_entity));
    }
    T::DATATYPE
}

/// The datatypes whose literals are read so.
pub(super) fn datatypes() -> [Datatype; 4] {
    let names = &[PREFIXES, &["", ":"], LOCAL_PARTS][..];
    [
        declared::<Entity, Entity>(&[ENTITIES, ENTITIES]),
        declared::<Entities, Entities>(&[ENTITIES, &[" "], ENTITIES, ENTITIES]),
        declared::<QName, QName>(names),
        // No text is a literal of `xs:NOTATION` itself.
        declared::<Notation, QName>(names),
    ]
}
