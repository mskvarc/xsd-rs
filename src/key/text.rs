//! The form of a key, which the documentation of [`key`](crate::key) describes.
//!
//! No two keys share a text. The name of a datatype ends at the first colon, and none is `list`. The number of bytes says
//! where the key of an item ends, whatever characters it has.

use crate::{Primitive, Value, XsdType};
use alloc::string::String;

/// The word with which the key of a list begins.
const LIST: &str = "list";

/// The name before the colon of a key. An item is never a list, which has the word of a list all the same.
fn name(value: &Value) -> &'static str {
    value.primitive().map_or(LIST, Primitive::name)
}

/// Room for the text of a value whose length nobody knows before it is written. A date fits, most durations do, and so does a
/// number of up to 64 bits. A longer text takes one more allocation, and the key is the same.
const ROOM: usize = 32;

/// The room that the text of a value needs, or [`ROOM`] where only writing it tells.
fn room(value: &Value) -> usize {
    if let Value::Decimal(number) = value {
        number.text_room().max(ROOM)
    } else if let Value::HexBinary(octets) = value {
        2 * octets.len()
    } else if let Value::Base64Binary(octets) = value {
        4 * octets.len().div_ceil(3)
    } else {
        value.as_text().map_or(ROOM, str::len)
    }
}

/// The key of the value with these items, where `append` writes the text that tells the atomic values of one primitive datatype
/// apart.
pub(super) fn key(items: &[Value], append: impl Fn(&Value, &mut String)) -> String {
    match items {
        [atomic] => {
            let name = name(atomic);
            let mut key = String::with_capacity(name.len() + 1 + room(atomic));
            key.push_str(name);
            key.push(':');
            append(atomic, &mut key);
            key
        }
        items => {
            let mut key = String::from(LIST);
            let mut text = String::new();
            for item in items {
                text.clear();
                append(item, &mut text);
                let name = name(item);
                key.push(' ');
                ((name.len() + 1 + text.len()) as u64).append_to(&mut key);
                key.extend([":", name, ":", &text]);
            }
            key
        }
    }
}
