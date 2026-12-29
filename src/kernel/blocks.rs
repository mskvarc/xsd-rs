//! The loops over the blocks of a text, for the targets that have vectors.

use crate::kernel::byte_class::ByteClass;

/// The first of the ASCII characters that belong to the class `C` together with all behind them. `None` when the last one,
/// the character 0x7F, is outside the class.
pub(super) const fn first_of_the_rest_of_ascii<C: ByteClass>() -> Option<u8> {
    let mut ranges = C::RANGES;
    while let [(first, last), others @ ..] = ranges {
        if *first <= 0x7F && 0x7F <= *last {
            return Some(*first);
        }
        ranges = others;
    }
    None
}

/// Writes the functions `run` and `is_run` of a set of instructions, which go over a text of at least `width` bytes in blocks.
///
/// It is a macro because a function for more instructions cannot be generic over them. The parts are functions of the same
/// file or of `load`, and `Vector` is the type of a block there. `stops` has a byte of 0xFF where a run ends, for the bytes of
/// a block and those one place before them, and `stops_at_start` is the same for the first block. `marks` makes a number of
/// that, with `bits` for each byte. `are_ascii_from` says whether four blocks are ASCII from one character on, which
/// is one comparison for all of them.
macro_rules! run_in_blocks {
    ($features:literal, $width:literal, $bits:literal, $load:ident, $stops:ident, $stops_at_start:ident, $either:ident, $marks:ident, $are_ascii_from:ident) => {
        /// The number of bytes at the start of a text of at least a block that belong to the class.
        #[inline]
        #[target_feature(enable = $features)]
        fn run<C: crate::kernel::byte_class::ByteClass>(text: &[u8]) -> usize {
            let Some((first, rest)) = text.split_first_chunk::<$width>() else {
                return 0;
            };
            let marks = $marks($stops_at_start::<C>($load(first)));
            if marks != 0 {
                return marks.trailing_zeros() as usize / $bits;
            }
            // For each block behind the first one, the block that starts a byte before it. A class without pairs does not look
            // at it, and then it is the block itself.
            let shifted = if const { C::PAIRS.is_empty() } {
                rest
            } else {
                text.get($width - 1..).unwrap_or_default()
            };
            let mut start = $width;
            // The first and the last block are all of a text up to twice their width.
            if text.len() > 2 * $width {
                if rest.len() >= 4 * $width {
                    let ((fours, _), (shifted, _)) = (rest.as_chunks::<{ 4 * $width }>(), shifted.as_chunks::<{ 4 * $width }>());
                    for (four, shifted) in fours.iter().zip(shifted) {
                        let ((blocks, _), (shifted, _)) = (four.as_chunks::<$width>(), shifted.as_chunks::<$width>());
                        let ([a, b, c, d], [e, f, g, h]) = (blocks, shifted) else {
                            break;
                        };
                        let (a, b) = ($stops::<C>($load(a), $load(e)), $stops::<C>($load(b), $load(f)));
                        let (c, d) = ($stops::<C>($load(c), $load(g)), $stops::<C>($load(d), $load(h)));
                        if $marks($either($either(a, b), $either(c, d))) != 0 {
                            break;
                        }
                        start += 4 * $width;
                    }
                }
                let ((blocks, _), (shifted, _)) = (
                    rest.get(start - $width..).unwrap_or_default().as_chunks::<$width>(),
                    shifted.get(start - $width..).unwrap_or_default().as_chunks::<$width>(),
                );
                for (block, shifted) in blocks.iter().zip(shifted) {
                    let marks = $marks($stops::<C>($load(block), $load(shifted)));
                    if marks != 0 {
                        return start + marks.trailing_zeros() as usize / $bits;
                    }
                    start += $width;
                }
            }
            // The last block overlaps the one before, in which no run ends.
            let Some(block) = text.last_chunk::<$width>() else {
                return text.len();
            };
            let shifted = if const { C::PAIRS.is_empty() } {
                block
            } else {
                match text.split_last().and_then(|(_, before)| before.last_chunk::<$width>()) {
                    Some(shifted) => shifted,
                    None => return text.len(),
                }
            };
            let marks = $marks($stops::<C>($load(block), $load(shifted)));
            if marks == 0 {
                text.len()
            } else {
                text.len() - $width + marks.trailing_zeros() as usize / $bits
            }
        }

        /// Whether no run ends in a text of at least a block.
        #[inline]
        #[target_feature(enable = $features)]
        fn is_run<C: crate::kernel::byte_class::ByteClass>(text: &[u8]) -> bool {
            let end = text.len();
            if end <= 2 * $width {
                return is_run_in_two_blocks::<C>(text);
            }
            // Four blocks that overlap are all of a text up to four times their width.
            if end <= 4 * $width {
                return are_clear::<C>(text, [0, $width, end - 2 * $width, end - $width]);
            }
            if is_plain_ascii::<C>(text) {
                return true;
            }
            // The first block has nothing before it, so the first four stand alone.
            if !are_clear::<C>(text, [0, $width, 2 * $width, 3 * $width]) {
                return false;
            }
            let start = 4 * $width;
            let ((fours, rest), shifted) = (
                text.get(start..).unwrap_or_default().as_chunks::<{ 4 * $width }>(),
                text.get(start - 1..).unwrap_or_default(),
            );
            for (four, shifted) in fours.iter().zip(shifted.as_chunks::<{ 4 * $width }>().0) {
                let ([a, b, c, d], [e, f, g, h]) = (four.as_chunks::<$width>().0, shifted.as_chunks::<$width>().0) else {
                    return false;
                };
                let (a, b) = ($stops::<C>($load(a), $load(e)), $stops::<C>($load(b), $load(f)));
                let (c, d) = ($stops::<C>($load(c), $load(g)), $stops::<C>($load(d), $load(h)));
                if $marks($either($either(a, b), $either(c, d))) != 0 {
                    return false;
                }
            }
            // The last four blocks overlap the ones before.
            rest.is_empty() || are_clear::<C>(text, [end - 4 * $width, end - 3 * $width, end - 2 * $width, end - $width])
        }

        /// Whether a text of at least four blocks is ASCII from one character on, all of which is in the class. `false` says
        /// nothing about another class or a class with pairs.
        #[inline]
        #[target_feature(enable = $features)]
        fn is_plain_ascii<C: crate::kernel::byte_class::ByteClass>(text: &[u8]) -> bool {
            let (Some(first), true) = (const { crate::kernel::blocks::first_of_the_rest_of_ascii::<C>() }, C::PAIRS.is_empty()) else {
                return false;
            };
            let (fours, rest) = text.as_chunks::<{ 4 * $width }>();
            // The last four blocks overlap the ones before.
            let last = if rest.is_empty() { None } else { text.last_chunk::<{ 4 * $width }>() };
            for four in fours.iter().chain(last) {
                let [a, b, c, d] = four.as_chunks::<$width>().0 else {
                    return false;
                };
                if !$are_ascii_from(first, [$load(a), $load(b), $load(c), $load(d)]) {
                    return false;
                }
            }
            true
        }

        /// The same for a text of at most two blocks, which are all of it where they overlap.
        #[inline]
        #[target_feature(enable = $features)]
        fn is_run_in_two_blocks<C: crate::kernel::byte_class::ByteClass>(text: &[u8]) -> bool {
            $marks($either(stops_at::<C>(text, 0), stops_at::<C>(text, text.len() - $width))) == 0
        }

        /// Whether no run ends in the four blocks at these places.
        #[inline]
        #[target_feature(enable = $features)]
        fn are_clear<C: crate::kernel::byte_class::ByteClass>(text: &[u8], [a, b, c, d]: [usize; 4]) -> bool {
            let first = $either(stops_at::<C>(text, a), stops_at::<C>(text, b));
            let last = $either(stops_at::<C>(text, c), stops_at::<C>(text, d));
            $marks($either(first, last)) == 0
        }

        /// The stops of the block at this place.
        #[inline]
        #[target_feature(enable = $features)]
        fn stops_at<C: crate::kernel::byte_class::ByteClass>(text: &[u8], place: usize) -> Vector {
            let block = $load(block_at(text, place));
            if place == 0 {
                $stops_at_start::<C>(block)
            } else if const { C::PAIRS.is_empty() } {
                $stops::<C>(block, block)
            } else {
                $stops::<C>(block, $load(block_at(text, place - 1)))
            }
        }

        /// The block at this place. Where it would end behind the text it is one of zeros, each of which ends a run.
        #[inline]
        fn block_at(text: &[u8], place: usize) -> &[u8; $width] {
            text.get(place..).and_then(<[u8]>::first_chunk).unwrap_or(&[0; $width])
        }
    };
}

pub(super) use run_in_blocks;
