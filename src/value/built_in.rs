//! What a built-in datatype and a [`Value`](crate::Value) have to do with each other. A literal becomes a value, a value
//! gives its canonical text back, and a value belongs to the datatype or not.
//!
//! Each function here asks the Rust type of a datatype through one `match`, and no other file has such a table.

use crate::{
    Context,
    Datatype,
    Error,
    SimpleType,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    canonical_text::canonical,
    context::PARTIAL,
    error::ErrorKind,
    list_literal::{each_item, read_items},
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
    value::{conversion::FromAtomic, text::Text},
    xml_chars,
    xsd_type::sealed::Internal,
};
use alloc::borrow::Cow;

/// Writes the functions of this module from one row for each datatype, which has its Rust type and, for a list, that of its
/// items.
macro_rules! built_in {
    (atomic { $($atomic:ident $atomic_type:ty;)* } list { $($list:ident $list_type:ty, of $item:ident $item_type:ty;)* }) => {
        /// Checks that a literal is in the lexical space (XSD 1.1 Part 2 section 4.1.4), which no context changes.
        ///
        /// # Errors
        ///
        /// As [`Datatype::validate`].
        pub(crate) fn check(datatype: Datatype, literal: &str) -> Result<(), Error> {
            match datatype {
                $(Datatype::$atomic => check_as::<$atomic_type>(literal),)*
                $(Datatype::$list => check_as::<$list_type>(literal),)*
                Datatype::AnySimpleType | Datatype::AnyAtomicType => check_characters(datatype, literal),
            }
        }

        /// The value of a literal.
        ///
        /// # Errors
        ///
        /// As [`Datatype::parse_in`].
        pub(crate) fn read_value(datatype: Datatype, literal: &str, context: &Context<'_>) -> Result<Value, Error> {
            match datatype {
                $(Datatype::$atomic => read_as::<$atomic_type>(literal, context),)*
                $(Datatype::$list => read_list_as::<$item_type>(datatype, literal, context),)*
                Datatype::AnySimpleType | Datatype::AnyAtomicType => read_several(datatype, literal),
            }
        }

        /// What `then` makes of the value of a literal that is written as nearly every one is. `None` says nothing about the
        /// literal, and a list is always left to [`read_value`].
        ///
        /// The value stays where it is made while `then` looks at it. No context is asked, so a type whose values depend on one has no
        /// common literals.
        pub(crate) fn read_common<R>(datatype: Datatype, literal: &str, then: impl FnOnce(Value) -> R) -> Option<R> {
            match datatype {
                $(Datatype::$atomic => read_common_as::<$atomic_type, R>(literal, then),)*
                $(Datatype::$list)|* | Datatype::AnySimpleType | Datatype::AnyAtomicType => None,
            }
        }

        /// Whether a text is surely a literal and the canonical representation of its value. `false` says nothing about it.
        fn is_canonical(datatype: Datatype, literal: &str) -> bool {
            match datatype {
                $(Datatype::$atomic => is_canonical_as::<$atomic_type>(literal),)*
                $(Datatype::$list => is_canonical_as::<$list_type>(literal),)*
                Datatype::AnySimpleType | Datatype::AnyAtomicType => false,
            }
        }

        /// Checks that a value is in the value space. An atomic value is one of a list when it is one of the item type, because
        /// it equals the list of that one item (XSD 1.1 Part 2 section 2.2.2).
        ///
        /// Whether a document declares an entity is left open here, because a value does not say it.
        ///
        /// # Errors
        ///
        /// Returns [`ValueSpace`](ErrorKind::ValueSpace), with the item type for a list.
        pub(crate) fn check_value(datatype: Datatype, atomic: &Value) -> Result<(), Error> {
            match datatype {
                $(Datatype::$atomic => <$atomic_type>::check_value(atomic),)*
                $(Datatype::$list => check_value(Datatype::$item, atomic),)*
                Datatype::AnySimpleType | Datatype::AnyAtomicType => Ok(()),
            }
        }
    };
}

