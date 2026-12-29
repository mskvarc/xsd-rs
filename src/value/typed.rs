//! Values with the datatype they are held under.

use crate::{
    Context,
    Datatype,
    Error,
    SimpleType,
    Value,
    XsdType,
    assess::{call::Call, canonical::assess_value_to_write},
    canonical_text::write_items,
    context::PARTIAL,
    definition::Assessment,
    numeric::{Double, Float, Integer},
    value::text::{Text, append_items},
};
use alloc::string::String;
use core::fmt;

/// A value together with its datatype.
///
/// The value always belongs to the datatype. `Display` writes the canonical representation under that datatype, which
/// is what [`SimpleType::canonical_text`] returns. Where that method returns a text, it doesn't matter which literal
/// you read.
///
/// Typed values have no `==`, because you could mean the same value, or the same value under the same datatype. Compare
/// [`value`](TypedValue::value), [`simple_type`](TypedValue::simple_type), or both. If you want to derive `PartialEq`
/// on a struct, give it a [`Datatype`] and a [`Value`] in two fields instead. Then everybody can see what it compares.
///
/// ```
/// use xsd_rs::{Datatype, TypedValue};
///
/// let age = Datatype::UnsignedByte.parse_typed("+042")?;
/// assert_eq!(age.to_string(), "42");
/// assert_eq!(
///     age.nearest_built_in().iri(),
///     "http://www.w3.org/2001/XMLSchema#unsignedByte"
/// );
/// assert_eq!(age.value(), TypedValue::from(42_u8).value());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// With the feature `serde`, a typed value of a built-in datatype is written as the IRI of the datatype and the
/// [`Value`]. User-defined datatypes can't be serialized, because their definition lives in your code. Store the
/// literal instead, and read it with [`parse_typed`](SimpleType::parse_typed).
///
/// A typed value doesn't keep the spelling of its literal, so `01` read as an `xs:integer` is written as `1`. An RDF
/// literal is its text and its datatype, so `"01"` and `"1"` are two literals with one value. If you work with RDF,
/// keep the text beside the value. If you know the datatype at compile time, [`Lexical`](crate::literal::Lexical) and
/// [`LexicalBuf`](crate::literal::LexicalBuf) keep it for you.
///
/// ```
/// use xsd_rs::Datatype;
///
/// let (one, other) = ("01", "1");
/// assert_ne!(one, other);
/// let value = |literal| Datatype::Integer.parse_typed(literal);
/// assert!(value(one)?.value().identical(value(other)?.value()));
/// assert_eq!(value(one)?.to_string(), "1");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// The value alone doesn't tell a string from an `xs:token` or an `xs:language`, because all of them are a
/// [`Value::String`]. It doesn't tell an `xs:integer` from an `xs:byte` or an `xs:decimal` either, because they are all
/// a [`Value::Decimal`]. Ask for the datatype where the difference matters, as it does for an RDF literal.
///
/// ```
/// use xsd_rs::{Datatype, TypedValue, Value};
///
/// /// Whether an RDF literal is a plain value in JSON. A reader takes a number without a fraction for an `xs:integer` and a
/// /// text for an `xs:string`, so every other datatype has to stand beside the value.
/// fn is_plain(typed: &TypedValue) -> bool {
///     match typed.value() {
///         Value::Boolean(_) => true,
///         Value::Decimal(_) => typed.nearest_built_in() == Datatype::Integer,
///         Value::String(_) => typed.nearest_built_in() == Datatype::String,
///         _ => false,
///     }
/// }
///
/// assert!(is_plain(&Datatype::Integer.parse_typed("7")?));
/// assert!(!is_plain(&Datatype::Byte.parse_typed("7")?));
/// assert!(is_plain(&Datatype::String.parse_typed("en")?));
/// assert!(!is_plain(&Datatype::Language.parse_typed("en")?));
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias("Literal", "TypedLiteral"))]
#[derive(Clone, Debug)]
pub struct TypedValue {
    /// A value of the datatype, with the member types by which it is written, so that writing it never searches for
    /// them.
    assessment: Assessment,
}

impl TypedValue {
    /// Puts a value under a datatype that contains it.
    ///
    /// Pass a [`Datatype`] or a [`SimpleType`], and anything that converts into a [`Value`]. [`TypedValue::from`] uses
    /// the datatype of the Rust type and can't fail.
    ///
    /// ```
    /// use xsd_rs::{Datatype, TypedValue, error::ErrorKind};
    ///
    /// let port = TypedValue::new(Datatype::UnsignedShort, 8080)?;
    /// assert_eq!(port.nearest_built_in(), Datatype::UnsignedShort);
    ///
    /// let error = TypedValue::new(Datatype::UnsignedShort, -1).unwrap_err();
    /// assert_eq!(error.kind(), ErrorKind::ValueSpace);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](crate::error::ErrorKind::ValueSpace) for a value outside the datatype, and the errors of
    /// [`SimpleType::contains`]. One of those is [`NeedsContext`](crate::error::ErrorKind::NeedsContext) for
    /// `xs:ENTITY` and `xs:ENTITIES`, which need [`new_in`](TypedValue::new_in).
    pub fn new(datatype: impl Into<SimpleType>, value: impl Into<Value>) -> Result<TypedValue, Error> {
        TypedValue::new_in(datatype, value, &PARTIAL)
    }

