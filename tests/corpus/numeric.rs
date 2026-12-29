//! The vectors of `decimal` and of the integers derived from it, run against the crate.

use crate::{
    collection::Collection,
    rulings::Rulings,
    runner::{Implementation, run},
    vector::{Context, Relation, TypedLiteral},
};
use std::{cmp::Ordering, marker::PhantomData};
use xsd_rs::{
    Error,
    XsdType,
    literal::Lexical,
    numeric::{Decimal, Integer, NegativeInteger, NonNegativeInteger, NonPositiveInteger, PositiveInteger},
};

/// The answers of the Rust type `T`, whose values are decimals.
struct Numbers<T>(PhantomData<T>);

/// The value of a literal of `T` as a decimal.
fn read<T: XsdType + Into<Decimal>>(literal: &str) -> Result<Decimal, Error> {
    xsd_rs::parse::<T>(literal).map(Into::into)
}

/// The value of a literal as a decimal. `None` when the datatype is not derived from `decimal`.
fn decimal(literal: &TypedLiteral) -> Option<Decimal> {
    let read = match literal.datatype.as_str() {
        "decimal" => read::<Decimal>,
        "integer" => read::<Integer>,
        "nonPositiveInteger" => read::<NonPositiveInteger>,
        "negativeInteger" => read::<NegativeInteger>,
        "nonNegativeInteger" => read::<NonNegativeInteger>,
        "positiveInteger" => read::<PositiveInteger>,
        "long" => read::<i64>,
        "int" => read::<i32>,
        "short" => read::<i16>,
        "byte" => read::<i8>,
        "unsignedLong" => read::<u64>,
        "unsignedInt" => read::<u32>,
        "unsignedShort" => read::<u16>,
        "unsignedByte" => read::<u8>,
        _other => return None,
    };
    Some(read(&literal.text).unwrap_or_else(|error| panic!("{literal} is {error}")))
}

impl<T: XsdType + Into<Decimal>> Implementation for Numbers<T> {
    fn is_valid(&self, literal: &str, _context: &Context) -> Option<bool> {
        let is_literal = Lexical::<T>::new(literal).is_ok();
        assert_eq!(xsd_rs::parse::<T>(literal).is_ok(), is_literal, "{literal:?} as {}", T::DATATYPE);
        Some(is_literal)
    }

    fn canonical(&self, literal: &str, _context: &Context) -> Option<String> {
        xsd_rs::parse::<T>(literal).ok().map(|value| value.to_string())
    }

    fn holds(&self, literal: &str, relation: Relation, other: &TypedLiteral, _context: &Context) -> Option<bool> {
        let value = read::<T>(literal).ok()?;
        // Values of two primitive datatypes are neither equal nor ordered.
        let order = decimal(other).map(|other| (value.cmp(&other), value.identical(&other)));
        Some(match relation {
            Relation::Equal => order.is_some_and(|(order, _)| order == Ordering::Equal),
            Relation::Unequal => order.is_none_or(|(order, _)| order != Ordering::Equal),
            Relation::Identical => order.is_some_and(|(_, is_identical)| is_identical),
            Relation::Distinct => order.is_none_or(|(_, is_identical)| !is_identical),
            Relation::Less => order.is_some_and(|(order, _)| order == Ordering::Less),
            Relation::Greater => order.is_some_and(|(order, _)| order == Ordering::Greater),
            Relation::Incomparable => order.is_none(),
        })
    }
}

/// Asserts that every vector of the datatype of `T` passes or is ruled.
fn assert_vectors<T: XsdType + Into<Decimal>>(collection: &Collection, rulings: &Rulings) {
    let report = run(collection, rulings, T::DATATYPE.name(), &Numbers::<T>(PhantomData));
    println!("{}: {report}", T::DATATYPE);
    assert!(report.failed.is_empty() && report.unanswered == 0, "{}: {report}", T::DATATYPE);
    assert!(report.passed > 700, "{} has only {} answers", T::DATATYPE, report.passed);
}

#[test]
fn every_vector_of_an_exact_number_passes_or_is_ruled() {
    let (collection, rulings) = (Collection::load().unwrap(), Rulings::load().unwrap());
    assert_vectors::<Decimal>(&collection, &rulings);
    assert_vectors::<Integer>(&collection, &rulings);
    assert_vectors::<NonPositiveInteger>(&collection, &rulings);
    assert_vectors::<NegativeInteger>(&collection, &rulings);
    assert_vectors::<NonNegativeInteger>(&collection, &rulings);
    assert_vectors::<PositiveInteger>(&collection, &rulings);
    assert_vectors::<i64>(&collection, &rulings);
    assert_vectors::<i32>(&collection, &rulings);
    assert_vectors::<i16>(&collection, &rulings);
    assert_vectors::<i8>(&collection, &rulings);
    assert_vectors::<u64>(&collection, &rulings);
    assert_vectors::<u32>(&collection, &rulings);
    assert_vectors::<u16>(&collection, &rulings);
    assert_vectors::<u8>(&collection, &rulings);
}
