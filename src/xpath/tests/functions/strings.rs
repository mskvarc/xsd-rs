//! The functions on strings (XQuery 1.0 and XPath 2.0 Functions and Operators sections 7.2 to 7.5).

use crate::xpath::tests::{assert_results, result};
use std::{format, string::ToString, vec::Vec};

#[test]
fn xp_34_strings_are_made_of_code_points() {
    assert_results(&[
        ("codepoints-to-string((2309, 2358, 2378, 2325))", "(\"\u{905}\u{936}\u{94a}\u{915}\")"),
        ("codepoints-to-string(())", "(\"\")"),
        ("codepoints-to-string(65536)", "(\"\u{10000}\")"),
        // None of these is a character that XML allows.
        ("codepoints-to-string(0)", "FOCH0001"),
        ("codepoints-to-string(55296)", "FOCH0001"),
        ("codepoints-to-string(65534)", "FOCH0001"),
        ("codepoints-to-string(1114112)", "FOCH0001"),
        ("codepoints-to-string(-1)", "FOCH0001"),
        ("codepoints-to-string(99999999999999999999999999999999999999999)", "FOCH0001"),
        ("string-to-codepoints('Th\u{e9}r\u{e8}se')", "(84, 104, 233, 114, 232, 115, 101)"),
        ("string-to-codepoints('\u{10000}')", "(65536)"),
        ("string-to-codepoints('')", "()"),
        ("string-to-codepoints(())", "()"),
        ("string-length('Harp not on that string, madam; that is past.')", "(45)"),
        ("string-length('\u{e9}\u{10000}')", "(2)"),
        ("string-length(())", "(0)"),
        ("('ab', 'c')[string-length() = 1]", "(\"c\")"),
        ("(12, 3)[string-length() = 2]", "(12)"),
        ("string-length()", "XPDY0002"),
        ("codepoint-equal('a', 'a'), codepoint-equal('a', 'A')", "(true, false)"),
        ("codepoint-equal('a', ()), codepoint-equal((), ())", "()"),
        ("codepoint-equal(xs:anyURI('a'), 'a')", "(true)"),
    ]);
}

#[test]
fn xp_34_a_substring_has_the_characters_between_two_rounded_positions() {
    assert_results(&[
        ("substring('motor car', 6)", "(\" car\")"),
        ("substring('metadata', 4, 3)", "(\"ada\")"),
        ("substring('12345', 1.5, 2.6)", "(\"234\")"),
        ("substring('12345', 0, 3)", "(\"12\")"),
        ("substring('12345', 5, -3)", "(\"\")"),
        ("substring('12345', -3, 5)", "(\"1\")"),
        ("substring('12345', 0 div 0E0, 3)", "(\"\")"),
        ("substring('12345', 1, 0 div 0E0)", "(\"\")"),
        ("substring((), 1, 3)", "(\"\")"),
        ("substring('12345', -42, 1 div 0E0)", "(\"12345\")"),
        ("substring('12345', -1 div 0E0, 1 div 0E0)", "(\"\")"),
        ("substring('12345', -1 div 0E0)", "(\"12345\")"),
        ("substring('12345', 1 div 0E0)", "(\"\")"),
        // A number halfway between two positions is rounded up, even when it is negative. The number just before it is
        // rounded down.
        ("substring('12345', 2.5)", "(\"345\")"),
        ("substring('12345', 2.4999999999999996)", "(\"2345\")"),
        ("substring('12345', -0.5, 2)", "(\"1\")"),
        ("substring('12345', 2, 1e300)", "(\"2345\")"),
        ("substring('\u{e9}\u{10000}a', 2, 1)", "(\"\u{10000}\")"),
        ("substring('\u{e9}\u{10000}a', 3)", "(\"a\")"),
        ("substring('abc', 'b')", "XPTY0004"),
    ]);
}

#[test]
fn xp_34_strings_are_joined_normalized_and_translated() {
    assert_results(&[
        ("concat('Thy ', (), 'old ', \"groans\", \"\", ' ring')", "(\"Thy old groans ring\")"),
        ("string-join(('Now', 'is', 'the', 'time', '...'), ' ')", "(\"Now is the time ...\")"),
        ("string-join(('Blow, ', 'blow!'), '')", "(\"Blow, blow!\")"),
        ("string-join((), 'separator')", "(\"\")"),
        ("string-join('a', '-'), string-join(('', ''), '-')", "(\"a\", \"-\")"),
        ("string-join((1, 2), ' ')", "XPTY0004"),
        (
            "normalize-space(' The  wealthy curled darlings of   our  nation. ')",
            "(\"The wealthy curled darlings of our nation.\")",
        ),
        ("normalize-space('\t\r\n a \n b\u{a0} ')", "(\"a b\\u{a0}\")"),
        ("normalize-space(())", "(\"\")"),
        ("(' a ', 'b')[normalize-space() = 'a']", "(\" a \")"),
        ("normalize-space()", "XPDY0002"),
        ("upper-case('abCd0'), lower-case('ABc!D')", "(\"ABCD0\", \"abc!d\")"),
        ("upper-case(()), lower-case(())", "(\"\", \"\")"),
        // The full mapping of Unicode can change the number of characters, and it depends on the end of a word.
        ("upper-case('Stra\u{df}e')", "(\"STRASSE\")"),
        ("lower-case('\u{130}')", "(\"i\\u{307}\")"),
        ("lower-case('\u{39f}\u{3a3}')", "(\"\u{3bf}\u{3c2}\")"),
        ("translate('bar', 'abc', 'ABC')", "(\"BAr\")"),
        ("translate('--aaa--', 'abc-', 'ABC')", "(\"AAA\")"),
        ("translate('abcdabc', 'abc', 'AB')", "(\"ABdAB\")"),
        // The first of two occurrences counts, and additional characters in the third argument are ignored.
        ("translate('aba', 'aba', 'xyz')", "(\"xyx\")"),
        ("translate('ab', 'a', 'xyz')", "(\"xb\")"),
        ("translate('ab', '', 'x'), translate((), 'a', 'b')", "(\"ab\", \"\")"),
        ("translate('\u{e9}\u{10000}', '\u{10000}\u{e9}', 'a\u{fffd}')", "(\"\u{fffd}a\")"),
    ]);
}

