//! The start of a restriction.

use crate::{Context, Datatype, SimpleType, definition::Restriction};

impl Datatype {
    /// Starts a restriction of the datatype, as [`SimpleType::restrict`] does.
    pub fn restrict(self) -> Restriction<'static> {
        SimpleType::from(self).restrict()
    }

    /// Starts a restriction of the datatype whose literals are read in `context`, as [`SimpleType::restrict_in`] does.
    pub fn restrict_in<'c>(self, context: &'c Context<'c>) -> Restriction<'c> {
        SimpleType::from(self).restrict_in(context)
    }
}
