//! Generated expressions of XPath against a second implementation. It is a naive backtracking matcher that tries all
//! alternatives in the order of XQuery 1.0 and XPath 2.0 Functions and Operators section 7.6.1.

use crate::regular_expression::search::tests::{STEPS, search};
use std::{boxed::Box, format, string::String, vec, vec::Vec};

/// The characters of the generated texts. Some are case-variants of each other, and some take several bytes.
const ALPHABET: [char; 9] = ['a', 'A', 'b', '\n', '-', 'k', '\u{212a}', '\u{131}', 'I'];

/// The meaning of an expression, as a syntax tree.
#[derive(Debug)]
enum Meaning {
    /// One of these characters.
    Character(Vec<char>),
    /// The anchor `^`.
    Start,
    /// The anchor `$`.
    End,
    /// All of these expressions in a row.
    Sequence(Vec<Meaning>),
    /// The first of these branches with which the whole expression matches.
    Alternation(Vec<Meaning>),
    /// A capture group with this number.
    Group(usize, Box<Meaning>),
    /// The text that the group with this number has captured last.
    BackReference(usize),
    /// This expression, repeated at least as often as the first number says and at most as often as the second one says.
    Repetition(Box<Meaning>, usize, Option<usize>, Greediness),
}

/// Whether many or few repetitions are tried first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Greediness {
    /// The largest number is tried first.
    Greedy,
    /// The smallest number is tried first.
    Lazy,
}

/// The start and the end of the text of each capture group, counted in characters. The whole match has the index 0.
type Groups = Vec<Option<(usize, usize)>>;

/// A continuation, which matches the rest of an expression from a position on and says whether that succeeds.
type Continuation<'r> = &'r mut dyn FnMut(usize, &mut Groups) -> bool;

/// A text that is searched, with the flags.
struct Subject<'t> {
    /// The characters of the text.
    text: &'t [char],
    /// Whether the flag `m` is set.
    has_line_anchors: bool,
    /// Whether the flag `i` is set.
    ignores_case: bool,
}

/// Whether two characters are the same or case-variants of each other.
fn are_alike(left: char, right: char) -> bool {
    left.to_lowercase().eq(right.to_lowercase()) || left.to_uppercase().eq(right.to_uppercase())
}

