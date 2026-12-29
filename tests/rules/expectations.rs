//! What a rule expects of the literals and the values of a type.

use std::{cmp::Ordering, fmt::Debug};
use xsd_rs::{
    Error,
    XsdType,
    error::{ErrorKind, Limit},
    literal::Lexical,
};

/// The value of a literal of `T`.
pub(crate) fn read<T: XsdType>(literal: &str) -> T {
    xsd_rs::parse(literal).unwrap_or_else(|error| panic!("{literal:?} is {error}"))
}

/// Asserts that each text is a literal of `T`, whether or not the crate holds its value.
pub(crate) fn assert_literals<T: XsdType>(texts: &[&str]) {
    for text in texts {
        assert!(Lexical::<T>::new(text).is_ok(), "{text:?} as {}", T::DATATYPE);
    }
}

/// Asserts that no text is a literal of `T`, and the byte at which each is refused.
pub(crate) fn assert_refused<T: Debug + XsdType>(texts: &[(&str, usize)]) {
    for (text, position) in texts {
        let error = xsd_rs::parse::<T>(text).unwrap_err();
        assert_eq!(
            (error.kind(), error.position()),
            (ErrorKind::Lexical, Some(*position)),
            "{text:?} as {}",
            T::DATATYPE
        );
        assert_eq!(*error.simple_type(), T::DATATYPE);
        assert_eq!(Lexical::<T>::new(text).unwrap_err(), error);
    }
}

/// Asserts that the two literals of each pair have identical values of `T`, and that the second one is their text.
pub(crate) fn assert_canonical<T: XsdType>(pairs: &[(&str, &str)]) {
    for (literal, canonical) in pairs {
        let value = read::<T>(literal);
        assert_eq!(value.to_string(), *canonical, "{literal:?}");
        assert!(value.identical(&read(canonical)), "{literal:?}");
    }
}

/// The first value is less than the second.
pub(crate) const LESS: Option<Ordering> = Some(Ordering::Less);
/// The two values are equal.
pub(crate) const EQUAL: Option<Ordering> = Some(Ordering::Equal);
/// The first value is greater than the second.
pub(crate) const GREATER: Option<Ordering> = Some(Ordering::Greater);
/// The two values are neither equal nor ordered.
pub(crate) const INCOMPARABLE: Option<Ordering> = None;

/// Asserts the order of the values of `T` that the two literals of each case have, in both directions.
pub(crate) fn assert_order<T: PartialOrd + XsdType>(cases: &[(&str, Option<Ordering>, &str)]) {
    for (literal, order, other) in cases {
        let (value, other_value) = (read::<T>(literal), read::<T>(other));
        assert_eq!(value.partial_cmp(&other_value), *order, "{literal} and {other}");
        assert_eq!(other_value.partial_cmp(&value), order.map(Ordering::reverse), "{other} and {literal}");
        assert_eq!(value == other_value, *order == EQUAL, "{literal} and {other}");
    }
}

/// Asserts that a constructor refuses its arguments because no value has them.
pub(crate) fn assert_no_value<T: Debug + XsdType>(result: Result<T, Error>) {
    let error = result.unwrap_err();
    assert_eq!((error.kind(), error.position()), (ErrorKind::ValueSpace, None));
    assert_eq!(*error.simple_type(), T::DATATYPE);
    assert!(error.is_violation());
}

/// Asserts that a result is the error for a value of `T` that is beyond `limit`, which no rule forbids.
pub(crate) fn assert_beyond<T: Debug + XsdType>(limit: Limit, result: Result<T, Error>) {
    let error = result.unwrap_err();
    assert_eq!(
        (error.kind(), error.limit(), error.position()),
        (ErrorKind::Unsupported, Some(limit), None),
        "{error}"
    );
    assert_eq!(*error.simple_type(), T::DATATYPE);
    assert!(!error.is_violation(), "{error}");
}

/// Asserts that each text is a literal of `T` whose value is beyond `limit`.
pub(crate) fn assert_literals_beyond<T: Debug + XsdType>(limit: Limit, texts: &[&str]) {
    assert_literals::<T>(texts);
    for text in texts {
        assert_beyond(limit, xsd_rs::parse::<T>(text));
    }
}
