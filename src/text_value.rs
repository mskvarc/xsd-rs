//! The traits that show the text of a value and the checked way in, which every type that holds a text shares.

use crate::{Error, XsdType, error::ErrorKind, xsd_type::sealed::Internal};

/// Checks that a text is a value of `T`, whose literals are its values. A refusal keeps the place of the fault.
pub(crate) fn check<T: XsdType>(text: &str) -> Result<(), Error> {
    T::check(text, Internal(())).map_err(|error| error.with_kind(ErrorKind::ValueSpace))
}

/// Writes everything that a type has whose literals are its values, one type in each row.
///
/// A row has the datatype and the scanner, then the types whose texts are checked, and at the end those that hold every text
/// of this one. The first list leaves out `&str`, `String` and `Cow<str>`, which every type has.
macro_rules! text_type {
    ($($type:ident as $datatype:ident, $scan:path, from [$($source:ty),*], into [$($target:ty),*];)*) => {
        $(
            $crate::text_value::text_value!($type as $datatype);

            $crate::xsd_type::read_from_str!($type);

            // Normalized whitespace comes in a `Cow`.
            $crate::text_value::narrowed_text!($type from alloc::string::String, alloc::borrow::Cow<'_, str> $(, $source)*);

            $crate::text_value::widened_text!($type into $($target),*);

            impl $crate::xsd_type::sealed::LexicalMapping for $type {
                fn check(literal: &str, _: $crate::xsd_type::sealed::Internal) -> Result<(), $crate::Error> {
                    $scan(literal).map_err(|fault| $crate::Error::lexical($crate::Datatype::$datatype, fault))
                }

                fn read(
                    literal: &str,
                    _: &$crate::Context<'_>,
                    internal: $crate::xsd_type::sealed::Internal,
                ) -> Result<$type, $crate::Error> {
                    $type::check(literal, internal)?;
                    Ok($type::from_checked(literal.into()))
                }

                fn is_canonical(literal: &str, internal: $crate::xsd_type::sealed::Internal) -> bool {
                    $type::check(literal, internal).is_ok()
                }
            }
        )*
    };
}

/// Writes the traits that show a type as the text of its method `as_str`, for each type and its generic parameters.
///
/// `Borrow<str>` asks that `==` and `Hash` of the type are those of the text. A map keyed by such a type is then searched
/// with a `&str`.
macro_rules! reads_as_text {
    ($([$($generics:tt)*] $type:ty;)*) => {
        $(
            impl<$($generics)*> core::ops::Deref for $type {
                type Target = str;

                fn deref(&self) -> &str {
                    self.as_str()
                }
            }

            impl<$($generics)*> AsRef<str> for $type {
                fn as_ref(&self) -> &str {
                    self.as_str()
                }
            }

            impl<$($generics)*> core::borrow::Borrow<str> for $type {
                fn borrow(&self) -> &str {
                    self.as_str()
                }
            }

            /// Writes the text as it is. A width and a fill apply, as they do to a `str`.
            impl<$($generics)*> core::fmt::Display for $type {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    core::fmt::Display::fmt(self.as_str(), f)
                }
            }

            // By hand, because the text says all that there is to show.
            impl<$($generics)*> core::fmt::Debug for $type {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    core::fmt::Debug::fmt(self.as_str(), f)
                }
            }
        )*
    };
}

/// Writes the traits of a type over a `String` in its field `0`, with its datatype. A literal can need more than its text to
/// be a value.
///
/// `Hash` and `==` are derived, so they are those of the text. No type gets an order, because the Recommendation
/// prescribes none for texts.
macro_rules! text_value {
    ($type:ident as $datatype:ident) => {
        impl $type {
            /// The text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// The value of a text that the caller knows to be in the value space.
            pub(crate) fn from_checked(text: alloc::string::String) -> $type {
                $type(text)
            }
        }

        impl $crate::XsdType for $type {
            const DATATYPE: $crate::Datatype = $crate::Datatype::$datatype;

            fn total_cmp(&self, other: &$type) -> core::cmp::Ordering {
                self.0.cmp(&other.0)
            }

            fn append_to(&self, text: &mut alloc::string::String) {
                text.push_str(&self.0);
            }
        }

        $crate::text_value::reads_as_text!([] $type;);

        impl From<$type> for alloc::string::String {
            fn from(value: $type) -> alloc::string::String {
                value.0
            }
        }

        $crate::text_value::equal_to_text!($type, str, &str, alloc::string::String);
    };
}

/// Writes the equality of a type with each type of string, in both directions.
macro_rules! equal_to_text {
    ($type:ident, $($string:ty),*) => {
        $(
            impl PartialEq<$string> for $type {
                fn eq(&self, other: &$string) -> bool {
                    let other: &str = other;
                    self.as_str() == other
                }
            }

            impl PartialEq<$type> for $string {
                fn eq(&self, other: &$type) -> bool {
                    other == self
                }
            }
        )*
    };
}

/// Writes `TryFrom` for `&str` and for each other source into a type that does not hold all its texts. Every text is
/// its own literal, so the check is that of the lexical space. A source taken by value gives its text back on refusal.
macro_rules! narrowed_text {
    ($type:ident from $($source:ty),+) => {
        $(
            /// Checks the text. Whitespace isn't trimmed. A refused text comes back with the error in
            /// [`Rejected`](crate::error::Rejected).
            impl TryFrom<$source> for $type {
                type Error = $crate::error::Rejected;

                fn try_from(text: $source) -> Result<$type, $crate::error::Rejected> {
                    match $crate::text_value::check::<$type>(&text) {
                        Ok(()) => Ok($type::from_checked(text.into())),
                        Err(error) => Err($crate::error::Rejected::new(text.into(), error)),
                    }
                }
            }
        )+

        /// Checks the text and copies it. Whitespace isn't trimmed.
        ///
        /// A refused text isn't copied. The conversion from a `Cow` copies a borrowed text even then, because its error
        /// gives the text back.
        impl TryFrom<&str> for $type {
            type Error = $crate::Error;

            fn try_from(text: &str) -> Result<$type, $crate::Error> {
                $crate::text_value::check::<$type>(text)?;
                Ok($type::from_checked(text.into()))
            }
        }
    };
}

/// Writes `From` for a type into each type that holds all its texts.
macro_rules! widened_text {
    ($type:ident into $($target:ty),*) => {
        $(
            /// The same text.
            impl From<$type> for $target {
                fn from(value: $type) -> $target {
                    <$target>::from_checked(value.into())
                }
            }
        )*
    };
}

pub(crate) use equal_to_text;
pub(crate) use narrowed_text;
pub(crate) use reads_as_text;
pub(crate) use text_type;
pub(crate) use text_value;
pub(crate) use widened_text;
