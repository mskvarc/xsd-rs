//! `enumeration` (XSD 1.1 Part 2 section 4.3.5).

use crate::{
    Value,
    kernel::short_key::short_key,
    key::{EqualityKey, IdentityKey},
    value::relations::are_identical,
};
use alloc::{boxed::Box, collections::BTreeSet, vec::Vec};

/// The largest number of values in one derivation step. A later version can allow more, and never fewer.
pub(crate) const MOST_VALUES: usize = 1_000_000;

/// The largest number of values that are compared one by one, which is faster than a search for so few.
const FEW: usize = 16;

/// The values of one derivation step, which can be none.
#[derive(Debug)]
pub(crate) struct Enumeration {
    /// The values, in the order in which they are given.
    values: Vec<Value>,
    /// How a value is found among them.
    lookup: Lookup,
}

/// How a value is found among the enumerated ones. More than [`FEW`] of them are never compared one by one.
#[derive(Debug)]
enum Lookup {
    /// The values are compared one by one.
    OneByOne,
    /// The numbers of the texts in ascending order, because each of them is short enough for [`short_key`].
    Short(Box<[u128]>),
    /// The decimal numbers in ascending order, each as the integer that its digits write and the number of digits behind the point.
    /// Equal numbers have equal parts.
    Decimals(Box<[(i128, u8)]>),
    /// The places of the values, sorted by the text of each value.
    Texts(Box<[u32]>),
    /// The keys of the values. A value with NaN equals no value, so it needs a key for identity. For every other value, two
    /// identical values are also equal.
    Keys {
        /// The keys of the values without NaN.
        equal: BTreeSet<EqualityKey>,
        /// The keys of the values with NaN.
        identical: BTreeSet<IdentityKey>,
    },
}

/// The text of a value of `xs:string` or `xs:anyURI`.
fn text_of(value: &Value) -> Option<&str> {
    match value.items() {
        [atomic] => atomic.as_text(),
        [..] => None,
    }
}

/// The parts of a decimal number. `None` for another value, and for a number that 128 bits do not hold.
#[inline]
fn decimal_parts(value: &Value) -> Option<(i128, u8)> {
    if let Value::Decimal(number) = value { number.in_128_bits() } else { None }
}

/// Whether the key is one of these, which are in ascending order.
#[inline]
fn has_key<K: Copy + Ord>(keys: &[K], key: K) -> bool {
    if keys.len() <= FEW {
        // No branch depends on which one it is.
        keys.iter().filter(|other| **other == key).count() > 0
    } else {
        keys.binary_search(&key).is_ok()
    }
}

impl Enumeration {
    /// The values of a datatype whose literals are its values, at most [`MOST_VALUES`] of them. [`has_text`] finds one.
    ///
    /// [`has_text`]: Enumeration::has_text
    pub(super) fn of_texts(values: Vec<Value>) -> Enumeration {
        let short = values.iter().map(|value| short_key(text_of(value)?.as_bytes())).collect::<Option<Vec<_>>>();
        let lookup = if let Some(mut keys) = short {
            keys.sort_unstable();
            Lookup::Short(keys.into())
        } else if values.len() <= FEW {
            Lookup::OneByOne
        } else {
            let mut places = (0_u32..).zip(&values).map(|(place, value)| (text_of(value), place)).collect::<Vec<_>>();
            places.sort_unstable();
            Lookup::Texts(places.into_iter().map(|(_, place)| place).collect())
        };
        Enumeration { values, lookup }
    }

    /// The values of any other datatype, at most [`MOST_VALUES`] of them. [`has_items`](Enumeration::has_items) finds one.
    pub(super) fn of_values(values: Vec<Value>) -> Enumeration {
        let decimals = values.iter().map(decimal_parts).collect::<Option<Vec<_>>>();
        let lookup = if let Some(mut keys) = decimals {
            keys.sort_unstable();
            Lookup::Decimals(keys.into())
        } else if values.len() <= FEW {
            Lookup::OneByOne
        } else {
            let (mut equal, mut identical) = (BTreeSet::new(), BTreeSet::new());
            for value in &values {
                match value.equality_key() {
                    Some(key) => equal.insert(key),
                    None => identical.insert(value.identity_key()),
                };
            }
            Lookup::Keys { equal, identical }
        };
        Enumeration { values, lookup }
    }

    /// The values.
    pub(super) fn values(&self) -> &[Value] {
        &self.values
    }

