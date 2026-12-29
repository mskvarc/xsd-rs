//! `Value` and `List`. The tag of a value says how to read its content.

use crate::{List, Primitive, Value, interop::serde::identifier::Identifier};
use core::{fmt, iter};
use serde::{
    Deserialize,
    Deserializer,
    Serialize,
    Serializer,
    de::{self, EnumAccess, SeqAccess, Unexpected, VariantAccess, Visitor},
};

/// The tag of a list, which follows those of the atomic values.
const LIST: &str = "list";

/// The index of a list.
const LIST_INDEX: u32 = 19;

/// Writes the names of the variants, and the two functions that write and read a value, from one table.
///
/// The index is what a binary format holds in place of the name, so a variant keeps both.
macro_rules! variants {
    ($($index:literal $variant:ident;)*) => {
        /// The tags of an atomic value, which are the names of the primitive datatypes.
        const ATOMIC_TAGS: &[&str] = &[$(Primitive::$variant.name()),*];

        /// The tags of a value.
        const VALUE_TAGS: &[&str] = &[$(Primitive::$variant.name(),)* LIST];

        /// Writes a value as a variant of the enum.
        fn serialize_variant<S: Serializer>(value: &Value, serializer: S) -> Result<S::Ok, S::Error> {
            match value {
                $(Value::$variant(value) => serializer.serialize_newtype_variant("Value", $index, Primitive::$variant.name(), value),)*
                Value::List(list) => serializer.serialize_newtype_variant("Value", LIST_INDEX, LIST, list),
            }
        }

        /// Reads the content of the atomic variant with this index.
        fn deserialize_atomic<'de, A: VariantAccess<'de>>(index: usize, content: A) -> Result<Value, A::Error> {
            match index {
                $($index => content.newtype_variant().map(Value::$variant),)*
                other => Err(de::Error::invalid_value(Unexpected::Unsigned(other as u64), &Identifier::Variant(ATOMIC_TAGS))),
            }
        }
    };
}

variants! {
    0 String;
    1 Boolean;
    2 Decimal;
    3 Float;
    4 Double;
    5 Duration;
    6 DateTime;
    7 Time;
    8 Date;
    9 GYearMonth;
    10 GYear;
    11 GMonthDay;
    12 GDay;
    13 GMonth;
    14 HexBinary;
    15 Base64Binary;
    16 AnyUri;
    17 QName;
    18 Notation;
}

