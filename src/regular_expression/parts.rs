//! A regular expression as a flat list of parts, which the parser writes and the compilers read.

use crate::{error::Limit, regular_expression::dialect::Case};
use alloc::{collections::BTreeSet, string::String, vec::Vec};

/// A regular expression as a flat list of its parts, in the order of the text.
///
/// The list takes the place of a syntax tree. A group is everything between its start and its end, and so is a character
/// class. No step of this crate from the text to the compiled form calls itself for a nested group.
///
/// The list stops growing once a limit is exceeded, and the parser reads on. So a text with a syntax error after that point
/// is reported as a syntax error, and only a well-formed expression is reported as beyond a limit.
#[derive(Debug)]
pub(super) struct Parts {
    /// The parts read so far. Empty once a limit is exceeded.
    list: Vec<Part>,
    /// The names of the blocks that this crate does not know, without the `Is`, each of them once.
    unknown_blocks: BTreeSet<String>,
    /// The bytes of memory that are left for more parts and for the compiled form.
    bytes_left: u64,
    /// The largest number of groups and character classes that may be open at once.
    max_nesting: usize,
    /// The first limit that the expression has exceeded.
    exceeded: Option<Limit>,
}

/// One part of a regular expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// The opening parenthesis of a group.
    StartGroup(GroupKind),
    /// The closing parenthesis of the group that was opened last.
    EndGroup,
    /// The `|` between two branches of an alternation.
    Alternation,
    /// A single character outside a character class.
    Character(char),
    /// The characters of an escape or of the wildcard. Outside a character class the part matches one of them. Inside a class
    /// it adds all of them to the character group.
    Set(Set),
    /// The opening bracket of a character class expression, together with the sign of the character group in it.
    StartClass(Sign),
    /// The characters from the first to the last one, as members of a character group.
    Range(char, char),
    /// The end of a character group. Either its class ends here, or a subtraction follows.
    EndCharacterGroup,
    /// The hyphen in front of a character class expression that is subtracted from the group before it.
    Subtraction,
    /// The closing bracket of the character class expression that was opened last.
    EndClass,
    /// The quantifier of the character, the class, the anchor or the group in front of it.
    Quantifier(Quantifier),
    /// The start of the text, which is `^` in XPath without the flag `m`.
    StartOfText,
    /// The end of the text, which is `$` in XPath without the flag `m`.
    EndOfText,
    /// The start of a line, which is `^` in XPath with the flag `m`.
    StartOfLine,
    /// The end of a line, which is `$` in XPath with the flag `m`.
    EndOfLine,
    /// The text that the group with this number has captured last. A group that has captured nothing stands for the empty
    /// text.
    BackReference(u32, Case),
}

/// Whether a group remembers what it has matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupKind {
    /// The group captures nothing. Every group of XSD is of this kind, because XSD only asks whether the whole text matches.
    NonCapturing,
    /// The group captures its text under the next free number, as every group of XPath does.
    Capturing,
}

/// Whether a set has the characters that it lists or all others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    /// The set has the characters that it lists.
    Positive,
    /// The set has every character that it does not list.
    Negative,
}

/// The characters that an escape or the wildcard stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Set {
    /// The characters that the set lists.
    pub(super) members: Members,
    /// Whether the set has the listed characters or all others.
    pub(super) sign: Sign,
}

/// The characters that a [`Set`] lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Members {
    /// The characters of these ranges, each of them given by its first and its last character.
    Ranges(&'static [(char, char)]),
    /// The characters of these general categories.
    Categories(&'static [&'static str]),
}

/// How often the atom in front of a quantifier is repeated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Quantifier {
    /// The smallest number of repetitions.
    pub(super) minimum: u32,
    /// The largest number of repetitions, or `None` for an unbounded quantifier such as `*`.
    pub(super) maximum: Option<u32>,
    /// Whether many or few repetitions are tried first.
    pub(super) greediness: Greediness,
}

/// Whether a quantifier tries many or few repetitions first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Greediness {
    /// The largest number of repetitions is tried first. Every quantifier of XSD is greedy.
    Greedy,
    /// The smallest number is tried first, as in `a*?`. The standard calls such a quantifier reluctant.
    Lazy,
}

/// The peak of the memory while the crate `regex` compiles an expression, as a multiple of the size of the compiled form.
///
/// The factor was measured. The crate builds an automaton for each of the two directions and copies each one, so several
/// of them are in memory at once.
///
/// The crate only limits the size of the compiled form, and it checks that limit last. Until then it also holds the syntax
/// tree of the expression. For most parts the tree is several times as large as what it compiles to, and an expression such
/// as `()()()` compiles to almost nothing. So the parts pay for the tree out of the memory for the compiled form.
const COMPILE_PEAK_FACTOR: u64 = 5;

