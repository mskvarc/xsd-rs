//! Which types, traits, conversions and constants exist. Most of it is checked when this file compiles.

use iri_rs::Iri;
use std::{
    any::type_name,
    borrow::Borrow,
    error,
    fmt::{Debug, Display},
    hash::Hash,
    ops::Deref,
    panic::{RefUnwindSafe, UnwindSafe},
    str::FromStr,
};
use xsd_rs::{
    Context,
    Datatype,
    Error,
    List,
    Primitive,
    SimpleType,
    TypedValue,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    definition::{Assertion, Assessment, DefinitionError, DefinitionErrorKind, FacetValue, Limits, Restriction},
    error::{ErrorKind, Limit, Reason, Rejected, UnknownDatatype},
    facet::{Cardinality, ExplicitTimezone, FacetKind, Facets, Ordered, Pattern, Variety, WhiteSpace},
    key::{EqualityKey, IdentityKey},
    literal::{Lexical, LexicalBuf},
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, TimezoneOffset, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// Calls a function with a type parameter for each of the types.
macro_rules! for_each {
    ($check:ident: $($type:ty),* $(,)?) => {
        [$($check::<$type>()),*]
    };
}

/// The datatype of a type that converts to a [`Value`] and to a [`TypedValue`], and back from a [`Value`].
fn datatype<T>() -> Datatype
where
    T: XsdType + Into<TypedValue>,
{
    T::DATATYPE
}

#[test]
fn every_datatype_with_values_has_one_rust_type() {
    let datatypes = for_each![datatype:
        XmlString, bool, Decimal, Float, Double, Duration, DateTime, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth, HexBinary, Base64Binary, AnyUri, QName,
        Notation, NormalizedString, Token, Language, NmToken, NmTokens, Name, NcName, Id, IdRef, IdRefs, Entity, Entities, Integer, NonPositiveInteger,
        NegativeInteger, i64, i32, i16, i8, NonNegativeInteger, u64, u32, u16, u8, PositiveInteger, YearMonthDuration, DayTimeDuration, DateTimeStamp,
    ];
    let expected = Datatype::all().into_iter().filter(|datatype| !datatype.is_special());
    assert_eq!(datatypes.to_vec(), expected.collect::<Vec<_>>());
}

/// A type that threads share and that survives a panic.
fn every_type<T: Debug + Send + Sync + Unpin + UnwindSafe + RefUnwindSafe>() {}

/// A type that a caller can copy with `clone`.
fn cloned<T: Clone>() {}

/// A type that never allocates.
fn copied<T: Copy>() {}

/// A type whose equality is reflexive and agrees with its hash.
fn a_map_key<T: Eq + Hash>() {}

/// A type with a total order.
fn sorted<T: Ord>() {}

/// A type with a partial order.
fn compared<T: PartialOrd>() {}

/// A type that reads a literal without a context.
fn read_from_text<T: FromStr<Err = Error>>() {}

/// A type that holds one text and compares with others.
fn text<T>()
where
    T: Deref<Target = str> + AsRef<str> + Borrow<str> + Display + Into<String> + PartialEq<str> + for<'a> PartialEq<&'a str> + PartialEq<String>,
    T: TryFrom<String, Error = Rejected> + for<'a> TryFrom<&'a str, Error = Error>,
{
}

/// A type that holds octets.
fn octets<T: Deref<Target = [u8]> + AsRef<[u8]> + Borrow<[u8]> + From<Vec<u8>> + Into<Vec<u8>>>() {}

/// An error.
fn error_type<T: error::Error + Clone + PartialEq>() {}

#[test]
fn the_types_implement_these_traits() {
    for_each![every_type:
        Assessment, Context<'static>, Datatype, Error, Lexical<'static, Date>, LexicalBuf<Date>, List, Primitive, SimpleType, TypedValue, Value, Assertion,
        DefinitionError, DefinitionErrorKind, FacetValue, Limits, Restriction<'static>, ErrorKind, Limit, Reason, Rejected, UnknownDatatype, Facets, Pattern, EqualityKey, IdentityKey,
        XmlString, Decimal, Float, Double, Duration, DateTime, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth, HexBinary, Base64Binary, AnyUri, QName,
        Notation, NormalizedString, Token, Language, NmToken, NmTokens, Name, NcName, Id, IdRef, IdRefs, Entity, Entities, Integer, NonPositiveInteger,
        NegativeInteger, NonNegativeInteger, PositiveInteger, YearMonthDuration, DayTimeDuration, DateTimeStamp, TimezoneOffset,
    ];
    for_each![cloned: Assessment, Context<'static>, Error, Reason, LexicalBuf<Date>, List, SimpleType, TypedValue, Value, Assertion, FacetValue, Limits, Restriction<'static>];
    for_each![copied:
        Datatype, Primitive, Lexical<'static, Date>, Variety, Ordered, Cardinality, WhiteSpace, ExplicitTimezone, FacetKind, ErrorKind, Limit, DefinitionErrorKind, UnknownDatatype,
        Float, Double, Duration, YearMonthDuration, DayTimeDuration, DateTime, DateTimeStamp, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth, TimezoneOffset,
    ];
    for_each![a_map_key:
        Datatype, Primitive, FacetKind, ErrorKind, Limit, SimpleType, Lexical<'static, Double>, LexicalBuf<Double>, EqualityKey, IdentityKey, XmlString, Decimal,
        Duration, DateTime, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth, HexBinary, Base64Binary, AnyUri, QName, Notation, NormalizedString, Token, Language,
        NmToken, NmTokens, Name, NcName, Id, IdRef, IdRefs, Entity, Entities, Integer, NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger,
        YearMonthDuration, DayTimeDuration, DateTimeStamp, TimezoneOffset,
    ];
    for_each![sorted:
        Decimal, Integer, NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger, YearMonthDuration, DayTimeDuration, DateTimeStamp, EqualityKey,
        IdentityKey, Datatype, Primitive,
    ];
    for_each![compared: Value, Float, Double, Duration, DateTime, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth];
    for_each![read_from_text:
        XmlString, Decimal, Float, Double, Duration, DateTime, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth, HexBinary, Base64Binary, AnyUri,
        NormalizedString, Token, Language, NmToken, NmTokens, Name, NcName, Id, IdRef, IdRefs, Integer, NonPositiveInteger, NegativeInteger, NonNegativeInteger,
        PositiveInteger, YearMonthDuration, DayTimeDuration, DateTimeStamp, LexicalBuf<Date>,
    ];
    for_each![text: XmlString, NormalizedString, Token, Language, NmToken, Name, NcName, Id, IdRef, AnyUri];
    for_each![octets: HexBinary, Base64Binary];
    for_each![error_type: Error, Rejected, DefinitionError, UnknownDatatype];
}

/// The conversions between the numbers of Rust and a type of numbers.
macro_rules! assert_numbers {
    ($type:ident: $($from:ty),*; $($into:ty),*) => {
        $(assert_eq!($type::from(<$from>::MAX).to_string(), <$from>::MAX.to_string());)*
        $(
            assert_eq!(<$into>::try_from(&$type::from(7_u8)), Ok(7));
            assert_eq!(<$into>::try_from($type::from(7_u8)), Ok(7));
        )*
    };
}

#[test]
fn the_numbers_convert_from_and_to_the_integers_of_rust() {
    assert_numbers!(Decimal: i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize; i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
    assert_numbers!(Integer: i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize; i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
}

/// Constants that a caller can write.
const IRI: Iri<&'static str> = Datatype::Date.iri();
/// The names of the primitive datatypes.
const NAME: &str = Primitive::Date.name();
/// Every datatype and every primitive one.
const ALL: ([Datatype; 49], [Primitive; 19]) = (Datatype::all(), Primitive::all());
/// The place of a datatype in the hierarchy.
const PLACE: (Option<Datatype>, Option<Primitive>, bool) = (
    Datatype::Byte.base_type(),
    Datatype::Byte.primitive(),
    Datatype::Byte.is_derived_from(Datatype::Integer),
);
/// A datatype whose values are numbers.
const NUMERIC: Option<bool> = <u8 as XsdType>::DATATYPE.numeric();
/// An offset, and the one of UTC.
const OFFSETS: (Option<TimezoneOffset>, TimezoneOffset) = (TimezoneOffset::from_minutes(60), TimezoneOffset::UTC);
/// Two numbers.
const NUMBERS: (Float, Double) = (Float::new(0.5), Double::new(0.5));
/// Limits for the definitions of strangers.
const LIMITS: Limits = Limits::new()
    .pattern_size(1)
    .assertion_steps(1)
    .assertion_items(1)
    .assertion_built_text(1)
    .assertion_digits(1)
    .assertion_backtracking_steps(1);
/// The context that knows nothing.
const UNKNOWN: Context<'static> = Context::partial();
/// The facets, the name of one and the IRI of one.
const FACETS: ([FacetKind; 14], &str, Iri<&'static str>) = (FacetKind::all(), FacetKind::Pattern.name(), FacetKind::Pattern.iri());
/// The names of a value of `whiteSpace` and of one of `explicitTimezone`.
const VALUES: (&str, &str) = (WhiteSpace::Collapse.name(), ExplicitTimezone::Required.name());
/// A limit for the tests of strangers.
const LENGTH: Limits = Limits::new().assertion_test_length(1);

#[test]
fn constants_hold_these_items() {
    assert_eq!((IRI.as_str(), NAME), ("http://www.w3.org/2001/XMLSchema#date", "date"));
    assert_eq!((ALL.0.len(), ALL.1.len()), (49, 19));
    assert_eq!(PLACE, (Some(Datatype::Short), Some(Primitive::Decimal), true));
    assert_eq!(NUMERIC, Some(true));
    assert_eq!((OFFSETS.0.map(TimezoneOffset::minutes), OFFSETS.1.minutes()), (Some(60), 0));
    assert_eq!((NUMBERS.0.get().to_bits(), NUMBERS.1.get().to_bits()), (0.5_f32.to_bits(), 0.5_f64.to_bits()));
    assert!(Datatype::Date.restrict().limits(LIMITS).pattern("a").build().is_err());
    assert!(Datatype::QName.parse_in("p:a", &UNKNOWN).is_err());
    assert_eq!((FACETS.0.len(), FACETS.1), (14, "pattern"));
    assert_eq!(FACETS.2.as_str(), "http://www.w3.org/2001/XMLSchema#pattern");
    assert_eq!(VALUES, ("collapse", "required"));
    assert!(Datatype::Date.restrict().limits(LENGTH).assertion("1 = 1").build().is_err());
}

/// A context for a shorter life.
fn shorter_context<'s>(context: Context<'static>) -> Context<'s> {
    context
}

/// A restriction for a shorter life.
fn shorter_restriction<'s>(restriction: Restriction<'static>) -> Restriction<'s> {
    restriction
}

