//! What a facet that is asked about a value sees of its member types.

use crate::{
    Context,
    Datatype,
    Error,
    SimpleType,
    assess::{
        call::Call,
        entity::EntityCheck,
        value::{Question, Search, TextItems, find},
    },
    error::ErrorKind,
    facet::FacetKind,
    value::assessed::Members,
};
use alloc::{boxed::Box, vec::Vec};

/// Looks for member types that have a value, as for an assertion around the datatype. It accepts a candidate in which no item is a
/// value of `xs:integer`. Returns the answer and the member types of the candidates that it was asked about.
fn search_without_an_integer(simple_type: &SimpleType, literal: &str) -> (Result<(), ErrorKind>, Vec<Vec<Datatype>>) {
    let value = simple_type.parse(literal).unwrap();
    let context = Context::partial();
    let call = Call::new(&context);
    let question = Question {
        text_items: TextItems::FirstReader,
        ..Question::of_membership(value.items(), call.accepting(EntityCheck::Declared))
    };
    let mut asked = Vec::new();
    let mut accept = |members: Option<Box<Members>>| {
        let members = members.unwrap();
        let types = if members.item_types.is_empty() {
            [members.member_type].into()
        } else {
            members.item_types
        };
        let types = types.iter().map(SimpleType::nearest_built_in).collect::<Vec<_>>();
        let has_integer = types.contains(&Datatype::Integer);
        asked.push(types);
        if has_integer {
            return Err(Error::because(ErrorKind::ValueSpace, Datatype::AnySimpleType, FacetKind::Assertions));
        }
        Ok(())
    };
    let answer = find(simple_type, question, &mut Search::until(&mut accept));
    (answer.map_err(|error| error.kind()), asked)
}

#[test]
fn a_facet_is_asked_about_each_member_type_that_has_the_value() {
    use Datatype::{Date, Decimal, Integer};
    let number = SimpleType::union_of([Integer, Date, Decimal]).unwrap();
    assert_eq!(search_without_an_integer(&number, "1.5"), (Ok(()), [[Decimal].into()].into()));
    assert_eq!(search_without_an_integer(&number, "1.0"), (Ok(()), [[Integer].into(), [Decimal].into()].into()));
    let nested = SimpleType::union_of([SimpleType::union_of([Integer, Decimal]).unwrap(), Date.into()]).unwrap();
    assert_eq!(search_without_an_integer(&nested, "1.0"), (Ok(()), [[Integer].into(), [Decimal].into()].into()));
    let integer = SimpleType::union_of([Date, Integer]).unwrap();
    assert_eq!(
        search_without_an_integer(&integer, "1"),
        (Err(ErrorKind::ValueSpace), [[Integer].into()].into())
    );
}

#[test]
fn the_answer_for_a_list_stays_open_when_an_item_has_another_member_type() {
    use Datatype::{Date, Decimal, Integer};
    let list_of = |member_types: [Datatype; 2]| SimpleType::list_of(SimpleType::union_of(member_types).unwrap()).unwrap();
    let numbers = list_of([Integer, Decimal]);
    // The literal reads as two values of `xs:decimal`, which the assertion accepts.
    assert_eq!(
        search_without_an_integer(&numbers, "1.0 2.0"),
        (Err(ErrorKind::NoCanonicalForm), [[Integer, Integer].into()].into())
    );
    assert_eq!(search_without_an_integer(&numbers, "1.5 2.5"), (Ok(()), [[Decimal, Decimal].into()].into()));
    let around = SimpleType::union_of([numbers, Date.into()]).unwrap();
    assert_eq!(search_without_an_integer(&around, "1.0 2.0").0, Err(ErrorKind::NoCanonicalForm));
    // Each item has one member type alone here, so the refusal is certain.
    let certain = SimpleType::union_of([list_of([Date, Integer]), Date.into()]).unwrap();
    assert_eq!(search_without_an_integer(&certain, "2002-10-10 2").0, Err(ErrorKind::ValueSpace));
}
