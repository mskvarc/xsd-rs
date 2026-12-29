//! Literals of the two binary datatypes.

use crate::{draw::Draw, literals::Spelling};

/// `octets` octets as `hexBinary` in capitals, which is the canonical spelling.
pub(crate) fn hex_of(draw: &mut Draw, octets: u64) -> String {
    draw.text("0123456789ABCDEF", 2 * octets)
}

/// 16 to 32 octets as `hexBinary`. Half of those that are sent are in small letters.
pub(crate) fn hex(draw: &mut Draw, spelling: Spelling) -> String {
    let octets = draw.number(16, 32);
    let literal = hex_of(draw, octets);
    if spelling.differs(draw, 50) { literal.to_ascii_lowercase() } else { literal }
}

/// `octets` octets as `base64Binary` without a space, which is the canonical spelling.
pub(crate) fn base64_of(draw: &mut Draw, octets: u64) -> String {
    let whole = draw.text("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/", octets / 3 * 4);
    // The last character before the padding has only bits that belong to an octet.
    let end = match octets % 3 {
        0 => String::new(),
        1 => draw.text("AQgw", 2) + "==",
        _ => draw.text("AQgw", 2) + draw.pick(&["A", "E", "I", "M", "Q", "U", "Y", "c", "g", "k", "o", "s", "w", "0", "4", "8"]) + "=",
    };
    whole + &end
}

/// 16 to 32 octets as `base64Binary`.
pub(crate) fn base64(draw: &mut Draw, _spelling: Spelling) -> String {
    let octets = draw.number(16, 32);
    base64_of(draw, octets)
}
