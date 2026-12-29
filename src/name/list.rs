//! `xs:NMTOKENS`, `xs:IDREFS` and `xs:ENTITIES`.

use crate::{
    Context,
    Datatype,
    Error,
    XsdType,
    canonical_text::write_items,
    error::ErrorKind,
    list_literal::{each_item, read_items},
    name::{Entity, IdRef, NmToken},
    scan::fault::Expected,
    xml_chars::names,
    xsd_type::{
        read_from_str,
        sealed::{Internal, LexicalMapping},
        total_cmp,
    },
};
use alloc::vec::{self, Vec};
use core::{cmp::Ordering, fmt, ops::Deref, slice};

/// Writes a list type over `Vec` of its item type, with the traits that the three types share.
macro_rules! name_list {
    ($($(#[$documentation:meta])* $name:ident of $item:ident, $are_usual:path;)*) => {
        $(
            $(#[$documentation])*
            #[derive(Clone, Debug, PartialEq, Eq, Hash)]
            pub struct $name(Vec<$item>);

            impl LexicalMapping for $name {
                fn check(literal: &str, internal: Internal) -> Result<(), Error> {
                    if $are_usual(literal) {
                        return Ok(());
                    }
                    each_item(Datatype::$name, literal, |item| $item::check(item, internal), |(), _| ())
                }

                fn read(literal: &str, context: &Context<'_>, internal: Internal) -> Result<$name, Error> {
                    read_items(Datatype::$name, literal, |item| $item::read(item, context, internal)).map($name)
                }

                fn is_canonical(literal: &str, internal: Internal) -> bool {
                    $name::check(literal, internal).is_ok()
                }
            }

            impl XsdType for $name {
                const DATATYPE: Datatype = Datatype::$name;

                /// The order of the first items that differ. A list that ends before the other one comes first.
                fn total_cmp(&self, other: &$name) -> Ordering {
                    self.0.iter().map($item::as_str).cmp(other.0.iter().map($item::as_str))
                }
            }

            impl Deref for $name {
                type Target = [$item];

                fn deref(&self) -> &[$item] {
                    &self.0
                }
            }

            /// Refuses an empty vector, because the datatype has no empty list.
            impl TryFrom<Vec<$item>> for $name {
                type Error = Error;

                fn try_from(items: Vec<$item>) -> Result<$name, Error> {
                    if items.is_empty() {
                        Err(Error::because(ErrorKind::ValueSpace, Datatype::$name, Expected::Item))
                    } else {
                        Ok($name(items))
                    }
                }
            }

            impl From<$name> for Vec<$item> {
                fn from(list: $name) -> Vec<$item> {
                    list.0
                }
            }

            impl IntoIterator for $name {
                type Item = $item;
                type IntoIter = vec::IntoIter<$item>;

                fn into_iter(self) -> vec::IntoIter<$item> {
                    self.0.into_iter()
                }
            }

            impl<'a> IntoIterator for &'a $name {
                type Item = &'a $item;
                type IntoIter = slice::Iter<'a, $item>;

                fn into_iter(self) -> slice::Iter<'a, $item> {
                    self.0.iter()
                }
            }

            /// Writes the items with one space between them. A width and a fill apply to the whole, and a precision has no
            /// effect.
            impl fmt::Display for $name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write_items(f, &self.0.iter())
                }
            }
        )*
    };
}

name_list! {
    /// A value of `xs:NMTOKENS`, one [`NmToken`] or more (XSD 1.1 Part 2 section 3.4.5).
    ///
    /// ```
    /// use xsd_rs::name::NmTokens;
    ///
    /// let sizes: NmTokens = xsd_rs::parse("10-inch 12-inch")?;
    /// assert_eq!(sizes.len(), 2);
    /// assert!(sizes.iter().all(|size| size.ends_with("-inch")));
    /// assert!(xsd_rs::parse::<NmTokens>("").is_err());
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    NmTokens of NmToken, names::are_usual_nm_tokens;
    /// A value of `xs:IDREFS`, one [`IdRef`] or more (XSD 1.1 Part 2 section 3.4.10).
    ///
    /// ```
    /// use xsd_rs::name::IdRefs;
    ///
    /// let targets: IdRefs = xsd_rs::parse("section-2 section-3")?;
    /// assert_eq!(targets[0], "section-2");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    IdRefs of IdRef, names::are_usual_nc_names;
    /// A value of `xs:ENTITIES`, one [`Entity`] or more (XSD 1.1 Part 2 section 3.4.12).
    ///
    /// There's no `FromStr`, because a literal alone doesn't say whether a document declares the names.
    ///
    /// ```
    /// use xsd_rs::{Context, name::Entities};
    ///
    /// let context = Context::new().unparsed_entity("logo").unparsed_entity("photo");
    /// let images: Entities = xsd_rs::parse_in("logo photo", &context)?;
    /// assert_eq!(images.to_string(), "logo photo");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    Entities of Entity, names::are_usual_nc_names;
}

read_from_str!(NmTokens, IdRefs);

total_cmp! {
    name::NmTokens: "10-inch 12-inch", "10-inch";
    name::IdRefs: "section-1 section-2", "section-1";
}

total_cmp! {
    /// use xsd_rs::{Context, name::Entities};
    ///
    /// let context = Context::new().unparsed_entity("logo").unparsed_entity("photo");
    /// let images = |literal| xsd_rs::parse_in::<Entities>(literal, &context);
    /// let mut values = vec![images("logo photo")?, images("logo")?];
    /// values.sort_by(Entities::total_cmp);
    /// assert_eq!(values[0].to_string(), "logo");
    Entities
}

#[cfg(test)]
mod tests {
    use crate::{
        Datatype,
        Error,
        error::ErrorKind,
        name::{Entities, Entity, NcName, NmTokens},
        scan::fault::Expected,
    };
    use alloc::{string::String, vec, vec::Vec};

    #[test]
    fn a_long_list_takes_no_memory_that_no_item_uses() {
        for count in [5, 9, 1025] {
            let list = crate::parse::<NmTokens>(&vec!["a"; count].join(" "));
            assert_eq!(list.map(|list| (list.len(), list.0.capacity())), Ok((count, count)));
        }
    }

    #[test]
    fn a_list_of_names_is_never_empty() {
        let empty = Err(Error::because(ErrorKind::ValueSpace, Datatype::NmTokens, Expected::Item));
        assert_eq!(NmTokens::try_from(Vec::new()), empty);
        let logo = Entity::assume_declared(NcName::from_checked(String::from("logo")));
        let images = Entities::try_from(vec![logo.clone()]);
        assert_eq!(images.map(Vec::from), Ok(vec![logo]));
    }
}
