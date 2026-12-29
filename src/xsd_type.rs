//! The Rust types whose values are those of a built-in datatype, and how a literal is read as one.

use crate::{Context, Datatype, Error, TypedValue, Value, canonical_text::append, context::PARTIAL};
use alloc::string::String;
use core::{
    cmp::Ordering,
    fmt::{Debug, Display},
};

/// Keeps [`XsdType`] closed to this crate, and holds what the crate asks of a type and does not promise to callers.
pub(crate) mod sealed {
    use crate::{Context, Error};

    /// The lexical mapping of the datatype.
    pub trait LexicalMapping: Sized {
        /// Whether the literal is in the lexical space.
        ///
        /// # Errors
        ///
        /// As [`Datatype::validate`](crate::Datatype::validate).
        fn check(literal: &str, _: Internal) -> Result<(), Error>;

        /// The value of a literal that is written as nearly every one is. `None` says nothing about the literal.
        ///
        /// Whoever reads a literal asks this first and says in `then` what becomes of the value. Each caller so has a function of
        /// its own, which the compiler makes a part of it, and the parts of the value stay in registers until they are written
        /// where they belong. [`read`](LexicalMapping::read) has more cases, so its result goes through memory.
        #[inline]
        fn read_common<R>(literal: &str, _: Internal, then: impl FnOnce(Self) -> R) -> Option<R> {
            let _ = (literal, then);
            None
        }

        /// The value of the literal in the context.
        ///
        /// # Errors
        ///
        /// As [`parse_in`](crate::parse_in).
        fn read(literal: &str, context: &Context<'_>, _: Internal) -> Result<Self, Error>;

        /// Whether a text is surely a literal and the canonical representation of its value.
        ///
        /// It takes little more than [`check`](LexicalMapping::check). `false` says nothing about the text.
        fn is_canonical(literal: &str, _: Internal) -> bool;
    }

