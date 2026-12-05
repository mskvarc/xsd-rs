//! XML names.
//!
//! `Name`, `NCName` and `NMTOKEN` follow the character classes of XML 1.0
//! Appendix B, which XSD 1.0 refers to. `QName` follows the name characters
//! of Namespaces in XML 1.0.

/// Checks that `s` is an XML 1.0 `Name`.
///
/// ```abnf
/// Name = (Letter / "_" / ":") *NameChar
/// ```
pub(crate) fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| is_letter(c) || matches!(c, '_' | ':')) && chars.all(is_name_char)
}

/// Checks that `s` is a Namespaces in XML 1.0 `NCName`, under the
/// character classes of XML 1.0 Appendix B.
///
/// ```abnf
/// NCName     = (Letter / "_") *NCNameChar
/// NCNameChar = Letter / Digit / "." / "-" / "_" / CombiningChar / Extender
/// ```
pub(crate) fn is_nc_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| is_letter(c) || c == '_') && chars.all(|c| c != ':' && is_name_char(c))
}

/// Checks that `s` is an XML 1.0 `Nmtoken`.
///
/// ```abnf
/// Nmtoken = 1*NameChar
/// ```
pub(crate) fn is_nmtoken(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_name_char)
}

/// Checks that `s` is a Namespaces in XML 1.0 `QName`.
///
/// ```abnf
/// QName = (Prefix ":" LocalPart) / LocalPart
/// ```
pub(crate) fn is_q_name(s: &str) -> bool {
    match s.split_once(':') {
        Some((prefix, local_part)) => is_q_name_nc_name(prefix) && is_q_name_nc_name(local_part),
        None => is_q_name_nc_name(s),
    }
}

/// ```abnf
/// NCName = NCNameStartChar *NCNameChar
///
/// NCNameStartChar = ALPHA / "_" / %xC0-D6 / %xD8-F6 / %xF8-2FF / %x370-37D / %x37F-1FFF / %x200C-200D / %x2070-218F / %x2C00-2FEF / %x3001-D7FF / %xF900-FDCF / %xFDF0-FFFD / %x10000-EFFFF
///
/// NCNameChar = NCNameStartChar / "-" / "." / DIGIT / %xB7 / %x0300-036F / %x203F-2040
/// ```
fn is_q_name_nc_name(s: &str) -> bool {
    let is_start = |c| {
        matches!(c,
            'A'..='Z' | 'a'..='z' | '_' | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}' | '\u{f8}'..='\u{2ff}' | '\u{370}'..='\u{37d}'
            | '\u{37f}'..='\u{1fff}' | '\u{200c}'..='\u{200d}' | '\u{2070}'..='\u{218f}' | '\u{2c00}'..='\u{2fef}'
            | '\u{3001}'..='\u{d7ff}' | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}' | '\u{10000}'..='\u{effff}'
        )
    };

    let mut chars = s.chars();
    chars.next().is_some_and(is_start)
        && chars.all(|c| is_start(c) || matches!(c, '-' | '.' | '0'..='9' | '\u{b7}' | '\u{300}'..='\u{36f}' | '\u{203f}'..='\u{2040}'))
}

/// ```abnf
/// Letter = BaseChar / Ideographic
/// ```
fn is_letter(c: char) -> bool {
    in_ranges(c, BASE_CHAR) || in_ranges(c, IDEOGRAPHIC)
}

/// ```abnf
/// NameChar = Letter / Digit / "." / "-" / "_" / ":" / CombiningChar / Extender
/// ```
fn is_name_char(c: char) -> bool {
    is_letter(c) || matches!(c, '.' | '-' | '_' | ':') || in_ranges(c, DIGIT) || in_ranges(c, COMBINING_CHAR) || in_ranges(c, EXTENDER)
}