/// A literal for a shorter life.
fn shorter_literal<'s>(literal: Lexical<'static, Date>) -> Lexical<'s, Date> {
    literal
}

#[test]
fn what_borrows_for_long_fits_where_a_shorter_life_is_asked_for() {
    let text = String::from("http://example.org/ 2002-10-10");
    let (name, date) = text.split_once(' ').unwrap();
    let context = shorter_context(Context::new()).namespace("p", name);
    assert!(Datatype::QName.parse_in("p:a", &context).is_ok());
    let restrictions = [shorter_restriction(Datatype::QName.restrict()), Datatype::QName.restrict_in(&context)];
    assert_eq!(restrictions.len(), 2);
    let literals = [shorter_literal(Lexical::new("2002-10-11").unwrap()), Lexical::new(date).unwrap()];
    assert_eq!(literals.map(|literal| literal.as_str()), ["2002-10-11", "2002-10-10"]);
}

/// A number for each variant of an enum that never gets another one. A new variant would not compile here.
macro_rules! closed {
    ($($name:ident: $type:ident { $($variant:ident)* })*) => {
        $(
            /// Whether the value has a variant of the list, which holds for every one.
            fn $name(value: $type) -> bool {
                match value {
                    $($type::$variant)|* => true,
                }
            }
        )*
    };
}

