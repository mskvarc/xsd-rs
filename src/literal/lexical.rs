//! Literals that keep their spelling.

use crate::{Context, Error, XsdType, error::Rejected, text_value::reads_as_text, xsd_type::sealed::Internal};
use alloc::{boxed::Box, string::String};
use core::{
    hash::{Hash, Hasher},
    marker::PhantomData,
    str::FromStr,
};

/// A borrowed literal that is valid for `T` and keeps its spelling.
///
/// It's `Copy`, and [`LexicalBuf`] is the owned form. Literals are compared and hashed as text, so `1.0` and `1` are two
/// literals with one value.
///
/// A literal has no order, because the order of two texts is not that of their values. As texts, `10` comes before `9`.
/// Order the values, or the texts that `as_str` gives.
///
/// ```compile_fail,E0369
/// use xsd_rs::{literal::Lexical, numeric::Integer};
///
/// let nine = Lexical::<Integer>::new("9")?;
/// let ten = Lexical::<Integer>::new("10")?;
/// assert!(nine < ten);
/// # Ok::<(), xsd_rs::Error>(())
/// ```
///
/// ```
/// use xsd_rs::{literal::Lexical, numeric::Decimal};
///
/// let literal = Lexical::<Decimal>::new("03.140")?;
/// assert_eq!(literal.as_str(), "03.140");
/// assert_eq!(literal.to_value()?.to_string(), "3.14");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
#[doc(alias = "Literal")]
pub struct Lexical<'a, T> {
    /// The literal.
    text: &'a str,
    /// The datatype. A function pointer has every auto trait, whatever `T` is.
    datatype: PhantomData<fn() -> T>,
}

impl<'a, T: XsdType> Lexical<'a, T> {
    /// Checks that `literal` is in the lexical space of `T`. Whitespace isn't trimmed.
    ///
    /// # Errors
    ///
    /// Returns the error of [`Datatype::validate`](crate::Datatype::validate). A valid literal is accepted even if its
    /// value is beyond a limit of the crate.
    pub fn new(literal: &'a str) -> Result<Lexical<'a, T>, Error> {
        T::check(literal, Internal(()))?;
        Ok(Lexical {
            text: literal,
            datatype: PhantomData,
        })
    }

    /// The value of the literal.
    ///
    /// # Errors
    ///
    /// Returns [`Unsupported`](crate::error::ErrorKind::Unsupported) for a value beyond a limit of the crate, and
    /// [`NeedsContext`](crate::error::ErrorKind::NeedsContext) where the value depends on a [`Context`].
    pub fn to_value(self) -> Result<T, Error> {
        crate::parse(self.text)
    }

    /// The value of the literal, with what `context` knows.
    ///
    /// ```
    /// use xsd_rs::{Context, literal::Lexical, name::QName};
    ///
    /// let literal = Lexical::<QName>::new("ex:colour")?;
    /// let context = Context::new().namespace("ex", "http://example.org/");
    /// assert_eq!(
    ///     literal.to_value_in(&context)?.namespace(),
    ///     Some("http://example.org/")
    /// );
    /// assert_eq!(literal.as_str(), "ex:colour");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`to_value`](Lexical::to_value), and [`Undeclared`](crate::error::ErrorKind::Undeclared) when the context
    /// says that a name in the literal is undeclared.
    pub fn to_value_in(self, context: &Context<'_>) -> Result<T, Error> {
        crate::parse_in(self.text, context)
    }
}

impl<'a, T> Lexical<'a, T> {
    /// The literal as it was written.
    #[must_use]
    pub fn as_str(&self) -> &'a str {
        self.text
    }

    /// Copies the literal into one that owns its text.
    ///
    /// ```
    /// use xsd_rs::{
    ///     literal::{Lexical, LexicalBuf},
    ///     temporal::Date,
    /// };
    ///
    /// let line = String::from("2002-10-10,12.50");
    /// let mut dates: Vec<LexicalBuf<Date>> = Vec::new();
    /// if let Some((date, _)) = line.split_once(',') {
    ///     dates.push(Lexical::new(date)?.into_owned());
    /// }
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[must_use]
    pub fn into_owned(self) -> LexicalBuf<T> {
        LexicalBuf {
            text: Box::from(self.text),
            datatype: PhantomData,
        }
    }
}

