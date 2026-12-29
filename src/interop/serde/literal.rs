//! The types whose values are written as a literal.

use crate::{
    Datatype,
    XsdType,
    binary::{Base64Binary, HexBinary},
    interop::serde::text,
    literal::{Lexical, LexicalBuf},
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};
use alloc::vec::Vec;
use core::{fmt, marker::PhantomData};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{self, Visitor},
};

/// Reads a literal from a string, or from the bytes of one, without copying it where the format allows.
struct LiteralVisitor<F> {
    /// The datatype of the literal.
    datatype: Datatype,
    /// Makes the value of the literal.
    read: F,
}

impl<T, F: FnOnce(&str) -> Result<T, crate::Error>> Visitor<'_> for LiteralVisitor<F> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a string with a literal of {}", self.datatype)
    }

    fn visit_str<E: de::Error>(self, literal: &str) -> Result<T, E> {
        (self.read)(literal).map_err(E::custom)
    }

    fn visit_bytes<E: de::Error>(self, literal: &[u8]) -> Result<T, E> {
        let literal = text::from_bytes(literal, &self)?;
        self.visit_str(literal)
    }
}

/// Borrows a literal of `T` from the input.
struct BorrowedVisitor<T>(PhantomData<fn() -> T>);

impl<'de, T: XsdType> Visitor<'de> for BorrowedVisitor<T> {
    type Value = Lexical<'de, T>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a string to borrow with a literal of {}, because only `LexicalBuf` copies one", T::DATATYPE)
    }

    fn visit_borrowed_str<E: de::Error>(self, literal: &'de str) -> Result<Lexical<'de, T>, E> {
        Lexical::new(literal).map_err(E::custom)
    }

    fn visit_borrowed_bytes<E: de::Error>(self, literal: &'de [u8]) -> Result<Lexical<'de, T>, E> {
        let literal = text::from_bytes(literal, &self)?;
        self.visit_borrowed_str(literal)
    }
}

/// Reads a value of `T` from a string by `read`.
fn deserialize<'de, T: XsdType, D: Deserializer<'de>>(deserializer: D, read: impl FnOnce(&str) -> Result<T, crate::Error>) -> Result<T, D::Error> {
    deserializer.deserialize_str(LiteralVisitor { datatype: T::DATATYPE, read })
}

/// Writes `Serialize` for each type, as its text where the value holds that and as what it displays otherwise.
macro_rules! serialize {
    (held: $($text:ty),+; displayed: $($value:ty),+;) => {
        $(
            /// Writes the text, which is the canonical representation, as a string.
            impl Serialize for $text {
                fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    serializer.serialize_str(self.as_str())
                }
            }
        )+
        $(
            /// Writes the canonical representation as a string.
            impl Serialize for $value {
                fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    serializer.collect_str(self)
                }
            }
        )+
    };
}

/// Writes `Deserialize` for each type whose literals need no context.
macro_rules! deserialize {
    ($($type:ty),+ $(,)?) => {
        $(
            /// Reads a literal from a string. Whitespace isn't trimmed.
            impl<'de> Deserialize<'de> for $type {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$type, D::Error> {
                    deserialize(deserializer, crate::parse)
                }
            }
        )+
    };
}

serialize! {
    held: XmlString, NormalizedString, Token, Language, NmToken, Name, NcName, Id, IdRef, Entity, AnyUri;
    displayed: NmTokens, IdRefs, Entities, Decimal, Integer, NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger,
        Float, Double, Duration, YearMonthDuration, DayTimeDuration, DateTime, DateTimeStamp, Time, Date, GYearMonth, GYear, GMonthDay,
        GDay, GMonth, HexBinary, Base64Binary;
}

deserialize! {
    XmlString, NormalizedString, Token, Language, NmToken, NmTokens, Name, NcName, Id, IdRef, IdRefs, Decimal, Integer,
    NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger, Float, Double, Duration, YearMonthDuration,
    DayTimeDuration, DateTime, DateTimeStamp, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth, HexBinary, Base64Binary, AnyUri,
}

/// Reads a name from a string. Whitespace isn't trimmed.
///
/// Reading assumes that a document declares the entity, as [`Entity::assume_declared`] does. The declaration belongs to
/// the document, and serialized data doesn't contain it.
impl<'de> Deserialize<'de> for Entity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Entity, D::Error> {
        deserialize(deserializer, declared_entity)
    }
}

/// Reads names from a string, with one space between them.
///
/// Reading assumes that a document declares each entity, as [`Entity::assume_declared`] does. The declarations belong
/// to the document, and serialized data doesn't contain them.
impl<'de> Deserialize<'de> for Entities {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Entities, D::Error> {
        deserialize(deserializer, |literal| {
            let names = Lexical::<Entities>::new(literal)?.as_str().split(' ');
            Entities::try_from(names.map(declared_entity).collect::<Result<Vec<_>, _>>()?)
        })
    }
}

/// The entity of a literal, whose declaration is taken as given.
fn declared_entity(literal: &str) -> Result<Entity, crate::Error> {
    let name = Lexical::<Entity>::new(literal)?;
    Ok(Entity::from_checked(name.as_str().into()))
}

/// Writes the literal as it was written.
impl<T> Serialize for Lexical<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// Borrows a literal from the input and checks it.
///
/// A format with escapes, such as JSON, can't lend a text that has one. Use [`LexicalBuf`] for that.
impl<'de: 'a, 'a, T: XsdType> Deserialize<'de> for Lexical<'a, T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Lexical<'a, T>, D::Error> {
        deserializer.deserialize_str(BorrowedVisitor(PhantomData))
    }
}

/// Writes the literal as it was written.
impl<T> Serialize for LexicalBuf<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// Reads a literal and checks it. It keeps its spelling.
impl<'de, T: XsdType> Deserialize<'de> for LexicalBuf<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<LexicalBuf<T>, D::Error> {
        let read = |literal: &str| literal.parse();
        deserializer.deserialize_str(LiteralVisitor { datatype: T::DATATYPE, read })
    }
}
