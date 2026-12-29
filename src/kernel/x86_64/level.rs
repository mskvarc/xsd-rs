//! Which level the CPU at hand has.

use crate::kernel::x86_64::cpuid::Cpu;
use core::sync::atomic::{AtomicU8, Ordering};

/// The instructions that a kernel may use.
///
/// A level above SSE2 holds a value that only this file makes, and only where the CPU has the instructions. So a `match`
/// on a level is the proof that a kernel may run.
///
/// There is none for what came between SSSE3 and AVX2, because no kernel gains from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Level {
    /// SSE2, which every CPU of the target has.
    Sse2,
    /// Everything up to SSSE3, which brought the lookup of 16 bytes at once.
    Ssse3(Ssse3),
    /// Everything up to AVX2, and POPCNT, LZCNT, BMI1 and BMI2.
    Avx2(Avx2),
}

/// The proof that the CPU has SSSE3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Ssse3(());

/// The proof that the CPU has AVX2, POPCNT, LZCNT, BMI1 and BMI2, and that the operating system keeps the registers of AVX.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Avx2(());

/// Nobody has asked the CPU yet.
const UNKNOWN: u8 = 0;
/// The number of [`Level::Sse2`].
const SSE2: u8 = 1;
/// The number of [`Level::Ssse3`].
const SSSE3: u8 = 2;
/// The number of [`Level::Avx2`].
const AVX2: u8 = 3;

/// The highest level that the build allows. `--cfg xsd_level="..."` lowers it, so that tests and benchmarks reach the lower
/// levels.
const HIGHEST: u8 = if cfg!(xsd_level = "sse2") {
    SSE2
} else if cfg!(xsd_level = "ssse3") {
    SSSE3
} else {
    AVX2
};

/// The number of the level that every CPU has that the build is for.
const LOWEST: u8 = number_of(Cpu::OF_BUILD);

/// The number of the level, once the CPU has answered. No other memory depends on it, so `Relaxed` is enough, and threads
/// that ask at the same time store the same answer.
static ANSWER: AtomicU8 = AtomicU8::new(UNKNOWN);

/// The level of the CPU at hand.
#[inline]
pub(super) fn level() -> Level {
    #[cfg(test)]
    if let Some(level) = tests::forced() {
        return level;
    }
    if LOWEST >= HIGHEST {
        return named(HIGHEST);
    }
    match ANSWER.load(Ordering::Relaxed) {
        UNKNOWN => named(ask()),
        answer => named(answer),
    }
}

/// The level with this number, which the CPU has to have.
#[inline]
fn named(number: u8) -> Level {
    match number {
        AVX2 => Level::Avx2(Avx2(())),
        SSSE3 => Level::Ssse3(Ssse3(())),
        _ => Level::Sse2,
    }
}

/// Asks the CPU for the number of its level, and keeps the answer.
#[cold]
#[inline(never)]
fn ask() -> u8 {
    let answer = present().min(HIGHEST);
    ANSWER.store(answer, Ordering::Relaxed);
    answer
}

/// The number of the highest level that the CPU has.
fn present() -> u8 {
    number_of(Cpu::ask())
}

/// The number of the highest level that a CPU with these instructions has.
const fn number_of(cpu: Cpu) -> u8 {
    match cpu {
        Cpu { avx2: true, .. } => AVX2,
        Cpu { ssse3: true, avx2: false } => SSSE3,
        Cpu { ssse3: false, avx2: false } => SSE2,
    }
}

#[cfg(test)]
pub(in crate::kernel) use crate::kernel::x86_64::level::tests::at_every_level;

#[cfg(test)]
mod tests {
    use crate::kernel::x86_64::level::{HIGHEST, Level, SSE2, level, named, present};
    use alloc::vec::Vec;
    use core::cell::Cell;
    use std::thread_local;

    thread_local! {
        /// The level that the tests of this thread run at. `None` is the one of the CPU.
        static FORCED: Cell<Option<Level>> = const { Cell::new(None) };
    }

    /// The level that a test asks for.
    pub(super) fn forced() -> Option<Level> {
        FORCED.get()
    }

    /// Runs the test at each level that the CPU has.
    pub(in crate::kernel) fn at_every_level(mut test: impl FnMut()) {
        for number in SSE2..=present() {
            FORCED.set(Some(named(number)));
            test();
        }
        FORCED.set(None);
    }

    #[test]
    fn the_tests_reach_each_level_of_the_cpu() {
        let mut levels = Vec::new();
        at_every_level(|| levels.push(level()));
        assert_eq!(levels.len(), usize::from(present()));
        assert!(levels.is_sorted(), "{levels:?}");
    }

    #[test]
    fn a_build_that_names_a_level_runs_at_it() {
        if cfg!(any(xsd_level = "sse2", xsd_level = "ssse3", xsd_level = "avx2")) {
            assert_eq!(level(), named(HIGHEST));
            assert!(present() >= HIGHEST, "the CPU does not have the level");
        } else {
            assert_eq!(level(), named(present()));
        }
    }
}
