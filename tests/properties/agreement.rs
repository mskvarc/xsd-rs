//! What every datatype, built in or defined, tells in the same way about a literal and its value.

use xsd_rs::{Context, SimpleType, TypedValue, error::ErrorKind};

/// Asks each operation about a literal, asserts that the answers agree, and returns the value if there is one.
pub(crate) fn assert_agreement(simple_type: &SimpleType, literal: &str, context: &Context<'_>) -> Option<TypedValue> {
    match simple_type.parse_typed_in(literal, context) {
        Ok(typed) => {
            assert_consistent(simple_type, literal, &typed, context);
            Some(typed)
        }
        Err(error) => {
            assert!(
                error.position().is_none_or(|position| literal.is_char_boundary(position)),
                "{literal:?} is {error}"
            );
            let is_literal = simple_type.validate_in(literal, context).is_ok();
            // `parse_in` knows without a context that no name can have the prefix `xmlns`, and the check does not ask.
            let is_reserved = error.kind() == ErrorKind::Undeclared && literal.contains("xmlns:");
            let without_value = [ErrorKind::Unsupported, ErrorKind::NeedsContext];
            assert!(!is_literal || is_reserved || without_value.contains(&error.kind()), "{literal:?} is {error}");
            None
        }
    }
}

/// Asserts what holds for a literal with a value.
fn assert_consistent(simple_type: &SimpleType, literal: &str, typed: &TypedValue, context: &Context<'_>) {
    let value = typed.value();
    assert_eq!(simple_type.validate_in(literal, context), Ok(()), "{literal:?}");
    assert_ne!(simple_type.contains_in(value, context), Ok(false), "{literal:?}");
    let assessment = simple_type.assess_in(literal, context);
    assert!(assessment.is_ok(), "{literal:?}");
    if let Ok(assessment) = assessment {
        assert!(assessment.value().identical(value), "{literal:?}");
        assert_eq!(assessment.member_type().validate_in(literal, context), Ok(()), "{literal:?}");
        for (index, item) in value.items().iter().enumerate() {
            let Some(item_type) = assessment.item_type(index) else { continue };
            assert_ne!(item_type.contains_in(item, context), Ok(false), "{literal:?}");
        }
    }
    let canonicalized = simple_type.canonicalize_in(literal, context);
    match simple_type.canonical_text_in(value, context) {
        Ok(canonical) => {
            assert_eq!(canonicalized.as_deref(), Ok(canonical.as_str()), "{literal:?}");
            assert_eq!(typed.to_string(), canonical, "{literal:?}");
            let typed_again = TypedValue::new_in(simple_type, value.clone(), context).map(|typed| typed.to_string());
            assert_eq!(typed_again.as_ref(), Ok(&canonical), "{literal:?}");
            assert_eq!(simple_type.validate_in(&canonical, context), Ok(()), "{literal:?}");
        }
        Err(error) => assert_eq!(canonicalized.map_err(|error| error.kind()), Err(error.kind()), "{literal:?}"),
    }
}
