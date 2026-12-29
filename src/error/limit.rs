//! The limits of the crate.

/// A limit that a literal, a value or a definition exceeds.
///
/// XSD 1.1 Part 2 section 5.4 has a minimum for each limit on a value, and the crate is at or above it. A literal beyond
/// a limit can still be valid, so the crate reports
/// [`ErrorKind::Unsupported`](crate::error::ErrorKind::Unsupported) and never changes the value.
///
/// ```
/// use xsd_rs::{Datatype, error::Limit};
///
/// let literal = "2147483648-01-01";
/// assert!(Datatype::Date.validate(literal).is_ok());
///
/// let error = Datatype::Date.parse(literal).unwrap_err();
/// assert_eq!(error.limit(), Some(Limit::Year));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Limit {
    /// The year of a date or time literal and that of its value fit an `i32`. A later version can hold more years, for which
    /// the types already give and take an `i64`.
    Year,
    /// A second of a date or time value has at most nine fraction digits, trailing zeros aside. This limit stays, because
    /// a fraction is given in nanoseconds.
    SecondFraction,
    /// The months of a duration are at most `u64::MAX`, either way.
    DurationMonths,
    /// The seconds of a duration, written without the point, are at most 2^128 − 1, with at most 38 fraction digits.
    DurationSeconds,
    /// A conversion from a number with an exponent writes at most 131,072 zeros that the number does not hold.
    Exponent,
    /// The compiled form of a pattern has a largest size, which the `Limits` of its definition set.
    PatternSize,
    /// A regular expression nests at most 24 levels deep. Each pair of parentheses and each subtraction in a character class
    /// is a level. A regular expression in an assertion nests at most 12 levels deep when it is compiled while the test
    /// runs. One that a string literal gives is compiled before that, unless the literals of the test are too large together
    /// for the pattern size of the `Limits`.
    ///
    /// Base types, item types and member types nest at most 256 levels deep.
    ///
    /// The test of an assertion nests at most 64 levels deep. The lists and unions around the assertion and in its base type
    /// count as well, because they are on the stack together with the test.
    ///
    /// A later version can allow more levels, but never fewer.
    Nesting,
    /// The test of an assertion has at most as many bytes as the `Limits` of its definition say. By default it can have any
    /// number of them.
    AssertionTestLength,
    /// The evaluation of an assertion has a budget, which the `Limits` of its definition set.
    AssertionBudget,
    /// An operand of an exact calculation in an assertion has at most as many digits as the `Limits` of its definition say.
    /// The two ends of a range such as `1 to 9` fit 128 bits, unless they are equal, and no setting changes that.
    AssertionDigits,
    /// A union has at most 4,096 member types. A union among them counts with all of its own, each time it stands there. A
    /// later version can allow more, and never fewer.
    UnionMembers,
    /// One derivation step enumerates at most 1,000,000 values. A later version can allow more, and never fewer.
    EnumeratedValues,
}

impl Limit {
    /// What a message says after "because".
    pub(crate) fn clause(self) -> &'static str {
        match self {
            Limit::Year => "the year does not fit 32 bits",
            Limit::SecondFraction => "the second has more than nine fraction digits",
            Limit::DurationMonths => "the number of months does not fit 64 bits",
            Limit::DurationSeconds => "the digits of the seconds do not fit 128 bits, or more than 38 of them follow the point",
            Limit::Exponent => "the number without its exponent has more than 131,072 additional zeros",
            Limit::PatternSize => "the pattern is too large",
            Limit::Nesting => {
                "the nesting is deeper than the crate allows, at most 24 levels in a regular expression, 64 in an assertion and 256 in definitions"
            }
            Limit::AssertionTestLength => "the test of an assertion is too long",
            Limit::AssertionBudget => "an assertion has used up its budget",
            Limit::AssertionDigits => "a number in an assertion has too many digits for a calculation or a range",
            Limit::UnionMembers => "a union has more than 4,096 member types, where a union among them counts with all of its own",
            Limit::EnumeratedValues => "an enumeration has more than 1,000,000 values",
        }
    }
}