built_in! {
    atomic {
        String XmlString;
        Boolean bool;
        Decimal Decimal;
        Float Float;
        Double Double;
        Duration Duration;
        DateTime DateTime;
        Time Time;
        Date Date;
        GYearMonth GYearMonth;
        GYear GYear;
        GMonthDay GMonthDay;
        GDay GDay;
        GMonth GMonth;
        HexBinary HexBinary;
        Base64Binary Base64Binary;
        AnyUri AnyUri;
        QName QName;
        Notation Notation;
        NormalizedString NormalizedString;
        Token Token;
        Language Language;
        NmToken NmToken;
        Name Name;
        NcName NcName;
        Id Id;
        IdRef IdRef;
        Entity Entity;
        Integer Integer;
        NonPositiveInteger NonPositiveInteger;
        NegativeInteger NegativeInteger;
        Long i64;
        Int i32;
        Short i16;
        Byte i8;
        NonNegativeInteger NonNegativeInteger;
        UnsignedLong u64;
        UnsignedInt u32;
        UnsignedShort u16;
        UnsignedByte u8;
        PositiveInteger PositiveInteger;
        YearMonthDuration YearMonthDuration;
        DayTimeDuration DayTimeDuration;
        DateTimeStamp DateTimeStamp;
    }
    list {
        NmTokens NmTokens, of NmToken NmToken;
        IdRefs IdRefs, of IdRef IdRef;
        Entities Entities, of Entity Entity;
    }
}

/// Checks a literal of the datatype whose values `T` holds.
#[inline(never)]
fn check_as<T: XsdType>(literal: &str) -> Result<(), Error> {
    T::check(literal, Internal(()))
}

/// Checks a literal of a list, which has one item or more.
#[inline(never)]
pub(crate) fn check_list(list: impl Into<SimpleType>, item_type: Datatype, literal: &str) -> Result<(), Error> {
    each_item(list, literal, |item| check(item_type, item), |(), _| ())
}

/// Reads a literal of the datatype whose values `T` holds.
#[inline(never)]
fn read_as<T: XsdType>(literal: &str, context: &Context<'_>) -> Result<Value, Error> {
    match T::read_common(literal, Internal(()), |value| Ok(value.into())) {
        Some(value) => value,
        None => T::read(literal, context, Internal(())).map(T::into),
    }
}

/// What `then` makes of the value of a common literal of the datatype whose values `T` holds.
#[inline(never)]
fn read_common_as<T: XsdType, R>(literal: &str, then: impl FnOnce(Value) -> R) -> Option<R> {
    T::read_common(literal, Internal(()), |value| then(value.into()))
}

/// Reads a literal of the list whose items `T` holds. The type is chosen once and not again for each item.
#[inline(never)]
fn read_list_as<T: XsdType>(list: Datatype, literal: &str, context: &Context<'_>) -> Result<Value, Error> {
    read_items(list, literal, |item| T::read(item, context, Internal(())).map(Into::<Value>::into)).map(|items| Value::List(items.into()))
}

/// Reads a literal of a list with this built-in item type, which has one item or more.
#[inline(never)]
pub(crate) fn read_list(list: impl Into<SimpleType>, item_type: Datatype, literal: &str, context: &Context<'_>) -> Result<Value, Error> {
    read_items(list, literal, |item| read(item_type, item, context)).map(|items| Value::List(items.into()))
}

/// The value of a literal of an atomic datatype.
///
/// # Errors
///
/// As [`Datatype::parse_in`]. A literal of a list stands for several atomic values, and one of `xs:anySimpleType` or
/// `xs:anyAtomicType` for one of several, so a valid one is reported as [`NoSingleValue`](ErrorKind::NoSingleValue).
pub(crate) fn read(datatype: Datatype, literal: &str, context: &Context<'_>) -> Result<Value, Error> {
    let value = read_value(datatype, literal, context)?;
    if let Value::List(_) = value {
        return Err(Error::new(ErrorKind::NoSingleValue, datatype));
    }
    Ok(value)
}

