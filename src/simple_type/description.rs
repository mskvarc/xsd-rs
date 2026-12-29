//! The text that names a datatype without a name.
//!
//! It says what the datatype is and what stands right below it. What stands further down would make a text that nobody reads to
//! its end, and it would say less about an error than the facet does.

use crate::{
    Datatype,
    SimpleType,
    simple_type::{
        Definition,
        component::{Component, Structure},
    },
};
use core::fmt;

/// The first of the base types that has a name, or that is a list or a union and no restriction.
fn nearest_with_more_to_say(base_type: &SimpleType) -> &SimpleType {
    let mut nearest = base_type;
    while let Definition::Made(component) = nearest.definition()
        && component.name().is_none()
        && *component.base_type() != Datatype::AnySimpleType
    {
        nearest = component.base_type();
    }
    nearest
}

/// Whether a datatype is named by itself, as a built-in one is.
pub(crate) fn has_name(simple_type: &SimpleType) -> bool {
    simple_type.built_in().is_some() || simple_type.name().is_some()
}

/// Writes the name of a definition, or what it is made of, such as "restriction of a list of xs:integer".
impl fmt::Display for Component {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(name) = self.name() {
            return fmt::Display::fmt(name, f);
        }
        if *self.base_type() != Datatype::AnySimpleType {
            return fmt::Display::fmt(&RestrictionOf(self.base_type()), f);
        }
        match self.structure() {
            Structure::List(item_type) => write!(f, "list of {}", Part(item_type)),
            Structure::Union(member_types) => write_union(member_types, f),
            Structure::Atomic(_) => f.write_str("datatype"),
        }
    }
}

/// A restriction of a datatype, which does not have to exist.
pub(crate) struct RestrictionOf<'a>(pub(crate) &'a SimpleType);

/// Writes "restriction of" and the first datatype below that has more to say.
impl fmt::Display for RestrictionOf<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "restriction of {}", Part(nearest_with_more_to_say(self.0)))
    }
}

/// A datatype in a sentence.
pub(crate) struct InSentence<'a>(pub(crate) &'a SimpleType);

/// Writes the name of the datatype, or its description with an article, such as "a restriction of xs:integer".
impl fmt::Display for InSentence<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Every description starts with a consonant or, as in "union", with the sound of one.
        if !has_name(self.0) {
            f.write_str("a ")?;
        }
        fmt::Display::fmt(self.0, f)
    }
}

/// A datatype in the description of another one.
struct Part<'a>(&'a SimpleType);

/// Writes the name of the datatype, or what it is with an article, such as "a list of xs:integer".
impl fmt::Display for Part<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let simple_type = self.0;
        if has_name(simple_type) {
            return fmt::Display::fmt(simple_type, f);
        }
        if simple_type.base_type().is_some_and(|base_type| base_type != Datatype::AnySimpleType) {
            let nearest = nearest_with_more_to_say(simple_type);
            return if has_name(nearest) {
                write!(f, "a restriction of {nearest}")
            } else if nearest.item_type().is_some() {
                f.write_str("a restriction of a list")
            } else {
                f.write_str("a restriction of a union")
            };
        }
        if let Some(item_type) = simple_type.item_type() {
            return if has_name(&item_type) {
                write!(f, "a list of {item_type}")
            } else {
                f.write_str("a list")
            };
        }
        f.write_str("a ")?;
        write_union(simple_type.member_types(), f)
    }
}

/// Writes a union by the names of its member types, or by their number when they are many or one has no name.
fn write_union(member_types: &[SimpleType], f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match member_types {
        [one, other] if has_name(one) && has_name(other) => write!(f, "union of {one} and {other}"),
        [one, other, last] if has_name(one) && has_name(other) && has_name(last) => write!(f, "union of {one}, {other} and {last}"),
        [one] if has_name(one) => write!(f, "union of {one} alone"),
        [_] => f.write_str("union of 1 member type"),
        [..] => write!(f, "union of {} member types", member_types.len()),
    }
}

#[cfg(test)]
mod tests {
    use crate::{Datatype, Error, SimpleType, Value, error::ErrorKind};

    #[test]
    fn an_error_says_in_one_line_which_definition_refused() {
        let mut union = SimpleType::union_of([Datatype::Date]).unwrap();
        // More levels have more member types than a definition can have.
        for _ in 0..10 {
            union = SimpleType::union_of([&union, &union]).unwrap();
        }
        for _ in 0..200 {
            union = union.restrict().build().unwrap();
        }
        let error = Error::new(ErrorKind::ValueSpace, &union);
        assert!(alloc::format!("{error:?}").len() < 200);
        assert_eq!(alloc::format!("{union:?}"), "SimpleType(restriction of a union of 2 member types)");
        assert_eq!(alloc::format!("{:?}", SimpleType::from(Datatype::Date)), "SimpleType(xs:date)");
        assert_eq!(SimpleType::from(Datatype::Date).contains(&Value::from(1)), Ok(false));
    }

    #[test]
    fn a_width_applies_to_the_whole_description() {
        let restriction = SimpleType::from(Datatype::Date).restrict().build().unwrap();
        assert_eq!(alloc::format!("[{restriction:>24}]"), "[  restriction of xs:date]");
    }
}
