//! The items of sequences, which are atomic values with their types.

use crate::{
    Datatype,
    Value,
    name::{NcName, QName},
    numeric::{Decimal, Double, Float},
    text::XmlString,
};
use alloc::{string::String, sync::Arc};

/// The type of an atomic value (XPath 2.0 section 2.5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AtomicType {
    /// A built-in datatype whose values are atomic.
    BuiltIn(Datatype),
    /// `xs:untypedAtomic`, which only XPath has. Its values are strings.
    UntypedAtomic,
}

impl AtomicType {
    /// `xs:string`.
    pub(super) const STRING: AtomicType = AtomicType::BuiltIn(Datatype::String);
    /// `xs:boolean`.
    pub(super) const BOOLEAN: AtomicType = AtomicType::BuiltIn(Datatype::Boolean);
    /// `xs:decimal`.
    pub(super) const DECIMAL: AtomicType = AtomicType::BuiltIn(Datatype::Decimal);
    /// `xs:integer`.
    pub(super) const INTEGER: AtomicType = AtomicType::BuiltIn(Datatype::Integer);
    /// `xs:float`.
    pub(super) const FLOAT: AtomicType = AtomicType::BuiltIn(Datatype::Float);
    /// `xs:double`.
    pub(super) const DOUBLE: AtomicType = AtomicType::BuiltIn(Datatype::Double);
    /// `xs:anyURI`.
    pub(super) const ANY_URI: AtomicType = AtomicType::BuiltIn(Datatype::AnyUri);

    /// Whether the type is `expected` or derives from it.
    pub(super) fn is(self, expected: AtomicType) -> bool {
        match (self, expected) {
            (AtomicType::BuiltIn(datatype), AtomicType::BuiltIn(expected)) => datatype == expected || datatype.is_derived_from(expected),
            (AtomicType::UntypedAtomic, AtomicType::BuiltIn(expected)) => expected == Datatype::AnyAtomicType,
            (AtomicType::UntypedAtomic, AtomicType::UntypedAtomic) => true,
            (AtomicType::BuiltIn(_), AtomicType::UntypedAtomic) => false,
        }
    }

    /// Whether the values of the type are numbers.
    pub(super) fn is_numeric(self) -> bool {
        [AtomicType::DECIMAL, AtomicType::DOUBLE, AtomicType::FLOAT]
            .iter()
            .any(|number| self.is(*number))
    }

    /// Whether a value of this type is promoted where a value of `expected` is required (XPath 2.0 appendix B.1).
    pub(super) fn is_promoted_to(self, expected: AtomicType) -> bool {
        let from: &[AtomicType] = match expected {
            AtomicType::DOUBLE => &[AtomicType::DECIMAL, AtomicType::FLOAT],
            AtomicType::FLOAT => &[AtomicType::DECIMAL],
            AtomicType::STRING => &[AtomicType::ANY_URI],
            AtomicType::BuiltIn(_) | AtomicType::UntypedAtomic => &[],
        };
        from.iter().any(|promoted| self.is(*promoted))
    }

    /// The type that a value of `xs:untypedAtomic` is cast to when a general comparison compares it with a value of this type
    /// (XPath 2.0 section 3.5.2).
    pub(super) fn compared_with_untyped(self) -> AtomicType {
        match self {
            AtomicType::BuiltIn(Datatype::DayTimeDuration | Datatype::YearMonthDuration) | AtomicType::UntypedAtomic => self,
            AtomicType::BuiltIn(_) if self.is_numeric() => AtomicType::DOUBLE,
            AtomicType::BuiltIn(datatype) => AtomicType::BuiltIn(datatype.primitive().map_or(datatype, Datatype::from)),
        }
    }
}

/// An atomic value with its type.
///
/// A clone of an item can allocate, because its value can be a string. After [`shared`](Item::shared) it does not.
#[derive(Clone, Debug)]
pub(crate) struct Item<'a> {
    /// The value.
    value: Storage<'a>,
    /// The type. The value is in its value space.
    atomic_type: AtomicType,
}

/// How an item stores its value.
#[derive(Clone, Debug)]
enum Storage<'a> {
    /// A value that the expression or a variable of the context owns.
    Borrowed(&'a Value),
    /// A value that the item owns.
    Owned(Value),
    /// A value that several items own together.
    Shared(Arc<Value>),
    /// A name with its prefix. A cast to `xs:string` writes the prefix, and [`Value`] has no room for it.
    Prefixed(Arc<(NcName, Value)>),
}

