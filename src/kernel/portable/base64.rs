//! Base64, one group of three octets at a time.

use crate::kernel::base64::encode_groups;
use core::mem::MaybeUninit;

/// Writes the four characters of each three octets to the start of `text`, with padding behind the last ones.
///
/// `text` has room for four characters for each three octets or a part of them, or more. What stands behind the characters may
/// change too.
#[inline]
pub(in crate::kernel) fn encode(octets: &[u8], text: &mut [MaybeUninit<u8>]) {
    encode_groups(octets, text);
}
