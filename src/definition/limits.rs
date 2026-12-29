//! How much work a pattern and an assertion may cause.

#[cfg(feature = "assertions")]
use crate::definition::limits::assertion::AssertionLimits;

#[cfg(feature = "assertions")]
mod assertion;

/// How much work the patterns and the assertions of one definition may cause.
///
/// The limits protect against definitions that a caller does not control. Whatever exceeds one is
/// [`Unsupported`](crate::error::ErrorKind::Unsupported) and never counts as a refusal of the value. The defaults suit
/// definitions that people write. A datatype that restricts another one keeps the limits of its base type for the
/// facets of the base type.
///
/// The limits for assertions hold for one evaluation, and one call can evaluate an assertion many times. That of an item
/// type is evaluated for each item of a list, and that of a member type for each literal or item that comes to it. So a list
/// of 100,000 items can use 100,000 times what these limits allow. `$value mod 2 = 0` takes about 0.15 microseconds, and
/// such a list 15 milliseconds. A test that uses all of its 1,000,000 steps takes as long as that for each item, and the list
/// takes more than twenty minutes. A caller who does not control the definitions sets smaller limits, or refuses long
/// literals before the check.
///
/// One call can evaluate an assertion of the list itself a few times. For a value of a union it can evaluate the assertion of
/// the union once for each member type that has the value. When a restriction with an enumeration is built, the assertions of
/// its base type are evaluated for each enumerated value.
///
/// Two of the limits that a caller cannot set multiply. One step enumerates at most 1,000,000 values, and a union has at most
/// 4,096 member types. `build` reads each enumerated value under each member type until one accepts it, so
/// 10,000 values under 4,096 member types take about half a second, and 1,000,000 take about a minute. Member types with facets
/// of their own, such as a bound each, take about twice as long. A caller who takes definitions from the network bounds the
/// number of the values, or the product of the two numbers, before `build`.
///
/// By default the test of an assertion can have any length. While it is read, it takes up to about 170 bytes of memory for each
/// of its own, so a caller who takes definitions from the network sets [`assertion_test_length`](Limits::assertion_test_length).
///
/// The facets that a further restriction adds have limits of their own, which start at the defaults. So a program gives its
/// limits to every restriction that it builds from the network, and not to the first one alone.
///
/// ```
/// # #[cfg(feature = "assertions")] {
/// use xsd_rs::{Datatype, definition::Limits, error::Limit};
///
/// const STRICT: Limits = Limits::new().assertion_steps(1_000);
///
/// let slow = Datatype::Integer
///     .restrict()
///     .assertion("every $i in 1 to 100000 satisfies $i > 0")
///     .limits(STRICT)
///     .build()?;
/// let error = slow.validate("1").unwrap_err();
/// assert_eq!(error.limit(), Some(Limit::AssertionBudget));
///
/// // The second step has the same test, and `STRICT` holds for it too.
/// let slower = slow
///     .restrict()
///     .assertion("every $i in 1 to 100000 satisfies $i > 0")
///     .limits(STRICT)
///     .build()?;
/// assert!(slower.validate("1").is_err());
/// # }
/// # Ok::<(), xsd_rs::definition::DefinitionError>(())
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Limits {
    /// The bytes that a compiled pattern may take.
    pub(crate) pattern_size: u64,
    /// How much work each assertion may cause.
    #[cfg(feature = "assertions")]
    pub(crate) assertions: AssertionLimits,
}

impl Limits {
    /// The limits of a restriction for which the caller sets none, as the documentation of each method states them. A
    /// caller who takes definitions from the network lowers them.
    ///
    /// ```
    /// # #[cfg(feature = "assertions")] {
    /// use xsd_rs::definition::Limits;
    ///
    /// const UNTRUSTED: Limits = Limits::new()
    ///     .pattern_size(64 * 1024)
    ///     .assertion_test_length(1024)
    ///     .assertion_steps(10_000)
    ///     .assertion_items(1_000)
    ///     .assertion_built_text(64 * 1024)
    ///     .assertion_backtracking_steps(10_000)
    ///     .assertion_digits(40);
    /// # }
    /// ```
    pub const fn new() -> Limits {
        Limits {
            pattern_size: 17 << 20,
            #[cfg(feature = "assertions")]
            assertions: AssertionLimits::DEFAULT,
        }
    }

    /// The bytes that a compiled pattern may take. The default is 17 MiB. It holds for each regular expression of an
    /// assertion as well.
    ///
    /// A repetition counts as often as it can happen, and a general category takes about 50 KB each time. So the default has
    /// room for `\w{1,255}` and for `[\w.\-]{1,64}@[\w.\-]{1,255}`, and `\w{1,1000}` needs 53 MiB. A character that is written
    /// out takes less, so a choice between 20,000 words fits as well.
    ///
    /// The work to compile a pattern and the memory for it grow with this limit, whatever the pattern repeats. Compiling
    /// takes at most about seven times as much memory, and up to 320 KB more for the tables of a character class. With the
    /// default, the most that was measured for a hostile pattern is 120 MB, and an ordinary one takes far less.
    ///
    /// The time that a hostile pattern takes for each character of a literal grows with the limit as well. With the default,
    /// `(a?){170000}` takes about two milliseconds for each character, so a literal of 100 KB takes more than three minutes. A
    /// caller who does not control the patterns sets a smaller limit, or refuses long literals before the check.
    ///
    /// A short pattern has a table for short texts of ASCII beside its compiled form. The table takes at most 4 KB, and a
    /// pattern has none when that is more than an eighth of the limit.
    ///
    /// The limit bounds the compiled form alone. The crate `regex` also keeps a cache for a match, which grows to at most
    /// 2 MiB for each of its two automata by the default of that crate. A pattern keeps one such cache for each thread that matches with it at the same
    /// time, so many patterns in many threads take a multiple of that.
    ///
    /// The string literals of one test are compiled before the test runs, as long as their compiled forms fit this limit
    /// together. The first one that does not fit and every literal after it are compiled while the test runs, each within the
    /// whole limit. Such a one nests at most 12 levels deep, as [`Limit::Nesting`](crate::error::Limit::Nesting) says.
    ///
    /// ```
    /// use xsd_rs::{Datatype, definition::Limits, error::Limit};
    ///
    /// let refused = Datatype::String
    ///     .restrict()
    ///     .pattern("(a{1000}){1000}")
    ///     .limits(Limits::new().pattern_size(64 * 1024))
    ///     .build();
    /// let error = refused.unwrap_err();
    /// assert_eq!(error.limit(), Some(Limit::PatternSize));
    /// assert!(!error.is_violation());
    /// ```
    pub const fn pattern_size(mut self, bytes: u64) -> Limits {
        self.pattern_size = bytes;
        self
    }
}

/// The defaults, as [`Limits::new`] gives them.
impl Default for Limits {
    fn default() -> Limits {
        Limits::new()
    }
}
