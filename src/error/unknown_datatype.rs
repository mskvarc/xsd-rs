//! The error of a text that is not the name of a built-in datatype.

use core::{error, fmt};

/// A text is not the name of a built-in datatype, from [`Datatype::from_str`](crate::Datatype#impl-FromStr-for-Datatype).
///
/// ```
/// use xsd_rs::Datatype;
///
/// let error = "xs:colour".parse::<Datatype>().unwrap_err();
/// assert_eq!(
///     error.to_string(),
///     "not the name of a built-in datatype of XML Schema"
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UnknownDatatype(pub(crate) ());

/// Says what the text is not. It does not repeat the text.
impl fmt::Display for UnknownDatatype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad("not the name of a built-in datatype of XML Schema")
    }
}

impl error::Error for UnknownDatatype {}
