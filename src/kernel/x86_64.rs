//! The kernels for the vectors of x86-64, at several levels.
//!
//! Every CPU of the target has SSE2, so a kernel for it runs without a question. [`Level`](level::Level) says what the CPU
//! at hand has beyond that. The question costs about as much as four blocks of 16 bytes, so a kernel asks it only for a
//! text that is long enough, and only where a higher level is faster.

pub(super) mod base64;
pub(super) mod class_marks;
pub(super) mod class_run;
mod cpuid;
pub(super) mod form;
pub(super) mod hex;
mod level;
mod load;

#[cfg(test)]
pub(super) use crate::kernel::x86_64::level::at_every_level;
