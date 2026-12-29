//! The `pattern` facet.

#[cfg(feature = "patterns")]
use crate::{
    error::cause::{Cause, Index},
    facet::FacetKind,
    regular_expression::{RegularExpression, dialect::UnknownBlocks, fault::Refusal},
};
#[cfg(feature = "patterns")]
use alloc::vec::Vec;
use alloc::{string::String, sync::Arc};
use core::fmt;

/// One regular expression of the `pattern` facet, in the language of XSD 1.1 Part 2 appendix G.
///
/// It matches a whole literal, so it needs no anchors, and `^` and `$` stand for themselves. A character is one of Unicode,
/// also above U+FFFF. The blocks in `\p{Is...}` are those of Unicode 16.0.0, and the names `Greek`, `CombiningMarksforSymbols`
/// and `PrivateUse`, which older versions gave to blocks, are known too. The general categories in `\p{...}` are those of
/// Unicode 16.0.0 or of a later version, because their tables come with the crate that matches the expression.
///
/// ```
/// # #[cfg(feature = "patterns")] {
/// use xsd_rs::Datatype;
///
/// let postcode = Datatype::Token.restrict().pattern("[0-9]{5}").build()?;
/// let patterns = postcode.facets().patterns();
/// assert_eq!(
///     patterns
///         .iter()
///         .map(|pattern| pattern.as_str())
///         .collect::<Vec<_>>(),
///     ["[0-9]{5}"]
/// );
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone)]
pub struct Pattern {
    /// Where the expression comes from.
    source: Source,
}

/// Where a pattern comes from.
#[derive(Clone)]
enum Source {
    /// The definition of a built-in datatype. The scanner of its literals holds them to the expression, so nothing compiles
    /// it.
    BuiltIn(&'static str),
    /// A restriction. Every definition below it shares the expression.
    #[cfg(feature = "patterns")]
    Restriction(Arc<Compiled>),
}

/// The regular expression of a restriction, ready to match.
#[cfg(feature = "patterns")]
struct Compiled {
    /// The expression as written.
    expression: String,
    /// The names of blocks in it that the crate does not know.
    unknown_blocks: Vec<String>,
    /// Its compiled form.
    regular_expression: RegularExpression,
}

#[cfg(feature = "patterns")]
impl Pattern {
    /// Compiles the patterns of one derivation step, which are alternatives. The compiled form takes at most `size` bytes.
    pub(crate) fn new(alternatives: &[String], unknown_blocks: UnknownBlocks, size: u64) -> Result<Pattern, Refusal> {
        let (regular_expression, unknown_blocks) = RegularExpression::new(alternatives.iter().map(String::as_str), unknown_blocks, size)?;
        let compiled = Compiled {
            expression: alternatives.join("|"),
            unknown_blocks,
            regular_expression,
        };
        Ok(Pattern {
            source: Source::Restriction(Arc::new(compiled)),
        })
    }

    /// Whether the literal is pattern-valid, which is that the expression matches the whole of it (XSD 1.1 Part 2 section
    /// 4.3.4.4). It is one of the base type of the step, so the scanner of a built-in datatype has already accepted it.
    fn accepts(&self, literal: &str) -> bool {
        match &self.source {
            Source::BuiltIn(_) => true,
            Source::Restriction(compiled) => compiled.regular_expression.matches(literal),
        }
    }
}

impl Pattern {
    /// The pattern in the definition of a built-in datatype.
    pub(super) const fn built_in(expression: &'static str) -> Pattern {
        Pattern {
            source: Source::BuiltIn(expression),
        }
    }

    /// The expression as written. Several patterns of one derivation step are one expression with a `|` between them.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match &self.source {
            Source::BuiltIn(expression) => expression,
            #[cfg(feature = "patterns")]
            Source::Restriction(compiled) => &compiled.expression,
        }
    }

    /// The names of blocks in the expression that this version of the crate does not know, each once and without the
    /// `Is`, in alphabetical order.
    ///
    /// A misspelled name is not an error by the Recommendation. `\p{IsX}` with an unknown `X` stands for every
    /// character, so a caller who wants to warn asks here.
    ///
    /// ```
    /// # #[cfg(feature = "patterns")] {
    /// use xsd_rs::Datatype;
    ///
    /// let greek = Datatype::String
    ///     .restrict()
    ///     .pattern(r"\p{IsGreek}\p{IsGrek}")
    ///     .build()?;
    /// for pattern in greek.facets().patterns() {
    ///     assert_eq!(pattern.unknown_blocks(), ["Grek"]);
    /// }
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn unknown_blocks(&self) -> &[String] {
        match &self.source {
            Source::BuiltIn(_) => &[],
            #[cfg(feature = "patterns")]
            Source::Restriction(compiled) => &compiled.unknown_blocks,
        }
    }
}

