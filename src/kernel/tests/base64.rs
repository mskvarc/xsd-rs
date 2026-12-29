use crate::kernel::{
    base64::{self, ALPHABET},
    portable,
    tests::{inputs::Inputs, written_text::written},
};
use alloc::string::String;
use core::mem::MaybeUninit;

/// The characters of the octets, group by group.
fn encode(octets: &[u8]) -> String {
    let character = |bits: u32| char::from(ALPHABET[(bits & 63) as usize]);
    let group = |octets: &[u8]| {
        let bits = (0..3).fold(0, |bits, place| bits << 8 | u32::from(octets.get(place).copied().unwrap_or_default()));
        let characters = [bits >> 18, bits >> 12, bits >> 6, bits].map(character);
        (0..4)
            .map(move |place| if place <= octets.len() { characters[place] } else { '=' })
            .collect::<String>()
    };
    octets.chunks(3).map(group).collect()
}

/// What stands behind a text that is not empty.
fn appended(octets: &[u8]) -> String {
    let mut text = String::from("\u{e9} ");
    base64::append(octets, &mut text);
    text.strip_prefix("\u{e9} ").unwrap().into()
}

#[test]
fn a_group_is_what_rfc_4648_section_10_shows() {
    for (octets, text) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(appended(octets.as_bytes()), text);
    }
}

#[test]
fn a_plain_form_writes_every_group() {
    for (octets, text) in [("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
        assert_eq!(written(8, |place| portable::base64::encode(octets.as_bytes(), place)), text);
    }
}

#[test]
fn octets_are_written_as_their_groups_are() {
    Inputs::of_bytes(|_| true).compare(encode, appended);
    Inputs::of_bytes(|_| true).compare(
        |octets| (octets.len() <= 192).then(|| encode(octets)),
        |octets| base64::encode(octets, &mut [MaybeUninit::uninit(); 256]).map(String::from),
    );
}
