use crate::kernel::{
    hex,
    portable,
    tests::{inputs::Inputs, written_text::written},
};
use alloc::{format, string::String, vec::Vec};
use core::mem::MaybeUninit;

/// The digits as the portable form writes them.
fn encode(octets: &[u8]) -> String {
    written(2 * octets.len(), |text| portable::hex::encode(octets, text))
}

/// The octets as the plain form reads them, two digits at a time.
fn decode(text: &[u8]) -> Option<Vec<u8>> {
    let digit = |character: &u8| char::from(*character).to_digit(16);
    let (pairs, rest) = text.as_chunks::<2>();
    let octet = |[first, second]: &[u8; 2]| u8::try_from(digit(first)? << 4 | digit(second)?).ok();
    pairs.iter().map(octet).collect::<Option<Vec<u8>>>().filter(|_| rest.is_empty())
}

/// What stands behind a text that is not empty.
fn appended(octets: &[u8]) -> String {
    let mut text = String::from("\u{e9} ");
    hex::append(octets, &mut text);
    text.strip_prefix("\u{e9} ").unwrap().into()
}

#[test]
fn octets_are_written_as_the_portable_form_writes_them() {
    Inputs::of_bytes(|_| true).compare(encode, appended);
    Inputs::of_bytes(|_| true).compare(
        |octets| (octets.len() <= 128).then(|| encode(octets)),
        |octets| hex::encode(octets, &mut [MaybeUninit::uninit(); 256]).map(String::from),
    );
}

#[test]
fn every_octet_is_its_two_digits() {
    for octet in 0..=u8::MAX {
        let text = format!("{octet:02X}");
        assert_eq!((encode(&[octet]), appended(&[octet])), (text.clone(), text));
    }
}

#[test]
fn digits_are_read_as_pairs() {
    Inputs::of_bytes(|byte| byte.is_ascii_hexdigit()).compare(decode, hex::decode);
}

#[test]
fn a_plain_form_reads_every_digit() {
    let text = b"0123456789abcdefABCDEF0F9a5B7c3D";
    let mut octets = [MaybeUninit::new(0); 16];
    assert!(portable::hex::decode(text, &mut octets));
    let (halves, _) = text.as_chunks::<16>();
    let (quarters, _) = text.as_chunks::<8>();
    assert_eq!(
        portable::hex::decode_two_pairs(text, text).map(|two| two.concat()),
        decode(&[*text, *text].concat())
    );
    assert_eq!(portable::hex::decode_two(&halves[0], &halves[1]).map(|two| two.concat()), decode(text));
    assert_eq!(
        portable::hex::decode_two_halves(quarters[1], quarters[2]).map(|two| two.concat()),
        decode(&text[8..24])
    );
    assert!(!portable::hex::decode(b"0g", &mut [MaybeUninit::new(0)]));
    assert_eq!(portable::hex::decode_two(&halves[0], b"000000000000g000"), None);
    assert_eq!(portable::hex::decode_two_halves(*b"000000/0", quarters[0]), None);
}