closed! {
    is_variety: Variety { Atomic List Union }
    is_ordered: Ordered { False Partial Total }
    is_cardinality: Cardinality { Finite CountablyInfinite }
    is_white_space: WhiteSpace { Preserve Replace Collapse }
    is_explicit_timezone: ExplicitTimezone { Optional Required Prohibited }
    is_facet_kind: FacetKind {
        Length MinLength MaxLength Pattern Enumeration WhiteSpace MaxInclusive MaxExclusive MinInclusive MinExclusive TotalDigits FractionDigits Assertions
        ExplicitTimezone
    }
    is_primitive: Primitive {
        String Boolean Decimal Float Double Duration DateTime Time Date GYearMonth GYear GMonthDay GDay GMonth HexBinary Base64Binary AnyUri QName Notation
    }
    is_datatype: Datatype {
        AnySimpleType AnyAtomicType String Boolean Decimal Float Double Duration DateTime Time Date GYearMonth GYear GMonthDay GDay GMonth HexBinary Base64Binary
        AnyUri QName Notation NormalizedString Token Language NmToken NmTokens Name NcName Id IdRef IdRefs Entity Entities Integer NonPositiveInteger NegativeInteger
        Long Int Short Byte NonNegativeInteger UnsignedLong UnsignedInt UnsignedShort UnsignedByte PositiveInteger YearMonthDuration DayTimeDuration DateTimeStamp
    }
}