    /// An argument that only this crate can make. Generic code can name the methods of a supertrait, and the argument
    /// keeps it from calling them.
    #[derive(Clone, Copy, Debug)]
    pub struct Internal(pub(crate) ());
}

/// A Rust type that holds the values of one built-in datatype.
///
/// `bool` is `xs:boolean`, `i8` to `i64` are `xs:byte` to `xs:long`, and `u8` to `u64` are `xs:unsignedByte` to
/// `xs:unsignedLong`. The other types are in [`numeric`](crate::numeric), [`text`](crate::text), [`name`](crate::name),
/// [`uri`](crate::uri), [`binary`](crate::binary) and [`temporal`](crate::temporal). The [first
/// page](crate#the-rust-type-of-each-datatype) has a table of them all. Other crates can't implement the trait.
///
/// `==` and `<` are the equality and the order of the Recommendation, so a type whose datatype has no order has none
/// here. `Display` writes the canonical representation, except for `QName` and `Notation`, which have none. The native
/// types keep their Rust traits, so `false < true` compiles although `xs:boolean` has no order.
///
/// Every type converts into a [`Value`] and a [`TypedValue`]. You can convert a `Value` or a `&Value` back if the type
/// has the value.
///
/// ```
/// use xsd_rs::{Error, XsdType, numeric::Decimal};
///
/// /// Reads a literal and says which datatype it was held to.
/// fn read<T: XsdType>(literal: &str) -> Result<(T, String), Error> {
///     Ok((xsd_rs::parse(literal)?, T::DATATYPE.to_string()))
/// }
///
/// let (price, datatype) = read::<Decimal>("3.14")?;
/// assert_eq!(
///     (price.to_string(), datatype),
///     (String::from("3.14"), String::from("xs:decimal"))
/// );
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not the Rust type of a built-in XSD datatype",
    label = "not a type of XSD values",
    note = "`!` stands for a type that is not named yet, so name it, as in `xsd_rs::parse::<Date>(literal)`",
    note = "use `Double` for `f64`, `Float` for `f32`, `XmlString` for `String` and `Integer` for `i128`",
    note = "`XsdType` lists the types"
)]
pub trait XsdType:
    sealed::LexicalMapping
    + Clone
    + Debug
    + Display
    + Into<TypedValue>
    + Into<Value>
    + PartialEq
    + Send
    + Sync
    + TryFrom<Value, Error = Error>
    + for<'a> TryFrom<&'a Value, Error = Error>
    + 'static
{
    /// The built-in datatype.
    const DATATYPE: Datatype;

    /// Whether the two values are identical, so that nothing can tell them apart (XSD 1.1 Part 2 section 2.2.1).
    ///
    /// This differs from `==` for floating-point numbers and for dates and times. NaN is identical to itself. The two
    /// zeros aren't identical, and neither are two values that stand for one instant at different offsets.
    ///
    /// ```
    /// use xsd_rs::{XsdType, temporal::DateTime};
    ///
    /// let noon: DateTime = xsd_rs::parse("2002-10-10T12:00:00Z")?;
    /// let one: DateTime = xsd_rs::parse("2002-10-10T13:00:00+01:00")?;
    /// assert_eq!(noon, one);
    /// assert!(!noon.identical(&one));
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    fn identical(&self, other: &Self) -> bool {
        self == other
    }

    /// An order for sorting, which any two values have.
    ///
    /// `<` leaves many pairs open, such as a date with an offset and one without. A sort needs an answer for every
    /// pair, and it can panic if you treat an open pair as equal. Where `<` decides, the two orders agree. The result
    /// is `Equal` exactly when the two values are [`identical`](XsdType::identical).
    ///
    /// - Numbers go by size. The negative zero comes before the positive one, and NaN comes last.
    /// - A date or time without an offset counts as UTC. If two are equal then, the one without an offset comes first.
    /// - Durations are added to the four dates of XSD 1.1 Part 2 section 3.3.6.1, and the first date with two different
    ///   sums decides.
    /// - Texts go by code point, names by the namespace and then by the local part, and octets by their numbers.
    ///   `false` comes before `true`.
    ///
    /// The Recommendation has no order for most of these pairs, so no facet uses this one. The types of this crate also
    /// have the method themselves, so you can sort them without importing the trait.
    ///
    /// ```
    /// use xsd_rs::temporal::DateTime;
    ///
    /// let mut log: Vec<DateTime> = vec![
    ///     xsd_rs::parse("2025-03-01T12:00:00Z")?,
    ///     xsd_rs::parse("2025-03-01T11:30:00")?,
    ///     xsd_rs::parse("2025-03-01T12:00:00+02:00")?,
    /// ];
    /// log.sort_by(DateTime::total_cmp);
    /// assert_eq!(log[0].to_string(), "2025-03-01T12:00:00+02:00");
    /// assert_eq!(log[1].to_string(), "2025-03-01T11:30:00");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("sort", "Ord"))]
    fn total_cmp(&self, other: &Self) -> Ordering;

    /// Appends the text of the value to `text`. It appends exactly what `to_string` returns.
    ///
    /// Use it to write many values into one text, such as the row of a table. A value then allocates nothing as long as
    /// the text has room for it, while `to_string` makes a new `String` for each. For one value alone, `to_string` is
    /// the shorter call.
    ///
    /// [`Value::append_to`] and [`TypedValue::append_to`] do the same for a type that is known when the program runs.
    ///
    /// ```
    /// use xsd_rs::{XsdType, numeric::Decimal, temporal::Date};
    ///
    /// let sales: [(Date, Decimal, u32); 2] = [
    ///     (xsd_rs::parse("2025-03-01")?, xsd_rs::parse("12.50")?, 3),
    ///     (xsd_rs::parse("2025-03-02")?, xsd_rs::parse("9.95")?, 11),
    /// ];
    /// let mut table = String::new();
    /// for (day, price, count) in &sales {
    ///     day.append_to(&mut table);
    ///     table.push(';');
    ///     price.append_to(&mut table);
    ///     table.push(';');
    ///     count.append_to(&mut table);
    ///     table.push('\n');
    /// }
    /// assert_eq!(table, "2025-03-01;12.5;3\n2025-03-02;9.95;11\n");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("push_to", "write_to", "to_string"))]
    fn append_to(&self, text: &mut String) {
        append(self, text);
    }
}

