//! Values of any datatype, whose kind is known when the program runs.

use crate::{
    Primitive,
    binary::{Base64Binary, HexBinary},
    name::{Notation, QName},
    numeric::{Decimal, Double, Float},
    temporal::{Date, DateTime, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time},
    text::XmlString,
    uri::AnyUri,
    value::list::List,
};
use core::slice;

pub(crate) mod assessed;
pub(crate) mod built_in;
mod conversion;
pub(crate) mod list;
pub(crate) mod relations;
pub(crate) mod text;
pub(crate) mod typed;

/// A value of any datatype (XSD 1.1 Part 2 section 2.2).
///
/// There's one variant for each of the 19 primitive datatypes and one for a [`List`] of atomic values. The
/// Recommendation is final, so the enum never gets another variant.
///
/// ```
/// use xsd_rs::{Datatype, Value};
///
/// /// The value as JSON, for the kinds that JSON has.
/// fn to_json(value: &Value) -> Option<String> {
///     match value {
///         Value::Boolean(truth) => Some(truth.to_string()),
///         Value::Decimal(number) => Some(number.to_string()),
///         _ => None,
///     }
/// }
///
/// assert_eq!(
///     to_json(&Datatype::Boolean.parse("1")?),
///     Some(String::from("true"))
/// );
/// assert_eq!(Value::from(0.5), Datatype::Double.parse("0.5")?);
/// assert_eq!(u8::try_from(Datatype::Integer.parse("200")?)?, 200);
/// assert_eq!(Datatype::Byte.parse("2")?, Datatype::Decimal.parse("2.0")?);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// A value doesn't know which datatype it was read as, so `2` as an `xs:byte` and `2.0` as an `xs:decimal` are the same
/// value. [`TypedValue`](crate::TypedValue) keeps the datatype, and its page shows how to tell a string from an
/// `xs:token`. A value of a user-defined datatype is a value of its primitive datatype, or a list of such values.
///
/// `==` and `<` follow the Recommendation. Values of two primitive datatypes are never equal, and `<` and `>` are both
/// false for two values that can't be compared. A list of one item is the same value as that item, in every relation.
/// Use [`equality_key`](Value::equality_key) for the keys of a map, and [`total_cmp`](Value::total_cmp) to sort.
///
/// Every Rust type of a datatype converts into a `Value` with `From`. It converts back with `TryFrom`, which fails if
/// the datatype doesn't have the value. The other Rust numbers convert too. An `f64` is an `xs:double`, an `f32` is an
/// `xs:float`, and an `i128`, `u128`, `isize` or `usize` is an `xs:integer`. There's no `From<&str>`, because a `&str`
/// can hold characters that XML forbids. [`XmlString::try_from`](crate::text::XmlString) checks them.
#[cfg_attr(
    feature = "serde",
    doc = "\nWith the feature `serde`, a [table](#the-form-of-every-type) shows how a value of each type is written."
)]
#[derive(Clone, Debug)]
pub enum Value {
    /// A value of `xs:string`, or of a datatype derived from it, such as `xs:token`.
    String(XmlString),
    /// A value of `xs:boolean`.
    Boolean(bool),
    /// A value of `xs:decimal`, or of a datatype derived from it, such as `xs:integer`.
    Decimal(Decimal),
    /// A value of `xs:float`.
    Float(Float),
    /// A value of `xs:double`.
    Double(Double),
    /// A value of `xs:duration`, or of one of the two datatypes derived from it.
    Duration(Duration),
    /// A value of `xs:dateTime`, or of `xs:dateTimeStamp`.
    DateTime(DateTime),
    /// A value of `xs:time`.
    Time(Time),
    /// A value of `xs:date`.
    Date(Date),
    /// A value of `xs:gYearMonth`.
    GYearMonth(GYearMonth),
    /// A value of `xs:gYear`.
    GYear(GYear),
    /// A value of `xs:gMonthDay`.
    GMonthDay(GMonthDay),
    /// A value of `xs:gDay`.
    GDay(GDay),
    /// A value of `xs:gMonth`.
    GMonth(GMonth),
    /// A value of `xs:hexBinary`.
    HexBinary(HexBinary),
    /// A value of `xs:base64Binary`.
    Base64Binary(Base64Binary),
    /// A value of `xs:anyURI`.
    AnyUri(AnyUri),
    /// A value of `xs:QName`.
    QName(QName),
    /// A value of `xs:NOTATION`.
    Notation(Notation),
    /// A value of a list datatype, such as `xs:NMTOKENS`.
    List(List),
}