#[test]
fn xp_34_a_string_has_four_normalization_forms() {
    // U+1E9B with U+0323 is the example of Unicode Standard Annex 15 in which all four forms differ.
    let text = "'\u{1e9b}\u{323}'";
    for (form, expected) in [
        ("", "\u{1e9b}\u{323}"),
        ("NFC", "\u{1e9b}\u{323}"),
        ("NFD", "\u{17f}\u{323}\u{307}"),
        ("NFKC", "\u{1e69}"),
        ("NFKD", "s\u{323}\u{307}"),
    ] {
        let codepoints = expected
            .chars()
            .map(|character| u32::from(character).to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let expression = format!("string-to-codepoints(normalize-unicode({text}, '{form}'))");
        assert_eq!(result(&expression), format!("({codepoints})"), "{form}");
    }
    assert_results(&[
        ("normalize-unicode('Mu\u{308}nchen')", "(\"M\u{fc}nchen\")"),
        ("normalize-unicode('M\u{fc}nchen', ' nfC ') eq 'M\u{fc}nchen'", "(true)"),
        ("normalize-unicode((), 'NFD')", "(\"\")"),
        ("normalize-unicode('a', 'FULLY-NORMALIZED')", "FOCH0003"),
        ("normalize-unicode('a', 'NFX')", "FOCH0003"),
        ("normalize-unicode('a', ())", "XPTY0004"),
    ]);
}

#[test]
fn xp_34_a_string_is_found_in_another_one_by_its_code_points() {
    assert_results(&[
        ("contains('tattoo', 't'), contains('tattoo', 'ttt')", "(true, false)"),
        ("contains('', ()), contains((), 'a')", "(true, false)"),
        ("starts-with('tattoo', 'tat'), starts-with('tattoo', 'att')", "(true, false)"),
        ("starts-with((), ()), starts-with('', 'a')", "(true, false)"),
        ("ends-with('tattoo', 'tattoo'), ends-with('tattoo', 'atto')", "(true, false)"),
        ("ends-with((), ()), ends-with((), 'a')", "(true, false)"),
        ("substring-before('tattoo', 'attoo'), substring-before('tattoo', 'tatto')", "(\"t\", \"\")"),
        (
            "substring-before((), ()), substring-before('a', 'b'), substring-before('a', '')",
            "(\"\", \"\", \"\")",
        ),
        ("substring-after('tattoo', 'tat'), substring-after('tattoo', 'tattoo')", "(\"too\", \"\")"),
        (
            "substring-after((), ()), substring-after('a', 'b'), substring-after('a', '')",
            "(\"\", \"\", \"a\")",
        ),
        // Two texts that are canonically equivalent have different code points.
        ("contains('\u{fc}', 'u'), contains('u\u{308}', '\u{fc}')", "(false, false)"),
    ]);
}

#[test]
fn xp_34_the_collation_by_code_points_is_the_only_one() {
    let by_code_points = "'http://www.w3.org/2005/xpath-functions/collation/codepoint'";
    for (call, expected) in [
        ("compare('a', 'b'", "(-1)"),
        ("contains('ab', 'b'", "(true)"),
        ("starts-with('ab', 'b'", "(false)"),
        ("ends-with('ab', 'b'", "(true)"),
        ("substring-before('ab', 'b'", "(\"a\")"),
        ("substring-after('ab', 'a'", "(\"b\")"),
        ("index-of(('a', 'b'), 'b'", "(2)"),
        ("distinct-values(('a', 'a')", "(\"a\")"),
        ("deep-equal('a', 'a'", "(true)"),
    ] {
        assert_eq!(result(&format!("{call}, {by_code_points})")), expected, "{call}");
        for other in ["'http://www.example.com/collations/French'", "'codepoint'", "''", "'%'"] {
            assert_eq!(result(&format!("{call}, {other})")), "FOCH0002", "{call} with {other}");
        }
        assert_eq!(result(&format!("{call}, ())")), "XPTY0004", "{call}");
    }
    // The base URI of the tests has another host, so the reference names the host itself.
    assert_eq!(result("compare('a', 'b', '//www.w3.org/2005/xpath-functions/collation/codepoint')"), "(-1)");
}
