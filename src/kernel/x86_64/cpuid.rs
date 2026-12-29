//! What the CPU says about itself.
//!
//! The standard library has a macro for this, but the crate has to work without it. The names of the bits are those of
//! "CPUID - CPU Identification" in volume 2 of the "Intel 64 and IA-32 Architectures Software Developer's Manual". AMD has
//! LZCNT under the name ABM at the same bit.

use core::arch::x86_64::{__cpuid_count, _xgetbv, CpuidResult};

/// The instructions that the levels ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cpu {
    /// SSSE3.
    pub(super) ssse3: bool,
    /// SSSE3, AVX2, POPCNT, LZCNT, BMI1 and BMI2, and an operating system that keeps the registers of AVX.
    pub(super) avx2: bool,
}

impl Cpu {
    /// What every CPU has that the build is for.
    pub(super) const OF_BUILD: Cpu = Cpu {
        ssse3: cfg!(target_feature = "ssse3"),
        avx2: cfg!(all(
            target_feature = "avx2",
            target_feature = "bmi1",
            target_feature = "bmi2",
            target_feature = "lzcnt",
            target_feature = "popcnt"
        )),
    };

    /// Asks the CPU at hand.
    #[expect(unsafe_code, reason = "there is no safe way to ask the operating system")]
    pub(super) fn ask() -> Cpu {
        // An enclave of SGX must not use the instruction, and Miri does not know it.
        if cfg!(any(target_env = "sgx", miri)) {
            return Cpu::OF_BUILD;
        }
        let (basic, extended, amd) = (leaf(1).ecx, leaf(7).ebx, leaf(0x8000_0001).ecx);
        let ssse3 = has(basic, &[9]);
        // POPCNT, OSXSAVE and AVX, then BMI1, AVX2 and BMI2, then LZCNT.
        let instructions = has(basic, &[23, 27, 28]) && has(extended, &[3, 5, 8]) && has(amd, &[5]);
        Cpu {
            ssse3,
            // SAFETY: the instructions have OSXSAVE among them.
            avx2: ssse3 && instructions && unsafe { keeps_the_registers_of_avx() },
        }
    }
}

/// Whether all of these bits are set in `register`.
fn has(register: u32, bits: &[u32]) -> bool {
    bits.iter().all(|bit| register >> bit & 1 == 1)
}

/// The registers for a leaf and its subleaf 0. They are zero where the CPU does not have the leaf, for which some CPUs give
/// those of another one.
fn leaf(number: u32) -> CpuidResult {
    // The first leaf of the basic ones names the last of them, and so does the first of the extended ones.
    if __cpuid_count(number & 0x8000_0000, 0).eax < number {
        return CpuidResult {
            eax: 0,
            ebx: 0,
            ecx: 0,
            edx: 0,
        };
    }
    __cpuid_count(number, 0)
}

/// Whether the operating system keeps the registers of AVX when it switches between threads.
///
/// # Safety
///
/// CPUID has to report OSXSAVE, or the instruction does not exist.
#[expect(unsafe_code, reason = "there is no safe way to ask")]
unsafe fn keeps_the_registers_of_avx() -> bool {
    // SAFETY: with OSXSAVE the CPU has XGETBV and the operating system allows it.
    let kept = unsafe { _xgetbv(0) };
    // The registers of SSE, and the upper halves of those of AVX.
    kept & 0b110 == 0b110
}

#[cfg(test)]
mod tests {
    use crate::kernel::x86_64::cpuid::{Cpu, has};
    use std::is_x86_feature_detected;

    #[test]
    fn the_cpu_says_what_the_standard_library_says() {
        let expected = Cpu {
            ssse3: is_x86_feature_detected!("ssse3"),
            avx2: is_x86_feature_detected!("avx2")
                && is_x86_feature_detected!("bmi1")
                && is_x86_feature_detected!("bmi2")
                && is_x86_feature_detected!("lzcnt")
                && is_x86_feature_detected!("popcnt"),
        };
        assert_eq!(Cpu::ask(), expected);
    }

    #[test]
    fn every_bit_that_is_asked_for_has_to_be_set() {
        assert!(has(0b1010, &[1, 3]));
        assert!(!has(0b1010, &[1, 2]));
        assert!(!has(0, &[0]));
        assert!(has(1 << 31, &[31]));
    }
}
