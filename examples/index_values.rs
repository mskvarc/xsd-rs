//! How do I find a value in a map or a database by any of its spellings?
//!
//! `1.0` and `+1` are the same number, and `12:00:00Z` and `13:00:00+01:00` are equal times. Take the `equality_key` of the
//! value as the key. Equal values have the same one, and its text stays the same in every 1.x release, so you can store it.
//!
//! Don't take the canonical text for this. Equal times can have two of them, and `1` is the canonical text of a number and
//! of a string. A database has to compare the keys byte for byte, because a collation that ignores case would join `a`
//! and `A`.

use std::collections::{BTreeMap, HashSet};
use xsd_rs::{Datatype, Error};

/// Returns the text of the key, or `None` for NaN, which equals nothing.
fn key(datatype: Datatype, text: &str) -> Result<Option<String>, Error> {
    Ok(datatype.parse(text)?.equality_key().map(String::from))
}

fn main() -> Result<(), Error> {
    let mut index = BTreeMap::new();
    for (datatype, text, reading) in [
        (Datatype::Decimal, "1.0", "the count"),
        (Datatype::String, "1", "the label"),
        (Datatype::Time, "12:00:00Z", "noon in Greenwich"),
        (Datatype::Double, "NaN", "the failed measurement"),
    ] {
        if let Some(key) = key(datatype, text)? {
            println!("{reading} is stored under {key}");
            index.insert(key, reading);
        }
    }
    assert_eq!(index.len(), 3);

    for (datatype, text, expected) in [
        (Datatype::Integer, "+1", Some("the count")),
        (Datatype::String, "1", Some("the label")),
        (Datatype::Time, "13:00:00+01:00", Some("noon in Greenwich")),
        // A time without an offset doesn't equal one that has an offset.
        (Datatype::Time, "12:00:00", None),
        // Numbers of two primitive datatypes are never equal. Convert them first if yours have to be.
        (Datatype::Double, "1", None),
    ] {
        let found = key(datatype, text)?.and_then(|key| index.get(&key).copied());
        assert_eq!(found, expected);
    }

    // With the canonical texts, the two times would be two entries.
    let texts = ["12:00:00Z", "13:00:00+01:00"].map(|text| Datatype::Time.canonicalize(text));
    assert_eq!(texts.into_iter().collect::<Result<HashSet<_>, _>>()?.len(), 2);
    Ok(())
}
