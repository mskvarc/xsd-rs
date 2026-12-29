use crate::scan::{
    Digits,
    Scanner,
    fault::{Expected, Fault},
    find,
};
use alloc::{format, string::String, vec};

#[test]
fn the_first_stop_is_found_wherever_it_is() {
    for length in 0..70 {
        let mut bytes = vec![b'a'; length];
        assert_eq!(find(&bytes, |byte| byte == b'b'), length);
        for stop in 0..length {
            bytes[stop..].fill(b'b');
            assert_eq!(find(&bytes, |byte| byte == b'b'), stop, "{length} bytes");
            bytes[stop..].fill(b'a');
        }
    }
}

#[test]
fn a_run_of_digits_continues_a_number() {
    let mut scanner = Scanner::new("0450x");
    assert_eq!(
        scanner.digits(12),
        Some(Digits {
            text: b"0450",
            number: 120_450
        })
    );
    assert_eq!((scanner.position(), scanner.digits(7), scanner.position()), (4, None, 4));
    let nines = "9".repeat(19);
    assert_eq!(Scanner::new(&nines).digits(0).map(|digits| digits.number), Some(9_999_999_999_999_999_999));
}

#[test]
fn bytes_beside_the_digits_are_none() {
    for byte in ["/", ":", "a", " ", "\u{661}", "\u{ff11}"] {
        assert_eq!(Scanner::new(byte).digits(0), None, "{byte}");
        let reason = if byte == " " { Expected::WhiteSpace } else { Expected::Digit };
        assert_eq!(Scanner::new(byte).two_digits(0..=99, Expected::Hour), fault(0, reason), "{byte}");
    }
}

/// The result of a scanner that stops at `position`.
fn fault<T>(position: usize, reason: Expected) -> Result<T, Fault> {
    Err(Fault { position, reason })
}

#[test]
fn a_number_of_two_digits_is_refused_at_the_digit_that_leaves_the_range() {
    let read = |text| Scanner::new(text).two_digits(1..=12, Expected::Month);
    assert_eq!((read("01"), read("12x"), read("099")), (Ok(1), Ok(12), Ok(9)));
    let cases = [
        ("", 0, Expected::Digit),
        ("x1", 0, Expected::Digit),
        ("1", 1, Expected::Digit),
        ("1x", 1, Expected::Digit),
        ("00", 1, Expected::Month),
        ("13", 1, Expected::Month),
        ("20", 0, Expected::Month),
        ("2", 0, Expected::Month),
        ("2x", 0, Expected::Month),
    ];
    for (text, position, reason) in cases {
        assert_eq!(read(text), fault(position, reason), "{text:?}");
    }
}

#[test]
fn a_scanner_moves_only_over_what_it_reads() {
    let mut scanner = Scanner::new("a-b");
    assert_eq!((scanner.eat(b'-'), scanner.position(), scanner.peek()), (false, 0, Some(b'a')));
    assert_eq!(scanner.expect(b'-'), fault(0, Expected::Character(b'-')));
    assert_eq!((scanner.eat(b'a'), scanner.expect(b'-'), scanner.position()), (true, Ok(()), 2));
    assert_eq!(scanner.end(Expected::End), fault(2, Expected::End));
    assert_eq!((scanner.eat(b'b'), scanner.end(Expected::End), scanner.peek()), (true, Ok(()), None));
    assert_eq!(scanner.expect(b'c'), fault(3, Expected::Character(b'c')));
    assert_eq!(Scanner::at("a-b", 2).peek(), Some(b'b'));
    let beyond = Scanner::at("a-b", 4);
    assert_eq!((beyond.position(), beyond.peek()), (3, None));
}

#[test]
fn a_scanner_counts_bytes() {
    let mut scanner = Scanner::at("é1", String::from("é").len());
    let digits = Digits { text: b"1", number: 1 };
    assert_eq!((scanner.position(), scanner.digits(0), scanner.position()), (2, Some(digits), 3));
}

#[test]
fn a_form_is_read_as_a_whole_or_not_at_all() {
    let mut scanner = Scanner::new("23:07:59Z");
    assert_eq!(scanner.form(b"00:00:00"), Some([23, 30, 0, 7, 70, 5, 59, 90]));
    assert_eq!(scanner.position(), 8);
    let mut scanner = Scanner::new("-12-");
    assert_eq!(scanner.form(b"-00-"), Some([1, 12, 20, 0, 0, 0, 0, 0]));
    // Every byte at every place, the ones of UTF-8 that fill a carry included.
    for place in 0..4 {
        for character in '\0'..='\u{ff}' {
            let mut text = ['1', '-', '1', '1'];
            text[place] = character;
            let text = text.iter().collect::<String>();
            let expected = if place == 1 { character == '-' } else { character.is_ascii_digit() };
            let mut scanner = Scanner::new(&text);
            assert_eq!(scanner.form(b"0-00").is_some(), expected, "{text:?}");
            assert_eq!(scanner.position(), if expected { 4 } else { 0 }, "{text:?}");
        }
    }
    assert_eq!(Scanner::new("1-1").form(b"0-00"), None);
}

#[test]
fn four_bytes_are_a_number_when_all_are_digits() {
    for number in 0..10_000 {
        let text = format!("{number:04}5");
        let mut scanner = Scanner::new(&text);
        assert_eq!((scanner.four_digits(), scanner.position()), (Some(number), 4));
    }
    for place in 0..4 {
        for character in '\0'..='\u{ff}' {
            let mut text = ['9'; 4];
            text[place] = character;
            let text = text.iter().collect::<String>();
            let mut scanner = Scanner::new(&text);
            assert_eq!(scanner.four_digits().is_some(), character.is_ascii_digit(), "{text:?}");
            assert_eq!(scanner.position(), if character.is_ascii_digit() { 4 } else { 0 }, "{text:?}");
        }
    }
    assert_eq!(Scanner::new("123").four_digits(), None);
}
