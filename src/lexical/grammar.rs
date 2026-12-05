//! Building blocks of the hand-written lexical grammars.
//!
//! Each function matches a prefix of its input and returns the rest, or
//! `None` if the input does not start with a match. Matches are greedy:
//! every grammar built from them is followed, where a fragment ends, by a
//! character that cannot continue the fragment.

/// Matches the byte `b`.
pub(crate) fn byte(s: &[u8], b: u8) -> Option<&[u8]> {
    match s {
        [first, rest @ ..] if *first == b => Some(rest),
        _ => None,
    }
}

/// Matches the bytes of `tag`.
pub(crate) fn tag<'a>(s: &'a [u8], tag: &[u8]) -> Option<&'a [u8]> {
    s.strip_prefix(tag)
}

/// Matches as many ASCII digits as possible, at least `min`, and returns
/// them with the rest.
pub(crate) fn digits(s: &[u8], min: usize) -> Option<(&[u8], &[u8])> {
    let len = s.iter().take_while(|b| b.is_ascii_digit()).count();
    (len >= min).then(|| s.split_at(len))
}

/// Matches two ASCII digits forming a number in `range`.
pub(crate) fn two_digits(s: &[u8], range: std::ops::RangeInclusive<u8>) -> Option<&[u8]> {
    match s {
        [a @ b'0'..=b'9', b @ b'0'..=b'9', rest @ ..] if range.contains(&((a - b'0') * 10 + (b - b'0'))) => Some(rest),
        _ => None,
    }
}

/// Checks that `s` is fully matched by `f`.
pub(crate) fn all<'a>(s: &'a str, f: impl FnOnce(&'a [u8]) -> Option<&'a [u8]>) -> bool {
    f(s.as_bytes()).is_some_and(<[u8]>::is_empty)
}

/// Matches an optional `matcher`.
pub(crate) fn opt<'a>(s: &'a [u8], matcher: impl FnOnce(&'a [u8]) -> Option<&'a [u8]>) -> &'a [u8] {
    matcher(s).unwrap_or(s)
}

/// ```abnf
/// year = [ "-" ] year-number
///
/// year-number = *3DIGIT NZDIGIT
///             / *2DIGIT NZDIGIT DIGIT
///             / *1DIGIT NZDIGIT 2DIGIT
///             / NZDIGIT 3*DIGIT
/// ```
pub(crate) fn year(s: &[u8]) -> Option<&[u8]> {
    let (number, rest) = digits(opt(s, |s| byte(s, b'-')), 1)?;
    let valid = if number.len() <= 4 {
        number.iter().any(|&b| b != b'0')
    } else {
        number[0] != b'0'
    };

    valid.then_some(rest)
}

/// ```abnf
/// month = "0" NZDIGIT
///       / "1" ( "0" / "1" / "2" )
/// ```
pub(crate) fn month(s: &[u8]) -> Option<&[u8]> {
    two_digits(s, 1..=12)
}

/// ```abnf
/// day = "0" NZDIGIT
///     / ("1" / "2") DIGIT
///     / "3" ("0" / "1")
/// ```
pub(crate) fn day(s: &[u8]) -> Option<&[u8]> {
    two_digits(s, 1..=31)
}

/// ```abnf
/// time = hour ":" minute ":" second ["." fraction]
///      / "24:00:00" ["." 1*"0"]
///
/// hour = ("0" / "1") DIGIT
///      / "2" ("0" / "1" / "2" / "3")
///
/// minute = ("0" / "1" / "2" / "3" / "4" / "5") DIGIT
///
/// second = ("0" / "1" / "2" / "3" / "4" / "5") DIGIT
///
/// fraction = 1*DIGIT
/// ```
pub(crate) fn time(s: &[u8]) -> Option<&[u8]> {
    if let Some(rest) = tag(s, b"24:00:00") {
        let zeros = |s| {
            let s = byte(s, b'.')?;
            let len = s.iter().take_while(|&&b| b == b'0').count();
            (len > 0).then(|| &s[len..])
        };

        return Some(opt(rest, zeros));
    }

    let s = two_digits(s, 0..=23)?;
    let s = byte(s, b':')?;
    let s = two_digits(s, 0..=59)?;
    let s = byte(s, b':')?;
    let s = two_digits(s, 0..=59)?;
    Some(opt(s, |s| digits(byte(s, b'.')?, 1).map(|(_, rest)| rest)))
}

/// ```abnf
/// timezone = ("+" / "-") ((("0" DIGIT / "1" ("0" / "1" / "2" / "3")) ":" minute) / "14:00")
///          / %s"Z"
/// ```
pub(crate) fn timezone(s: &[u8]) -> Option<&[u8]> {
    match s {
        [b'Z', rest @ ..] => Some(rest),
        [b'+' | b'-', rest @ ..] => tag(rest, b"14:00").or_else(|| {
            let s = two_digits(rest, 0..=13)?;
            let s = byte(s, b':')?;
            two_digits(s, 0..=59)
        }),
        _ => None,
    }
}