impl Subject<'_> {
    /// Whether `^` matches at a position, by section 7.6.1.1.
    fn is_start(&self, at: usize) -> bool {
        at == 0 || self.has_line_anchors && self.text[at - 1] == '\n' && at < self.text.len()
    }

    /// Whether `$` matches at a position, by section 7.6.1.1.
    fn is_end(&self, at: usize) -> bool {
        let is_end_of_text = at == self.text.len();
        if self.has_line_anchors {
            self.text.get(at) == Some(&'\n') || is_end_of_text && self.text.last() != Some(&'\n')
        } else {
            is_end_of_text
        }
    }

    /// Whether an expression matches from a position on, and the rest of the whole expression after it.
    fn succeeds(&self, meaning: &Meaning, at: usize, groups: &mut Groups, rest: Continuation<'_>) -> bool {
        match meaning {
            Meaning::Character(members) => {
                let is_member = |character: &char| {
                    members
                        .iter()
                        .any(|member| member == character || self.ignores_case && are_alike(*member, *character))
                };
                self.text.get(at).is_some_and(is_member) && rest(at + 1, groups)
            }
            Meaning::Start => self.is_start(at) && rest(at, groups),
            Meaning::End => self.is_end(at) && rest(at, groups),
            Meaning::Sequence(parts) => self.succeed_in_order(parts, at, groups, rest),
            Meaning::Alternation(branches) => branches.iter().any(|branch| self.succeeds(branch, at, groups, rest)),
            Meaning::Group(number, inner) => self.succeeds(inner, at, groups, &mut |end, groups| {
                let before = groups[*number].replace((at, end));
                rest(end, groups) || {
                    groups[*number] = before;
                    false
                }
            }),
            Meaning::BackReference(number) => {
                let (start, end) = groups[*number].unwrap_or((at, at));
                let (captured, next) = (&self.text[start..end], self.text.get(at..at + end - start));
                let is_same = |next: &[char]| {
                    let mut pairs = next.iter().zip(captured);
                    pairs.all(|(left, right)| left == right || self.ignores_case && are_alike(*left, *right))
                };
                next.is_some_and(is_same) && rest(at + end - start, groups)
            }
            Meaning::Repetition(part, minimum, maximum, greediness) => {
                let bounds = (*minimum, maximum.unwrap_or(usize::MAX), *greediness);
                self.succeeds_repeatedly(part, bounds, 0, at, groups, rest)
            }
        }
    }

    /// Whether these expressions match in a row, and the rest of the whole expression after them.
    fn succeed_in_order(&self, parts: &[Meaning], at: usize, groups: &mut Groups, rest: Continuation<'_>) -> bool {
        match parts.split_first() {
            None => rest(at, groups),
            Some((first, others)) => self.succeeds(first, at, groups, &mut |end, groups| self.succeed_in_order(others, end, groups, rest)),
        }
    }

    /// Whether a repetition succeeds that has matched `count` iterations so far, and the rest of the whole expression after
    /// it. No iteration may match the empty text.
    fn succeeds_repeatedly(
        &self,
        part: &Meaning,
        bounds: (usize, usize, Greediness),
        count: usize,
        at: usize,
        groups: &mut Groups,
        rest: Continuation<'_>,
    ) -> bool {
        let (minimum, maximum, greediness) = bounds;
        let is_enough = count >= minimum;
        if is_enough && greediness == Greediness::Lazy && rest(at, groups) {
            return true;
        }
        let has_more = count < maximum
            && self.succeeds(part, at, groups, &mut |end, groups| {
                self.succeeds_repeatedly(part, bounds, count + 1, end, groups, rest)
            });
        has_more || is_enough && greediness == Greediness::Greedy && rest(at, groups)
    }

    /// The first match that starts at `from` or later, with its capture groups. The expression has `count` of them.
    fn find(&self, meaning: &Meaning, from: usize, count: usize) -> Option<Groups> {
        (from..=self.text.len()).find_map(|start| {
            let mut groups = vec![None; count + 1];
            let mut found = None;
            self.succeeds(meaning, start, &mut groups, &mut |end, groups| {
                groups[0] = Some((start, end));
                found = Some(groups.clone());
                true
            });
            found
        })
    }
}

/// A generator of expressions and texts, which is a xorshift generator with a fixed seed.
struct Random {
    /// The state of the generator.
    state: u64,
    /// The number of groups that have been opened in the current expression.
    groups: usize,
    /// The numbers of the closed groups in the current expression, to which a back-reference can refer.
    closed: Vec<usize>,
    /// The number of back-references in all expressions.
    references: usize,
    /// The characters of the current expression and of its texts. There are few, so that more texts match.
    alphabet: [char; 4],
}

impl Random {
    /// A number less than `bound`.
    fn below(&mut self, bound: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        usize::try_from(self.state % u64::try_from(bound).unwrap()).unwrap()
    }

