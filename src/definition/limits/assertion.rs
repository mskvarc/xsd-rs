//! How much work an assertion may cause.

use crate::definition::Limits;

/// How much work each assertion of one definition may cause.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AssertionLimits {
    /// The bytes that the test may have.
    pub(crate) test_length: u64,
    /// The steps of one evaluation.
    pub(crate) steps: u64,
    /// The items that one evaluation puts into sequences.
    pub(crate) items: u64,
    /// The bytes of text that one evaluation builds.
    pub(crate) built_text: u64,
    /// The steps of the regular expressions with a back-reference in one evaluation.
    pub(crate) backtracking_steps: u64,
    /// The digits of an operand of an exact calculation.
    pub(crate) digits: u64,
}

impl AssertionLimits {
    /// The limits of a restriction for which the caller sets none.
    pub(super) const DEFAULT: AssertionLimits = AssertionLimits {
        test_length: u64::MAX,
        steps: 1_000_000,
        items: 1_000_000,
        built_text: 16 << 20,
        backtracking_steps: 1_000_000,
        digits: 4_096,
    };
}

/// The settings for the assertions alone.
impl Limits {
    /// The bytes that the test of one assertion may have. By default a test can have any length.
    ///
    /// `build` looks at the length before it reads the test, so a longer one takes no memory and no time. The namespaces and the
    /// base URI of the [`Assertion`](crate::definition::Assertion) do not count.
    ///
    /// ```
    /// use xsd_rs::{Datatype, definition::Limits, error::Limit};
    ///
    /// let definition = |test: &str| {
    ///     Datatype::Integer
    ///         .restrict()
    ///         .assertion(test)
    ///         .limits(Limits::new().assertion_test_length(16))
    ///         .build()
    /// };
    /// assert!(definition("$value mod 2 = 0").is_ok());
    ///
    /// let error = definition("$value mod 10 = 0").unwrap_err();
    /// assert_eq!(error.limit(), Some(Limit::AssertionTestLength));
    /// assert!(!error.is_violation());
    /// ```
    pub const fn assertion_test_length(self, bytes: u64) -> Limits {
        let assertions = AssertionLimits {
            test_length: bytes,
            ..self.assertions
        };
        Limits { assertions, ..self }
    }

    /// The steps that the evaluation of one assertion may take. The default is 1,000,000, which take about 15 milliseconds.
    ///
    /// Each part of the test that is evaluated takes one, and so does each item that is visited and each 64 bytes of text
    /// that are read. Searching a text for a regular expression takes one more for each 4 KiB that its compiled form may take.
    ///
    /// Such a step can take longer than others, because it compares 64 bytes with 4 KiB of the compiled form in the worst
    /// case. So a hostile regular expression such as `(a?){20000}c` keeps an assertion busy for up to about 30 seconds with
    /// the default. A caller who does not control the assertions sets a smaller limit.
    pub const fn assertion_steps(self, steps: u64) -> Limits {
        let assertions = AssertionLimits { steps, ..self.assertions };
        Limits { assertions, ..self }
    }

    /// The items that the evaluation of one assertion may put into sequences. The default is 1,000,000.
    ///
    /// A range such as `1 to 1000` puts none anywhere as long as its items are only counted, compared or visited. An item
    /// takes 80 bytes and a sequence doubles its room when it is full, so the default allows an assertion to hold about 130
    /// MB for a moment. What `fn:distinct-values` remembers of a value counts as an item too, and up to three of them among
    /// numbers of several types.
    pub const fn assertion_items(self, items: u64) -> Limits {
        let assertions = AssertionLimits { items, ..self.assertions };
        Limits { assertions, ..self }
    }

    /// The bytes of text that the evaluation of one assertion may build. The default is 16 MiB.
    ///
    /// A number that is copied counts with its digits. The text of the test does not count here, and
    /// [`assertion_test_length`](Limits::assertion_test_length) bounds it.
    pub const fn assertion_built_text(self, bytes: u64) -> Limits {
        let assertions = AssertionLimits {
            built_text: bytes,
            ..self.assertions
        };
        Limits { assertions, ..self }
    }

    /// The steps that a regular expression with a back-reference may take in one assertion. The default is 1,000,000.
    ///
    /// Such an expression is matched by trying one way after the other. Each part of it that is tried takes a step, and so
    /// does each round of a repetition and each character that is looked at. The time for a step depends neither on the
    /// text nor on the expression, so the default ends within a fraction of a second. The ways that are left to try take up
    /// to about 50 MB with it, and ten times as many steps can take ten times as much.
    ///
    /// The default has room for one search with `(\p{L})\1` in 200 KB of ordinary text, or with `(\w+)\s+\1` in 80 KB. An
    /// expression such as `(a*)*\1b` can use up any number of steps for a short text. Other regular expressions take none of
    /// these steps.
    pub const fn assertion_backtracking_steps(self, steps: u64) -> Limits {
        let assertions = AssertionLimits {
            backtracking_steps: steps,
            ..self.assertions
        };
        Limits { assertions, ..self }
    }

    /// The digits that an operand of an exact calculation in an assertion may have. The default is 4,096. Whatever has more
    /// exceeds [`Limit::AssertionDigits`](crate::error::Limit::AssertionDigits).
    pub const fn assertion_digits(self, digits: u64) -> Limits {
        let assertions = AssertionLimits { digits, ..self.assertions };
        Limits { assertions, ..self }
    }
}
