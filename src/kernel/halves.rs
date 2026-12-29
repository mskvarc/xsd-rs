//! A class of bytes as two tables, for a CPU that looks up 16 bytes at once.

use crate::kernel::byte_class::{ByteClass, has};

/// The class `C` as two tables for the two halves of a byte. A byte belongs to it where the entries of its halves have a bit
/// in common.
///
/// Behind a high half the class has a set of low halves. Each bit stands for such a set. A high half has the bits of all sets
/// that lie within its own, so a set that others add up to needs no bit. A class can have eight sets that do.
pub(super) struct Halves {
    /// The entry for each low half, which has the bits of the sets that it is in.
    pub(super) low: [u8; 16],
    /// The entry for each high half.
    pub(super) high: [u8; 16],
}

impl Halves {
    /// The tables of the class `C`.
    pub(super) const fn of<C: ByteClass>() -> Halves {
        let sets = sets::<C>();
        let (mut low, mut high) = ([0; 16], [0; 16]);
        let (mut rest, mut bit) = (sets.as_slice(), 0);
        let mut place = 0;
        while let [set, others @ ..] = rest {
            if is_needed(&sets, place, *set) {
                assert!(bit < 8, "the class needs more than eight sets");
                let mut half = 0;
                while half < 16 {
                    if *set >> half & 1 == 1 {
                        add_bit(&mut low, half, bit);
                    }
                    if at(&sets, half) & *set == *set {
                        add_bit(&mut high, half, bit);
                    }
                    half += 1;
                }
                bit += 1;
            }
            place += 1;
            rest = others;
        }
        Halves { low, high }
    }
}

/// The low halves of the class behind each high half, as the bits of a number.
const fn sets<C: ByteClass>() -> [u16; 16] {
    let mut sets = [0; 16];
    let mut byte = 0_u8;
    loop {
        if has::<C>(byte)
            && let Some(set) = sets.as_mut_slice().split_at_mut((byte >> 4) as usize).1.first_mut()
        {
            *set |= 1 << (byte & 15);
        }
        if byte == u8::MAX {
            return sets;
        }
        byte += 1;
    }
}

/// The set of this high half.
const fn at(sets: &[u16; 16], half: usize) -> u16 {
    match sets.as_slice().split_at(half).1.first() {
        Some(set) => *set,
        None => 0,
    }
}

/// Whether a set needs a bit. It does not when it is empty, when a high half before `place` has the same one, or when the
/// smaller sets within it add up to it.
const fn is_needed(sets: &[u16; 16], place: usize, set: u16) -> bool {
    let (mut sum, mut half) = (0, 0);
    while half < 16 {
        let other = at(sets, half);
        if other == set && half < place {
            return false;
        }
        if other != set && other & set == other {
            sum |= other;
        }
        half += 1;
    }
    sum != set
}

/// Sets a bit of the entry for this half.
const fn add_bit(table: &mut [u8; 16], half: usize, bit: u8) {
    if let Some(entry) = table.as_mut_slice().split_at_mut(half).1.first_mut() {
        *entry |= 1 << bit;
    }
}
