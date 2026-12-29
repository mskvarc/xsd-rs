//! Generated expressions against a second implementation. The generator writes the text of each expression together with its
//! meaning, so the second implementation needs no parser.

use crate::regular_expression::tests::{compiled, matches};
use std::{boxed::Box, collections::BTreeSet, format, string::String, vec, vec::Vec};

/// The characters of the generated texts. They have different general categories, and some of them take several bytes. U+D7FF
/// and U+E000 are the characters on both sides of the surrogates.
const ALPHABET: [char; 11] = ['a', 'b', 'c', 'B', '1', '-', '^', 'é', '\u{d7ff}', '\u{e000}', '\u{1d7a8}'];

/// The meaning of an expression, as a syntax tree.
enum Meaning {
    /// One of these characters.
    Character(Vec<char>),
    /// All of these expressions in a row.
    Sequence(Vec<Meaning>),
    /// One of these branches.
    Alternation(Vec<Meaning>),
    /// This expression, repeated at least as often as the first number says and at most as often as the second one says.
    Repetition(Box<Meaning>, usize, Option<usize>),
}

impl Meaning {
    /// All positions where a match can end that starts at one of these positions.
    fn ends(&self, text: &[char], starts: &BTreeSet<usize>) -> BTreeSet<usize> {
        match self {
            Meaning::Character(members) => {
                let is_member = |start: &&usize| text.get(**start).is_some_and(|character| members.contains(character));
                starts.iter().filter(is_member).map(|start| start + 1).collect()
            }
            Meaning::Sequence(parts) => parts.iter().fold(starts.clone(), |positions, part| part.ends(text, &positions)),
            Meaning::Alternation(branches) => branches.iter().flat_map(|branch| branch.ends(text, starts)).collect(),
            Meaning::Repetition(part, minimum, maximum) => {
                let mut positions = (0..*minimum).fold(starts.clone(), |positions, _| part.ends(text, &positions));
                // An unbounded repetition finds no more positions after as many iterations as there are characters.
                let more = maximum.map_or(text.len(), |maximum| maximum - minimum);
                for _ in 0..more {
                    positions.extend(part.ends(text, &positions));
                }
                positions
            }
        }
    }

    /// Whether the expression matches the whole text.
    fn matches(&self, text: &str) -> bool {
        let text = text.chars().collect::<Vec<_>>();
        self.ends(&text, &BTreeSet::from([0])).contains(&text.len())
    }
}

/// A xorshift generator with a fixed seed.
struct Random(u64);

impl Random {
    /// A number less than `bound`.
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound).unwrap()).unwrap()
    }

    /// One of the values.
    fn one_of<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.below(values.len())]
    }

    /// A text of up to six characters.
    fn text(&mut self) -> String {
        (0..self.below(7)).map(|_| self.one_of(&ALPHABET)).collect()
    }

    /// An expression whose groups are nested at most `depth` levels deep.
    fn expression(&mut self, depth: usize) -> (String, Meaning) {
        let branches = (0..=self.below(3)).map(|_| self.branch(depth)).collect::<Vec<_>>();
        let (texts, meanings): (Vec<_>, Vec<_>) = branches.into_iter().unzip();
        (texts.join("|"), Meaning::Alternation(meanings))
    }

    /// A branch.
    fn branch(&mut self, depth: usize) -> (String, Meaning) {
        let (texts, meanings): (Vec<_>, Vec<_>) = (0..self.below(4)).map(|_| self.piece(depth)).unzip();
        (texts.concat(), Meaning::Sequence(meanings))
    }

    /// An atom with or without a quantifier.
    fn piece(&mut self, depth: usize) -> (String, Meaning) {
        let (atom, meaning) = self.atom(depth);
        let (minimum, more) = (self.below(3), self.below(3));
        let (quantifier, minimum, maximum) = match self.below(9) {
            0 => (String::from("?"), 0, Some(1)),
            1 => (String::from("*"), 0, None),
            2 => (String::from("+"), 1, None),
            3 => (format!("{{{minimum}}}"), minimum, Some(minimum)),
            4 => (format!("{{0{minimum},}}"), minimum, None),
            5 => (format!("{{{minimum},{}}}", minimum + more), minimum, Some(minimum + more)),
            _ => return (atom, meaning),
        };
        (format!("{atom}{quantifier}"), Meaning::Repetition(Box::new(meaning), minimum, maximum))
    }

    /// An atom, which is a character, an escape, a class or a group.
    fn atom(&mut self, depth: usize) -> (String, Meaning) {
        match self.below(6) {
            0 | 1 if depth > 0 => {
                let (text, meaning) = self.expression(depth - 1);
                (format!("({text})"), meaning)
            }
            0..=2 => {
                let (text, is_member) = self.class(3);
                (text, meaning_of(&*is_member))
            }
            3 => {
                let (text, is_member) = self.one_of(&ESCAPES);
                (String::from(text), meaning_of(&is_member))
            }
            _ => {
                let character = self.one_of(&ALPHABET);
                let is_escaped = matches!(character, '-' | '^') && self.below(2) == 0;
                (
                    format!("{}{character}", if is_escaped { "\\" } else { "" }),
                    Meaning::Character(vec![character]),
                )
            }
        }
    }

    /// A character class expression with its members. At most `depth` other classes are subtracted from it, one inside the
    /// other.
    fn class(&mut self, depth: usize) -> (String, Members) {
        let is_negative = self.below(3) == 0;
        let mut text = String::from(if is_negative { "[^" } else { "[" });
        let mut parts: Vec<Members> = Vec::new();
        // A hyphen needs no backslash at both ends of the group, and after a range or an escape for several characters.
        if self.below(5) == 0 {
            add_hyphen(&mut text, &mut parts);
        }
        for _ in 0..=self.below(3) {
            match self.below(3) {
                0 => {
                    let (escape, is_member) = self.one_of(&ESCAPES);
                    // Inside brackets the `.` is not the wildcard.
                    if escape != "." {
                        text.push_str(escape);
                        parts.push(Box::new(is_member));
                        if self.below(4) == 0 {
                            add_hyphen(&mut text, &mut parts);
                        }
                    }
                }
                1 => {
                    let (first, last) = self.one_of(&RANGES);
                    text.extend([first, '-', last]);
                    parts.push(Box::new(move |character| (first..=last).contains(&character)));
                    if self.below(4) == 0 {
                        add_hyphen(&mut text, &mut parts);
                    }
                }
                _ => {
                    let member = self.one_of(&ALPHABET);
                    if matches!(member, '-' | '^') {
                        text.push('\\');
                    }
                    text.push(member);
                    parts.push(Box::new(move |character| character == member));
                }
            }
        }
        if parts.is_empty() {
            text.push('a');
            parts.push(Box::new(|character| character == 'a'));
        }
        if self.below(5) == 0 {
            add_hyphen(&mut text, &mut parts);
        }
        let mut is_subtracted: Members = Box::new(|_| false);
        if depth > 0 && self.below(3) == 0 {
            let (class, is_member) = self.class(depth - 1);
            text.push('-');
            text.push_str(&class);
            is_subtracted = is_member;
        }
        text.push(']');
        let is_member = move |character| (parts.iter().any(|part| part(character)) != is_negative) && !is_subtracted(character);
        (text, Box::new(is_member))
    }
}