/// An owned literal that is valid for `T` and keeps its spelling.
///
/// ```
/// use xsd_rs::{literal::LexicalBuf, temporal::Date};
///
/// let literal = LexicalBuf::<Date>::new(String::from("2002-10-10+00:00"))?;
/// assert_eq!(literal.as_str(), "2002-10-10+00:00");
/// assert_eq!(literal.to_value()?.to_string(), "2002-10-10Z");
/// # Ok::<(), xsd_rs::Error>(())
/// ```
pub struct LexicalBuf<T> {
    /// The literal.
    text: Box<str>,
    /// The datatype. A function pointer has every auto trait, whatever `T` is.
    datatype: PhantomData<fn() -> T>,
}

impl<T: XsdType> LexicalBuf<T> {
    /// Checks that `literal` is in the lexical space of `T`. Whitespace isn't trimmed.
    ///
    /// If you normalize the whitespace first, pass the result with `into_owned`, which copies the text only when it's
    /// borrowed.
    ///
    /// ```
    /// use xsd_rs::{Datatype, literal::LexicalBuf, numeric::Decimal};
    ///
    /// let price = Datatype::Decimal.normalize_white_space(" 12.50\n");
    /// let literal = LexicalBuf::<Decimal>::new(price.into_owned())?;
    /// assert_eq!(literal.as_str(), "12.50");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the error of [`Lexical::new`] together with the text, so you get a refused `String` back.
    pub fn new(literal: String) -> Result<LexicalBuf<T>, Rejected> {
        match T::check(&literal, Internal(())) {
            Ok(()) => Ok(LexicalBuf {
                text: literal.into_boxed_str(),
                datatype: PhantomData,
            }),
            Err(error) => Err(Rejected::new(literal, error)),
        }
    }

    /// The value of the literal, as [`Lexical::to_value`] gives it.
    ///
    /// # Errors
    ///
    /// As [`Lexical::to_value`].
    pub fn to_value(&self) -> Result<T, Error> {
        self.as_lexical().to_value()
    }

    /// The value of the literal, with what `context` knows, as [`Lexical::to_value_in`] gives it.
    ///
    /// ```
    /// use xsd_rs::{Context, literal::LexicalBuf, name::QName};
    ///
    /// let literal = LexicalBuf::<QName>::new(String::from("ex:colour"))?;
    /// let context = Context::new().namespace("ex", "http://example.org/");
    /// assert_eq!(literal.to_value_in(&context)?.local_part(), "colour");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Lexical::to_value_in`].
    pub fn to_value_in(&self, context: &Context<'_>) -> Result<T, Error> {
        self.as_lexical().to_value_in(context)
    }
}

impl<T> LexicalBuf<T> {
    /// The literal as it was written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Borrows the literal.
    #[must_use]
    pub fn as_lexical(&self) -> Lexical<'_, T> {
        Lexical {
            text: &self.text,
            datatype: PhantomData,
        }
    }
}

// By hand, because a derive would ask for `T: Copy`.
impl<T> Copy for Lexical<'_, T> {}

// By hand, because a derive would ask for `T: Clone`.
impl<T> Clone for Lexical<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

// By hand, because a derive would ask for `T: Clone`.
impl<T> Clone for LexicalBuf<T> {
    fn clone(&self) -> LexicalBuf<T> {
        self.as_lexical().into_owned()
    }
}

/// Checks a literal and copies it.
impl<T: XsdType> FromStr for LexicalBuf<T> {
    type Err = Error;

    fn from_str(literal: &str) -> Result<LexicalBuf<T>, Error> {
        Lexical::new(literal).map(Lexical::into_owned)
    }
}

/// Copies the literal.
impl<T> From<Lexical<'_, T>> for LexicalBuf<T> {
    fn from(literal: Lexical<'_, T>) -> LexicalBuf<T> {
        literal.into_owned()
    }
}

/// The text of the literal.
impl<T> From<LexicalBuf<T>> for String {
    fn from(literal: LexicalBuf<T>) -> String {
        literal.text.into_string()
    }
}

reads_as_text! {
    [T] Lexical<'_, T>;
    [T] LexicalBuf<T>;
}

/// Writes the equality and the hash of the literals, which are those of their texts, for each type and its generic
/// parameters. The order of two texts is not that of their values, so a literal has none.
macro_rules! compares_as_text {
    ($([$($generics:tt)*] $type:ty;)*) => {
        $(
            /// Whether the two texts are the same. Two spellings of one value are different literals.
            impl<$($generics)*> PartialEq for $type {
                fn eq(&self, other: &Self) -> bool {
                    self.as_str() == other.as_str()
                }
            }

            impl<$($generics)*> Eq for $type {}

            impl<$($generics)*> Hash for $type {
                fn hash<H: Hasher>(&self, state: &mut H) {
                    self.as_str().hash(state);
                }
            }
        )*
    };
}

compares_as_text! {
    [T] Lexical<'_, T>;
    [T] LexicalBuf<T>;
}
