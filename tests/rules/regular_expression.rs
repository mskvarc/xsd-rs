//! The regular expressions of the facet `pattern`, as a definition reports what is wrong with one.

use xsd_rs::{
    Datatype,
    definition::{DefinitionError, DefinitionErrorKind, Limits},
    error::Limit,
    facet::{FacetKind, Pattern},
};

/// The error for a restriction by one pattern.
fn refusal(pattern: &str, limits: Limits) -> DefinitionError {
    let restriction = Datatype::Token.restrict().pattern(pattern).limits(limits);
    restriction.build().err().unwrap_or_else(|| panic!("{pattern:?} is accepted"))
}

#[test]
fn rx_18_a_pattern_that_is_no_regular_expression_is_an_error() {
    let cases = [
        ("[0-9]{5", 7),
        ("a{,2}", 2),
        ("a{3,2}", 5),
        ("[^]", 2),
        ("[z-a]", 3),
        ("[--z]", 3),
        ("(?:a)", 1),
        ("a*?", 2),
        (r"é\b", 3),
        (r"\p{Foo}", 3),
        ("[a", 2),
        ("a)", 1),
        ("a\0", 1),
    ];
    for (pattern, position) in cases {
        let error = refusal(pattern, Limits::new());
        assert_eq!(error.kind(), DefinitionErrorKind::Pattern, "{pattern:?}");
        assert_eq!((error.position(), error.facet()), (Some(position), Some(FacetKind::Pattern)), "{pattern:?}");
        assert!(error.is_violation(), "{pattern:?}");
    }
    let message = refusal("[0-9]{5", Limits::new()).to_string();
    assert!(message.starts_with("not a regular expression at byte 7, because "), "{message}");
}

#[test]
fn rx_18_an_error_says_which_of_several_patterns_is_no_regular_expression() {
    let restriction = Datatype::Token.restrict().pattern("abc").pattern("[0-9]+").pattern("x)");
    let error = restriction.build().unwrap_err();
    assert_eq!((error.kind(), error.position()), (DefinitionErrorKind::Pattern, Some(1)));
    let message = error.to_string();
    assert!(message.starts_with("pattern 3 is not a regular expression at byte 1, because "), "{message}");
}

#[test]
fn rx_19_a_regular_expression_beyond_a_limit_is_unsupported() {
    let nested = format!("{}{}", "(".repeat(300), ")".repeat(300));
    let small = Limits::new().pattern_size(1_000);
    let cases = [
        ("a{100000000}", Limits::new(), Limit::PatternSize),
        ("a{99999999999999999999}", Limits::new(), Limit::PatternSize),
        ("[a-z]{100}", small, Limit::PatternSize),
        (&nested, Limits::new(), Limit::Nesting),
    ];
    for (pattern, limits, limit) in cases {
        let error = refusal(pattern, limits);
        assert_eq!((error.kind(), error.limit()), (DefinitionErrorKind::Unsupported, Some(limit)), "{pattern}");
        assert_eq!((error.position(), error.facet()), (None, Some(FacetKind::Pattern)), "{pattern}");
        assert!(!error.is_violation(), "{pattern}");
    }
}

#[test]
fn rx_11_a_caller_chooses_what_an_unknown_block_stands_for() {
    let restriction = Datatype::String.restrict().pattern(r"\p{IsGrek}").pattern(r"\P{IsGrek}a");
    let everything = restriction.clone().build().unwrap();
    assert!(everything.validate("\u{3b1}").is_ok() && everything.validate("\na").is_ok());
    let nothing = restriction.unknown_blocks_match_nothing().build().unwrap();
    assert!(nothing.validate("\u{3b1}").is_err() && nothing.validate("\na").is_err());
    for simple_type in [everything, nothing] {
        let names = simple_type.facets().patterns().iter().map(Pattern::unknown_blocks).collect::<Vec<_>>();
        assert_eq!(names, [["Grek"]]);
    }
}

#[test]
fn ordinary_patterns_compile_with_the_default_limits() {
    // Each pattern with a literal that it accepts and one that it refuses.
    let long = "é".repeat(256);
    for (pattern, accepted, refused) in [
        (r"\w{1,200}", "Zoë", ""),
        (r"\w{1,255}", "Zoë", long.as_str()),
        (r"[\w\s]{1,255}", "Zoë B", "a-b"),
        (r"\p{L}{1,255}", "Zoë", "a1"),
        (r"[\p{L}\p{N} ]{1,255}", "Zoë 1", long.as_str()),
        (r"[\p{L}\p{M}\p{N}\p{P}\p{S}\s]{1,255}", "a, b", long.as_str()),
        (r"[\w.\-]{1,64}@[\w.\-]{1,255}", "a.b@example.org", "a.b"),
    ] {
        let simple_type = Datatype::String.restrict().pattern(pattern).build().unwrap();
        assert!(simple_type.validate(accepted).is_ok() && simple_type.validate(refused).is_err(), "{pattern}");
    }
    let words = (0..20_000).map(|number| format!("word{number:05}")).collect::<Vec<_>>().join("|");
    let simple_type = Datatype::String.restrict().pattern(&words).build().unwrap();
    assert!(simple_type.validate("word19999").is_ok() && simple_type.validate("word20000").is_err());
}