/// Reads a literal as a value of `T`.
///
/// Whitespace isn't trimmed. A literal with whitespace that the datatype doesn't allow is refused, so if your text
/// comes from an XML document, call [`Datatype::normalize_white_space`] first.
///
/// ```
/// use xsd_rs::numeric::Decimal;
///
/// let price: Decimal = xsd_rs::parse("3.140")?;
/// assert_eq!(price.to_string(), "3.14");
///
/// // The rules are those of XSD and not of Rust.
/// assert_eq!(xsd_rs::parse::<u64>("-0")?, 0);
/// assert!("-0".parse::<u64>().is_err());
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// # Errors
///
/// Returns an error of the kind [`Lexical`](crate::error::ErrorKind::Lexical) for a literal outside the lexical space,
/// and [`Unsupported`](crate::error::ErrorKind::Unsupported) for a value beyond a [`Limit`](crate::error::Limit). A
/// literal of `QName`, `Entity` or `Entities` gives [`NeedsContext`](crate::error::ErrorKind::NeedsContext) and needs
/// [`parse_in`]. A literal of `Notation` is always refused, as
/// [`NotationNotEnumerated`](crate::error::ErrorKind::NotationNotEnumerated) says.
#[doc(alias("parse_from_str", "from_str"))]
pub fn parse<T: XsdType>(literal: &str) -> Result<T, Error> {
    parse_in(literal, &PARTIAL)
}

/// Reads a literal as a value of `T`, with what `context` knows.
///
/// ```
/// use xsd_rs::{Context, name::QName};
///
/// let context = Context::new().namespace("ex", "http://example.org/");
/// let name: QName = xsd_rs::parse_in("ex:colour", &context)?;
/// assert_eq!(name.local_part(), "colour");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// # Errors
///
/// As [`parse`], and [`Undeclared`](crate::error::ErrorKind::Undeclared) when the context says that a prefix or an
/// unparsed entity is undeclared.
pub fn parse_in<T: XsdType>(literal: &str, context: &Context<'_>) -> Result<T, Error> {
    if let Some(value) = T::read_common(literal, sealed::Internal(()), Ok) {
        return value;
    }
    // This result has a place of its own. In the one of the common value, that value is written in parts and then copied as a whole,
    // and the copy waits for all of the parts.
    let value = T::read(literal, context, sealed::Internal(()))?;
    Ok(value)
}

/// Writes `FromStr` by the lexical mapping, for the types whose literals need no context.
macro_rules! read_from_str {
    ($($type:ty),* $(,)?) => {
        $(
            /// Reads a literal, as [`xsd_rs::parse`](crate::parse) does. Whitespace isn't trimmed.
            impl core::str::FromStr for $type {
                type Err = $crate::Error;

                fn from_str(literal: &str) -> Result<$type, $crate::Error> {
                    $crate::parse(literal)
                }
            }
        )*
    };
}

/// Writes the method `total_cmp` of a type itself, so that a caller can sort without an import of [`XsdType`].
///
/// A row has the path of the type and two canonical literals for the example, of which the second one is sorted before the
/// first one. A type whose literals need a context comes with its own example.
macro_rules! total_cmp {
    ($($module:ident::$type:ident: $last:literal, $first:literal;)+) => {
        $(
            $crate::xsd_type::total_cmp! {
                #[doc = concat!("use xsd_rs::", stringify!($module), "::", stringify!($type), ";")]
                #[doc = ""]
                #[doc = concat!("let mut values: Vec<", stringify!($type), "> =")]
                #[doc = concat!("    vec![xsd_rs::parse(\"", $last, "\")?, xsd_rs::parse(\"", $first, "\")?];")]
                #[doc = concat!("values.sort_by(", stringify!($type), "::total_cmp);")]
                #[doc = concat!("assert_eq!(values[0].to_string(), \"", $first, "\");")]
                $type
            }
        )+
    };
    ($(#[$example:meta])+ $type:ident) => {
        impl $type {
            /// An order for sorting, which any two values have.
            ///
            /// [`XsdType::total_cmp`](crate::XsdType::total_cmp) describes it. This method needs no import of the trait.
            ///
            /// ```
            $(#[$example])+
            /// # Ok::<(), xsd_rs::Error>(())
            /// ```
            #[doc(alias("sort", "Ord"))]
            #[must_use]
            pub fn total_cmp(&self, other: &$type) -> core::cmp::Ordering {
                $crate::XsdType::total_cmp(self, other)
            }
        }
    };
}

pub(crate) use read_from_str;
pub(crate) use total_cmp;
