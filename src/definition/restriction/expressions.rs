//! The patterns and the assertions of a restriction.

#[cfg(feature = "assertions")]
use crate::{definition::Assertion, facet::assertions::Assertions};
use crate::{
    definition::{DefinitionError, Limits, Restriction},
    facet::Pattern,
    regular_expression::dialect::UnknownBlocks,
};
use alloc::{string::String, vec::Vec};
#[cfg(feature = "assertions")]
use core::mem;

/// The regular expressions and the XPath tests that a step gives, and how much work they may cause.
#[derive(Clone, Debug)]
pub(super) struct Expressions {
    /// The patterns, which are alternatives.
    patterns: Vec<String>,
    /// What a block with an unknown name in a pattern stands for.
    unknown_blocks: UnknownBlocks,
    /// The assertions.
    #[cfg(feature = "assertions")]
    assertions: Vec<Assertion>,
    /// How much work each of them may cause.
    limits: Limits,
}

impl Expressions {
    /// Those of a step that gives none.
    pub(super) fn new() -> Expressions {
        Expressions {
            patterns: Vec::new(),
            unknown_blocks: UnknownBlocks::MatchEverything,
            #[cfg(feature = "assertions")]
            assertions: Vec::new(),
            limits: Limits::new(),
        }
    }

    /// The patterns of this step as one, or `None` when it has none.
    pub(super) fn pattern(&self) -> Result<Option<Pattern>, DefinitionError> {
        if self.patterns.is_empty() {
            return Ok(None);
        }
        let pattern = Pattern::new(&self.patterns, self.unknown_blocks, self.limits.pattern_size);
        pattern.map(Some).map_err(|refusal| DefinitionError::of_patterns(refusal, self.patterns.len()))
    }

    /// The assertions of this step with their tests, whose static errors are those of the definition (XSD 1.1 Part 1 section
    /// 3.13.6.2).
    #[cfg(feature = "assertions")]
    pub(super) fn assertions(&mut self) -> Result<Assertions, DefinitionError> {
        let given = mem::take(&mut self.assertions);
        let count = given.len();
        let mut checked = Assertions::default();
        for (index, assertion) in given.into_iter().enumerate() {
            let expression = assertion.expression(&self.limits);
            let expression = expression.map_err(|refusal| DefinitionError::of_assertion(refusal, index, count))?;
            checked.add(assertion, expression, self.limits.clone());
        }
        Ok(checked)
    }
}

/// The methods for the two facets that hold an expression.
impl Restriction<'_> {
    /// Adds a regular expression that the whole literal has to match, in the language of XSD 1.1 Part 2 appendix G.
    ///
    /// The expression needs no anchors. `^` and `$` stand for themselves, so `^[0-9]{4}$` refuses `2025`.
    /// [`Pattern`](crate::facet::Pattern) says what a character and a class of characters are.
    ///
    /// The function `fn:matches` of XPath, and with it `sh:pattern` of SHACL, looks for a match anywhere in the text, and has
    /// anchors and flags. For such an expression use an [`assertion`](Restriction::assertion) with `matches($value, '...')`.
    ///
    /// Several patterns of one step are alternatives, as several `pattern` elements of a schema document are. To ask
    /// for two patterns at once, restrict the result again.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let code = Datatype::Token
    ///     .restrict()
    ///     .pattern("[A-Z]{3}")
    ///     .pattern("[0-9]{3}")
    ///     .build()?;
    /// assert!(code.validate("EUR").is_ok());
    /// assert!(code.validate("978").is_ok());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn pattern(mut self, expression: &str) -> Self {
        self.expressions.patterns.push(String::from(expression));
        self
    }

    /// Adds an XPath 2.0 test on `$value`, given as a text or as an [`Assertion`] with namespaces.
    ///
    /// The tests come behind all other facets. One that is false refuses the value, even where another one needs more than
    /// the [`limits`](Restriction::limits) allow. Without a false one, a test that nobody can decide makes the answer
    /// [`Unsupported`](crate::error::ErrorKind::Unsupported), or [`NeedsContext`](crate::error::ErrorKind::NeedsContext) when
    /// it asks for the current time and no clock tells it.
    ///
    /// The message of the error quotes the test that refused, and [`Error::facet_index`](crate::Error::facet_index) gives its number.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let pairs = SimpleType::list_of(Datatype::Integer)?
    ///     .restrict()
    ///     .assertion("count($value) mod 2 = 0")
    ///     .build()?;
    /// assert!(pairs.validate("1 2 3 4").is_ok());
    /// assert!(pairs.validate("1 2 3").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    #[cfg(feature = "assertions")]
    pub fn assertion(mut self, test: impl Into<Assertion>) -> Self {
        self.expressions.assertions.push(test.into());
        self
    }

    /// Makes `\p{IsX}` and `\P{IsX}` stand for no character when the block `X` is unknown.
    ///
    /// Without this they stand for every character, as the Recommendation has it, and
    /// [`Pattern::unknown_blocks`](crate::facet::Pattern::unknown_blocks) names them.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let strict = Datatype::String
    ///     .restrict()
    ///     .pattern(r"\p{IsGrek}+")
    ///     .unknown_blocks_match_nothing()
    ///     .build()?;
    /// assert!(strict.validate("\u{3b1}").is_err());
    /// # Ok::<(), xsd_rs::definition::DefinitionError>(())
    /// ```
    pub fn unknown_blocks_match_nothing(mut self) -> Self {
        self.expressions.unknown_blocks = UnknownBlocks::MatchNothing;
        self
    }

    /// Sets how much work the patterns and the assertions of this step may cause.
    pub fn limits(mut self, limits: Limits) -> Self {
        self.expressions.limits = limits;
        self
    }
}