impl Value {
    /// The items of a list, or the value itself as the only item if it's atomic.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let numbers = SimpleType::list_of(Datatype::Integer)?;
    /// assert_eq!(numbers.parse("1 2 3")?.items().len(), 3);
    /// assert_eq!(Datatype::Integer.parse("1")?.items().len(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn items(&self) -> &[Value] {
        if let Value::List(list) = self { list } else { slice::from_ref(self) }
    }

    /// The text of an `xs:string` or of a datatype derived from it, such as `xs:token`. `None` for every other value,
    /// an `xs:anyURI` included.
    ///
    /// [`Display`](core::fmt::Display) writes a text for every value.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let city = Datatype::Token.parse("New York")?;
    /// assert_eq!(city.as_str(), Some("New York"));
    /// assert_eq!(Datatype::Integer.parse("7")?.as_str(), None);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        if let Value::String(text) = self { Some(text) } else { None }
    }

    /// The nearest `f64` to an `xs:decimal`, `xs:float` or `xs:double`. `None` for every other value.
    ///
    /// A decimal is rounded, as [`Decimal::to_f64_nearest`] describes. The other two convert exactly. `f64::try_from`
    /// accepts an `xs:double` only.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// assert_eq!(Datatype::Decimal.parse("0.10")?.to_f64_nearest(), Some(0.1));
    /// assert_eq!(Datatype::Float.parse("0.5")?.to_f64_nearest(), Some(0.5));
    /// assert_eq!(Datatype::Boolean.parse("1")?.to_f64_nearest(), None);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("as_f64", "to_f64"))]
    #[must_use]
    pub fn to_f64_nearest(&self) -> Option<f64> {
        if let Value::Decimal(number) = self {
            Some(number.to_f64_nearest())
        } else if let Value::Float(number) = self {
            Some(number.get().into())
        } else if let Value::Double(number) = self {
            Some(number.get())
        } else {
            None
        }
    }

    /// The primitive datatype of an atomic value. `None` for a list, even one with a single item.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Primitive};
    ///
    /// let number = Datatype::Byte.parse("7")?;
    /// assert_eq!(number.primitive(), Some(Primitive::Decimal));
    ///
    /// let names = Datatype::NmTokens.parse("red green")?;
    /// assert_eq!(names.primitive(), None);
    /// assert_eq!(names.items()[0].primitive(), Some(Primitive::String));
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias = "kind")]
    #[must_use]
    pub fn primitive(&self) -> Option<Primitive> {
        match self {
            Value::String(_) => Some(Primitive::String),
            Value::Boolean(_) => Some(Primitive::Boolean),
            Value::Decimal(_) => Some(Primitive::Decimal),
            Value::Float(_) => Some(Primitive::Float),
            Value::Double(_) => Some(Primitive::Double),
            Value::Duration(_) => Some(Primitive::Duration),
            Value::DateTime(_) => Some(Primitive::DateTime),
            Value::Time(_) => Some(Primitive::Time),
            Value::Date(_) => Some(Primitive::Date),
            Value::GYearMonth(_) => Some(Primitive::GYearMonth),
            Value::GYear(_) => Some(Primitive::GYear),
            Value::GMonthDay(_) => Some(Primitive::GMonthDay),
            Value::GDay(_) => Some(Primitive::GDay),
            Value::GMonth(_) => Some(Primitive::GMonth),
            Value::HexBinary(_) => Some(Primitive::HexBinary),
            Value::Base64Binary(_) => Some(Primitive::Base64Binary),
            Value::AnyUri(_) => Some(Primitive::AnyUri),
            Value::QName(_) => Some(Primitive::QName),
            Value::Notation(_) => Some(Primitive::Notation),
            Value::List(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        List,
        Value,
        numeric::{Double, Float},
    };
    use core::slice;

    #[test]
    fn an_atomic_value_is_its_own_only_item() {
        let atomic = Value::from(true);
        assert_eq!(atomic.items(), slice::from_ref(&atomic));
        let items = [Value::from(Double::new(1.0)), Value::from(Float::new(1.0))];
        assert_eq!(Value::from(items.iter().cloned().collect::<List>()).items(), items);
        assert_ne!(items.first(), items.last());
    }
}
