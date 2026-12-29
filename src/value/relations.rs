//! Identity, equality and order of values whose datatype is known when the program runs (XSD 1.1 Part 2 section 2.2).
//!
//! The three relations of two atomic values are those of their primitive datatype. Values of two primitive datatypes are
//! neither identical nor equal, and they have no order.

use crate::{Value, XsdType};
use core::cmp::Ordering;

/// Asks two atomic values of one primitive datatype. The answer for values of two is `$otherwise`, and so is that for a list,
/// which no item is.
macro_rules! compare {
    ($left:expr, $right:expr, $otherwise:expr; $($($variant:ident)|+ => |$one:ident, $other:ident| $answer:expr;)+) => {
        match $left {
            $($(Value::$variant($one) => if let Value::$variant($other) = $right { $answer } else { $otherwise },)+)+
            Value::List(_) => $otherwise,
        }
    };
    ($left:expr, $right:expr, $otherwise:expr; |$one:ident, $other:ident| $answer:expr) => {
        compare! {
            $left, $right, $otherwise;
            String | Boolean | Decimal | Float | Double | Duration | DateTime | Time | Date | GYearMonth | GYear | GMonthDay | GDay | GMonth
                | HexBinary | Base64Binary | AnyUri | QName | Notation => |$one, $other| $answer;
        }
    };
}

/// Whether two values with these items are the same by `relation`, which is asked for each two items at one place.
fn are_same(items: &[Value], others: &[Value], relation: impl Fn(&Value, &Value) -> bool) -> bool {
    items.len() == others.len() && items.iter().zip(others).all(|(item, other)| relation(item, other))
}

/// Whether the values with these items are identical.
pub(crate) fn are_identical(items: &[Value], others: &[Value]) -> bool {
    are_same(items, others, |item, other| compare!(item, other, false; |one, other| one.identical(other)))
}

impl Value {
    /// Whether the two values are identical, so that nothing can tell them apart (XSD 1.1 Part 2 section 2.2.1).
    /// [`XsdType::identical`](crate::XsdType::identical) says where this differs from `==`.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let nan = Datatype::Double.parse("NaN")?;
    /// assert_ne!(nan, nan);
    /// assert!(nan.identical(&nan));
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn identical(&self, other: &Value) -> bool {
        are_identical(self.items(), other.items())
    }

    /// An order for sorting, which any two values have. [`XsdType::total_cmp`] says how it decides where `<` doesn't.
    ///
    /// Values are compared item by item, and the first items that differ decide. A list that ends before the other one
    /// comes first. Two items of different primitive datatypes are in the order of [`Primitive`](crate::Primitive), so
    /// every `xs:decimal` comes before every `xs:double`.
    ///
    /// ```
    /// use xsd_rs::{Datatype, Value};
    ///
    /// let mut values = vec![
    ///     Datatype::Double.parse("NaN")?,
    ///     Datatype::Date.parse("2025-03-01")?,
    ///     Datatype::Double.parse("1.5")?,
    ///     Datatype::Integer.parse("10")?,
    ///     Datatype::Integer.parse("9")?,
    /// ];
    /// values.sort_by(Value::total_cmp);
    /// let texts = values.iter().map(Value::to_string).collect::<Vec<_>>();
    /// assert_eq!(texts, ["9", "10", "1.5E0", "NaN", "2025-03-01"]);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("sort", "Ord"))]
    #[must_use]
    pub fn total_cmp(&self, other: &Value) -> Ordering {
        let (items, others) = (self.items(), other.items());
        let mut orders = items.iter().zip(others).map(|(item, other)| {
            let of_datatypes = item.primitive().cmp(&other.primitive());
            compare!(item, other, of_datatypes; |one, other| one.total_cmp(other))
        });
        let first_difference = orders.find(|order| order.is_ne());
        first_difference.unwrap_or_else(|| items.len().cmp(&others.len()))
    }
}

/// Whether the two values are equal (XSD 1.1 Part 2 section 2.2.2). NaN equals nothing, not even itself.
// By hand, because a list of one item equals that item.
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        are_same(
            self.items(),
            other.items(),
            |item, other| compare!(item, other, false; |one, other| one == other),
        )
    }
}

/// The order of the primitive datatype (XSD 1.1 Part 2 section 2.2.3).
///
/// `None` for values of two primitive datatypes, and for two values that the order of their datatype leaves
/// incomparable. Two values of a datatype without an order are equal or incomparable. The same goes for a list with
/// several items or none and any other value. A list of one item is that item (section 2.4.1.2), so it has the item's
/// order.
impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Value) -> Option<Ordering> {
        match (self.items(), other.items()) {
            ([item], [other]) => compare! {
                item, other, None;
                Decimal | Float | Double | Duration | DateTime | Time | Date | GYearMonth | GYear | GMonthDay | GDay | GMonth
                    => |one, other| one.partial_cmp(other);
                String | Boolean | HexBinary | Base64Binary | AnyUri | QName | Notation
                    => |one, other| (one == other).then_some(Ordering::Equal);
            },
            ([..], [..]) => (self == other).then_some(Ordering::Equal),
        }
    }
}
