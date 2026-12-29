//! The language of the facet `pattern` against the grammar and the rules of XSD 1.1 Part 2 appendix G.

use crate::{automaton::Automaton, generator::literals};
use xsd_rs::{
    Datatype,
    definition::{DefinitionErrorKind, Limits},
};

/// `NormalChar`, as far as the characters of the texts need it.
const NORMAL: &str = r"[^.\\?*+{}()|\[\]\x01]";

/// `SingleCharEsc`.
const SINGLE_ESCAPE: &str = r"\\[nrt\\|.?*+(){}\-\[\]\^]";

/// `charClassEsc`.
const SET: &str = r"\\(?:[sSiIcCdDwW]|[pP]\{(?:L[ultmo]?|M[nce]?|N[dlo]?|P[cdseifo]?|Z[slp]?|S[mcko]?|C[cfon]?|Is[a-zA-Z0-9\-]+)\})";

/// The place of the fault in a text that is no regular expression, or `None` for a regular expression.
///
/// The compiled form may take little, which saves the work for it. A limit is no fault.
fn fault(text: &str) -> Option<usize> {
    let limits = Limits::new().pattern_size(2_000);
    let error = Datatype::String.restrict().pattern(text).limits(limits).build().err()?;
    (error.kind() == DefinitionErrorKind::Pattern).then(|| error.position().unwrap())
}

/// Alternatives in a group.
fn any(alternatives: impl IntoIterator<Item = String>) -> String {
    format!("(?:{})", alternatives.into_iter().collect::<Vec<_>>().join("|"))
}

/// Every `charRange` between two characters of the alphabet, of which neither is a hyphen without a backslash, and of which
/// the first one is not the text `left_out`.
fn ranges(alphabet: &str, left_out: &str) -> String {
    let unescaped = alphabet.chars().filter(|character| !"\\[]-\u{1}".contains(*character));
    let escaped = alphabet.chars().filter(|character| r"\|.?*+(){}-[]^".contains(*character));
    let ends = unescaped.map(|character| (String::from(character), character));
    let ends = ends.chain(escaped.map(|character| (format!("\\{character}"), character)));
    let ends = ends.chain([(String::from(r"\n"), '\n')]).collect::<Vec<_>>();
    any(ends.iter().filter(|(text, _)| text != left_out).flat_map(|(start, first)| {
        let last = ends.iter().filter(move |(_, last)| first <= last);
        last.map(move |(end, _)| format!("{start}-{end}").escape_unicode().to_string())
    }))
}

/// `charClassExpr` with up to `depth` subtractions.
///
/// By the rules of section G.4.1 a hyphen can follow a single character only at the end of a group. The other hyphens are at
/// the start of a group and behind a range or an escape for several characters.
fn class(alphabet: &str, depth: usize) -> String {
    let single = format!(r"(?:[^\\\[\]\-\x01]|{SINGLE_ESCAPE})");
    let not_circumflex = format!(r"(?:[^\\\[\]\-\^\x01]|{SINGLE_ESCAPE})");
    let end = if depth == 0 {
        String::from(r"\]")
    } else {
        format!(r"(?:\]|-{}\])", class(alphabet, depth - 1))
    };
    let ranges_anywhere = ranges(alphabet, "");
    let group = |single_at_start: &str, ranges_at_start: &str| {
        format!("(?:-|{single_at_start}|(?:{SET}|{ranges_at_start})-?)(?:{single}|(?:{SET}|{ranges_anywhere})-?)*-?{end}")
    };
    // A `^` at the start is the sign of a negative group, whatever follows.
    let negative = group(&single, &ranges_anywhere);
    let positive = group(&not_circumflex, &ranges(alphabet, "^"));
    format!(r"\[(?:\^{negative}|{positive})")
}

/// `quantifier`, for numbers of up to four digits with a second one of up to five, all of them 1 or 2.
fn quantifier() -> String {
    let digits = |length: u32| (0..1_u32 << length).map(move |bits| (0..length).fold(0, |number, digit| 10 * number + 1 + (bits >> digit & 1)));
    let quantities = (1..=4).flat_map(digits).map(|minimum| {
        let maximum = (1..=5).flat_map(digits).filter(|maximum| minimum <= *maximum);
        format!("{minimum}(?:,{}?)?", any(maximum.map(|maximum| maximum.to_string())))
    });
    format!(r"(?:[?*+]|\{{{}\}})", any(quantities))
}

/// `regExp` made of the atoms and of groups up to `depth` levels deep.
fn expression(atoms: &str, depth: usize) -> String {
    let group = if depth == 0 {
        String::new()
    } else {
        format!(r"|\({}\)", expression(atoms, depth - 1))
    };
    let branch = format!("(?:(?:{atoms}{group}){}?)*", quantifier());
    format!(r"{branch}(?:\|{branch})*")
}

/// Asserts that a text is refused exactly where it stops being the start of a regular expression.
fn assert_language(expression: &str, slots: &[&[&str]], alphabet: &str) {
    let automaton = Automaton::new(expression);
    let texts = literals(slots, alphabet, |text| automaton.fault(text).is_none());
    let mut accepted = 0;
    for text in &texts {
        let expected = automaton.fault(text);
        assert_eq!(fault(text), expected, "{text:?}");
        accepted += usize::from(expected.is_none());
    }
    assert!(
        texts.len() / 20 < accepted && accepted < texts.len(),
        "{accepted} of {} texts are expressions",
        texts.len()
    );
}

#[test]
fn a_character_class_is_refused_where_no_expression_goes_on() {
    // No escape stands for the character `~` or for one above it.
    let alphabet = "ab~^-[]\\{}1ndpPLuIs\u{1}";
    let slots: [&[&str]; 5] = [
        &["[", "[^", "a["],
        &["-", "a", "a-b", r"\d", r"\-", "^", r"\p{Lu}", r"~-\n", r"a-\p{Foo}", r"b-\P{Lu}"],
        &["", "-", "1-a", r"\P{Is-d}", "b"],
        &["", "-", "-[b]", "-[^a-[b]]"],
        &["]", "]{1}"],
    ];
    let atoms = format!("{NORMAL}|{SINGLE_ESCAPE}|{SET}|{}", class(alphabet, 3));
    assert_language(&expression(&atoms, 0), &slots, alphabet);
}

#[test]
fn a_group_or_a_quantifier_is_refused_where_no_expression_goes_on() {
    let slots: [&[&str]; 5] = [
        &["", "(", "a|(", "(a|"],
        &["a", ".", r"\p{L}", r"\n", "()", ""],
        &["", "?", "{12}", "{1,}", "{2,12}"],
        &["", "b", "|", r"\."],
        &["", ")", ")+", "){2,2}"],
    ];
    let atoms = format!(r"{NORMAL}|\.|{SINGLE_ESCAPE}|{SET}");
    assert_language(&expression(&atoms, 3), &slots, "ab\\{}(),|*?+.12n]\u{1}");
}
