//! What the two binary types share, which is everything but the notation of the octets.

use crate::canonical_text::write_in_parts;
use core::{fmt, mem::MaybeUninit};

/// The number of characters that are written at once through a buffer on the stack.
///
/// A `String` that grows by large parts moves less often.
pub(super) const BLOCK: usize = 2048;

/// Writes the lexical mapping and the traits of each type over a `Vec<u8>` in its field `0`, with the functions that check
/// a literal, read its octets and know its canonical form, and the one that writes that form behind a text.
macro_rules! octets {
    ($($type:ident, $check:path, $octets_of:path, $is_canonical:path, $append:path;)*) => {
        $(
            impl $crate::xsd_type::sealed::LexicalMapping for $type {
                fn check(literal: &str, _: $crate::xsd_type::sealed::Internal) -> Result<(), $crate::Error> {
                    $check(literal).map_err(|fault| $crate::Error::lexical($crate::Datatype::$type, fault))
                }

                fn read(
                    literal: &str,
                    _: &$crate::Context<'_>,
                    _: $crate::xsd_type::sealed::Internal,
                ) -> Result<$type, $crate::Error> {
                    let octets = $octets_of(literal);
                    octets.map($type).map_err(|fault| $crate::Error::lexical($crate::Datatype::$type, fault))
                }

                fn is_canonical(literal: &str, _: $crate::xsd_type::sealed::Internal) -> bool {
                    $is_canonical(literal)
                }
            }

            impl $type {
                /// The canonical representation, which the codec writes at once.
                pub(crate) fn to_text(&self) -> alloc::string::String {
                    let mut text = alloc::string::String::new();
                    $append(&self.0, &mut text);
                    text
                }
            }

            impl $crate::XsdType for $type {
                const DATATYPE: $crate::Datatype = $crate::Datatype::$type;

                fn total_cmp(&self, other: &$type) -> core::cmp::Ordering {
                    self.0.cmp(&other.0)
                }

                fn append_to(&self, text: &mut alloc::string::String) {
                    $append(&self.0, text);
                }
            }

            impl core::ops::Deref for $type {
                type Target = [u8];

                fn deref(&self) -> &[u8] {
                    &self.0
                }
            }

            impl AsRef<[u8]> for $type {
                fn as_ref(&self) -> &[u8] {
                    &self.0
                }
            }

            // Equality and hash are those of the octets, so a map keyed by values is searched with a slice.
            impl core::borrow::Borrow<[u8]> for $type {
                fn borrow(&self) -> &[u8] {
                    &self.0
                }
            }

            impl From<alloc::vec::Vec<u8>> for $type {
                fn from(octets: alloc::vec::Vec<u8>) -> $type {
                    $type(octets)
                }
            }

            impl From<&[u8]> for $type {
                fn from(octets: &[u8]) -> $type {
                    $type(octets.into())
                }
            }

            impl<const N: usize> From<[u8; N]> for $type {
                fn from(octets: [u8; N]) -> $type {
                    $type(octets.into())
                }
            }

            impl<const N: usize> From<&[u8; N]> for $type {
                fn from(octets: &[u8; N]) -> $type {
                    $type(octets.into())
                }
            }

            impl From<$type> for alloc::vec::Vec<u8> {
                fn from(value: $type) -> alloc::vec::Vec<u8> {
                    value.0
                }
            }
        )*
    };
}

pub(super) use octets;

/// Writes the canonical representation of `octets` through a buffer, so that a long value needs no second copy of its text.
///
/// `encode` writes the characters of a part of the octets into the buffer, and [`BLOCK`] bytes hold those of `at_once`.
pub(super) fn write_text(
    octets: &[u8],
    f: &mut fmt::Formatter<'_>,
    at_once: usize,
    encode: impl for<'b> Fn(&[u8], &'b mut [MaybeUninit<u8>]) -> Option<&'b str>,
) -> fmt::Result {
    write_in_parts(f, |out| {
        let mut buffer = [MaybeUninit::uninit(); BLOCK];
        octets
            .chunks(at_once)
            .try_for_each(|part| out.write_str(encode(part, &mut buffer).ok_or(fmt::Error)?))
    })
}
