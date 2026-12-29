//! The text of a value whose datatype is known when the program runs.

use crate::{
    Datatype,
    Error,
    List,
    Value,
    XsdType,
    canonical_text::{pad, write_items},
    error::ErrorKind,
    temporal::YearMonthDuration,
};
use alloc::string::{String, ToString};
use core::fmt;

impl Value {
    /// The characters of a value of `xs:string` or of `xs:anyURI`, whose only literal is the value itself.
    pub(crate) fn as_text(&self) -> Option<&str> {
        match self {
            Value::String(text) => Some(text),
            Value::AnyUri(uri) => Some(uri),
            Value::Boolean(_)
            | Value::Decimal(_)
            | Value::Float(_)
            | Value::Double(_)
            | Value::Duration(_)
            | Value::DateTime(_)
            | Value::Time(_)
            | Value::Date(_)
            | Value::GYearMonth(_)
            | Value::GYear(_)
            | Value::GMonthDay(_)
            | Value::GDay(_)
            | Value::GMonth(_)
            | Value::HexBinary(_)
            | Value::Base64Binary(_)
            | Value::QName(_)
            | Value::Notation(_)
            | Value::List(_) => None,
        }
    }
}

impl Value {
    /// Appends the text of the value to `text`. It appends exactly what `to_string` returns.
    ///
    /// Use it to write many values into one text. A value then allocates nothing as long as the text has room for it,
    /// while `to_string` makes a new `String` for each. [`XsdType::append_to`] does the same for a Rust type.
    ///
    /// ```
    /// use xsd_rs::Datatype;
    ///
    /// let columns = [Datatype::Date, Datatype::Decimal, Datatype::Boolean];
    /// let mut row = String::new();
    /// for (datatype, literal) in columns.into_iter().zip(["2025-03-01", "12.50", "1"]) {
    ///     if !row.is_empty() {
    ///         row.push(';');
    ///     }
    ///     datatype.parse(literal)?.append_to(&mut row);
    /// }
    /// assert_eq!(row, "2025-03-01;12.5;true");
    /// # Ok::<(), xsd_rs::Error>(())
    /// ```
    #[doc(alias("push_to", "write_to", "to_string"))]
    pub fn append_to(&self, text: &mut String) {
        match self {
            Value::String(value) => value.append_to(text),
            Value::Boolean(value) => value.append_to(text),
            Value::Decimal(value) => value.append_to(text),
            Value::Float(value) => value.append_to(text),
            Value::Double(value) => value.append_to(text),
            Value::Duration(value) => value.append_to(text),
            Value::DateTime(value) => value.append_to(text),
            Value::Time(value) => value.append_to(text),
            Value::Date(value) => value.append_to(text),
            Value::GYearMonth(value) => value.append_to(text),
            Value::GYear(value) => value.append_to(text),
            Value::GMonthDay(value) => value.append_to(text),
            Value::GDay(value) => value.append_to(text),
            Value::GMonth(value) => value.append_to(text),
            Value::HexBinary(value) => value.append_to(text),
            Value::Base64Binary(value) => value.append_to(text),
            Value::AnyUri(value) => value.append_to(text),
            Value::QName(value) => value.append_to(text),
            Value::Notation(value) => value.append_to(text),
            Value::List(list) => append_items(list.iter(), Value::append_to, text),
        }
    }
}

/// Appends the items of a list with one space between each two.
pub(crate) fn append_items<T>(items: impl Iterator<Item = T>, append: impl Fn(T, &mut String), text: &mut String) {
    for (index, item) in items.enumerate() {
        if index > 0 {
            text.push(' ');
        }
        append(item, text);
    }
}

