//! `Datatype`, by its IRI.

use crate::{Datatype, interop::serde::text};
use core::fmt;
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{self, Unexpected, Visitor},
};

/// Writes the IRI, such as `http://www.w3.org/2001/XMLSchema#date`, as a string.
impl Serialize for Datatype {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.iri().as_str())
    }
}

/// Reads the IRI from a string, as [`Datatype::from_iri`] does.
impl<'de> Deserialize<'de> for Datatype {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Datatype, D::Error> {
        deserializer.deserialize_str(IriVisitor)
    }
}

/// Reads the IRI of a datatype from a string.
struct IriVisitor;

impl Visitor<'_> for IriVisitor {
    type Value = Datatype;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the IRI of a built-in datatype of XML Schema in a string")
    }

    fn visit_str<E: de::Error>(self, iri: &str) -> Result<Datatype, E> {
        Datatype::from_iri(iri).ok_or_else(|| E::invalid_value(Unexpected::Str(iri), &self))
    }

    fn visit_bytes<E: de::Error>(self, iri: &[u8]) -> Result<Datatype, E> {
        let iri = text::from_bytes(iri, &self)?;
        self.visit_str(iri)
    }
}
