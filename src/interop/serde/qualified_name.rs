//! `QName` and `Notation`, which have no canonical representation (XSD 1.1 Part 2 sections 3.3.18 and 3.3.19).

use crate::{
    interop::serde::identifier::Identifier,
    name::{Notation, QName},
};
use alloc::string::String;
use core::fmt;
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{self, MapAccess, SeqAccess, Visitor},
    ser::SerializeStruct,
};

/// The field of the namespace name.
const NAMESPACE: &str = "namespace";

/// The field of the local part.
const LOCAL: &str = "local";

/// Writes a structure with the fields `namespace` and `local`, so the name reads back without a prefix or a context.
///
/// For a name in no namespace, the field `namespace` has no value, as in `{"namespace":null,"local":"a"}`. It's never
/// left out, because some formats don't write the names of fields and couldn't tell which one is missing. No format
/// says whether it writes them.
impl Serialize for QName {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("QName", FIELDS.len())?;
        fields.serialize_field(NAMESPACE, &self.namespace())?;
        fields.serialize_field(LOCAL, self.local_part())?;
        fields.end()
    }
}

/// Reads a structure with the fields `namespace` and `local`. The namespace can be absent or null.
///
/// Any other field is refused. Otherwise a misspelled `namespace` would give a name in no namespace.
impl<'de> Deserialize<'de> for QName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<QName, D::Error> {
        deserializer.deserialize_struct("QName", FIELDS, NameVisitor)
    }
}

/// Writes the name as a [`QName`].
impl Serialize for Notation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.name().serialize(serializer)
    }
}

/// Reads the name as a [`QName`].
///
/// Reading assumes that a schema declares the notation, as [`Notation::assume_declared`] does. The declaration belongs
/// to the schema, and serialized data doesn't contain it.
impl<'de> Deserialize<'de> for Notation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Notation, D::Error> {
        QName::deserialize(deserializer).map(Notation::assume_declared)
    }
}

/// The fields in the order in which they are written.
const FIELDS: &[&str] = &[NAMESPACE, LOCAL];

/// Reads the two fields, by their names or by their order.
struct NameVisitor;

impl NameVisitor {
    /// The name with these parts.
    fn name<E: de::Error>(namespace: Option<String>, local_part: &str) -> Result<QName, E> {
        QName::new(namespace.unwrap_or_default(), local_part).map_err(E::custom)
    }
}

impl<'de> Visitor<'de> for NameVisitor {
    type Value = QName;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a structure with the fields `{NAMESPACE}` and `{LOCAL}`")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut fields: A) -> Result<QName, A::Error> {
        let missing = |index| de::Error::invalid_length(index, &self);
        let namespace = fields.next_element()?.ok_or_else(|| missing(0))?;
        let local_part = fields.next_element::<String>()?.ok_or_else(|| missing(1))?;
        NameVisitor::name(namespace, &local_part)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut fields: A) -> Result<QName, A::Error> {
        let (mut namespace, mut local_part) = (None, None);
        while let Some(index) = fields.next_key_seed(Identifier::Field(FIELDS))? {
            let (is_repeated, name) = if index == 0 {
                (namespace.replace(fields.next_value::<Option<String>>()?).is_some(), NAMESPACE)
            } else {
                (local_part.replace(fields.next_value::<String>()?).is_some(), LOCAL)
            };
            if is_repeated {
                return Err(de::Error::duplicate_field(name));
            }
        }
        let local_part = local_part.ok_or_else(|| de::Error::missing_field(LOCAL))?;
        NameVisitor::name(namespace.flatten(), &local_part)
    }
}