/// Checks that `c` is in one of `ranges`, sorted and disjoint.
fn in_ranges(c: char, ranges: &[(char, char)]) -> bool {
    ranges
        .binary_search_by(|&(lo, hi)| {
            if hi < c {
                std::cmp::Ordering::Less
            } else if lo > c {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// `BaseChar`, XML 1.0 Appendix B.
#[rustfmt::skip]
const BASE_CHAR: &[(char, char)] = &[
    ('\u{41}', '\u{5a}'), ('\u{61}', '\u{7a}'), ('\u{c0}', '\u{d6}'), ('\u{d8}', '\u{f6}'), ('\u{f8}', '\u{ff}'), ('\u{100}', '\u{131}'),
    ('\u{134}', '\u{13e}'), ('\u{141}', '\u{148}'), ('\u{14a}', '\u{17e}'), ('\u{180}', '\u{1c3}'), ('\u{1cd}', '\u{1f0}'), ('\u{1f4}', '\u{1f5}'),
    ('\u{1fa}', '\u{217}'), ('\u{250}', '\u{2a8}'), ('\u{2bb}', '\u{2c1}'), ('\u{386}', '\u{386}'), ('\u{388}', '\u{38a}'), ('\u{38c}', '\u{38c}'),
    ('\u{38e}', '\u{3a1}'), ('\u{3a3}', '\u{3ce}'), ('\u{3d0}', '\u{3d6}'), ('\u{3da}', '\u{3da}'), ('\u{3dc}', '\u{3dc}'), ('\u{3de}', '\u{3de}'),
    ('\u{3e0}', '\u{3e0}'), ('\u{3e2}', '\u{3f3}'), ('\u{401}', '\u{40c}'), ('\u{40e}', '\u{44f}'), ('\u{451}', '\u{45c}'), ('\u{45e}', '\u{481}'),
    ('\u{490}', '\u{4c4}'), ('\u{4c7}', '\u{4c8}'), ('\u{4cb}', '\u{4cc}'), ('\u{4d0}', '\u{4eb}'), ('\u{4ee}', '\u{4f5}'), ('\u{4f8}', '\u{4f9}'),
    ('\u{531}', '\u{556}'), ('\u{559}', '\u{559}'), ('\u{561}', '\u{586}'), ('\u{5d0}', '\u{5ea}'), ('\u{5f0}', '\u{5f2}'), ('\u{621}', '\u{63a}'),
    ('\u{641}', '\u{64a}'), ('\u{671}', '\u{6b7}'), ('\u{6ba}', '\u{6be}'), ('\u{6c0}', '\u{6ce}'), ('\u{6d0}', '\u{6d3}'), ('\u{6d5}', '\u{6d5}'),
    ('\u{6e5}', '\u{6e6}'), ('\u{905}', '\u{939}'), ('\u{93d}', '\u{93d}'), ('\u{958}', '\u{961}'), ('\u{985}', '\u{98c}'), ('\u{98f}', '\u{990}'),
    ('\u{993}', '\u{9a8}'), ('\u{9aa}', '\u{9b0}'), ('\u{9b2}', '\u{9b2}'), ('\u{9b6}', '\u{9b9}'), ('\u{9dc}', '\u{9dd}'), ('\u{9df}', '\u{9e1}'),
    ('\u{9f0}', '\u{9f1}'), ('\u{a05}', '\u{a0a}'), ('\u{a0f}', '\u{a10}'), ('\u{a13}', '\u{a28}'), ('\u{a2a}', '\u{a30}'), ('\u{a32}', '\u{a33}'),
    ('\u{a35}', '\u{a36}'), ('\u{a38}', '\u{a39}'), ('\u{a59}', '\u{a5c}'), ('\u{a5e}', '\u{a5e}'), ('\u{a72}', '\u{a74}'), ('\u{a85}', '\u{a8b}'),
    ('\u{a8d}', '\u{a8d}'), ('\u{a8f}', '\u{a91}'), ('\u{a93}', '\u{aa8}'), ('\u{aaa}', '\u{ab0}'), ('\u{ab2}', '\u{ab3}'), ('\u{ab5}', '\u{ab9}'),
    ('\u{abd}', '\u{abd}'), ('\u{ae0}', '\u{ae0}'), ('\u{b05}', '\u{b0c}'), ('\u{b0f}', '\u{b10}'), ('\u{b13}', '\u{b28}'), ('\u{b2a}', '\u{b30}'),
    ('\u{b32}', '\u{b33}'), ('\u{b36}', '\u{b39}'), ('\u{b3d}', '\u{b3d}'), ('\u{b5c}', '\u{b5d}'), ('\u{b5f}', '\u{b61}'), ('\u{b85}', '\u{b8a}'),
    ('\u{b8e}', '\u{b90}'), ('\u{b92}', '\u{b95}'), ('\u{b99}', '\u{b9a}'), ('\u{b9c}', '\u{b9c}'), ('\u{b9e}', '\u{b9f}'), ('\u{ba3}', '\u{ba4}'),
    ('\u{ba8}', '\u{baa}'), ('\u{bae}', '\u{bb5}'), ('\u{bb7}', '\u{bb9}'), ('\u{c05}', '\u{c0c}'), ('\u{c0e}', '\u{c10}'), ('\u{c12}', '\u{c28}'),
    ('\u{c2a}', '\u{c33}'), ('\u{c35}', '\u{c39}'), ('\u{c60}', '\u{c61}'), ('\u{c85}', '\u{c8c}'), ('\u{c8e}', '\u{c90}'), ('\u{c92}', '\u{ca8}'),
    ('\u{caa}', '\u{cb3}'), ('\u{cb5}', '\u{cb9}'), ('\u{cde}', '\u{cde}'), ('\u{ce0}', '\u{ce1}'), ('\u{d05}', '\u{d0c}'), ('\u{d0e}', '\u{d10}'),
    ('\u{d12}', '\u{d28}'), ('\u{d2a}', '\u{d39}'), ('\u{d60}', '\u{d61}'), ('\u{e01}', '\u{e2e}'), ('\u{e30}', '\u{e30}'), ('\u{e32}', '\u{e33}'),
    ('\u{e40}', '\u{e45}'), ('\u{e81}', '\u{e82}'), ('\u{e84}', '\u{e84}'), ('\u{e87}', '\u{e88}'), ('\u{e8a}', '\u{e8a}'), ('\u{e8d}', '\u{e8d}'),
    ('\u{e94}', '\u{e97}'), ('\u{e99}', '\u{e9f}'), ('\u{ea1}', '\u{ea3}'), ('\u{ea5}', '\u{ea5}'), ('\u{ea7}', '\u{ea7}'), ('\u{eaa}', '\u{eab}'),
    ('\u{ead}', '\u{eae}'), ('\u{eb0}', '\u{eb0}'), ('\u{eb2}', '\u{eb3}'), ('\u{ebd}', '\u{ebd}'), ('\u{ec0}', '\u{ec4}'), ('\u{f40}', '\u{f47}'),
    ('\u{f49}', '\u{f69}'), ('\u{10a0}', '\u{10c5}'), ('\u{10d0}', '\u{10f6}'), ('\u{1100}', '\u{1100}'), ('\u{1102}', '\u{1103}'), ('\u{1105}', '\u{1107}'),
    ('\u{1109}', '\u{1109}'), ('\u{110b}', '\u{110c}'), ('\u{110e}', '\u{1112}'), ('\u{113c}', '\u{113c}'), ('\u{113e}', '\u{113e}'), ('\u{1140}', '\u{1140}'),
    ('\u{114c}', '\u{114c}'), ('\u{114e}', '\u{114e}'), ('\u{1150}', '\u{1150}'), ('\u{1154}', '\u{1155}'), ('\u{1159}', '\u{1159}'), ('\u{115f}', '\u{1161}'),
    ('\u{1163}', '\u{1163}'), ('\u{1165}', '\u{1165}'), ('\u{1167}', '\u{1167}'), ('\u{1169}', '\u{1169}'), ('\u{116d}', '\u{116e}'), ('\u{1172}', '\u{1173}'),
    ('\u{1175}', '\u{1175}'), ('\u{119e}', '\u{119e}'), ('\u{11a8}', '\u{11a8}'), ('\u{11ab}', '\u{11ab}'), ('\u{11ae}', '\u{11af}'), ('\u{11b7}', '\u{11b8}'),
    ('\u{11ba}', '\u{11ba}'), ('\u{11bc}', '\u{11c2}'), ('\u{11eb}', '\u{11eb}'), ('\u{11f0}', '\u{11f0}'), ('\u{11f9}', '\u{11f9}'), ('\u{1e00}', '\u{1e9b}'),
    ('\u{1ea0}', '\u{1ef9}'), ('\u{1f00}', '\u{1f15}'), ('\u{1f18}', '\u{1f1d}'), ('\u{1f20}', '\u{1f45}'), ('\u{1f48}', '\u{1f4d}'), ('\u{1f50}', '\u{1f57}'),
    ('\u{1f59}', '\u{1f59}'), ('\u{1f5b}', '\u{1f5b}'), ('\u{1f5d}', '\u{1f5d}'), ('\u{1f5f}', '\u{1f7d}'), ('\u{1f80}', '\u{1fb4}'), ('\u{1fb6}', '\u{1fbc}'),
    ('\u{1fbe}', '\u{1fbe}'), ('\u{1fc2}', '\u{1fc4}'), ('\u{1fc6}', '\u{1fcc}'), ('\u{1fd0}', '\u{1fd3}'), ('\u{1fd6}', '\u{1fdb}'), ('\u{1fe0}', '\u{1fec}'),
    ('\u{1ff2}', '\u{1ff4}'), ('\u{1ff6}', '\u{1ffc}'), ('\u{2126}', '\u{2126}'), ('\u{212a}', '\u{212b}'), ('\u{212e}', '\u{212e}'), ('\u{2180}', '\u{2182}'),
    ('\u{3041}', '\u{3094}'), ('\u{30a1}', '\u{30fa}'), ('\u{3105}', '\u{312c}'), ('\u{ac00}', '\u{d7a3}'),
];

/// `Ideographic`, XML 1.0 Appendix B.
#[rustfmt::skip]
const IDEOGRAPHIC: &[(char, char)] = &[
    ('\u{3007}', '\u{3007}'), ('\u{3021}', '\u{3029}'), ('\u{4e00}', '\u{9fa5}'),
];

/// `CombiningChar`, XML 1.0 Appendix B.
#[rustfmt::skip]
const COMBINING_CHAR: &[(char, char)] = &[
    ('\u{300}', '\u{345}'), ('\u{360}', '\u{361}'), ('\u{483}', '\u{486}'), ('\u{591}', '\u{5a1}'), ('\u{5a3}', '\u{5b9}'), ('\u{5bb}', '\u{5bd}'),
    ('\u{5bf}', '\u{5bf}'), ('\u{5c1}', '\u{5c2}'), ('\u{5c4}', '\u{5c4}'), ('\u{64b}', '\u{652}'), ('\u{670}', '\u{670}'), ('\u{6d6}', '\u{6dc}'),
    ('\u{6dd}', '\u{6df}'), ('\u{6e0}', '\u{6e4}'), ('\u{6e7}', '\u{6e8}'), ('\u{6ea}', '\u{6ed}'), ('\u{901}', '\u{903}'), ('\u{93c}', '\u{93c}'),
    ('\u{93e}', '\u{94c}'), ('\u{94d}', '\u{94d}'), ('\u{951}', '\u{954}'), ('\u{962}', '\u{963}'), ('\u{981}', '\u{983}'), ('\u{9bc}', '\u{9bc}'),
    ('\u{9be}', '\u{9be}'), ('\u{9bf}', '\u{9bf}'), ('\u{9c0}', '\u{9c4}'), ('\u{9c7}', '\u{9c8}'), ('\u{9cb}', '\u{9cd}'), ('\u{9d7}', '\u{9d7}'),
    ('\u{9e2}', '\u{9e3}'), ('\u{a02}', '\u{a02}'), ('\u{a3c}', '\u{a3c}'), ('\u{a3e}', '\u{a3e}'), ('\u{a3f}', '\u{a3f}'), ('\u{a40}', '\u{a42}'),
    ('\u{a47}', '\u{a48}'), ('\u{a4b}', '\u{a4d}'), ('\u{a70}', '\u{a71}'), ('\u{a81}', '\u{a83}'), ('\u{abc}', '\u{abc}'), ('\u{abe}', '\u{ac5}'),
    ('\u{ac7}', '\u{ac9}'), ('\u{acb}', '\u{acd}'), ('\u{b01}', '\u{b03}'), ('\u{b3c}', '\u{b3c}'), ('\u{b3e}', '\u{b43}'), ('\u{b47}', '\u{b48}'),
    ('\u{b4b}', '\u{b4d}'), ('\u{b56}', '\u{b57}'), ('\u{b82}', '\u{b83}'), ('\u{bbe}', '\u{bc2}'), ('\u{bc6}', '\u{bc8}'), ('\u{bca}', '\u{bcd}'),
    ('\u{bd7}', '\u{bd7}'), ('\u{c01}', '\u{c03}'), ('\u{c3e}', '\u{c44}'), ('\u{c46}', '\u{c48}'), ('\u{c4a}', '\u{c4d}'), ('\u{c55}', '\u{c56}'),
    ('\u{c82}', '\u{c83}'), ('\u{cbe}', '\u{cc4}'), ('\u{cc6}', '\u{cc8}'), ('\u{cca}', '\u{ccd}'), ('\u{cd5}', '\u{cd6}'), ('\u{d02}', '\u{d03}'),
    ('\u{d3e}', '\u{d43}'), ('\u{d46}', '\u{d48}'), ('\u{d4a}', '\u{d4d}'), ('\u{d57}', '\u{d57}'), ('\u{e31}', '\u{e31}'), ('\u{e34}', '\u{e3a}'),
    ('\u{e47}', '\u{e4e}'), ('\u{eb1}', '\u{eb1}'), ('\u{eb4}', '\u{eb9}'), ('\u{ebb}', '\u{ebc}'), ('\u{ec8}', '\u{ecd}'), ('\u{f18}', '\u{f19}'),
    ('\u{f35}', '\u{f35}'), ('\u{f37}', '\u{f37}'), ('\u{f39}', '\u{f39}'), ('\u{f3e}', '\u{f3e}'), ('\u{f3f}', '\u{f3f}'), ('\u{f71}', '\u{f84}'),
    ('\u{f86}', '\u{f8b}'), ('\u{f90}', '\u{f95}'), ('\u{f97}', '\u{f97}'), ('\u{f99}', '\u{fad}'), ('\u{fb1}', '\u{fb7}'), ('\u{fb9}', '\u{fb9}'),
    ('\u{20d0}', '\u{20dc}'), ('\u{20e1}', '\u{20e1}'), ('\u{302a}', '\u{302f}'), ('\u{3099}', '\u{3099}'), ('\u{309a}', '\u{309a}'),
];

/// `Digit`, XML 1.0 Appendix B.
#[rustfmt::skip]
const DIGIT: &[(char, char)] = &[
    ('\u{30}', '\u{39}'), ('\u{660}', '\u{669}'), ('\u{6f0}', '\u{6f9}'), ('\u{966}', '\u{96f}'), ('\u{9e6}', '\u{9ef}'), ('\u{a66}', '\u{a6f}'),
    ('\u{ae6}', '\u{aef}'), ('\u{b66}', '\u{b6f}'), ('\u{be7}', '\u{bef}'), ('\u{c66}', '\u{c6f}'), ('\u{ce6}', '\u{cef}'), ('\u{d66}', '\u{d6f}'),
    ('\u{e50}', '\u{e59}'), ('\u{ed0}', '\u{ed9}'), ('\u{f20}', '\u{f29}'),
];

/// `Extender`, XML 1.0 Appendix B.
#[rustfmt::skip]
const EXTENDER: &[(char, char)] = &[
    ('\u{b7}', '\u{b7}'), ('\u{2d0}', '\u{2d0}'), ('\u{2d1}', '\u{2d1}'), ('\u{387}', '\u{387}'), ('\u{640}', '\u{640}'), ('\u{e46}', '\u{e46}'),
    ('\u{ec6}', '\u{ec6}'), ('\u{3005}', '\u{3005}'), ('\u{3031}', '\u{3035}'), ('\u{309d}', '\u{309e}'), ('\u{30fc}', '\u{30fe}'),
];
