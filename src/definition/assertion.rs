//! An XPath test with the names it may use.

use crate::{
    Context,
    definition::Limits,
    error::Limit,
    xpath::{Expression, fault::Refusal, static_context::StaticContext},
};
use alloc::{string::String, sync::Arc, vec::Vec};

/// The variables that a test can use (XSD 1.1 Part 2 section 4.3.13.3).
const VARIABLES: [&str; 1] = ["value"];

/// An XPath 2.0 test of the facet `assertions` (XSD 1.1 Part 2 section 4.3.13).
///
/// The variable `$value` holds the value. The value passes if the test is true. The function `boolean` decides
/// for a result that is not a boolean. There is no document, so the test has no context item.
///
/// `$value` has the nearest built-in datatype of the value, so under a restriction of `xs:short` it is an `xs:short`. For
/// a list it is the sequence of the items, and for a union it has the datatype of the first member type that accepts the
/// literal.
///
/// A text converts into an assertion without namespaces, so [`Restriction::assertion`] takes `"$value mod 2 = 0"` as it
/// is. A test that names a datatype, such as `xs:date`, needs a binding for the prefix. The functions of XPath are written
/// without one, as in `count($value)`, and `fn:count($value)` needs a binding for `fn`.
///
/// ```
/// use xsd_rs::{Datatype, definition::Assertion};
///
/// let test = Assertion::new("xs:date(concat($value, '-01')) lt xs:date('2030-01-01')")
///     .namespace("xs", "http://www.w3.org/2001/XMLSchema");
/// let month = Datatype::String
///     .restrict()
///     .pattern("[0-9]{4}-[0-9]{2}")
///     .assertion(test)
///     .build()?;
/// assert!(month.validate("2025-06").is_ok());
/// assert!(month.validate("2031-06").is_err());
/// # Ok::<(), xsd_rs::definition::DefinitionError>(())
/// ```
///
/// # Errors in a test
///
/// `build` refuses a test that breaks the grammar or names something unknown. An error while the test runs makes it false.
/// A type error is one of these, so a test that does not fit the datatype is accepted and then refuses every value. The
/// message of such a refusal has the code of the error, which is `XPTY0004` for a type error. A literal that has to pass
/// shows the mistake.
///
/// A forgotten `$` is such a mistake too. In `value mod 2 = 0` the word `value` is a path to an element, and there is no
/// document. So `build` accepts the test, and it refuses every value with `XPDY0002`.
///
/// ```
/// use xsd_rs::Datatype;
///
/// // A date is not a number, so the test ends with an error for every date.
/// let even = Datatype::Date
///     .restrict()
///     .assertion("$value mod 2 = 0")
///     .build()?;
/// assert!(even.validate("2002-10-10").is_err());
///
/// let even = Datatype::Date
///     .restrict()
///     .assertion("day-from-date($value) mod 2 = 0")
///     .build()?;
/// assert!(even.validate("2002-10-10").is_ok());
/// # Ok::<(), xsd_rs::definition::DefinitionError>(())
/// ```
///
/// # Time
///
/// A test can ask for the current time, as with `current-date()`. A date or a time without an offset gets the implicit time
/// zone there, which a bound such as `minInclusive` never gives it. A [`Context`] sets both, and its methods say what holds
/// without them.
///
/// # What the standard leaves open
///
/// - Tests are written in XPath 2.0 (Second Edition), with the functions of XQuery 1.0 and XPath 2.0 Functions and
///   Operators (Second Edition). XPath 1.0 compatibility is off.
/// - A static error refuses the definition. A type error is found when the test runs, and then the test is false.
/// - The only collation is the Unicode codepoint collation. `fn:doc` finds no document, and the default collection is
///   empty.
/// - Sums, differences and products of integers and decimals are exact. A quotient with endless digits is rounded to 38
///   significant digits, or to the scale of the operands if that is larger.
/// - A test that exceeds one of its limits is [`Unsupported`](crate::error::ErrorKind::Unsupported) and doesn't count as
///   false.
///
/// [`Restriction::assertion`]: crate::definition::Restriction::assertion
#[derive(Clone, Debug)]
#[must_use]
pub struct Assertion {
    /// The parts, which every copy shares. A datatype has a copy of each assertion of its base type.
    record: Arc<Record>,
}

