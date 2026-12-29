//! The sequences of octets, `xs:anyURI` and the lists whose literals need no context.

use crate::round_trips::round_trip;
use xsd_rs::{
    Datatype,
    binary::{Base64Binary, HexBinary},
    name::{IdRefs, NmTokens},
    uri::AnyUri,
};

const OCTETS: &[&str] = &["", "00", "0f", "Fa", "f", " "];
const GROUPS: &[&str] = &["", "AQID", "A Q I D ", "+/zZ", "A"];
const PADDED: &[&str] = &["", "AQ==", "AQ= =", "AQI=", "AR=="];
const REFERENCES: &[&str] = &["", "http://example.org/", "é", "%20", " ", "\u{1}"];
const ITEMS: &[&str] = &["", "a", "-b", "é", " "];

/// The round trip of each datatype.
pub(super) fn round_trips() -> Vec<(Datatype, usize)> {
    let items = &[ITEMS, &[" "], ITEMS, ITEMS][..];
    vec![
        round_trip::<HexBinary>(&[OCTETS, OCTETS, OCTETS], "09afAFg "),
        round_trip::<Base64Binary>(&[GROUPS, GROUPS, PADDED], "AQIgw+/= -"),
        round_trip::<AnyUri>(&[REFERENCES, REFERENCES, REFERENCES], "a:/%é \t\u{0}"),
        round_trip::<NmTokens>(items, "a-é: \t"),
        round_trip::<IdRefs>(items, "a-é: \t"),
    ]
}
