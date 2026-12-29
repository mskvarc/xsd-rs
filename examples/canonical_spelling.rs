//! How do I store one spelling of each value?
//!
//! `+0012.50`, `12.50` and `12.5` are the same number. If you store what `canonicalize` returns, there is one spelling for
//! each value of a datatype, so you can compare the texts.
//!
//! That isn't yet the same as `==`. `12:00:00Z` and `13:00:00+01:00` are equal and still two values, so they keep two
//! spellings. If both have to find the same entry, use the key from the example `index_values`. Also keep the text as it
//! was if you have to give it back, for example because it is part of an RDF literal or of something that was signed.

use std::{borrow::Cow, error::Error};
use xsd_rs::Datatype;

/// Returns the spelling to store for a text whose datatype has this IRI.
fn canonical<'t>(iri: &str, text: &'t str) -> Result<Cow<'t, str>, Box<dyn Error>> {
    let datatype = Datatype::from_iri(iri).ok_or("the datatype isn't one of XSD")?;
    Ok(datatype.canonicalize(text)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    for (name, text, expected) in [
        ("decimal", "+0012.50", "12.5"),
        ("unsignedByte", "-0", "0"),
        ("double", "5", "5.0E0"),
        ("boolean", "1", "true"),
        ("dateTime", "1999-12-31T24:00:00+00:00", "2000-01-01T00:00:00Z"),
        ("duration", "PT36H", "P1DT12H"),
        // Equal times, and two spellings.
        ("time", "12:00:00Z", "12:00:00Z"),
        ("time", "13:00:00+01:00", "13:00:00+01:00"),
    ] {
        let stored = canonical(&format!("http://www.w3.org/2001/XMLSchema#{name}"), text)?;
        assert_eq!(stored, expected);
        println!("{text} is stored as {stored}");
    }

    // A text that is canonical already is borrowed.
    assert!(matches!(Datatype::Decimal.canonicalize("12.5")?, Cow::Borrowed("12.5")));

    // The text is checked on the way, and `colour` isn't a datatype of XSD.
    assert!(Datatype::Boolean.canonicalize("yes").is_err());
    assert!(canonical("http://example.org/colour", "red").is_err());
    Ok(())
}