/// The primitive datatype of a value, by a match that names every variant with the type that it holds.
fn primitive(value: &Value) -> Option<Primitive> {
    Some(match value {
        Value::String(XmlString { .. }) => Primitive::String,
        Value::Boolean(true | false) => Primitive::Boolean,
        Value::Decimal(Decimal { .. }) => Primitive::Decimal,
        Value::Float(Float { .. }) => Primitive::Float,
        Value::Double(Double { .. }) => Primitive::Double,
        Value::Duration(Duration { .. }) => Primitive::Duration,
        Value::DateTime(DateTime { .. }) => Primitive::DateTime,
        Value::Time(Time { .. }) => Primitive::Time,
        Value::Date(Date { .. }) => Primitive::Date,
        Value::GYearMonth(GYearMonth { .. }) => Primitive::GYearMonth,
        Value::GYear(GYear { .. }) => Primitive::GYear,
        Value::GMonthDay(GMonthDay { .. }) => Primitive::GMonthDay,
        Value::GDay(GDay { .. }) => Primitive::GDay,
        Value::GMonth(GMonth { .. }) => Primitive::GMonth,
        Value::HexBinary(HexBinary { .. }) => Primitive::HexBinary,
        Value::Base64Binary(Base64Binary { .. }) => Primitive::Base64Binary,
        Value::AnyUri(AnyUri { .. }) => Primitive::AnyUri,
        Value::QName(QName { .. }) => Primitive::QName,
        Value::Notation(Notation { .. }) => Primitive::Notation,
        Value::List(List { .. }) => return None,
    })
}

#[test]
fn nine_enums_never_get_another_variant() {
    assert!(is_variety(Variety::Atomic) && is_ordered(Ordered::Total) && is_cardinality(Cardinality::Finite));
    assert!(is_white_space(WhiteSpace::Collapse) && is_explicit_timezone(ExplicitTimezone::Optional));
    assert!(FacetKind::all().into_iter().all(is_facet_kind) && Primitive::all().into_iter().all(is_primitive));
    assert!(Datatype::all().into_iter().all(is_datatype));
    assert_eq!(primitive(&Value::from(1)), Some(Primitive::Decimal));
    assert_eq!(primitive(&Value::from(xsd_rs::parse::<NmTokens>("a b").unwrap())), None);
}

#[test]
fn no_item_of_a_list_is_a_list() {
    let numbers = |numbers: &[u8]| numbers.iter().copied().map(Value::from).collect::<Vec<_>>();
    let nested = || {
        vec![
            Value::from(1_u8),
            Value::from(List::from(numbers(&[2, 3]))),
            Value::from(List::from(Vec::new())),
        ]
    };
    let mut extended = List::from(Vec::new());
    extended.extend(nested());
    for list in [List::from(nested()), nested().into_iter().collect(), extended] {
        assert!(list.iter().all(|item| item.primitive() == Some(Primitive::Decimal)));
        assert_eq!(list[..], numbers(&[1, 2, 3]));
    }
}

/// Asserts that a number of Rust is the value of this literal, and that the value gives the number back.
macro_rules! assert_value {
    ($($number:expr, $type:ty, $datatype:ident, $literal:literal;)*) => {
        $(
            let value = Datatype::$datatype.parse($literal).unwrap();
            assert!(Value::from($number).identical(&value));
            assert!(TypedValue::from($number).value().identical(&value) && TypedValue::from($number).nearest_built_in() == Datatype::$datatype);
            assert_eq!((<$type>::try_from(&value), <$type>::try_from(value.clone())), (Ok($number), Ok($number)));
        )*
    };
}

#[test]
fn a_number_of_rust_becomes_a_value_and_comes_back() {
    assert_value! {
        0.1_f64, f64, Double, "0.1";
        0.1_f32, f32, Float, "0.1";
        -7_i128, i128, Integer, "-7";
        u128::MAX, u128, Integer, "340282366920938463463374607431768211455";
        -7_isize, isize, Integer, "-7";
        7_usize, usize, Integer, "7";
    }
}

/// The name of a type that converts into a facet value, as a reference to it does. That this function compiles is the proof.
fn converts<T: Into<FacetValue>>() -> &'static str
where
    for<'a> &'a T: Into<FacetValue>,
{
    type_name::<T>()
}

#[test]
fn these_types_convert_into_a_facet_value() {
    let texts_and_numbers = for_each![converts:
        &str, String, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, bool,
    ];
    let values = for_each![converts:
        Value, List, XmlString, NormalizedString, Token, Language, NmToken, NmTokens, Name, NcName, Id, IdRef, IdRefs, Entity, Entities, Decimal, Integer,
        NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger, Float, Double, Duration, YearMonthDuration, DayTimeDuration, DateTime,
        DateTimeStamp, Time, Date, GYearMonth, GYear, GMonthDay, GDay, GMonth, HexBinary, Base64Binary, AnyUri, QName, Notation,
    ];
    assert!(texts_and_numbers.into_iter().chain(values).all(|name| !name.is_empty()));
    // The special numbers of Rust are written as XSD writes them.
    let step = Datatype::Double.restrict().enumeration([f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 0.5]);
    let special = step.build().unwrap();
    assert!(["INF", "-INF", "NaN", "0.5"].into_iter().all(|literal| special.validate(literal).is_ok()));
}
