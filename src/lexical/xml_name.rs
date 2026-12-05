//! XML names.
//!
//! Productions of XML 1.0 (Fifth Edition) and Namespaces in XML 1.0, which
//! XSD 1.1 refers to for `Name`, `NCName`, `NMTOKEN`, `ID`, `IDREF` and
//! `QName`.

/// Checks that `s` is a `Name`.
///
/// ```abnf
/// Name = NameStartChar *NameChar
/// ```
pub(crate) fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(is_name_start_char) && chars.all(is_name_char)
}

/// Checks that `s` is an `NCName`: a `Name` without colon.
pub(crate) fn is_nc_name(s: &str) -> bool {
    !s.contains(':') && is_name(s)
}

/// Checks that `s` is an `Nmtoken`.
///
/// ```abnf
/// Nmtoken = 1*NameChar
/// ```
pub(crate) fn is_nmtoken(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_name_char)
}

/// Checks that `s` is a `QName`.
///
/// ```abnf
/// QName = (Prefix ":" LocalPart) / LocalPart
///
/// Prefix = NCName
///
/// LocalPart = NCName
/// ```
pub(crate) fn is_q_name(s: &str) -> bool {
    match s.split_once(':') {
        Some((prefix, local_part)) => is_nc_name(prefix) && is_nc_name(local_part),
        None => is_nc_name(s),
    }
}

/// ```abnf
/// NameStartChar = ":" / ALPHA / "_" / %xC0-D6 / %xD8-F6 / %xF8-2FF / %x370-37D / %x37F-1FFF / %x200C-200D
///               / %x2070-218F / %x2C00-2FEF / %x3001-D7FF / %xF900-FDCF / %xFDF0-FFFD / %x10000-EFFFF
/// ```
fn is_name_start_char(c: char) -> bool {
    matches!(c,
        ':' | 'A'..='Z' | '_' | 'a'..='z' | '\u{c0}'..='\u{d6}' | '\u{d8}'..='\u{f6}' | '\u{f8}'..='\u{2ff}' | '\u{370}'..='\u{37d}'
        | '\u{37f}'..='\u{1fff}' | '\u{200c}'..='\u{200d}' | '\u{2070}'..='\u{218f}' | '\u{2c00}'..='\u{2fef}' | '\u{3001}'..='\u{d7ff}'
        | '\u{f900}'..='\u{fdcf}' | '\u{fdf0}'..='\u{fffd}' | '\u{10000}'..='\u{effff}'
    )
}

/// ```abnf
/// NameChar = NameStartChar / "-" / "." / DIGIT / %xB7 / %x0300-036F / %x203F-2040
/// ```
fn is_name_char(c: char) -> bool {
    is_name_start_char(c) || matches!(c, '-' | '.' | '0'..='9' | '\u{b7}' | '\u{300}'..='\u{36f}' | '\u{203f}'..='\u{2040}')
}