/// Whether a class contains a character.
type Members = Box<dyn Fn(char) -> bool>;

/// Adds a hyphen without a backslash to a group, unless the group ends with such a hyphen already.
fn add_hyphen(text: &mut String, parts: &mut Vec<Members>) {
    if !text.ends_with('-') || text.ends_with(r"\-") {
        text.push('-');
        parts.push(Box::new(|character| character == '-'));
    }
}

/// The ranges that a class is made of, each with its first and its last character.
const RANGES: [(char, char); 8] = [
    ('a', 'c'),
    ('1', 'a'),
    ('A', 'Z'),
    ('b', 'b'),
    ('é', '\u{ff}'),
    ('é', '\u{10ffff}'),
    (' ', '\u{d7ff}'),
    ('\u{e000}', '\u{fffd}'),
];

/// The text of an escape, and a function that says whether the escape matches a character.
type Escape = (&'static str, fn(char) -> bool);

/// Escapes and the wildcard. The functions are right for the characters of [`ALPHABET`], by their general categories.
const ESCAPES: [Escape; 11] = [
    (".", |_| true),
    (r"\d", |character| character == '1'),
    (r"\D", |character| character != '1'),
    (r"\w", |character| !matches!(character, '-' | '\u{d7ff}' | '\u{e000}')),
    (r"\W", |character| matches!(character, '-' | '\u{d7ff}' | '\u{e000}')),
    (r"\p{Cn}", |character| character == '\u{d7ff}'),
    (r"\p{Co}", |character| character == '\u{e000}'),
    (r"\p{Lu}", |character| matches!(character, 'B' | '\u{1d7a8}')),
    (r"\P{L}", |character| matches!(character, '1' | '-' | '^' | '\u{d7ff}' | '\u{e000}')),
    (r"\p{IsBasicLatin}", |character| character.is_ascii()),
    (r"\i", |character| !matches!(character, '1' | '-' | '^' | '\u{e000}')),
];

/// The meaning of a class or an escape, which matches one of its members in [`ALPHABET`].
fn meaning_of(is_member: &dyn Fn(char) -> bool) -> Meaning {
    Meaning::Character(ALPHABET.into_iter().filter(|character| is_member(*character)).collect())
}

#[test]
fn generated_expressions_match_the_same_texts_as_the_second_implementation() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let mut matched = 0;
    for _ in 0..600 {
        let (expression, meaning) = random.expression(3);
        let compiled = compiled(&expression);
        for _ in 0..50 {
            let text = random.text();
            let expected = meaning.matches(&text);
            assert_eq!(matches(&compiled, &text), expected, "{expression:?} and {text:?}");
            matched += usize::from(expected);
        }
    }
    assert!((3_000..27_000).contains(&matched), "{matched} of 30,000 texts match, so the test proves little");
}