    /// One of the values.
    fn one_of<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.below(values.len())]
    }

    /// A text of up to seven characters.
    fn text(&mut self) -> Vec<char> {
        let alphabet = self.alphabet;
        (0..self.below(8)).map(|_| self.one_of(&alphabet)).collect()
    }

    /// An expression whose groups are nested at most `depth` levels deep.
    fn expression(&mut self, depth: usize) -> (String, Meaning) {
        let branches = (0..=self.below(2)).map(|_| self.branch(depth)).collect::<Vec<_>>();
        let (texts, meanings): (Vec<_>, Vec<_>) = branches.into_iter().unzip();
        (texts.join("|"), Meaning::Alternation(meanings))
    }

    /// A branch with at least one character. So no iteration of a repetition matches the empty text, because the standard
    /// does not say what happens then.
    fn branch(&mut self, depth: usize) -> (String, Meaning) {
        let mut parts = (0..self.below(3)).map(|_| self.piece(depth)).collect::<Vec<_>>();
        parts.push(self.character());
        parts.extend((0..self.below(3)).map(|_| self.piece(depth)).collect::<Vec<_>>());
        let (texts, meanings): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
        (texts.concat(), Meaning::Sequence(meanings))
    }

    /// An anchor, a back-reference, or an atom with or without a quantifier.
    fn piece(&mut self, depth: usize) -> (String, Meaning) {
        let (atom, meaning) = match self.below(8) {
            0 => return (String::from("^"), Meaning::Start),
            1 => return (String::from("$"), Meaning::End),
            2 if !self.closed.is_empty() => {
                let closed = self.closed.clone();
                let number = self.one_of(&closed);
                self.references += 1;
                return (format!("\\{number}"), Meaning::BackReference(number));
            }
            3 | 4 if depth > 0 => {
                self.groups += 1;
                let number = self.groups;
                let (text, meaning) = self.expression(depth - 1);
                self.closed.push(number);
                (format!("({text})"), Meaning::Group(number, Box::new(meaning)))
            }
            _ => self.character(),
        };
        let (quantifier, minimum, maximum) = match self.below(8) {
            0 => ("?", 0, Some(1)),
            1 => ("*", 0, None),
            2 => ("+", 1, None),
            3 => ("{2}", 2, Some(2)),
            4 => ("{1,2}", 1, Some(2)),
            _ => return (atom, meaning),
        };
        let (mark, greediness) = self.one_of(&[("", Greediness::Greedy), ("?", Greediness::Lazy)]);
        let meaning = Meaning::Repetition(Box::new(meaning), minimum, maximum, greediness);
        (format!("{atom}{quantifier}{mark}"), meaning)
    }

    /// A character or a class of three characters.
    fn character(&mut self) -> (String, Meaning) {
        let alphabet = self.alphabet;
        let (first, second) = (self.one_of(&alphabet), self.one_of(&alphabet));
        if self.below(3) == 0 {
            (format!("[\\-{first}{second}]").replace("--", "-"), Meaning::Character(vec!['-', first, second]))
        } else {
            (String::from(first), Meaning::Character(vec![first]))
        }
    }
}

/// Converts positions that are counted in characters to byte offsets.
fn in_bytes(groups: &Groups, text: &[char]) -> Vec<Option<(usize, usize)>> {
    let bytes = |position: usize| text[..position].iter().map(|character| character.len_utf8()).sum::<usize>();
    groups.iter().map(|group| group.map(|(start, end)| (bytes(start), bytes(end)))).collect()
}

#[test]
fn generated_expressions_find_what_the_second_implementation_finds() {
    let mut random = Random {
        state: 0x9e37_79b9_7f4a_7c15,
        groups: 0,
        closed: Vec::new(),
        references: 0,
        alphabet: ['a'; 4],
    };
    let mut found = 0;
    for _ in 0..1_500 {
        (random.groups, random.closed) = (0, Vec::new());
        random.alphabet = [(); 4].map(|()| random.one_of(&ALPHABET));
        let (expression, meaning) = random.expression(2);
        if random.groups > 9 {
            continue;
        }
        let letters = random.one_of(&["", "m", "i", "mi"]);
        let search = search(&expression, letters);
        for _ in 0..12 {
            let text = random.text();
            let subject = Subject {
                text: &text,
                has_line_anchors: letters.contains('m'),
                ignores_case: letters.contains('i'),
            };
            let from = random.below(text.len() + 1);
            let expected = subject.find(&meaning, from, random.groups).map(|groups| in_bytes(&groups, &text));
            let characters = text.iter().collect::<String>();
            let from = text[..from].iter().map(|character| character.len_utf8()).sum();
            let captures = search.captures(&search.haystack(&characters), from, &mut STEPS.clone()).unwrap();
            let captures = captures.map(|captures| {
                captures
                    .into_iter()
                    .map(|range| range.map(|range| (range.start, range.end)))
                    .collect::<Vec<_>>()
            });
            assert_eq!(captures, expected, "{expression:?}, {letters:?} and {characters:?} from {from}");
            found += usize::from(expected.is_some());
        }
    }
    assert!(
        found > 3_000 && random.references > 300,
        "{found} matches and {} references prove little",
        random.references
    );
}
