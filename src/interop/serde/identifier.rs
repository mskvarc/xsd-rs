//! The names of the fields of a structure and of the variants of an enum, as a format gives them.

use crate::interop::serde::text;
use core::fmt;
use serde::{
    Deserializer,
    de::{self, DeserializeSeed, Unexpected, Visitor},
};

/// Reads one of these names as its index among them.
///
/// A format gives the name, as text or as bytes, or the index alone.
#[derive(Clone, Copy)]
pub(super) enum Identifier {
    /// The name of a field.
    Field(&'static [&'static str]),
    /// The name of a variant.
    Variant(&'static [&'static str]),
}

impl Identifier {
    /// The names.
    fn names(self) -> &'static [&'static str] {
        match self {
            Identifier::Field(names) | Identifier::Variant(names) => names,
        }
    }
}

impl<'de> DeserializeSeed<'de> for Identifier {
    type Value = usize;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<usize, D::Error> {
        deserializer.deserialize_identifier(self)
    }
}

impl Visitor<'_> for Identifier {
    type Value = usize;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Identifier::Field(_) => "field",
            Identifier::Variant(_) => "variant",
        };
        write!(f, "the name of a {kind} or its index, which is less than {}", self.names().len())
    }

    fn visit_u64<E: de::Error>(self, index: u64) -> Result<usize, E> {
        let known = usize::try_from(index).ok().filter(|index| *index < self.names().len());
        known.ok_or_else(|| E::invalid_value(Unexpected::Unsigned(index), &self))
    }

    fn visit_str<E: de::Error>(self, name: &str) -> Result<usize, E> {
        let index = self.names().iter().position(|known| *known == name);
        index.ok_or_else(|| match self {
            Identifier::Field(names) => E::unknown_field(name, names),
            Identifier::Variant(names) => E::unknown_variant(name, names),
        })
    }

    fn visit_bytes<E: de::Error>(self, name: &[u8]) -> Result<usize, E> {
        let name = text::from_bytes(name, &self)?;
        self.visit_str(name)
    }
}
