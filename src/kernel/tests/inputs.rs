//! The texts that every kernel is asked about.
//!
//! A release build takes all of them, and a debug build a sample. Miri takes two for each length at which a kernel turns to
//! another branch.

use crate::kernel::{
    at_every_level,
    tests::{guarded_text::GuardedText, shard::Shard},
};
use alloc::{vec, vec::Vec};
use core::{fmt::Debug, ops::RangeInclusive};

/// The longest text. A kernel can take four vectors of 32 bytes at once, behind four first ones, and this is enough for two
/// such steps and a rest.
const LONGEST: usize = 400;

/// The lengths for Miri. Every shape of the start and of the end of a text is among the short ones, and the others are around one
/// and two steps of the longest loops.
const LENGTHS_FOR_MIRI: [RangeInclusive<usize>; 5] = [0..=40, 95..=97, 127..=129, 191..=193, 255..=257];

/// The number of texts made at random.
const RANDOM: usize = if cfg!(debug_assertions) { 20_000 } else { 10_000_000 };

/// What the texts for a kernel are made of.
pub(super) struct Inputs {
    /// What the kernel goes over. The first piece fills the texts, and has one byte.
    usual: Vec<Vec<u8>>,
    /// What stands once at every place of a text.
    other: Vec<Vec<u8>>,
}

impl Inputs {
    /// Texts of any bytes. Most of them are ones that `is_usual` picks.
    pub(super) fn of_bytes(is_usual: impl Fn(u8) -> bool) -> Inputs {
        let bytes = || (0..=u8::MAX).map(|byte| vec![byte]);
        Inputs {
            usual: bytes().filter(|byte| is_usual(byte[0])).collect(),
            other: bytes().collect(),
        }
    }

    /// The same usual bytes, with these pairs in place of the other ones.
    pub(super) fn with_others(self, pairs: impl IntoIterator<Item = [u8; 2]>) -> Inputs {
        Inputs {
            other: pairs.into_iter().map(Vec::from).collect(),
            ..self
        }
    }

    /// Compares a kernel at each level that the CPU has with its portable form.
    ///
    /// The texts have every length up to 400 bytes. Each of the other pieces stands at every place of them, each text
    /// stands at every alignment and next to memory that cannot be read, and ten million texts are random. Several runs can
    /// share the places and the random texts.
    pub(super) fn compare<A: Debug + PartialEq>(&self, portable: impl Fn(&[u8]) -> A, kernel: impl Fn(&[u8]) -> A) {
        at_every_level(|| {
            let assert_same = |text: &[u8]| assert_eq!(kernel(text), portable(text), "{:?}", text.escape_ascii());
            if cfg!(miri) {
                return self.every_branch(assert_same);
            }
            let shard = Shard::of_this_run();
            self.every_piece_at_every_place(&shard, assert_same);
            self.every_alignment_and_guard(assert_same);
            self.random(&shard, assert_same);
        });
    }

    /// A text of usual pieces at each length for Miri, and one with other pieces in it. Each is as long as its memory.
    fn every_branch(&self, mut check: impl FnMut(&[u8])) {
        let mut random = Random(3);
        for length in LENGTHS_FOR_MIRI.into_iter().flatten() {
            for others in [0, 8] {
                check(&self.text(&mut random, length, others).into_boxed_slice());
            }
        }
    }

    /// Texts of the filling piece, each with one other piece in it.
    fn every_piece_at_every_place(&self, shard: &Shard, mut check: impl FnMut(&[u8])) {
        // A sample has one piece at each place.
        let step = if cfg!(debug_assertions) { self.other.len() } else { 1 };
        let mut turn = 0;
        for length in 0..=LONGEST {
            for place in 0..=length {
                // Each place starts with another piece, so that a sample has all of them too.
                turn += 1;
                if !shard.takes(turn) {
                    continue;
                }
                for piece in self.other.iter().skip(turn % step).step_by(step) {
                    if place + piece.len() <= length {
                        let mut text = vec![self.usual[0][0]; length];
                        text[place..place + piece.len()].copy_from_slice(piece);
                        check(&text);
                    }
                }
            }
        }
    }

    /// Texts of the usual pieces at each offset from a boundary of 64 bytes, and at both ends of a readable part of memory.
    fn every_alignment_and_guard(&self, mut check: impl FnMut(&[u8])) {
        let mut random = Random(1);
        let mut guarded = GuardedText::new();
        let mut buffer = vec![0; LONGEST + 128];
        let start = buffer.as_ptr().align_offset(64);
        for length in 0..=LONGEST {
            for others in [0, 1] {
                let text = self.text(&mut random, length, others);
                check(guarded.before_a_guard(&text));
                check(guarded.behind_a_guard(&text));
                for offset in (0..64).step_by(if cfg!(debug_assertions) { 13 } else { 1 }) {
                    let place = &mut buffer[start + offset..][..text.len()];
                    place.copy_from_slice(&text);
                    check(place);
                }
            }
        }
    }

    /// Texts of a random length, with none, a few or many of the other pieces.
    fn random(&self, shard: &Shard, mut check: impl FnMut(&[u8])) {
        let mut seeds = Random(2);
        for number in 0..RANDOM {
            // Every text has numbers of its own, so it is the same one in every run.
            let mut random = Random(seeds.bits());
            if !shard.takes(number) {
                continue;
            }
            let length = random.below(LONGEST + 1);
            // One in 64 of the pieces in most texts, and one in two in the others.
            let others = [0, 1, 1, 32][random.below(4)];
            let text = self.text(&mut random, length, others);
            check(&text);
        }
    }

    /// A text of at most `length` bytes, in which `others` of 64 pieces are other ones.
    fn text(&self, random: &mut Random, length: usize, others: usize) -> Vec<u8> {
        let mut text = Vec::with_capacity(length);
        loop {
            let pieces = if random.below(64) < others { &self.other } else { &self.usual };
            let piece = &pieces[random.below(pieces.len())];
            if text.len() + piece.len() > length {
                return text;
            }
            text.extend_from_slice(piece);
        }
    }
}

/// Numbers that look random, the same ones in every run (`SplitMix64`).
pub(super) struct Random(pub(super) u64);

impl Random {
    /// A number below `end`.
    pub(super) fn below(&mut self, end: usize) -> usize {
        usize::try_from(self.bits() >> 33).unwrap() % end
    }

    /// A number of 64 bits below `end`, on targets with a shorter `usize` too.
    pub(super) fn number_below(&mut self, end: u64) -> u64 {
        self.bits() % end
    }

    /// The next 64 bits.
    fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut bits = self.0;
        bits = (bits ^ bits >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ bits >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        bits ^ bits >> 31
    }
}
