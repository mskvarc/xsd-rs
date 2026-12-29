//! The syntax and the meaning of the expressions of XSD 1.1 Part 2 appendix G, rule by rule.

use crate::{
    regular_expression::{
        RegularExpression,
        dialect::UnknownBlocks,
        fault::SyntaxRule,
        tests::{SIZE, assert_matches, compiled, fault, matches},
    },
    xml_chars::{is_name_char, is_name_start_char},
};
use std::{format, string::String, vec::Vec};

/// Asserts for every character of Unicode whether an expression matches it.
fn assert_characters(expression: &str, is_member: impl Fn(char) -> bool) {
    let compiled = compiled(expression);
    let mut text = String::new();
    for character in '\0'..=char::MAX {
        text.clear();
        text.push(character);
        assert_eq!(
            matches(&compiled, &text),
            is_member(character),
            "{expression} and U+{:04X}",
            u32::from(character)
        );
    }
}

/// Asserts the position and the broken rule of the syntax error in each text.
fn assert_faults(faults: &[(&str, usize, SyntaxRule)]) {
    for (expression, position, rule) in faults {
        assert_eq!(fault(expression), (*position, *rule), "{expression:?}");
    }
}

#[test]
fn rx_1_an_expression_matches_the_whole_text() {
    assert_matches("A.*Z", &["AZ", "AxyzZ"], &["AZx", "xAZ", "A", ""]);
    assert_matches(".*AAA.*", &["AAA", "xAAAy"], &["AAxA"]);
    assert_matches("a|b", &["a", "b"], &["ab", "ac", "cb"]);
    assert_matches("", &[""], &["a", "\n"]);
    // The end of the text does not match in front of a last line feed, as `$` does in other languages.
    assert_matches("a", &["a"], &["a\n", "\na"]);
}

#[test]
fn rx_2_a_branch_can_be_empty() {
    assert_matches("a|", &["a", ""], &["a|"]);
    assert_matches("|a", &["a", ""], &["|a"]);
    assert_matches("||", &[""], &["|"]);
    assert_matches("a(|b)c", &["ac", "abc"], &["abbc"]);
    assert_matches("()", &[""], &["()"]);
    assert_matches("ab|cd", &["ab", "cd"], &["abd", "acd"]);
}

#[test]
fn rx_3_a_quantifier_repeats_the_atom_before_it() {
    assert_matches("a?", &["", "a"], &["aa"]);
    assert_matches("a*", &["", "a", "aaa"], &["b"]);
    assert_matches("a+", &["a", "aaa"], &[""]);
    assert_matches("a{2}", &["aa"], &["a", "aaa"]);
    assert_matches("a{2,}", &["aa", "aaaaa"], &["a"]);
    assert_matches("a{2,3}", &["aa", "aaa"], &["a", "aaaa"]);
    assert_matches("a{0}b{0,0}", &[""], &["a", "b"]);
    assert_matches("a{0,2}", &["", "a", "aa"], &["aaa"]);
    assert_matches("a{002,0003}", &["aa", "aaa"], &["a", "aaaa"]);
    assert_matches("ab{2}", &["abb"], &["abab"]);
    assert_matches("(ab){2}", &["abab"], &["abb"]);
    assert_matches("(a|b)*", &["", "abba"], &["abc"]);
    assert_faults(&[
        ("a{,2}", 2, SyntaxRule::Quantity),
        ("a{}", 2, SyntaxRule::Quantity),
        ("a{2 }", 3, SyntaxRule::Quantity),
        ("a{2,3,4}", 5, SyntaxRule::Quantity),
        ("a{-1}", 2, SyntaxRule::Quantity),
        ("a{٣}", 2, SyntaxRule::Quantity),
        ("a{2", 3, SyntaxRule::Quantity),
        ("a{2,", 4, SyntaxRule::Quantity),
        ("a{2,3", 5, SyntaxRule::Quantity),
        ("a{3,2}", 5, SyntaxRule::QuantityOrder),
        ("a{10,9}", 6, SyntaxRule::QuantityOrder),
        ("a{99999999999999999999999,99999999999999999999998}", 49, SyntaxRule::QuantityOrder),
        ("a*?", 2, SyntaxRule::Quantifier),
        ("a??", 2, SyntaxRule::Quantifier),
        ("a{2}+", 4, SyntaxRule::Quantifier),
        ("a**", 2, SyntaxRule::Quantifier),
        ("*", 0, SyntaxRule::Quantifier),
        ("a|*", 2, SyntaxRule::Quantifier),
        ("(+a)", 1, SyntaxRule::Quantifier),
        ("{2}", 0, SyntaxRule::Quantifier),
    ]);
}

