//! What a union and a list say about a literal beyond its value.

use crate::{
    SimpleType,
    Value,
    value::assessed::{Assessed, Members},
};
use alloc::boxed::Box;

/// The value of a literal with the member types that accepted it, from [`SimpleType::assess`].
///
/// A union tries its member types in order, and the first that accepts the literal gives the value. That member is no
/// part of the value.
///
/// ```
/// use xsd_rs::{Datatype, SimpleType};
///
/// let integer_or_text = SimpleType::union_of([Datatype::Integer, Datatype::Token])?;
/// let assessment = integer_or_text.assess("12")?;
/// assert_eq!(*assessment.member_type(), Datatype::Integer);
/// assert_eq!(assessment.value().to_string(), "12");
///
/// let list = SimpleType::list_of(&integer_or_text)?.assess("12 dozen")?;
/// assert!(
///     list.item_type(1)
///         .is_some_and(|item| *item == Datatype::Token)
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug)]
pub struct Assessment {
    /// The value.
    value: Value,
    /// The datatype that has the value.
    simple_type: SimpleType,
    /// The member types that have it. `None` where no union is part of the datatype.
    members: Option<Box<Members>>,
}

impl Assessment {
    /// The assessment of a value of `simple_type`, which these member types have. `None` stands for a datatype without a union in
    /// it.
    #[inline]
    pub(crate) fn new(value: Value, simple_type: SimpleType, members: Option<Box<Members>>) -> Assessment {
        Assessment { value, simple_type, members }
    }

    /// The datatype that has the value, which is a union where a member type gave it.
    pub(crate) fn simple_type(&self) -> &SimpleType {
        &self.simple_type
    }

    /// The value that the literal stands for. It does not say which member type gave it.
    #[must_use]
    pub fn value(&self) -> &Value {
        &self.value
    }

    /// The value of the literal, without the member types.
    ///
    /// ```
    /// use xsd_rs::{Datatype, SimpleType};
    ///
    /// let date_or_year = SimpleType::union_of([Datatype::Date, Datatype::GYear])?;
    /// let assessment = date_or_year.assess("2002")?;
    /// if *assessment.member_type() == Datatype::GYear {
    ///     assert_eq!(assessment.into_value().to_string(), "2002");
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn into_value(self) -> Value {
        self.value
    }

    /// The member type that gave the value, which is never a union itself. It is the datatype itself when that is no
    /// union.
    #[must_use]
    pub fn member_type(&self) -> &SimpleType {
        self.as_assessed().member_type()
    }

    /// The member type that gave the item at `index` of a list, or the item type of the list if that is not a union.
    /// `None` beyond the last item and for a value that is not a list.
    #[must_use]
    pub fn item_type(&self, index: usize) -> Option<&SimpleType> {
        self.as_assessed().item_type(index)
    }

    /// The value as the facets of the datatype and the writer of its text see it.
    pub(crate) fn as_assessed(&self) -> Assessed<'_> {
        Assessed::new(self.value.items(), &self.simple_type, self.members.as_deref())
    }
}
