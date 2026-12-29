//! Which of the relations of the Recommendation a Rust type has.

use std::{hash::Hash, marker::PhantomData};
use xsd_rs::{
    Datatype,
    TypedValue,
    Value,
    XsdType,
    binary::{Base64Binary, HexBinary},
    facet::Ordered,
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, Notation, QName},
    numeric::{Decimal, Double, Float, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
    temporal::{Date, DateTime, DateTimeStamp, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time, YearMonthDuration},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The answer for a type without the trait.
trait Otherwise {
    /// Whether the type has the trait.
    const ANSWER: bool = false;
}

/// Writes the question whether a type has a trait. The constant of the question hides that of `Otherwise` where its
/// bound holds.
macro_rules! question {
    ($question:ident: $trait:ident) => {
        struct $question<T>(PhantomData<T>);

        impl<T: $trait> $question<T> {
            const ANSWER: bool = true;
        }

        impl<T> Otherwise for $question<T> {}
    };
}

question!(HasEq: Eq);
question!(HasHash: Hash);
question!(HasOrd: Ord);
question!(HasPartialOrd: PartialOrd);
question!(HasPartialEq: PartialEq);

#[test]
fn val_22_two_typed_values_are_not_compared() {
    assert_eq!((HasPartialEq::<TypedValue>::ANSWER, HasPartialEq::<Value>::ANSWER), (false, true));
    let typed = |datatype: Datatype| datatype.parse_typed("7").unwrap();
    let (byte, integer) = (typed(Datatype::Byte), typed(Datatype::Integer));
    assert_eq!((byte.value() == integer.value(), byte.simple_type() == integer.simple_type()), (true, false));
}

#[test]
fn rel_3_nan_does_not_equal_itself() {
    let (float, double) = (Float::new(f32::NAN), Double::new(f64::NAN));
    assert!(float != float && double != double);
    assert_eq!((HasEq::<Float>::ANSWER, HasEq::<Double>::ANSWER), (false, false));
}

/// Asserts for each type that it has `Eq` and `Hash` where its equality is reflexive, `Ord` where its order is total,
/// and `PartialOrd` where the Recommendation prescribes an order.
macro_rules! assert_relations {
    ($([$($type:ty),*] $is_reflexive:literal $is_total:literal;)*) => {
        $($(
            assert_eq!((HasEq::<$type>::ANSWER, HasHash::<$type>::ANSWER), ($is_reflexive, $is_reflexive), "{}", <$type>::DATATYPE);
            assert_eq!(HasOrd::<$type>::ANSWER, $is_total, "{}", <$type>::DATATYPE);
            assert_eq!(HasPartialOrd::<$type>::ANSWER, <$type>::DATATYPE.ordered() != Some(Ordered::False), "{}", <$type>::DATATYPE);
        )*)*
    };
}

#[test]
fn rel_7_a_type_has_the_traits_that_its_relations_allow() {
    assert_relations! {
        [Decimal, Integer, NonPositiveInteger, NegativeInteger, NonNegativeInteger, PositiveInteger] true true;
        [Float, Double] false false;
        [DateTime, Date, Time, GYearMonth, GYear, GMonthDay, GDay, GMonth, Duration] true false;
        [DateTimeStamp, YearMonthDuration, DayTimeDuration] true true;
        [XmlString, NormalizedString, Token, Language, AnyUri, HexBinary, Base64Binary] true false;
        [Name, NcName, NmToken, NmTokens, Id, IdRef, IdRefs, Entity, Entities, QName, Notation] true false;
    }
}

/// Asserts for each type that neither the Recommendation nor the type itself gives an order to its values.
macro_rules! assert_without_order {
    ($($type:ty),*) => {
        $(
            assert_eq!(<$type>::DATATYPE.ordered(), Some(Ordered::False), "{}", <$type>::DATATYPE);
            assert_eq!((HasPartialOrd::<$type>::ANSWER, HasOrd::<$type>::ANSWER), (false, false), "{}", <$type>::DATATYPE);
        )*
    };
}

#[test]
fn str_5_no_type_of_texts_has_an_order() {
    assert_without_order!(XmlString);
}

#[test]
fn bin_2_no_type_of_octets_has_an_order() {
    assert_without_order!(HexBinary, Base64Binary);
}

#[test]
fn uri_6_no_reference_comes_before_another() {
    assert_without_order!(AnyUri);
}

#[test]
fn qn_11_no_qualified_name_comes_before_another() {
    assert_without_order!(QName, Notation);
}