#[test]
fn rx_4_a_parenthesis_groups_and_does_not_capture() {
    assert_matches("a(b(c|d))e", &["abce", "abde"], &["abe"]);
    assert_matches("(a)", &["a"], &["(a)"]);
    assert_faults(&[
        ("(?:a)", 1, SyntaxRule::Group),
        ("(?=a)", 1, SyntaxRule::Group),
        ("(a)\\1", 4, SyntaxRule::Escape),
        ("a)", 1, SyntaxRule::Parenthesis),
        (")", 0, SyntaxRule::Parenthesis),
        ("(a))", 3, SyntaxRule::Parenthesis),
        ("(a", 2, SyntaxRule::Character(')')),
        ("((a)", 4, SyntaxRule::Character(')')),
        ("(", 1, SyntaxRule::Character(')')),
    ]);
}

#[test]
fn rx_5_every_other_character_stands_for_itself() {
    assert_matches("^A$", &["^A$"], &["A"]);
    assert_matches("a b\t-&~#<>/'\"%@=:;,!_`", &["a b\t-&~#<>/'\"%@=:;,!_`"], &["ab"]);
    assert_matches("é\u{1d7a8}\u{fffd}", &["é\u{1d7a8}\u{fffd}"], &["e"]);
    assert_faults(&[
        ("a]", 1, SyntaxRule::Metacharacter),
        ("a}", 1, SyntaxRule::Metacharacter),
        ("a\0", 1, SyntaxRule::XmlCharacter),
        ("é\u{1}", 2, SyntaxRule::XmlCharacter),
        ("[a\u{ffff}]", 2, SyntaxRule::XmlCharacter),
        ("[a-\u{fffe}]", 3, SyntaxRule::XmlCharacter),
        ("\\\0", 1, SyntaxRule::Escape),
    ]);
    // Every printable character of ASCII that is not a metacharacter, between two letters.
    for character in (' '..='~').filter(|character| !r".\?*+{}()|[]".contains(*character)) {
        let text = format!("a{character}b");
        assert_matches(&text, &[&text], &["ab", "a", &format!("a{character}{character}b")]);
    }
}