/// Writes the canonical representation under the primitive datatype, with one space between the items of a list.
///
/// A value of `xs:QName` or `xs:NOTATION` has no canonical representation. It's written as `{namespace}local`, which
/// isn't a valid literal.
///
/// A width and a fill apply to the whole text. A precision cuts a text value, as it does a `str`, and has no effect on
/// any other value.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::String(value) => value.fmt(f),
            Value::Boolean(value) => pad(f, if *value { "true" } else { "false" }),
            Value::Decimal(value) => value.fmt(f),
            Value::Float(value) => value.fmt(f),
            Value::Double(value) => value.fmt(f),
            Value::Duration(value) => value.fmt(f),
            Value::DateTime(value) => value.fmt(f),
            Value::Time(value) => value.fmt(f),
            Value::Date(value) => value.fmt(f),
            Value::GYearMonth(value) => value.fmt(f),
            Value::GYear(value) => value.fmt(f),
            Value::GMonthDay(value) => value.fmt(f),
            Value::GDay(value) => value.fmt(f),
            Value::GMonth(value) => value.fmt(f),
            Value::HexBinary(value) => value.fmt(f),
            Value::Base64Binary(value) => value.fmt(f),
            Value::AnyUri(value) => value.fmt(f),
            Value::QName(value) => value.fmt(f),
            Value::Notation(value) => value.fmt(f),
            Value::List(list) => list.fmt(f),
        }
    }
}

/// Writes the items with one space between them, as [`Value`] does.
impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_items(f, &self.iter())
    }
}

/// The canonical text of a value under a datatype that has it.
///
/// `Display` writes that of the primitive datatype for a value that has none under the datatype.
#[derive(Clone, Copy)]
pub(crate) struct Text<'a> {
    /// The datatype.
    datatype: Datatype,
    /// The value, or an item of a list.
    value: &'a Value,
}

impl<'a> Text<'a> {
    /// The text of a value of `datatype`.
    pub(crate) fn new(datatype: Datatype, value: &'a Value) -> Text<'a> {
        Text { datatype, value }
    }

    /// Appends what `Display` writes.
    pub(crate) fn append_to(self, text: &mut String) {
        match self.year_month_duration() {
            Some(duration) => duration.append_to(text),
            None => self.value.append_to(text),
        }
    }

    /// The value as the type of `xs:yearMonthDuration`, when that is the datatype. Zero is the one value that a derived datatype
    /// writes in another way than its primitive datatype.
    fn year_month_duration(self) -> Option<YearMonthDuration> {
        if self.datatype == Datatype::YearMonthDuration {
            YearMonthDuration::try_from(self.value).ok()
        } else {
            None
        }
    }

    /// The canonical representation under the datatype, which is not special.
    ///
    /// # Errors
    ///
    /// Returns [`NoCanonicalForm`](ErrorKind::NoCanonicalForm) for the values of `xs:QName` and `xs:NOTATION`.
    pub(crate) fn canonical_text(self) -> Result<String, Error> {
        match self.value {
            Value::QName(_) | Value::Notation(_) => Err(Error::new(ErrorKind::NoCanonicalForm, self.datatype)),
            Value::HexBinary(octets) => Ok(octets.to_text()),
            Value::Base64Binary(octets) => Ok(octets.to_text()),
            Value::String(_)
            | Value::Boolean(_)
            | Value::Decimal(_)
            | Value::Float(_)
            | Value::Double(_)
            | Value::Duration(_)
            | Value::DateTime(_)
            | Value::Time(_)
            | Value::Date(_)
            | Value::GYearMonth(_)
            | Value::GYear(_)
            | Value::GMonthDay(_)
            | Value::GDay(_)
            | Value::GMonth(_)
            | Value::AnyUri(_)
            | Value::List(_) => Ok(self.to_string()),
        }
    }
}

/// The texts of the items of a list with one space between each two.
pub(crate) fn joined(mut texts: impl Iterator<Item = Result<String, Error>>) -> Result<String, Error> {
    let mut all = texts.next().unwrap_or(Ok(String::new()))?;
    for text in texts {
        all.extend([" ", &text?]);
    }
    Ok(all)
}

impl fmt::Display for Text<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.year_month_duration() {
            Some(duration) => duration.fmt(f),
            None => self.value.fmt(f),
        }
    }
}
