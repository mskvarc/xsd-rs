//! The conversions between the typed values and a value of any datatype.

use crate::{
    Datatype,
    Error,
    List,
    Primitive,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    error::{
        ErrorKind,
        Rejected,
        cause::{Declaration, Requirement},
    },
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{
        Decimal,
        Double,
        Float,
        Integer,
        NegativeInteger,
        NonNegativeInteger,
        NonPositiveInteger,
        PositiveInteger,
        conversion::{FromDecimal, not_held},
    },
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    text_value,
    uri::AnyUri,
};
use alloc::{vec, vec::Vec};

/// A type whose values are some of those that one variant of [`Value`] holds, or all of them.
pub(super) trait FromAtomic: XsdType {
    /// Checks that an atomic value, such as an item of a list, is one of the type, without a copy of it.
    ///
    /// Whether a document declares an entity is left open here, because a value does not say it.
    ///
    /// # Errors
    ///
    /// Returns [`ValueSpace`](ErrorKind::ValueSpace) for every other value.
    fn check_value(atomic: &Value) -> Result<(), Error>;
}

/// The error of an atomic datatype for a value of another primitive datatype than its own, or for a list, which has none.
#[cold]
fn of_other_kind(datatype: Datatype, primitive: Option<Primitive>) -> Error {
    let requirement = primitive.map_or(Requirement::OneItem, Requirement::OtherPrimitive);
    Error::because(ErrorKind::ValueSpace, datatype, requirement)
}

/// Checks a number for an integer type of Rust.
fn check_native<T: for<'a> TryFrom<&'a Decimal, Error = Error>>(number: &Decimal) -> Result<(), Error> {
    T::try_from(number).map(|_| ())
}

/// Checks a number for an integer type without a limit on one side.
fn check_integer<T: XsdType + FromDecimal>(number: &Decimal) -> Result<(), Error> {
    if T::holds(number) { Ok(()) } else { Err(not_held(T::DATATYPE)) }
}

/// Checks a value of a type that is copied for the type of a derived datatype.
fn check_copy<P: Copy, T: TryFrom<P, Error = Error>>(value: &P) -> Result<(), Error> {
    T::try_from(*value).map(|_| ())
}

/// The step from a text to a type that does not hold every text.
fn text<T: TryFrom<XmlString, Error = Rejected>>(text: XmlString) -> Result<T, Error> {
    T::try_from(text).map_err(Error::from)
}

/// The step from a name to an entity, which needs a context to say that the name is declared.
fn entity(name: &XmlString) -> Result<Entity, Error> {
    text_value::check::<Entity>(name)?;
    Err(Error::because(ErrorKind::NeedsContext, Datatype::Entity, Declaration::UnparsedEntity))
}

/// The item of a list that has one item alone, which equals the list.
///
/// # Errors
///
/// Returns the error of the datatype for any other list and for an atomic value of another primitive datatype.
fn only_item(datatype: Datatype, value: Value) -> Result<Value, Error> {
    let primitive = value.primitive();
    <[Value; 1]>::try_from(into_items(value))
        .ok()
        .filter(|_| primitive.is_none())
        .map(|[item]| item)
        .ok_or_else(|| of_other_kind(datatype, primitive))
}

/// The items of a list, or the atomic value alone.
fn into_items(value: Value) -> Vec<Value> {
    if let Value::List(list) = value { list.into() } else { vec![value] }
}

/// The items of a list as values of their type. One that is not a value of it is told before a name that needs a context.
fn typed_items<T: FromAtomic>(items: Vec<Value>) -> Result<Vec<T>, Error> {
    items.iter().try_for_each(T::check_value).map_err(Error::without_place)?;
    items.into_iter().map(T::try_from).collect()
}

/// Writes the conversions of each atomic type, by its datatype and the variant that holds its values.
///
/// The types under `whole` are those of the primitive datatypes. A row under `part` ends in the check of a value of the
/// variant and the step from it to a value of the type.
macro_rules! atomic {
    (
        whole { $($whole:ty, $primitive:ident;)* }
        part { $($part:ty, $datatype:ident => $variant:ident, $check:expr, $step:expr;)* }
    ) => {
        $(atomic!(@ $whole, $primitive => $primitive, |_| Ok(()), Ok);)*
        $(atomic!(@ $part, $datatype => $variant, $check, $step);)*
    };
    (@ $type:ty, $datatype:ident => $variant:ident, $check:expr, $step:expr) => {
        /// The same value. [`TypedValue`](crate::TypedValue) also keeps the datatype.
        impl From<$type> for Value {
            fn from(value: $type) -> Value {
                Value::$variant(value.into())
            }
        }

        impl FromAtomic for $type {
            fn check_value(atomic: &Value) -> Result<(), Error> {
                if let Value::$variant(value) = atomic { $check(value) } else { Err(of_other_kind(Datatype::$datatype, atomic.primitive())) }
            }
        }

        /// The same value, if the type has it. A list of one item counts as that item.
        impl TryFrom<Value> for $type {
            type Error = Error;

            fn try_from(value: Value) -> Result<$type, Error> {
                if let Value::$variant(value) = value {
                    $step(value)
                } else {
                    <$type>::try_from(only_item(Datatype::$datatype, value)?)
                }
            }
        }

        /// The same value, as for an owned [`Value`]. A refused value isn't copied.
        impl TryFrom<&Value> for $type {
            type Error = Error;

            fn try_from(value: &Value) -> Result<$type, Error> {
                let [atomic] = value.items() else {
                    return Err(of_other_kind(Datatype::$datatype, None));
                };
                <$type>::check_value(atomic)?;
                <$type>::try_from(atomic.clone())
            }
        }
    };
}