/// Writes an enum whose tag is the name of the primitive datatype, as in `{"decimal":"1.5"}`.
///
/// The tag of a list is `list`, and its content is a sequence with one such form for each item.
///
/// ```
/// use xsd_rs::{Datatype, Value};
///
/// let price = Datatype::Decimal.parse("12.50")?;
/// let json = serde_json::to_string(&price)?;
/// assert_eq!(json, r#"{"decimal":"12.5"}"#);
/// assert_eq!(serde_json::from_str::<Value>(&json)?, price);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # The form of every type
///
/// A type has the same form in every format, and it stays the same for the whole major version. This is how each one
/// looks in JSON.
///
/// | Type | Form | In JSON |
/// |---|---|---|
/// | `bool`, `i8` to `i64`, `u8` to `u64` | the usual one of serde | `true`, `42` |
/// | [`QName`](crate::name::QName), [`Notation`](crate::name::Notation) | a structure with the namespace, which can be null, and the local part | `{"namespace":"http://example.org/","local":"a"}` |
/// | every other type with literals, such as [`Decimal`](crate::numeric::Decimal) | the canonical representation in a string | `"12.5"` |
/// | [`Value`] that is atomic | an enum whose tag is the name of the primitive datatype | `{"decimal":"12.5"}` |
/// | [`Value`] that is a list | the same enum with the tag `list` and the form of a [`List`] | `{"list":[{"decimal":"1"}]}` |
/// | [`List`] | a sequence with the form of a [`Value`] for each item | `[{"decimal":"1"},{"decimal":"2"}]` |
/// | [`Datatype`](crate::Datatype) | the IRI in a string | `"http://www.w3.org/2001/XMLSchema#date"` |
/// | [`Lexical`](crate::literal::Lexical), [`LexicalBuf`](crate::literal::LexicalBuf) | the literal as it was written, in a string | `"+012.50"` |
/// | [`TypedValue`](crate::TypedValue) of a built-in datatype | the pair of its [`Datatype`](crate::Datatype) and its [`Value`] | `["http://www.w3.org/2001/XMLSchema#byte",{"decimal":"7"}]` |
/// | [`SimpleType`](crate::SimpleType) | none, and the next section says what to store | |
///
/// # A value with its datatype
///
/// A [`Value`] doesn't say which datatype it was read as. A [`TypedValue`](crate::TypedValue) keeps the two together
/// and is written as a pair of them.
///
/// ```
/// use xsd_rs::{Datatype, TypedValue, Value};
///
/// let age = Datatype::UnsignedByte.parse_typed("+042")?;
/// let json = serde_json::to_string(&age)?;
/// assert_eq!(
///     json,
///     r#"["http://www.w3.org/2001/XMLSchema#unsignedByte",{"decimal":"42"}]"#
/// );
/// assert_eq!(serde_json::from_str::<TypedValue>(&json)?.to_string(), "42");
///
/// // The pair can be read as one too.
/// let (datatype, value): (Datatype, Value) = serde_json::from_str(&json)?;
/// assert_eq!(
///     TypedValue::new(datatype, value)?.nearest_built_in(),
///     Datatype::UnsignedByte
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Reading assumes that a document declares the names of an `xs:ENTITY` and of an `xs:ENTITIES`, as it does for
/// [`Entity`](crate::name::Entity).
///
/// A value of a user-defined datatype is refused when you write it, because the definition lives in your code. Store a
/// name of your own for the datatype, and the literal instead of the value.
/// [`SimpleType::parse_typed`](crate::SimpleType::parse_typed) reads it back. A [`Value`] wouldn't always be enough. If
/// the datatype has a pattern, it can't always tell whether it has the value, and
/// [`TypedValue::new`](crate::TypedValue::new) then fails with
/// [`NoCanonicalForm`](crate::error::ErrorKind::NoCanonicalForm).
///
/// # A key
///
/// An [`EqualityKey`](crate::key::EqualityKey) and an [`IdentityKey`](crate::key::IdentityKey) can't be made from data,
/// so they have no form of their own. Their `as_str` gives you the text to store in an index. If you need the key
/// again, take it from the value.
impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_variant(self, serializer)
    }
}

/// Reads an enum whose tag is the name of the primitive datatype, or `list`. The tag alone says how to read the content.
impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_enum("Value", VALUE_TAGS, ValueVisitor)
    }
}

/// Writes a sequence of the items.
impl Serialize for List {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self)
    }
}

/// Reads a sequence of the items. An item can't be a list.
impl<'de> Deserialize<'de> for List {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<List, D::Error> {
        deserializer.deserialize_seq(ListVisitor)
    }
}

/// An item of a list, which is atomic.
struct Item(Value);

/// Reads the form of an atomic value. A list has no tag here.
impl<'de> Deserialize<'de> for Item {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Item, D::Error> {
        deserializer.deserialize_enum("Value", ATOMIC_TAGS, ItemVisitor)
    }
}

/// Reads an atomic value from its tag and its content.
struct ItemVisitor;

impl<'de> Visitor<'de> for ItemVisitor {
    type Value = Item;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an atomic value under the name of its primitive datatype")
    }

    fn visit_enum<A: EnumAccess<'de>>(self, variant: A) -> Result<Item, A::Error> {
        let (index, content) = variant.variant_seed(Identifier::Variant(ATOMIC_TAGS))?;
        deserialize_atomic(index, content).map(Item)
    }
}

/// Reads a value from its tag and its content.
struct ValueVisitor;

impl<'de> Visitor<'de> for ValueVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "an atomic value under the name of its primitive datatype, or a list under the name `{LIST}`")
    }

    fn visit_enum<A: EnumAccess<'de>>(self, variant: A) -> Result<Value, A::Error> {
        let (index, content) = variant.variant_seed(Identifier::Variant(VALUE_TAGS))?;
        if index == ATOMIC_TAGS.len() {
            content.newtype_variant().map(Value::List)
        } else {
            deserialize_atomic(index, content)
        }
    }
}

/// Reads the items of a list.
struct ListVisitor;

impl<'de> Visitor<'de> for ListVisitor {
    type Value = List;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a sequence of atomic values")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<List, A::Error> {
        // The length that a format announces can come from an attacker, so no memory is taken for it before the items are there.
        iter::from_fn(|| items.next_element::<Item>().transpose())
            .map(|item| item.map(|Item(value)| value))
            .collect()
    }
}
