//! The vectors of the datatypes without an order, run against the values of the crate.

use crate::{
    collection::Collection,
    rulings::Rulings,
    runner::{Implementation, run},
    validity::declarations,
    vector::{Context, Relation, TypedLiteral},
};
use xsd_rs::{
    Context as Declarations,
    Datatype,
    XsdType,
    binary::{Base64Binary, HexBinary},
    literal::Lexical,
    name::{Entities, Entity, Id, IdRef, IdRefs, Name, NcName, NmToken, NmTokens, QName},
    text::{Language, NormalizedString, Token, XmlString},
    uri::AnyUri,
};

/// The value that a literal has where the declarations of a vector are in scope.
type Read<T> = fn(&str, &Context) -> Option<T>;

/// The answers of the Rust type `T`, whose values are among those of `P`. That is the type of its primitive datatype, and `T`
/// itself for a list.
struct Values<T, P> {
    /// The value of a literal.
    read: Read<T>,
    /// The value of a literal that the first one is compared with.
    read_other: Read<P>,
}

impl<T: XsdType + Into<P>, P: XsdType> Implementation for Values<T, P> {
    fn is_valid(&self, literal: &str, context: &Context) -> Option<bool> {
        let has_value = (self.read)(literal, context).is_some();
        assert!(!has_value || Lexical::<T>::new(literal).is_ok(), "{literal:?} has a value and is no literal");
        Some(has_value)
    }

    fn canonical(&self, literal: &str, context: &Context) -> Option<String> {
        (self.read)(literal, context).map(|value| value.to_string())
    }

    fn holds(&self, literal: &str, relation: Relation, other: &TypedLiteral, context: &Context) -> Option<bool> {
        let value: P = (self.read)(literal, context)?.into();
        // A literal of a derived datatype has the same value under the primitive one, and two primitive datatypes share no
        // value.
        let primitive = Datatype::from_name(&other.datatype)?.primitive().map(Datatype::from);
        let other = (primitive == Some(P::DATATYPE)).then(|| (self.read_other)(&other.text, context).unwrap());
        let is_equal = other.as_ref().is_some_and(|other| value == *other);
        let is_identical = other.is_some_and(|other| value.identical(&other));
        Some(match relation {
            Relation::Equal => is_equal,
            Relation::Unequal | Relation::Incomparable => !is_equal,
            Relation::Identical => is_identical,
            Relation::Distinct => !is_identical,
            // None of the types has an order that could be asked.
            Relation::Less | Relation::Greater => false,
        })
    }
}

/// What the answers are compared with.
struct Vectors {
    /// The vectors of all sources.
    collection: Collection,
    /// The rulings on those that are wrong.
    rulings: Rulings,
}

/// Asserts that every vector of the datatype of `T` passes or is ruled, and that there are at least `least` of them.
fn assert_answers<T: XsdType + Into<P>, P: XsdType>(vectors: &Vectors, values: &Values<T, P>, least: usize) {
    let report = run(&vectors.collection, &vectors.rulings, T::DATATYPE.name(), values);
    println!("{}: {report}", T::DATATYPE);
    assert!(report.failed.is_empty() && report.unanswered == 0, "{}: {report}", T::DATATYPE);
    assert!(report.passed >= least, "{} has only {} answers", T::DATATYPE, report.passed);
}

/// As [`assert_answers`], for a datatype whose literals can need a declaration while those of the primitive one do not.
fn assert_vectors<T: XsdType + Into<P>, P: XsdType>(vectors: &Vectors, read: Read<T>, least: usize) {
    let read_other = value::<P>;
    assert_answers(vectors, &Values { read, read_other }, least);
}

/// The value of a literal that needs no declaration.
fn value<T: XsdType>(literal: &str, _context: &Context) -> Option<T> {
    xsd_rs::parse(literal).ok()
}

/// The entity or the entities that a literal names. Where a vector lists none, every name is taken for a declared one.
fn entities<T: XsdType>(literal: &str, context: &Context) -> Option<T> {
    let declared = if context.entities.is_some() {
        declarations(context)
    } else {
        literal.split(' ').fold(Declarations::new(), Declarations::unparsed_entity)
    };
    xsd_rs::parse_in(literal, &declared).ok()
}

/// The name that a literal stands for. Where a vector lists no namespaces, every prefix is taken for a bound one.
fn name(literal: &str, context: &Context) -> Option<QName> {
    let declared = match (&context.namespaces, literal.split_once(':')) {
        (None, Some((prefix, _))) => Declarations::new().namespace(prefix, "http://example.org/"),
        (None, None) | (Some(_), _) => declarations(context),
    };
    xsd_rs::parse_in(literal, &declared).ok()
}

#[test]
fn every_vector_of_a_datatype_without_an_order_passes_or_is_ruled() {
    let vectors = Vectors {
        collection: Collection::load().unwrap(),
        rulings: Rulings::load().unwrap(),
    };
    assert_vectors::<bool, bool>(&vectors, value, 200);
    assert_vectors::<XmlString, XmlString>(&vectors, value, 600);
    assert_vectors::<NormalizedString, XmlString>(&vectors, value, 600);
    assert_vectors::<Token, XmlString>(&vectors, value, 600);
    assert_vectors::<Language, XmlString>(&vectors, value, 600);
    assert_vectors::<NmToken, XmlString>(&vectors, value, 600);
    assert_vectors::<Name, XmlString>(&vectors, value, 600);
    assert_vectors::<NcName, XmlString>(&vectors, value, 600);
    assert_vectors::<Id, XmlString>(&vectors, value, 600);
    assert_vectors::<IdRef, XmlString>(&vectors, value, 600);
    assert_vectors::<Entity, XmlString>(&vectors, entities, 600);
    assert_vectors::<HexBinary, HexBinary>(&vectors, value, 700);
    assert_vectors::<Base64Binary, Base64Binary>(&vectors, value, 700);
    assert_vectors::<AnyUri, AnyUri>(&vectors, value, 700);
    assert_vectors::<NmTokens, NmTokens>(&vectors, value, 1000);
    assert_vectors::<IdRefs, IdRefs>(&vectors, value, 1000);
    assert_vectors::<Entities, Entities>(&vectors, entities, 1000);
    let names = Values { read: name, read_other: name };
    assert_answers::<QName, QName>(&vectors, &names, 900);
}
