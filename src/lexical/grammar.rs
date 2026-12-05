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

/// XSD 1.1 year: at least four digits, and no leading zero beyond four.
///
/// ```abnf
/// year = [ "-" ] year-number
///
/// year-number = NZDIGIT 3*DIGIT
///             / "0" 3DIGIT
/// ```
pub(crate) fn year(s: &[u8]) -> Option<&[u8]> {
    let (number, rest) = digits(opt(s, |s| byte(s, b'-')), 4)?;
    (number.len() == 4 || number[0] != b'0').then_some(rest)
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

/// Matches a duration whose date part may have the components of
/// `date_units`, among `YMD` in that order, and which may have a time part
/// if `with_time` is set. At least one component must be present.
///
/// ```abnf
/// duration = [ "-" ] %s"P" ((year-month [ day-time ]) / day-time)
///
/// year-month = (year [ month ]) / month
///
/// year = 1*DIGIT %s"Y"
///
/// month = 1*DIGIT %s"M"
///
/// day-time = (day [ time ]) / time
///
/// day = 1*DIGIT %s"D"
/// ```
pub(crate) fn duration<'a>(s: &'a [u8], date_units: &[u8], with_time: bool) -> Option<&'a [u8]> {
    let s = byte(opt(s, |s| byte(s, b'-')), b'P')?;
    let (s, date) = components(s, date_units);

    match with_time.then(|| duration_time(s)).flatten() {
        Some(rest) => Some(rest),
        None => date.then_some(s),
    }
}

/// ```abnf
/// time = %s"T" ((hour [ minute ] [ second ]) / (minute [ second ]) / second)
///
/// hour = 1*DIGIT %s"H"
///
/// minute = 1*DIGIT %s"M"
///
/// second = ((1*DIGIT ["." *DIGIT] ) / "." 1*DIGIT) %s"S"
/// ```
fn duration_time(s: &[u8]) -> Option<&[u8]> {
    let (s, any) = components(byte(s, b'T')?, b"HM");

    let second = |s| {
        let (integer, s) = digits(s, 0)?;
        let (fraction, s) = match byte(s, b'.') {
            Some(s) => digits(s, 0)?,
            None => (&[][..], s),
        };

        let nonempty = !integer.is_empty() || !fraction.is_empty();
        nonempty.then(|| byte(s, b'S')).flatten()
    };

    match second(s) {
        Some(rest) => Some(rest),
        None => any.then_some(s),
    }
}

/// Matches the optional `1*DIGIT unit` components of `units`, in order, and
/// returns the rest with whether any matched.
fn components<'a>(mut s: &'a [u8], units: &[u8]) -> (&'a [u8], bool) {
    let mut any = false;
    for &unit in units {
        if let Some(rest) = digits(s, 1).and_then(|(_, rest)| byte(rest, unit)) {
            s = rest;
            any = true;
        }
    }

    (s, any)
}