/// Whether a text is surely the canonical representation of a value that `T` holds.
#[inline(never)]
fn is_canonical_as<T: XsdType>(literal: &str) -> bool {
    T::is_canonical(literal, Internal(()))
}

/// The canonical representation of the value of a literal, which is the literal itself exactly when it is that text.
///
/// # Errors
///
/// As [`Datatype::canonicalize`].
#[inline]
pub(crate) fn canonicalize(datatype: Datatype, literal: &str) -> Result<Cow<'_, str>, Error> {
    if is_canonical(datatype, literal) {
        Ok(Cow::Borrowed(literal))
    } else {
        rewrite(datatype, literal)
    }
}

/// The canonical representation of a literal, which is probably another text, by way of its value.
#[inline(never)]
fn rewrite(datatype: Datatype, literal: &str) -> Result<Cow<'_, str>, Error> {
    if datatype.is_special() || matches!(datatype, Datatype::QName | Datatype::Notation) {
        if datatype != Datatype::Notation {
            check(datatype, literal)?;
        }
        return Err(Error::new(ErrorKind::NoCanonicalForm, datatype));
    }
    read(datatype, literal, &PARTIAL).map(|atomic| canonical(literal, &Text::new(datatype, &atomic)))
}

/// Checks a literal of one of the two special datatypes, whose lexical space is every sequence of XML characters (XSD 1.1
/// Part 2 sections 3.2.1.2 and 3.2.2.2).
fn check_characters(datatype: Datatype, literal: &str) -> Result<(), Error> {
    xml_chars::string(literal).map_err(|fault| Error::lexical(datatype, fault))
}

/// The error for a literal of a special datatype, which stands for several values.
#[cold]
fn read_several(datatype: Datatype, literal: &str) -> Result<Value, Error> {
    check_characters(datatype, literal)?;
    Err(Error::new(ErrorKind::NoSingleValue, datatype))
}

#[cfg(test)]
mod tests {
    use crate::{
        Context,
        Datatype,
        Primitive,
        Value,
        error::ErrorKind,
        name::{NcName, QName},
        numeric::Decimal,
        value::built_in::read,
    };
    use alloc::string::String;

    #[test]
    fn a_literal_has_a_value_of_the_primitive_datatype() {
        let context = Context::new().namespace("p", "http://example.org/").unparsed_entity("a");
        for datatype in Datatype::all().into_iter().filter(|datatype| datatype.primitive() == Some(Primitive::String)) {
            let text = Value::from(NcName::from_checked(String::from("a")));
            assert_eq!(read(datatype, "a", &context), Ok(text), "{datatype}");
            assert_eq!(
                read(datatype, "\0", &context).map_err(|error| error.kind()),
                Err(ErrorKind::Lexical),
                "{datatype}"
            );
        }
        for datatype in Datatype::all().into_iter().filter(|datatype| datatype.primitive() == Some(Primitive::Decimal)) {
            let literal = if matches!(datatype, Datatype::NonPositiveInteger | Datatype::NegativeInteger) {
                "-7"
            } else {
                "+7"
            };
            let number = literal.parse::<Decimal>().map(Value::from);
            assert_eq!(read(datatype, literal, &context), number, "{datatype}");
        }
        assert_eq!(read(Datatype::QName, "p:a", &context), QName::new("http://example.org/", "a").map(Value::from));
    }

    #[test]
    fn a_literal_without_one_atomic_value_is_no_value() {
        let context = Context::new().unparsed_entity("a");
        let kind = |datatype, literal| read(datatype, literal, &context).map_err(|error| error.kind());
        for datatype in [
            Datatype::AnySimpleType,
            Datatype::AnyAtomicType,
            Datatype::NmTokens,
            Datatype::IdRefs,
            Datatype::Entities,
        ] {
            assert_eq!(kind(datatype, "a"), Err(ErrorKind::NoSingleValue), "{datatype}");
            assert_eq!(kind(datatype, "\0"), Err(ErrorKind::Lexical), "{datatype}");
        }
        assert_eq!(kind(Datatype::Notation, "a"), Err(ErrorKind::NotationNotEnumerated));
    }
}
