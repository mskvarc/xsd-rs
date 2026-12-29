//! `TypedValue`, as its datatype and its value.

use crate::{
    Datatype,
    Error,
    TypedValue,
    Value,
    name::{Entities, Entity, IdRefs, NcName},
};
use alloc::vec::Vec;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

/// Writes the [`Datatype`] and the [`Value`] as a pair, as in
/// `["http://www.w3.org/2001/XMLSchema#byte",{"decimal":"7"}]`.
///
/// Only a built-in datatype can be found again by its IRI, so a value of a user-defined datatype is refused, even if
/// the datatype has a name.
///
/// ```
/// use xsd_rs::{Datatype, TypedValue};
///
/// let age = Datatype::UnsignedByte.parse_typed("+042")?;
/// let json = serde_json::to_string(&age)?;
/// assert_eq!(
///     json,
///     r#"["http://www.w3.org/2001/XMLSchema#unsignedByte",{"decimal":"42"}]"#
/// );
///
/// let read: TypedValue = serde_json::from_str(&json)?;
/// assert_eq!(read.nearest_built_in(), Datatype::UnsignedByte);
/// assert!(read.value().identical(age.value()));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
impl Serialize for TypedValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.simple_type().built_in() {
            Some(datatype) => (datatype, self.value()).serialize(serializer),
            None => Err(ser::Error::custom(format_args!(
                "only a value of a built-in datatype is written, because its IRI leads back to it, and this one is of `{}`",
                self.simple_type()
            ))),
        }
    }
}

/// Reads a pair of a [`Datatype`] and a [`Value`], and checks that the value belongs to the datatype.
///
/// Reading a value of `xs:ENTITY` or `xs:ENTITIES` assumes that a document declares the names, as
/// [`Entity::assume_declared`] does. Reading a value of `xs:NOTATION` assumes that a schema declares the notation.
/// These declarations belong to the document and the schema, and serialized data doesn't contain them. An `xs:QName` is
/// written with its namespace, so it needs no context.
impl<'de> Deserialize<'de> for TypedValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<TypedValue, D::Error> {
        let (datatype, value) = <(Datatype, Value)>::deserialize(deserializer)?;
        typed(datatype, value).map_err(de::Error::custom)
    }
}

/// The value with this datatype, where the declaration of an entity is taken as given.
fn typed(datatype: Datatype, value: Value) -> Result<TypedValue, Error> {
    if datatype == Datatype::Entity {
        let name = NcName::try_from(value).map_err(|error| error.of_part_of(datatype))?;
        return Ok(Entity::assume_declared(name).into());
    }
    if datatype == Datatype::Entities {
        // The two lists have the same names, and those of `xs:IDREFS` need no declaration.
        let names = IdRefs::try_from(value).map_err(|error| error.of_part_of(datatype))?;
        let entities = names.into_iter().map(|name| Entity::assume_declared(name.into())).collect::<Vec<_>>();
        return Entities::try_from(entities).map(TypedValue::from);
    }
    TypedValue::new(datatype, value)
}
