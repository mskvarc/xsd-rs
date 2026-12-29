//! The identifiers of the rules, for tests whose data names a rule.

/// The list, with headings that start with `#`.
const IDENTIFIERS: &str = include_str!("identifiers.txt");

/// Whether the crate has a rule with this identifier, such as `DEC-7`.
pub(crate) fn is_rule(identifier: &str) -> bool {
    !identifier.is_empty() && IDENTIFIERS.lines().any(|line| line == identifier)
}
