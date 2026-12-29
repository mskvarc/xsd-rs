//! Percent-encoding (RFC 3986 section 2.1).

/// The octets of a character in UTF-8, each as a percent sign and two digits. The digits are of upper case, as the section
/// asks for.
pub(crate) fn percent_encoded(character: char) -> impl Iterator<Item = char> {
    let mut octets = [0; 4];
    let length = character.encode_utf8(&mut octets).len();
    octets.into_iter().take(length).flat_map(|octet| ['%', digit(octet >> 4), digit(octet & 0x0F)])
}

/// The hexadecimal digit of a number below 16.
fn digit(number: u8) -> char {
    char::from(if number < 10 { b'0' + number } else { b'A' - 10 + number })
}