/// The patterns of a datatype, one for each derivation step that has one.
#[derive(Clone)]
pub(super) enum Patterns {
    /// Those of a built-in datatype.
    BuiltIn(&'static [Pattern]),
    /// Those of a definition, which shares them with the definitions below it that add none.
    Shared(Arc<[Pattern]>),
}

impl Patterns {
    /// The patterns, those of the base types first.
    pub(super) fn as_slice(&self) -> &[Pattern] {
        match self {
            Patterns::BuiltIn(patterns) => patterns,
            Patterns::Shared(patterns) => patterns,
        }
    }

    /// Checks a literal against each of them. The error has the first one that refuses it.
    #[cfg(feature = "patterns")]
    pub(super) fn check(&self, literal: &str) -> Result<(), Cause> {
        match self.as_slice().iter().position(|pattern| !pattern.accepts(literal)) {
            Some(index) => Err(Cause::Facet(FacetKind::Pattern, Index::new(index))),
            None => Ok(()),
        }
    }
}

/// Shows the expression and the unknown blocks, and not the compiled form.
impl fmt::Debug for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pattern")
            .field("expression", &self.as_str())
            .field("unknown_blocks", &self.unknown_blocks())
            .finish_non_exhaustive()
    }
}

/// Writes the expression.
impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

#[cfg(all(test, feature = "patterns"))]
mod tests {
    use crate::{
        facet::Pattern,
        regular_expression::{
            dialect::UnknownBlocks,
            fault::{Fault, Refusal, SyntaxRule},
        },
    };
    use alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    };

    /// The pattern of a step that gives these expressions.
    fn pattern(alternatives: &[&str]) -> Result<Pattern, Refusal> {
        let alternatives = alternatives.iter().copied().map(String::from).collect::<Vec<_>>();
        Pattern::new(&alternatives, UnknownBlocks::MatchEverything, 1 << 20)
    }

    #[test]
    fn the_patterns_of_a_step_are_alternatives() {
        let code = pattern(&["[A-Z]{3}", "[0-9]{3}|x"]).unwrap();
        for (literal, expected) in [("EUR", true), ("978", true), ("x", true), ("EU", false), ("EUR978", false)] {
            assert_eq!(code.accepts(literal), expected, "{literal}");
        }
        assert_eq!((code.as_str(), code.to_string().as_str()), ("[A-Z]{3}|[0-9]{3}|x", "[A-Z]{3}|[0-9]{3}|x"));
    }

    #[test]
    fn each_pattern_is_an_expression_of_its_own() {
        // Joined by a `|` the two would be one group.
        let fault = Fault {
            position: 2,
            rule: SyntaxRule::Character(')'),
        };
        assert_eq!(pattern(&["(a", "b)"]).unwrap_err(), Refusal::Fault { branch: 0, fault });
        // The place is the one in the second pattern.
        let fault = Fault {
            position: 1,
            rule: SyntaxRule::Parenthesis,
        };
        assert_eq!(pattern(&["abc", "b)"]).unwrap_err(), Refusal::Fault { branch: 1, fault });
    }

    #[test]
    fn debug_shows_the_expression_and_not_its_compiled_form() {
        let pattern = pattern(&[r"é\p{IsB}"]).unwrap();
        let shown = format!("{pattern:?}");
        assert_eq!(shown, r#"Pattern { expression: "é\\p{IsB}", unknown_blocks: ["B"], .. }"#);
    }

    #[test]
    fn unknown_blocks_are_named_once_and_in_order() {
        let pattern = pattern(&[r"\p{IsB}\p{IsGreek}\P{IsA-1}", r"[\p{IsB}]"]).unwrap();
        assert_eq!(pattern.unknown_blocks(), ["A-1", "B"]);
    }
}
