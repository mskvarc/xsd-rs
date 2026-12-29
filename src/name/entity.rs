//! `xs:ENTITY`.

use crate::{
    Context,
    Datatype,
    Error,
    error::cause::Declaration,
    name::{Name, NcName},
    text::{NormalizedString, Token, XmlString},
    text_value::{text_value, widened_text},
    xml_chars::names,
    xsd_type::{
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use alloc::string::String;

/// A value of `xs:ENTITY`, the name of an unparsed entity (XSD 1.1 Part 2 section 3.4.11).
///
/// A name is a value only if a document type definition declares it. [`parse_in`](crate::parse_in) asks the
/// [`Context`](crate::Context). There's no `FromStr`, because a literal alone never says enough. For the same reason,
/// `Entity::try_from` refuses a [`Value`](crate::Value) that is a name, with the kind
/// [`NeedsContext`](crate::error::ErrorKind::NeedsContext). If you know that the name is declared, use
/// [`Entity::assume_declared`].
///
/// ```
/// use xsd_rs::{Context, name::Entity};
///
/// let context = Context::new().unparsed_entity("logo");
/// assert_eq!(xsd_rs::parse_in::<Entity>("logo", &context)?, "logo");
/// assert!(xsd_rs::parse_in::<Entity>("photo", &context).is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Entity(String);

impl Entity {
    /// The entity with this name, for when you know that the document declares it. Nothing checks that.
    ///
    /// ```
    /// use xsd_rs::name::Entity;
    ///
    /// let logo = Entity::assume_declared("logo".parse()?);
    /// assert_eq!(logo, "logo");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn assume_declared(name: NcName) -> Entity {
        Entity::from_checked(name.into())
    }

    /// Checks that the context declares the entity with this name.
    pub(crate) fn check_declared(name: &str, context: &Context<'_>) -> Result<(), Error> {
        context
            .check_unparsed_entity(name)
            .map_err(|kind| Error::because(kind, Datatype::Entity, Declaration::UnparsedEntity))
    }
}

/// A name is a literal in every context, and it has a value where the context declares it (XSD 1.1 Part 2 section
/// 3.4.11).
impl LexicalMapping for Entity {
    fn check(literal: &str, _: Internal) -> Result<(), Error> {
        names::nc_name(literal).map_err(|fault| Error::lexical(Datatype::Entity, fault))
    }

    fn read(literal: &str, context: &Context<'_>, internal: Internal) -> Result<Entity, Error> {
        Entity::check(literal, internal)?;
        Entity::check_declared(literal, context)?;
        Ok(Entity::from_checked(literal.into()))
    }

    /// Every name is its own canonical representation. The mapping of the Recommendation depends on a context, so it has none
    /// for the datatype, and this one is an addition (XSD 1.1 Part 2 section 2.3.1).
    fn is_canonical(literal: &str, internal: Internal) -> bool {
        Entity::check(literal, internal).is_ok()
    }
}

text_value!(Entity as Entity);

widened_text!(Entity into NcName, Name, Token, NormalizedString, XmlString);

total_cmp! {
    /// use xsd_rs::name::Entity;
    ///
    /// let mut values = vec![
    ///     Entity::assume_declared("photo".parse()?),
    ///     Entity::assume_declared("logo".parse()?),
    /// ];
    /// values.sort_by(Entity::total_cmp);
    /// assert_eq!(values[0], "logo");
    Entity
}
