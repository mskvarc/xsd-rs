//! Keys for maps, sets and database indexes.
//!
//! [`Value`](crate::Value) has neither `Eq` nor `Hash`, because NaN doesn't equal itself. A key has both, and `Ord` for
//! sorted containers. Its text stays the same for the whole major version, so you can store it in a database. Two keys
//! are equal exactly when their texts are.
//!
//! # Which key to use
//!
//! - [`EqualityKey`]: shared by equal values, from [`Value::equality_key`](crate::Value::equality_key).
//! - [`IdentityKey`]: shared by identical values, from [`Value::identity_key`](crate::Value::identity_key).
//!
//! Two RDF literals denote the same value when their values are identical, so use the [`IdentityKey`] for RDF.
//!
//! The [`EqualityKey`] follows the equality of XML Schema, which is `==` on a [`Value`](crate::Value). The `=` of
//! SPARQL, XPath and SQL finds more values equal. It also compares numbers of two primitive datatypes, such as 1 as an
//! `xs:integer` and as an `xs:double`, and it gives a time without an offset one. For an index that answers such
//! queries, convert the stored values and the one that you look up first, and take their keys afterwards.
//!
//! # The text of a key
//!
//! The key of an atomic value is the local name of its primitive datatype, a colon, and a text that tells the values of
//! that datatype apart. In most keys, this is the canonical representation under the primitive datatype, as in
//! `decimal:12.5`. A name of `xs:QName` or `xs:NOTATION` is written as `{namespace}local`, or as `local` if it's in no
//! namespace.
//!
//! An equality key differs in two cases, where equal values have several canonical representations. Both zeros of
//! `xs:float` and `xs:double` have the text `0.0E0`. A date or time has the seconds from the start of year 1 to its
//! place on the timeline (XSD 1.1 Part 2 section E.3.4), followed by a `Z` if the value has an offset. That section
//! fills in the fields that the value doesn't have. So `2002-10-10T12:00:00Z` and `2002-10-10T13:00:00+01:00` share the
//! key `dateTime:63169848000Z`.
//!
//! The seconds are a decimal number in its canonical form. Half a second later the key is `dateTime:63169848000.5Z`,
//! without a zero at the end. Before the start of year 1 the number is negative, so `0000-12-31T23:59:59.5Z` has the
//! key `dateTime:-0.5Z`.
//!
//! The key of a list is the word `list` and the key of each item. In front of each item's key are a space, the number
//! of bytes of that key and a colon. A list of one item has the key of that item, because the two are the same value.
//!
//! ```
//! use xsd_rs::Datatype;
//!
//! let names = Datatype::NmTokens.parse("red green")?;
//! assert_eq!(
//!     names.identity_key().as_str(),
//!     "list 10:string:red 12:string:green"
//! );
//! assert_eq!(
//!     Datatype::NmTokens.parse("red")?.identity_key().as_str(),
//!     "string:red"
//! );
//!
//! let day = Datatype::Date.parse("2002-10-10+12:00")?;
//! assert_eq!(day.identity_key().as_str(), "date:2002-10-10+12:00");
//! assert_eq!(
//!     day.equality_key().as_ref().map(|key| key.as_str()),
//!     Some("date:63169761600Z")
//! );
//! # Ok::<(), xsd_rs::Error>(())
//! ```
//!
//! # In a database
//!
//! Compare the texts byte for byte. A collation that ignores case or spaces at the end makes one key of `string:a`,
//! `string:A` and `string:a `, which belong to three values.
//!
//! A key contains the characters of its value without escapes, so it can have line breaks and every other character
//! that XML allows. It's about as long as the canonical representation of the value, plus a little for each item of a
//! list. If your index limits the length of a text, store a hash of the key.

mod equality;
mod identity;
mod text;

pub use equality::EqualityKey;
pub use identity::IdentityKey;