/// The parts of an assertion, which are an XPath Expression property record (XSD 1.1 Part 1 section 3.13.1).
#[derive(Clone, Debug)]
struct Record {
    /// The test as written.
    test: String,
    /// The prefixes, each with its namespace name.
    namespaces: Vec<(String, String)>,
    /// The namespace name of types without a prefix.
    default_namespace: Option<String>,
    /// The base URI.
    base_uri: Option<String>,
}

impl Assertion {
    /// The assertion of a test without namespaces. [`Restriction::build`](crate::definition::Restriction::build) checks
    /// the test.
    pub fn new(test: impl Into<String>) -> Assertion {
        let record = Record {
            test: test.into(),
            namespaces: Vec::new(),
            default_namespace: None,
            base_uri: None,
        };
        Assertion { record: Arc::new(record) }
    }

    /// Binds `prefix` to the namespace `name` for the names in the test.
    ///
    /// The namespaces of a context that [`restrict_in`](crate::SimpleType::restrict_in) takes do not reach a test, so each
    /// assertion gets its own. An empty prefix sets nothing, and
    /// [`default_namespace`](Assertion::default_namespace) alone sets the namespace of names without a prefix. So a caller
    /// can pass on every namespace that is in scope in a schema document.
    pub fn namespace(mut self, prefix: &str, name: impl AsRef<str>) -> Assertion {
        if !prefix.is_empty() {
            let namespaces = &mut Arc::make_mut(&mut self.record).namespaces;
            namespaces.push((prefix.into(), name.as_ref().into()));
        }
        self
    }

    /// Sets the namespace of the names of types without a prefix, which is `xpathDefaultNamespace` in a schema document.
    ///
    /// ```
    /// use xsd_rs::{Datatype, definition::Assertion};
    ///
    /// let test = Assertion::new("$value instance of integer")
    ///     .default_namespace("http://www.w3.org/2001/XMLSchema");
    /// assert!(Datatype::Decimal.restrict().assertion(test).build().is_ok());
    /// ```
    pub fn default_namespace(mut self, name: impl AsRef<str>) -> Assertion {
        Arc::make_mut(&mut self.record).default_namespace = Some(name.as_ref().into());
        self
    }

    /// Sets the IRI against which `fn:resolve-uri` resolves a relative reference.
    ///
    /// ```
    /// use xsd_rs::{Datatype, definition::Assertion};
    ///
    /// let test = Assertion::new(
    ///     "starts-with(string(resolve-uri(string($value))), 'https://example.org/docs/')",
    /// )
    /// .base_uri("https://example.org/docs/");
    /// let local = Datatype::AnyUri.restrict().assertion(test).build()?;
    /// assert!(local.validate("intro.html").is_ok());
    /// assert!(local.validate("../secret.html").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn base_uri(mut self, uri: impl AsRef<str>) -> Assertion {
        Arc::make_mut(&mut self.record).base_uri = Some(uri.as_ref().into());
        self
    }

    /// The test as written.
    #[must_use]
    pub fn test(&self) -> &str {
        &self.record.test
    }

    /// The test with its names resolved (XSD 1.1 Part 1 section 3.13.6.2).
    pub(super) fn expression(&self, limits: &Limits) -> Result<Expression, Refusal> {
        let record = &*self.record;
        if record.test.len() as u64 > limits.assertions.test_length {
            return Err(Refusal::Limit(Limit::AssertionTestLength));
        }
        let namespaces = record.namespaces.iter();
        let context = namespaces.fold(Context::new(), |context, (prefix, name)| context.namespace(prefix, name));
        let context = match &record.default_namespace {
            Some(name) => context.default_namespace(name),
            None => context,
        };
        let context = StaticContext {
            namespaces: &context,
            variables: &VARIABLES,
            base_uri: record.base_uri.as_deref(),
            limits,
        };
        Expression::new(&record.test, context)
    }
}

/// The assertion of a test without namespaces.
impl From<&str> for Assertion {
    fn from(test: &str) -> Assertion {
        Assertion::new(test)
    }
}

/// The assertion of a test without namespaces.
impl From<String> for Assertion {
    fn from(test: String) -> Assertion {
        Assertion::new(test)
    }
}

/// The assertion of a test without namespaces, copied.
impl From<&String> for Assertion {
    fn from(test: &String) -> Assertion {
        Assertion::new(test.as_str())
    }
}