#[test]
fn rx_6_a_character_class_is_an_escape_an_expression_or_the_wildcard() {
    assert_matches(r"\.\d[a-c].", &[".1a.", ".9cz"], &["x1a.", ".xa.", ".1d.", ".1a", ".1a\n"]);
    assert_faults(&[(r"a\", 2, SyntaxRule::Escape), ("[", 1, SyntaxRule::Character(']'))]);
}

#[test]
fn rx_7_single_character_escapes() {
    for (expression, text) in [(r"\n", "\n"), (r"\r", "\r"), (r"\t", "\t")] {
        assert_matches(expression, &[text], &["n", "r", "t", expression]);
        assert_matches(&format!("[{expression}]"), &[text], &["n", "r", "t", "\\"]);
    }
    for character in r"\|.-^?*+{}()[]".chars() {
        let text = String::from(character);
        let expression = format!("\\{character}");
        assert_matches(&expression, &[&text], &["", "a", &expression]);
        assert_matches(&format!("[{expression}]"), &[&text], &["", "a", &expression]);
    }
    // A backslash before any other character of ASCII is an error. The filter also leaves out the letters of the escapes for
    // several characters.
    for character in ('\0'..='\x7f').filter(|character| !r"\|.-^?*+{}()[]nrtsSiIcCdDwWpP".contains(*character)) {
        assert_eq!(fault(&format!("a\\{character}")), (2, SyntaxRule::Escape), "{character:?}");
        assert_eq!(fault(&format!("[a\\{character}]")), (3, SyntaxRule::Escape), "{character:?}");
    }
}

#[test]
fn rx_8_multi_character_escapes() {
    assert_characters(".", |character| !matches!(character, '\n' | '\r'));
    let is_space = |character| matches!(character, ' ' | '\t' | '\n' | '\r');
    assert_characters(r"\s", is_space);
    assert_characters(r"\S", |character| !is_space(character));
    assert_characters(r"\i", is_name_start_char);
    assert_characters(r"\I", |character| !is_name_start_char(character));
    assert_characters(r"\c", is_name_char);
    assert_characters(r"\C", |character| !is_name_char(character));
    assert_matches(r"\d+", &["0123456789", "\u{663}"], &["a", "\u{bd}"]);
    assert_matches(r"\D+", &["a\u{bd}"], &["0", "\u{663}"]);
    // `_` is punctuation, U+0301 is a mark, `+` is a symbol, U+00AD is a format character, and U+0378 is not assigned.
    assert_matches(r"\w+", &["aé1\u{301}+\u{20ac}"], &["_", " ", "\u{ad}", "\u{378}", "-", "\u{e000}"]);
    assert_matches(r"\W+", &["_ \u{ad}\u{378}-\u{e000}"], &["a", "1", "\u{301}", "+"]);
    assert_matches(r"\i\c*", &["_a.b-1", ":"], &["1a", "-a", ""]);
    assert_matches(r"[\s\S]", &["\n", "\u{10ffff}"], &["", "ab"]);
}

#[test]
fn rx_9_general_categories() {
    assert_matches(r"\p{Lu}*", &["ABÉ\u{1d7a8}"], &["a", "1"]);
    assert_matches(r"\P{Lu}*", &["aé1"], &["A", "\u{1d7a8}"]);
    assert_matches(r"\p{L}\p{N}\p{P}\p{Z}\p{S}\p{C}\p{M}", &["a1. +\n\u{301}"], &["11. +\n\u{301}"]);
    assert_matches(r"[\p{Nd}\p{Lu}]", &["1", "A"], &["a"]);
    assert_matches(r"[^\p{Nd}\p{Lu}]", &["a"], &["1", "A"]);
    assert_matches(r"\p{Cn}\p{C}", &["\u{378}\u{378}"], &["a\u{378}"]);
    assert_faults(&[
        (r"\p{Cs}", 4, SyntaxRule::Property),
        (r"\p{Foo}", 3, SyntaxRule::Property),
        (r"\p{lu}", 3, SyntaxRule::Property),
        (r"\p{LU}", 4, SyntaxRule::Property),
        (r"\p{Lu1}", 5, SyntaxRule::Character('}')),
        (r"\p{LC}", 4, SyntaxRule::Property),
        (r"\p{}", 3, SyntaxRule::Property),
        (r"\p{ L}", 3, SyntaxRule::Property),
        (r"\pL", 2, SyntaxRule::Character('{')),
        (r"\p{L", 4, SyntaxRule::Character('}')),
        (r"\p{Lu", 5, SyntaxRule::Character('}')),
        (r"\p{", 3, SyntaxRule::Property),
        (r"[\P{Greek}]", 4, SyntaxRule::Property),
        (r"\p", 2, SyntaxRule::Character('{')),
    ]);
}

#[test]
fn rx_10_blocks_have_normalized_names() {
    assert_characters(r"\p{IsBasicLatin}", |character| character <= '\u{7f}');
    assert_characters(r"\P{IsBasicLatin}", |character| character > '\u{7f}');
    assert_characters(r"\p{IsLatin-1Supplement}", |character| matches!(character, '\u{80}'..='\u{ff}'));
    assert_characters(r"\p{IsGreekandCoptic}", |character| matches!(character, '\u{370}'..='\u{3ff}'));
    // These blocks are known, and a text holds none of their code points.
    for name in ["HighSurrogates", "HighPrivateUseSurrogates", "LowSurrogates"] {
        assert_characters(&format!(r"\p{{Is{name}}}"), |_| false);
        assert_characters(&format!(r"\P{{Is{name}}}"), |_| true);
    }
    assert_faults(&[
        (r"\p{Is}", 5, SyntaxRule::Property),
        (r"\p{I}", 4, SyntaxRule::Property),
        (r"\p{Is Basic Latin}", 5, SyntaxRule::Property),
        (r"\p{IsBasic_Latin}", 10, SyntaxRule::Character('}')),
        (r"\p{IsBasicLatin", 15, SyntaxRule::Character('}')),
        (r"\p{IsÉ}", 5, SyntaxRule::Property),
    ]);
}

#[test]
fn rx_11_an_unknown_block_matches_every_character() {
    let branches = [r"\p{IsGrek}\P{IsUnknown-2}", r"[\p{IsGrek}\p{IsBasicLatin}]"];
    let new = |unknown_blocks| RegularExpression::new(branches, unknown_blocks, SIZE).unwrap();
    let (everything, names) = new(UnknownBlocks::MatchEverything);
    assert_eq!(names, ["Grek", "Unknown-2"]);
    assert!(matches(&everything, "a\n") && matches(&everything, "\u{10ffff}"));
    let (nothing, names) = new(UnknownBlocks::MatchNothing);
    assert_eq!(names, ["Grek", "Unknown-2"]);
    assert!(matches(&nothing, "a") && !matches(&nothing, "\u{3b1}") && !matches(&nothing, "a\n"));
    // The names of blocks are case-sensitive.
    assert_eq!(
        RegularExpression::new([r"\p{Isbasiclatin}"], UnknownBlocks::MatchEverything, SIZE).unwrap().1,
        ["basiclatin"]
    );
    assert_eq!(
        RegularExpression::new([r"\p{IsBasicLatin}"], UnknownBlocks::MatchEverything, SIZE).unwrap().1,
        [""; 0]
    );
}

#[test]
fn rx_12_block_names_of_unicode_3_1_are_known() {
    assert_characters(r"\p{IsGreek}", |character| matches!(character, '\u{370}'..='\u{3ff}'));
    assert_characters(r"\p{IsCombiningMarksforSymbols}", |character| matches!(character, '\u{20d0}'..='\u{20ff}'));
    assert_characters(
        r"\p{IsPrivateUse}",
        |character| matches!(character, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}'),
    );
    let expression = r"\p{IsGreek}\P{IsCombiningMarksforSymbols}\p{IsPrivateUse}";
    assert_eq!(RegularExpression::new([expression], UnknownBlocks::MatchEverything, SIZE).unwrap().1, [""; 0]);
}

#[test]
fn rx_13_a_class_is_subtracted_from_a_group() {
    assert_matches("[a-z-[aeiou]]+", &["bcd"], &["abc", "-"]);
    assert_matches("[^a-z-[0-9]]", &["A", "-"], &["a", "5"]);
    assert_matches("[a-z-[^aeiou]]", &["a", "u"], &["b", "A"]);
    assert_matches("[a-z-[b-y-[m]]]", &["a", "m", "z"], &["b", "l", "n", "y"]);
    assert_matches("[a-z--[b-z]]", &["a", "-"], &["b"]);
    assert_matches(r"[\w-[\d]]", &["a"], &["1", "_"]);
    assert_faults(&[
        ("[-[a]]", 2, SyntaxRule::EmptyGroup),
        ("[^-[a]]", 3, SyntaxRule::EmptyGroup),
        ("[a-[b]c]", 6, SyntaxRule::Character(']')),
        ("[a-[b]", 6, SyntaxRule::Character(']')),
        ("[a-[]]", 4, SyntaxRule::EmptyGroup),
        ("[a-[b]-[c]]", 6, SyntaxRule::Character(']')),
    ]);
}

#[test]
fn rx_14_a_circumflex_at_the_start_makes_a_group_negative() {
    assert_matches("[^X]", &["a", "^", "\n", "\u{10ffff}"], &["X", ""]);
    assert_matches("[^^]", &["a"], &["^"]);
    assert_matches("[^^a]", &["b"], &["^", "a"]);
    assert_matches("[a^]", &["a", "^"], &["b"]);
    assert_matches("[^-a]", &["b"], &["-", "a"]);
    assert_faults(&[
        ("[^]", 2, SyntaxRule::EmptyGroup),
        ("[]", 1, SyntaxRule::EmptyGroup),
        ("[]a]", 1, SyntaxRule::EmptyGroup),
    ]);
}

#[test]
fn rx_14_a_negative_group_leaves_out_both_sides_of_the_surrogates() {
    // U+D7FF is not assigned, and U+E000 is for private use. Between them are only surrogates, which are not characters.
    let both = ["\u{d7ff}", "\u{e000}"];
    for expression in [
        r"[^\p{Cn}\p{Co}]",
        r"[^\p{C}]",
        r"[^\W]",
        r"[^\P{L}]",
        "[^\u{d7ff}\u{e000}]",
        "[^\u{d7ff}-\u{e000}]",
        "[^ -\u{d7ff}\u{e000}-\u{fffd}]",
        r"[^\i\I]",
        "[^\\i\u{e000}]",
        "[^\\p{Co}\u{d7ff}]",
        r"[^\p{IsHangulJamoExtended-B}\p{IsPrivateUse}]",
        r"[^\p{Cn}\p{Co}-[a]]",
        r"[\s\S-[\p{Cn}\p{Co}]]",
    ] {
        assert_matches(expression, &[], &both);
    }
    assert_matches(r"[^\p{Cn}]", &["\u{e000}"], &["\u{d7ff}"]);
    assert_matches(r"[^\p{Co}]", &["\u{d7ff}"], &["\u{e000}"]);
    assert_matches(r"[^\P{Cn}\P{Co}]", &[], &both);
    assert_matches(r"[^a-[^\p{Cn}\p{Co}]]", &both, &["a", "b"]);
    assert_characters("[^ -\u{d7ff}\u{e000}-\u{fffd}]", |character| !(' '..='\u{fffd}').contains(&character));
    assert_characters("[^\\c\u{e000}]", |character| !is_name_char(character) && character != '\u{e000}');
    assert_characters("[^\\C\u{d7ff}]", |character| is_name_char(character) && character != '\u{d7ff}');
    assert_characters(r"[^\i\I]", |_| false);
}

#[test]
fn rx_15_a_part_of_a_group_is_a_character_a_range_or_an_escape() {
    assert_matches("[a-c]", &["a", "b", "c"], &["d", "-", "`"]);
    assert_matches("[a-a]", &["a"], &["b"]);
    assert_matches("[.?*+(){}|$]+", &[".?*+(){}|$"], &["a", "\\"]);
    assert_matches("[ -~é]", &["a", "é"], &["\n", "è"]);
    assert_matches("[a&&b~~c--[c]]", &["a", "&", "b", "~", "-"], &["c"]);
    assert_matches("[\u{10000}-\u{10ffff}]", &["\u{1d7a8}"], &["\u{ffff}"]);
    assert_faults(&[
        ("[z-a]", 3, SyntaxRule::RangeOrder),
        ("a[b-a]", 4, SyntaxRule::RangeOrder),
        ("[a-;]", 3, SyntaxRule::RangeOrder),
        ("[>-=]", 3, SyntaxRule::RangeOrder),
        (r"[a-\n]", 4, SyntaxRule::RangeOrder),
        // `}` is the highest character that an escape stands for. So the backslash is wrong after `é` and right after `~`.
        (r"[é-\n]", 4, SyntaxRule::RangeOrder),
        (r"[~-\}]", 3, SyntaxRule::RangeOrder),
        (r"[}-\|]", 4, SyntaxRule::RangeOrder),
        ("[é-è]", 4, SyntaxRule::RangeOrder),
        (r"[\]", 3, SyntaxRule::Character(']')),
        (r"[\q]", 2, SyntaxRule::Escape),
        ("[a[b]]", 2, SyntaxRule::Metacharacter),
        ("[a", 2, SyntaxRule::Character(']')),
        ("[^", 2, SyntaxRule::Character(']')),
    ]);
}

#[test]
fn rx_16_a_hyphen_is_read_by_what_follows_it() {
    assert_matches("[-a]", &["-", "a"], &["b"]);
    assert_matches("[a-]", &["-", "a"], &["b"]);
    assert_matches("[-]", &["-"], &["a"]);
    assert_matches("[--]", &["-"], &["a"]);
    assert_matches(r"[\d-z]", &["1", "-", "z"], &["a"]);
    assert_matches("[a-k-z]", &["a", "k", "-", "z"], &["l", "y"]);
    assert_matches(r"[!-\-]", &["!", "+", "-"], &["."]);
    assert_matches(r"[\--a]", &["-", "a", "."], &[","]);
    assert_matches("[a--[b]]", &["a", "-"], &["b"]);
    assert_matches("[--[a]]", &["-"], &["a"]);
    assert_matches(r"[a-z\-0-9]", &["a", "-", "5"], &["/"]);
    assert_faults(&[
        ("[--z]", 3, SyntaxRule::Range),
        ("[a--]", 4, SyntaxRule::Range),
        ("[a--b]", 4, SyntaxRule::Range),
        ("[!--]", 4, SyntaxRule::Range),
        (r"[a-\d]", 4, SyntaxRule::Range),
        (r"[a-\p{L}]", 4, SyntaxRule::Range),
        (r"[a-\p{Foo}]", 4, SyntaxRule::Range),
        (r"[a-\P", 4, SyntaxRule::Range),
        (r"[é-\d]", 4, SyntaxRule::Range),
        (r"[é-\p{L}]", 4, SyntaxRule::Range),
        (r"[é-\", 4, SyntaxRule::Range),
        ("[a-", 3, SyntaxRule::Range),
        ("[a--", 4, SyntaxRule::Range),
        ("[--", 3, SyntaxRule::Range),
        ("[---a]", 4, SyntaxRule::Range),
        ("[a-c--z]", 6, SyntaxRule::Range),
    ]);
}

#[test]
fn rx_17_a_metacharacter_needs_no_backslash_in_a_group() {
    // `^` and `-` need one where they would have another meaning.
    assert_matches(r"[\^a]", &["^", "a"], &["b"]);
    assert_matches(r"[a\-z]", &["a", "-", "z"], &["b"]);
    assert_matches(r"[\[\]\\]", &["[", "]", "\\"], &["a"]);
    // These are metacharacters outside a group and ordinary characters inside one.
    let metacharacters = ".?*+{}()|".chars().map(String::from).collect::<Vec<_>>();
    for metacharacter in &metacharacters {
        assert_matches(&format!("[{metacharacter}]"), &[metacharacter], &["a", ""]);
    }
}

#[test]
fn every_production_accepts_one_text_and_refuses_another() {
    let productions = [
        (64, "a|b", "a|*"),
        (65, "ab", "a)b"),
        (66, "a+", "+a"),
        (67, "a{2}", "a*?"),
        (68, "a{2,3}", "a{}"),
        (69, "a{2,3}", "a{3,2}"),
        (70, "a{2,}", "a{,2}"),
        (71, "a{02}", "a{x}"),
        (72, "(a)", "(a"),
        (73, "^", "]"),
        (74, "[a]", "[a"),
        (75, "[a]", "a]"),
        (76, "[a-[b]]", "[-[b]]"),
        (77, "[ab]", "[]"),
        (78, "[^a]", "[^]"),
        (79, r"[\da-c-]", r"[\da-]c-]"),
        (80, r"[\na]", "[[]"),
        (81, "[a-c]", "[a--]"),
        (82, "[.]", "[[a]"),
        (83, r"\d", r"\e"),
        (84, r"\-", r"\$"),
        (85, r"\p{L}", r"\p{l}"),
        (86, r"\P{L}", r"\P{l}"),
        (87, r"\p{IsThai}", r"\p{Thai}"),
        (88, r"\p{Nd}", r"\p{Xx}"),
        (89, r"\p{Lu}", r"\p{Lx}"),
        (90, r"\p{Mn}", r"\p{Mx}"),
        (91, r"\p{Nl}", r"\p{Nx}"),
        (92, r"\p{Pc}", r"\p{Px}"),
        (93, r"\p{Zs}", r"\p{Zx}"),
        (94, r"\p{Sm}", r"\p{Sx}"),
        (95, r"\p{Cn}", r"\p{Cs}"),
        (96, r"\p{IsLatin-1Supplement}", r"\p{IsLatin_1}"),
        (97, r"\w", r"\a"),
        (98, ".", ".{"),
    ];
    for (index, (production, accepted, refused)) in productions.into_iter().enumerate() {
        assert_eq!(production, 64 + index);
        compiled(accepted);
        fault(refused);
    }
}

/// These tests of the W3C suite have a literal that matches its pattern and breaks another rule. The runner of the suite only
/// sees that the literal is refused, so this test checks only the pattern.
#[test]
fn a_literal_that_another_rule_refuses_still_matches_its_pattern() {
    let date_time = r"\p{Nd}{4}-\d\d-\d\dT\d\d:\d\d:\d\d";
    for (test, expression, text) in [
        ("p2.i", "[0-9]*", ""),
        ("p4.i", "[0-9]*", "10"),
        ("p7.i", r"\-[0-9]*", "-10"),
        ("reDE3.i", date_time, "2001-06-06T12:12:61"),
        ("reDE4.i", date_time, "2001-06-32T12:12:00"),
        ("reDF3.i", r"\c+", "abc"),
        ("reDF5.i", r"\p{Nd}+:\d\d:\d\d(\-\d\d:\d\d)?", "12345:12:12-12:12"),
        ("reDH7a.i", r"\c[\c\d]*", "ab"),
    ] {
        assert!(matches(&compiled(expression), text), "{test}");
    }
}