impl<'a> Item<'a> {
    /// An item of this datatype that borrows its value.
    pub(super) fn borrowed(value: &'a Value, datatype: Datatype) -> Item<'a> {
        Item {
            value: Storage::Borrowed(value),
            atomic_type: AtomicType::BuiltIn(datatype),
        }
    }

    /// An item of this type that owns its value.
    pub(super) fn new(value: impl Into<Value>, atomic_type: AtomicType) -> Item<'a> {
        Item {
            value: Storage::Owned(value.into()),
            atomic_type,
        }
    }

    /// An `xs:integer` with this value, which must not have a fraction.
    pub(super) fn integer(value: Decimal) -> Item<'a> {
        Item::new(value, AtomicType::INTEGER)
    }

    /// An `xs:integer` for a number of items or a position.
    pub(super) fn count(items: u128) -> Item<'a> {
        Item::integer(items.into())
    }

    /// An `xs:string` with these characters. XML has to allow all of them.
    pub(super) fn text(text: String) -> Item<'a> {
        Item::new(XmlString::from_checked(text), AtomicType::STRING)
    }

    /// An `xs:QName` with the prefix of its literal, if the literal has one.
    pub(super) fn name(prefix: Option<NcName>, name: QName) -> Item<'a> {
        let name = Value::from(name);
        Item {
            value: match prefix {
                Some(prefix) => Storage::Prefixed(Arc::new((prefix, name))),
                None => Storage::Owned(name),
            },
            atomic_type: AtomicType::BuiltIn(Datatype::QName),
        }
    }

    /// The value.
    pub(super) fn value(&self) -> &Value {
        match &self.value {
            Storage::Borrowed(value) => value,
            Storage::Owned(value) => value,
            Storage::Shared(value) => value,
            Storage::Prefixed(name) => &name.1,
        }
    }

    /// The characters of a value of `xs:string`, `xs:untypedAtomic` or `xs:anyURI`. `None` for any other value.
    pub(super) fn as_text(&self) -> Option<&str> {
        self.value().as_text()
    }

    /// The type.
    pub(super) fn atomic_type(&self) -> AtomicType {
        self.atomic_type
    }

    /// The prefix of a name. `None` for a name without a prefix, and for any other value.
    pub(super) fn prefix(&self) -> Option<&NcName> {
        match &self.value {
            Storage::Prefixed(name) => Some(&name.0),
            Storage::Borrowed(_) | Storage::Owned(_) | Storage::Shared(_) => None,
        }
    }

    /// The same value with another type. The value has to be in the value space of that type.
    pub(super) fn with_type(self, atomic_type: AtomicType) -> Item<'a> {
        Item { atomic_type, ..self }
    }

    /// The same item with its value borrowed from this one.
    pub(super) fn reborrow(&self) -> Item<'_> {
        let value = match &self.value {
            Storage::Prefixed(name) => Storage::Prefixed(Arc::clone(name)),
            Storage::Borrowed(_) | Storage::Owned(_) | Storage::Shared(_) => Storage::Borrowed(self.value()),
        };
        Item {
            value,
            atomic_type: self.atomic_type,
        }
    }

    /// The same item in a form that can be cloned without an allocation.
    pub(super) fn shared(self) -> Item<'a> {
        match self.value {
            Storage::Owned(value) if holds_memory(&value) => Item {
                value: Storage::Shared(Arc::new(value)),
                atomic_type: self.atomic_type,
            },
            Storage::Borrowed(_) | Storage::Owned(_) | Storage::Shared(_) | Storage::Prefixed(_) => self,
        }
    }
}

/// Whether a clone of the value allocates memory.
fn holds_memory(value: &Value) -> bool {
    match value {
        Value::String(_) | Value::HexBinary(_) | Value::Base64Binary(_) | Value::AnyUri(_) | Value::QName(_) | Value::Notation(_) | Value::List(_) => true,
        Value::Decimal(number) => number.magnitude().is_none(),
        Value::Boolean(_)
        | Value::Float(_)
        | Value::Double(_)
        | Value::Duration(_)
        | Value::DateTime(_)
        | Value::Time(_)
        | Value::Date(_)
        | Value::GYearMonth(_)
        | Value::GYear(_)
        | Value::GMonthDay(_)
        | Value::GDay(_)
        | Value::GMonth(_) => false,
    }
}

impl From<bool> for Item<'_> {
    fn from(truth: bool) -> Self {
        Item::new(truth, AtomicType::BOOLEAN)
    }
}

impl From<f32> for Item<'_> {
    fn from(number: f32) -> Self {
        Item::new(Float::new(number), AtomicType::FLOAT)
    }
}

impl From<f64> for Item<'_> {
    fn from(number: f64) -> Self {
        Item::new(Double::new(number), AtomicType::DOUBLE)
    }
}
