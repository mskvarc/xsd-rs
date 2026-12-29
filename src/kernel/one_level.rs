//! The levels of a target whose CPUs all have the same instructions.

/// Runs the test at each level of the target, of which there is one.
pub(super) fn at_every_level(mut test: impl FnMut()) {
    test();
}
