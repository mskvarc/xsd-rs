//! How do I keep an RDF literal as it was written and compare it by value?
//!
//! In RDF, `"01"^^xs:integer` and `"1"^^xs:integer` are two terms with the same value. So keep the text and the IRI as they
//! came in, and put the value beside them. A literal with an unknown datatype or a text that isn't valid has no value, and
//! it is still a literal.
//!
//! For the same value, compare the identity keys and not the values with `==`. `12:00:00Z` equals `13:00:00+01:00` in XML
//! Schema, but they are two values. The `=` of SPARQL is a third comparison, which also finds the integer 1 equal to the
//! double 1.

use xsd_rs::{Datatype, Value};

/// A literal of a graph.
struct Literal<'a> {
    /// The text as it was written.
    text: &'a str,
    /// The IRI of the datatype.
    datatype: &'a str,
    /// The value, or `None` if the text isn't valid or the datatype isn't one of XSD.
    value: Option<Value>,
}

impl<'a> Literal<'a> {
    /// Returns the literal with this text and this datatype.
    fn new(text: &'a str, datatype: &'a str) -> Literal<'a> {
        let value = Datatype::from_iri(datatype).and_then(|known| known.parse(text).ok());
        Literal { text, datatype, value }
    }

    /// Whether the two are the same term.
    fn is_same_term(&self, other: &Literal<'_>) -> bool {
        (self.text, self.datatype) == (other.text, other.datatype)
    }

    /// Whether the two have the same value, or `None` if one of them has no value.
    fn has_same_value(&self, other: &Literal<'_>) -> Option<bool> {
        Some(self.value.as_ref()?.identity_key() == other.value.as_ref()?.identity_key())
    }
}

fn main() {
    let integer = Datatype::Integer.iri();
    let (one, other) = (Literal::new("1", integer.as_str()), Literal::new("01", integer.as_str()));
    assert!(!one.is_same_term(&other));
    assert_eq!(one.has_same_value(&other), Some(true));

    // An integer is a decimal, so the two datatypes share their values.
    let decimal = Datatype::Decimal.iri();
    assert_eq!(one.has_same_value(&Literal::new("1.0", decimal.as_str())), Some(true));

    let time = Datatype::Time.iri();
    let (london, paris) = (Literal::new("12:00:00Z", time.as_str()), Literal::new("13:00:00+01:00", time.as_str()));
    assert_eq!(london.has_same_value(&paris), Some(false));
    assert_eq!(london.value, paris.value);

    // Neither of these has a value, and the first one is still the same term as itself.
    let colour = Literal::new("red", "http://example.org/colour");
    assert!(colour.is_same_term(&colour) && colour.has_same_value(&colour).is_none());
    assert!(Literal::new("yes", Datatype::Boolean.iri().as_str()).value.is_none());
    println!("\"{}\"^^<{}>", other.text, other.datatype);
}
