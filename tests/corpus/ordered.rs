//! The vectors of a datatype with an order, run against its type.

use crate::{
    collection::Collection,
    rulings::Rulings,
    runner::{Implementation, Report, run},
    vector::{Context, Relation, TypedLiteral},
};
use std::marker::PhantomData;
use xsd_rs::{Datatype, Error, XsdType, error::ErrorKind, literal::Lexical};

/// The answers of the Rust type `T`, whose values are among those of `P`, the type of its primitive datatype. A question
/// about a value beyond a limit of the crate has none.
struct Ordered<T, P>(PhantomData<(T, P)>);

/// The value of a literal of `T`. `None` when it is beyond a limit of the crate.
fn read<T: XsdType>(literal: &str) -> Option<T> {
    let is_unsupported = |error: &Error| error.kind() == ErrorKind::Unsupported;
    match xsd_rs::parse::<T>(literal) {
        Ok(value) => Some(value),
        Err(error) if is_unsupported(&error) => None,
        Err(error) => panic!("{literal:?} is {error}"),
    }
}

impl<T: XsdType + Into<P>, P: PartialOrd + XsdType> Implementation for Ordered<T, P> {
    fn is_valid(&self, literal: &str, _context: &Context) -> Option<bool> {
        let is_literal = Lexical::<T>::new(literal).is_ok();
        let is_refused = xsd_rs::parse::<T>(literal).is_err_and(|error| error.kind() == ErrorKind::Lexical);
        assert_eq!(is_refused, !is_literal, "{literal:?} as {}", T::DATATYPE);
        Some(is_literal)
    }

    fn canonical(&self, literal: &str, _context: &Context) -> Option<String> {
        read::<T>(literal).map(|value| value.to_string())
    }

    fn holds(&self, literal: &str, relation: Relation, other: &TypedLiteral, _context: &Context) -> Option<bool> {
        let value: P = read::<T>(literal)?.into();
        // Values of two primitive datatypes are neither identical nor equal nor ordered. A literal of a derived datatype has
        // the same value under the primitive one.
        let datatype = Datatype::all().into_iter().find(|datatype| datatype.name() == other.datatype);
        let other = if datatype.and_then(Datatype::primitive) == P::DATATYPE.primitive() {
            Some(read::<P>(&other.text)?)
        } else {
            None
        };
        let is_equal = other.as_ref().is_some_and(|other| value == *other);
        let is_identical = other.as_ref().is_some_and(|other| value.identical(other));
        Some(match relation {
            Relation::Equal => is_equal,
            Relation::Unequal => !is_equal,
            Relation::Identical => is_identical,
            Relation::Distinct => !is_identical,
            Relation::Less => other.is_some_and(|other| value < other),
            Relation::Greater => other.is_some_and(|other| value > other),
            Relation::Incomparable => other.is_none_or(|other| value.partial_cmp(&other).is_none()),
        })
    }
}

/// Asserts what [`assert_derived_vectors`] does for a type that is its own primitive datatype.
pub(crate) fn assert_vectors<T: PartialOrd + XsdType>(collection: &Collection, rulings: &Rulings, least: usize) -> Report {
    assert_derived_vectors::<T, T>(collection, rulings, least)
}

/// Asserts that every vector of the datatype of `T` passes or is ruled, and that there are more than `least`. Returns the
/// report, which counts the questions about values beyond a limit. `P` is the type of the primitive datatype.
pub(crate) fn assert_derived_vectors<T, P>(collection: &Collection, rulings: &Rulings, least: usize) -> Report
where
    T: XsdType + Into<P>,
    P: PartialOrd + XsdType,
{
    let report = run(collection, rulings, T::DATATYPE.name(), &Ordered::<T, P>(PhantomData));
    println!("{}: {report}", T::DATATYPE);
    assert!(report.failed.is_empty(), "{}: {report}", T::DATATYPE);
    assert!(report.passed > least, "{} has only {} answers", T::DATATYPE, report.passed);
    report
}