impl Part {
    /// The memory that the part is charged for the syntax trees of the crate `regex`, in bytes.
    ///
    /// The numbers were measured with version 1.13.2 of the crate. A test counts the memory for each kind of part, and it
    /// fails when a later version takes more than the documentation of the limit allows.
    ///
    /// The crate joins characters in a row to one node of its syntax tree. A part between two characters ends such a node,
    /// and the next character needs another one. The anchors and the capture groups pay for that node as well, and their
    /// numbers are at least 14% above the measured ones, to leave room for later versions of the crate. The other numbers
    /// have no such room, because ordinary patterns come close to the default limit. A character next to a quantifier or a
    /// group can take about a third more than its charge. The documented bound of seven times the limit allows for that.
    fn tree_bytes(self) -> u64 {
        match self {
            Part::Character(_) => 128,
            Part::Range(_, _) => 544,
            Part::Set(set) => set.members.tree_bytes(),
            Part::StartGroup(GroupKind::NonCapturing) | Part::EndGroup | Part::BackReference(_, _) => 256,
            Part::StartGroup(GroupKind::Capturing) => 1_152,
            Part::StartOfText | Part::EndOfText => 1_088,
            Part::StartOfLine => 3_584,
            Part::EndOfLine => 1_536,
            Part::Alternation => 512,
            Part::StartClass(_) | Part::EndCharacterGroup | Part::Subtraction | Part::EndClass => 384,
            Part::Quantifier(_) => 704,
        }
    }
}

impl Members {
    /// An upper bound for the memory that a set with these members takes before the compiled form, in bytes. It holds for
    /// both signs, because the complement of some ranges has at most one range more.
    fn tree_bytes(self) -> u64 {
        let (each, count) = match self {
            Members::Ranges(ranges) => (330_u64, ranges.len()),
            // No category of Unicode 16.0.0 has more than 750 ranges, and each range takes eight bytes.
            Members::Categories(categories) => (6_000, categories.len()),
        };
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        each.saturating_mul(count).saturating_add(1_400)
    }
}

impl Parts {
    /// An empty list for an expression whose compiled form may take `size` bytes. At most `max_nesting` groups and character
    /// classes may be open at once.
    pub(super) fn new(size: u64, max_nesting: usize) -> Parts {
        Parts {
            list: Vec::new(),
            unknown_blocks: BTreeSet::new(),
            bytes_left: size.saturating_mul(COMPILE_PEAK_FACTOR),
            max_nesting,
            exceeded: None,
        }
    }

    /// Adds a part to the end of the list, and does nothing once a limit is exceeded.
    pub(super) fn push(&mut self, part: Part) {
        if self.reserve(part.tree_bytes()) {
            self.list.push(part);
        }
    }

    /// Adds the name of a block that this crate does not know. The caller has [reserved](Parts::reserve) the memory for its
    /// characters.
    pub(super) fn push_unknown_block(&mut self, name: String) {
        if self.exceeded.is_none() {
            self.unknown_blocks.insert(name);
        }
    }

    /// Records that the expression exceeds a limit, and frees the parts read so far. The first limit is the one that is
    /// reported.
    pub(super) fn exceed(&mut self, limit: Limit) {
        self.exceeded.get_or_insert(limit);
        self.list = Vec::new();
    }

    /// Takes bytes out of the memory that is left. Returns whether the expression is still within every limit.
    pub(super) fn reserve(&mut self, bytes: u64) -> bool {
        match self.bytes_left.checked_sub(bytes) {
            Some(left) => self.bytes_left = left,
            None => self.exceed(Limit::PatternSize),
        }
        self.exceeded.is_none()
    }

    /// Checks whether this many groups and character classes may be open at once. Records the exceeded limit when they may
    /// not.
    pub(super) fn check_nesting(&mut self, levels: usize) -> bool {
        let is_allowed = levels <= self.max_nesting;
        if !is_allowed {
            self.exceed(Limit::Nesting);
        }
        is_allowed
    }

    /// The largest size of the compiled form that fits the memory left by the parts, in bytes.
    pub(super) fn compiled_size(&self) -> u64 {
        self.bytes_left / COMPILE_PEAK_FACTOR
    }

    /// The finished list, and the names of the blocks that this crate does not know, in alphabetical order. The error is the
    /// first limit that the expression exceeds.
    pub(super) fn finish(self) -> Result<(Vec<Part>, Vec<String>), Limit> {
        self.exceeded.map_or(Ok((self.list, self.unknown_blocks.into_iter().collect())), Err)
    }
}