/// Writes the conversions of each list type, by the type of its items.
macro_rules! list {
    ($($type:ident of $item:ident;)*) => {
        $(
            /// The items as values of any datatype.
            impl From<$type> for List {
                fn from(list: $type) -> List {
                    list.into_iter().map(Value::from).collect()
                }
            }

            /// The same value. [`TypedValue`](crate::TypedValue) also keeps the datatype.
            impl From<$type> for Value {
                fn from(list: $type) -> Value {
                    Value::List(List::from(list))
                }
            }

            /// The same value, if the type has it. An atomic value counts as a list of that one item.
            impl TryFrom<Value> for $type {
                type Error = Error;

                fn try_from(value: Value) -> Result<$type, Error> {
                    $type::try_from(typed_items::<$item>(into_items(value))?)
                }
            }

            /// The same value, as for an owned [`Value`].
            impl TryFrom<&Value> for $type {
                type Error = Error;

                fn try_from(value: &Value) -> Result<$type, Error> {
                    $type::try_from(value.clone())
                }
            }
        )*
    };
}

atomic! {
    whole {
        XmlString, String;
        bool, Boolean;
        Decimal, Decimal;
        Float, Float;
        Double, Double;
        Duration, Duration;
        DateTime, DateTime;
        Time, Time;
        Date, Date;
        GYearMonth, GYearMonth;
        GYear, GYear;
        GMonthDay, GMonthDay;
        GDay, GDay;
        GMonth, GMonth;
        HexBinary, HexBinary;
        Base64Binary, Base64Binary;
        AnyUri, AnyUri;
        QName, QName;
        Notation, Notation;
    }
    part {
        NormalizedString, NormalizedString => String, text_value::check::<NormalizedString>, text;
        Token, Token => String, text_value::check::<Token>, text;
        Language, Language => String, text_value::check::<Language>, text;
        NmToken, NmToken => String, text_value::check::<NmToken>, text;
        Name, Name => String, text_value::check::<Name>, text;
        NcName, NcName => String, text_value::check::<NcName>, text;
        Id, Id => String, text_value::check::<Id>, text;
        IdRef, IdRef => String, text_value::check::<IdRef>, text;
        Entity, Entity => String, text_value::check::<Entity>, |name| entity(&name);
        Integer, Integer => Decimal, check_integer::<Integer>, Integer::try_from;
        NonPositiveInteger, NonPositiveInteger => Decimal, check_integer::<NonPositiveInteger>, NonPositiveInteger::try_from;
        NegativeInteger, NegativeInteger => Decimal, check_integer::<NegativeInteger>, NegativeInteger::try_from;
        NonNegativeInteger, NonNegativeInteger => Decimal, check_integer::<NonNegativeInteger>, NonNegativeInteger::try_from;
        PositiveInteger, PositiveInteger => Decimal, check_integer::<PositiveInteger>, PositiveInteger::try_from;
        i64, Long => Decimal, check_native::<i64>, i64::try_from;
        i32, Int => Decimal, check_native::<i32>, i32::try_from;
        i16, Short => Decimal, check_native::<i16>, i16::try_from;
        i8, Byte => Decimal, check_native::<i8>, i8::try_from;
        u64, UnsignedLong => Decimal, check_native::<u64>, u64::try_from;
        u32, UnsignedInt => Decimal, check_native::<u32>, u32::try_from;
        u16, UnsignedShort => Decimal, check_native::<u16>, u16::try_from;
        u8, UnsignedByte => Decimal, check_native::<u8>, u8::try_from;
        YearMonthDuration, YearMonthDuration => Duration, check_copy::<Duration, YearMonthDuration>, YearMonthDuration::try_from;
        DayTimeDuration, DayTimeDuration => Duration, check_copy::<Duration, DayTimeDuration>, DayTimeDuration::try_from;
        DateTimeStamp, DateTimeStamp => DateTime, check_copy::<DateTime, DateTimeStamp>, DateTimeStamp::try_from;
    }
}

list! {
    NmTokens of NmToken;
    IdRefs of IdRef;
    Entities of Entity;
}

/// Writes the conversions of each number of Rust that is not the type of a datatype, by the type of this crate that holds it and
/// the step back from that.
macro_rules! number {
    ($($number:ident is $datatype:literal, $type:ident, $back:expr;)*) => {
        $(
            #[doc = concat!("A value of `", $datatype, "`.")]
            impl From<$number> for Value {
                fn from(number: $number) -> Value {
                    Value::from($type::from(number))
                }
            }

            #[doc = concat!("The number in a value of `", $datatype, "`. Any other value is refused.")]
            impl TryFrom<Value> for $number {
                type Error = Error;

                fn try_from(value: Value) -> Result<$number, Error> {
                    $type::try_from(value).and_then($back)
                }
            }

            #[doc = concat!("The number in a value of `", $datatype, "`. Any other value is refused.")]
            impl TryFrom<&Value> for $number {
                type Error = Error;

                fn try_from(value: &Value) -> Result<$number, Error> {
                    $type::try_from(value).and_then($back)
                }
            }
        )*
    };
}

number! {
    f64 is "xs:double", Double, |number| Ok(number.get());
    f32 is "xs:float", Float, |number| Ok(number.get());
    i128 is "xs:integer", Integer, i128::try_from;
    u128 is "xs:integer", Integer, u128::try_from;
    isize is "xs:integer", Integer, isize::try_from;
    usize is "xs:integer", Integer, usize::try_from;
}

impl From<List> for Value {
    fn from(list: List) -> Value {
        Value::List(list)
    }
}