    /// Puts a value under a datatype that contains it, with what `context` knows.
    ///
    /// ```
    /// use xsd_rs::{Context, Datatype, TypedValue, name::NcName};
    ///
    /// let context = Context::new().unparsed_entity("logo");
    /// let name: NcName = xsd_rs::parse("logo")?;
    /// let logo = TypedValue::new_in(Datatype::Entity, name, &context)?;
    /// assert_eq!(logo.nearest_built_in(), Datatype::Entity);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`new`](TypedValue::new). An entity that the context says is undeclared is outside the datatype.
    pub fn new_in(datatype: impl Into<SimpleType>, value: impl Into<Value>, context: &Context<'_>) -> Result<TypedValue, Error> {
        let assessment = assess_value_to_write(datatype.into(), value.into(), &Call::new(context))?;
        Ok(TypedValue { assessment })
    }

    /// The typed value of an assessment whose member types are those that write the value.
    pub(crate) fn from_assessment(assessment: Assessment) -> TypedValue {
        TypedValue { assessment }
    }

    /// The datatype as you gave it, which can be a user-defined one. [`nearest_built_in`](TypedValue::nearest_built_in)
    /// returns the built-in datatype that it's based on.
    #[doc(alias = "datatype")]
    #[must_use]
    pub fn simple_type(&self) -> &SimpleType {
        self.assessment.simple_type()
    }

    /// The datatype itself if it's built in, otherwise the nearest built-in one among its base types.
    ///
    /// If a definition has a name, [`expanded_name`](SimpleType::expanded_name) of
    /// [`simple_type`](TypedValue::simple_type) returns it.
    #[must_use]
    pub fn nearest_built_in(&self) -> Datatype {
        self.simple_type().nearest_built_in()
    }

    /// The value, which you can compare with values of other datatypes.
    #[must_use]
    pub fn value(&self) -> &Value {
        self.assessment.value()
    }

    /// The value, without the datatype.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let port = Datatype::UnsignedShort.parse_typed("8080")?;
    /// assert_eq!(u16::try_from(port.into_value())?, 8080);
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn into_value(self) -> Value {
        self.assessment.into_value()
    }

    /// Appends the text of the value to `text`. It appends exactly what `to_string` returns.
    ///
    /// Use it to write many values into one text. A value then allocates nothing as long as the text has room for it,
    /// while `to_string` makes a new `String` for each. [`XsdType::append_to`] does the same for a Rust type.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let mut row = String::new();
    /// for (datatype, literal) in [
    ///     (Datatype::YearMonthDuration, "P12M"),
    ///     (Datatype::UnsignedInt, "007"),
    /// ] {
    ///     datatype.parse_typed(literal)?.append_to(&mut row);
    ///     row.push('\n');
    /// }
    /// assert_eq!(row, "P1Y\n7\n");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("push_to", "write_to", "to_string"))]
    pub fn append_to(&self, text: &mut String) {
        if let Value::List(list) = self.value() {
            append_items(list.iter().enumerate(), |(index, item), text| self.text(index, item).append_to(text), text);
        } else {
            self.text(0, self.value()).append_to(text);
        }
    }

    /// The text of the item with this index, or of the value itself, under the datatype that writes it.
    fn text<'v>(&self, index: usize, item: &'v Value) -> Text<'v> {
        let writing_type = self.assessment.as_assessed().writing_type(index);
        Text::new(writing_type.nearest_built_in(), item)
    }
}

/// Writes the canonical representation under the datatype, which is the text that [`SimpleType::canonical_text`]
/// returns. Zero is `P0M` as an `xs:yearMonthDuration` and `PT0S` as an `xs:duration`.
///
/// For a union, the first member type that has the value writes it. An [`Assessment`] can name a later one that read
/// the literal. If an earlier member type can't tell whether it has the value, the one that gave the value writes it.
///
/// ```
/// use xsd_rs::{Datatype, SimpleType};
///
/// let span = SimpleType::union_of([Datatype::YearMonthDuration, Datatype::Duration])?;
/// let zero = span.parse_typed("PT0S")?;
/// assert_eq!(zero.to_string(), "P0M");
/// assert_eq!(span.canonical_text(zero.value())?, "P0M");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// A value of `xs:QName` or `xs:NOTATION` has no canonical representation. It's written as `{namespace}local`, which
/// isn't a valid literal. If a pattern leaves the datatype without a canonical representation, you get the one of the
/// primitive datatype.
impl fmt::Display for TypedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Value::List(list) = self.value() {
            write_items(f, &list.iter().enumerate().map(|(index, item)| self.text(index, item)))
        } else {
            self.text(0, self.value()).fmt(f)
        }
    }
}

/// The value under the datatype of its Rust type, [`XsdType::DATATYPE`].
impl<T: XsdType> From<T> for TypedValue {
    fn from(value: T) -> TypedValue {
        TypedValue {
            assessment: Assessment::new(value.into(), SimpleType::from(T::DATATYPE), None),
        }
    }
}

/// Writes the conversion of each number of Rust that is not the type of a datatype, by the type of this crate that holds it.
macro_rules! from_number {
    ($($number:ident is $datatype:literal, $type:ident;)*) => {
        $(
            #[doc = concat!("The number as an `", $datatype, "`.")]
            impl From<$number> for TypedValue {
                fn from(number: $number) -> TypedValue {
                    TypedValue::from($type::from(number))
                }
            }
        )*
    };
}

from_number! {
    f64 is "xs:double", Double;
    f32 is "xs:float", Float;
    i128 is "xs:integer", Integer;
    u128 is "xs:integer", Integer;
    isize is "xs:integer", Integer;
    usize is "xs:integer", Integer;
}
