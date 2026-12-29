//! The kernels, which look at many bytes of a text at once.
//!
//! A kernel takes bytes and says something about them that holds on every CPU, such as how many of them belong to a class
//! of characters, or which number or date stands in the usual form of one. It knows no datatype, no error and no name of the
//! crate outside this module, and it refuses no literal. Where it does not know the answer it says so, and the scanner
//! decides. The place of a fault comes from the scanner, and that of a duration also from a kernel that is the same on
//! every CPU. So no error and no place depends on the CPU.
//!
//! The file of a family below this module has what the kernel promises, and the function that the crate calls. The same
//! name stands in the module of each target. `portable` is the plain form that the others are compared with, and every
//! target without vectors runs it. `neon` runs on 64-bit Arm, whose CPUs all have it, and `x86_64` has several levels.
//!
//! This is the only file that names a target. `--cfg xsd_level="portable"` takes the vectors away from every target, and
//! `x86_64` has the other values. Miri runs the kernels of x86-64 and the portable ones on 64-bit Arm.
//!
//! No kernel reads a byte outside its text. A text of up to 16 bytes is copied into a block with zeros behind it, and the
//! last block of a longer one overlaps the block before.

/// Expands to the items of the first block whose condition the build meets.
///
/// It has the syntax and the name of the `cfg-if` crate, because `rustfmt` follows a module that is declared inside a
/// macro only if the macro has this name.
macro_rules! cfg_if {
    (if #[cfg($first:meta)] { $($one:item)* } else if #[cfg($second:meta)] { $($two:item)* } else { $($three:item)* }) => {
        $(#[cfg($first)] $one)*
        $(#[cfg(all(not($first), $second))] $two)*
        $(#[cfg(not(any($first, $second)))] $three)*
    };
}

mod ascii;
pub(crate) mod base64;
pub(crate) mod byte_class;
pub(crate) mod byte_count;
pub(crate) mod class_marks;
pub(crate) mod class_run;
pub(crate) mod date_time;
mod date_time_text;
pub(crate) mod digits;
pub(crate) mod duration;
mod duration_text;
pub(crate) mod form;
pub(crate) mod hex;
pub(crate) mod long_text;
pub(crate) mod number;
pub(crate) mod number_form;
pub(crate) mod padding;
pub(crate) mod scientific_text;
pub(crate) mod short_key;
pub(crate) mod short_text;
pub(crate) mod two_digits;
pub(crate) mod word_text;

cfg_if! {
    if #[cfg(all(target_arch = "aarch64", target_feature = "neon", target_endian = "little", not(miri), not(xsd_level = "portable")))] {
        mod blocks;
        mod comparisons;
        mod halves;
        mod neon;
        #[cfg(test)]
        mod one_level;
        mod parts;
        #[cfg(test)]
        mod portable;
        use crate::kernel::neon as target;
        #[cfg(test)]
        use crate::kernel::one_level::at_every_level;
    } else if #[cfg(all(target_arch = "x86_64", target_feature = "sse2", not(xsd_level = "portable")))] {
        mod blocks;
        mod comparisons;
        mod halves;
        mod parts;
        #[cfg(test)]
        mod portable;
        mod x86_64;
        use crate::kernel::x86_64 as target;
        #[cfg(test)]
        use crate::kernel::x86_64::at_every_level;
    } else {
        #[cfg(test)]
        mod one_level;
        mod portable;
        use crate::kernel::portable as target;
        #[cfg(test)]
        use crate::kernel::one_level::at_every_level;
    }
}

#[cfg(test)]
mod tests;