    /// Whether one of the values is this text.
    pub(super) fn has_text(&self, text: &str) -> bool {
        let at = |place: u32| usize::try_from(place).ok().and_then(|place| self.values.get(place)).and_then(text_of);
        match &self.lookup {
            Lookup::Short(keys) => short_key(text.as_bytes()).is_some_and(|key| has_key(keys, key)),
            Lookup::Texts(places) => places.binary_search_by(|place| at(*place).cmp(&Some(text))).is_ok(),
            Lookup::OneByOne | Lookup::Decimals(_) | Lookup::Keys { .. } => self.values.iter().any(|value| text_of(value) == Some(text)),
        }
    }

    /// Whether one of the values is equal or identical to the value with these items (section 4.3.5.4).
    pub(super) fn has_items(&self, items: &[Value]) -> bool {
        match &self.lookup {
            Lookup::Decimals(keys) => match items {
                [item] => decimal_parts(item).is_some_and(|key| has_key(keys, key)),
                [..] => false,
            },
            Lookup::Keys { equal, identical } => match EqualityKey::of(items) {
                Some(key) => equal.contains(&key),
                None => identical.contains(&IdentityKey::of(items)),
            },
            // Only a value with NaN can be identical to a value that it does not equal, and such a value does not equal itself.
            Lookup::OneByOne | Lookup::Short(_) | Lookup::Texts(_) if items.iter().eq(items) => match items {
                [item] => self.values.iter().any(|value| item == value),
                [..] => self.values.iter().any(|value| items == value.items()),
            },
            Lookup::OneByOne | Lookup::Short(_) | Lookup::Texts(_) => self.values.iter().any(|value| are_identical(items, value.items())),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Value, facet::enumeration::Enumeration, numeric::Decimal, text::XmlString};
    use alloc::{borrow::ToOwned, format, string::String, vec::Vec};

    #[test]
    fn a_text_is_found_in_every_way_of_looking_it_up() {
        // Few and many texts, all of them short, and with one that is not.
        for count in [1, 2, 10, 16, 17, 100] {
            for longest in [String::from("last"), "x".repeat(15), "x".repeat(16), "x".repeat(40)] {
                let texts = (1..count).map(|number| format!("n{number}")).chain([longest]).collect::<Vec<_>>();
                let values = texts.iter().map(|text| Value::from(XmlString::from_checked(text.clone()))).collect::<Vec<_>>();
                let enumeration = Enumeration::of_texts(values);
                for text in &texts {
                    assert!(enumeration.has_text(text), "{text} of {count}");
                    let [longer, shorter] = [format!("{text}x"), text.split_at(text.len() - 1).0.to_owned()];
                    for other in [longer, shorter, format!("{text}\0"), text.to_uppercase()] {
                        assert_eq!(enumeration.has_text(&other), texts.contains(&other), "{other} of {count}");
                    }
                }
                assert!(!enumeration.has_text(""));
            }
        }
    }

    #[test]
    fn a_decimal_is_found_in_every_way_of_looking_it_up() {
        let decimal = |literal: &str| Value::from(literal.parse::<Decimal>().unwrap());
        // The largest number of 128 bits with a sign, the one behind it, and one of the large form.
        for longest in [
            "7",
            "-0.5",
            "170141183460469231731687303715884105727",
            "170141183460469231731687303715884105728",
            "0.0000000000000000000000000000000000000000001",
        ] {
            for count in [0, 1, 9, 16, 17, 100] {
                let literals = (0..count)
                    .map(|number| format!("{}.{}", number - 5, number % 10))
                    .chain([String::from(longest)]);
                let literals = literals.collect::<Vec<_>>();
                let enumeration = Enumeration::of_values(literals.iter().map(|literal| decimal(literal)).collect());
                for literal in &literals {
                    // The same value in another spelling.
                    let padded = format!("{literal}{}", if literal.contains('.') { "00" } else { ".00" });
                    assert!(enumeration.has_items(&[decimal(&padded)]), "{padded} of {count}");
                    // Its negative, and values that differ from it in one part.
                    let negative = literal.strip_prefix('-').map_or_else(|| format!("-{literal}"), ToOwned::to_owned);
                    for other in [negative, format!("{padded}1"), format!("{}0", literal.replace('.', ""))] {
                        let other = decimal(&other);
                        let is_there = literals.iter().any(|literal| decimal(literal) == other);
                        assert_eq!(enumeration.has_items(&[other]), is_there, "{literal} of {count}");
                    }
                }
                assert!(!enumeration.has_items(&[]) && !enumeration.has_items(&[decimal("7"), decimal("7")]));
                assert!(!enumeration.has_items(&[Value::from(XmlString::from_checked(String::from("7")))]));
            }
        }
    }
}
