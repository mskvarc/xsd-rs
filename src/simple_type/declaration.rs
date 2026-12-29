//! Which datatypes have names among their values, for which a document needs a declaration.

use crate::{Datatype, SimpleType, simple_type::Definition};

impl Datatype {
    /// Whether the values are names that need a declaration, or lists of them (XSD 1.1 Part 2 sections 3.3.18, 3.3.19 and
    /// 3.4.11).
    pub(crate) fn needs_declarations(self) -> bool {
        matches!(self.item_type().unwrap_or(self), Datatype::QName | Datatype::Notation | Datatype::Entity)
    }
}

impl SimpleType {
    /// Whether a value can hold a name that needs a declaration, by an item type or a member type as well.
    pub(crate) fn needs_declarations(&self) -> bool {
        match *self.definition() {
            Definition::BuiltIn(datatype) | Definition::ListOf(datatype) => datatype.needs_declarations(),
            Definition::Made(ref component) => component.needs_declarations(),
        }
    }
}
