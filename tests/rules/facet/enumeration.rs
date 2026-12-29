//! `enumeration`.

use crate::facet::{assert_breaks, assert_refused_by, assert_valid, built, names, refusal, source};
use std::iter;
#[cfg(feature = "patterns")]
use xsd_rs::TypedValue;
use xsd_rs::{
    Context,
    Datatype,
    List,
    SimpleType,
    Value,
    definition::DefinitionErrorKind::{self, FacetValue as RefusedValue},
    error::{ErrorKind, Limit},
    facet::{FacetKind, Ordered},
    name::{NcName, Notation, QName},
    numeric::Decimal,
    text::Token,
};

/// The code of the constraint on enumerated values.
const RESTRICTION: &str = "enumeration-valid-restriction";

/// A datatype that enumerates the values of these literals.
fn enumerated<'l>(base_type: impl Into<SimpleType>, literals: impl IntoIterator<Item = &'l str>) -> SimpleType {
    built(base_type.into().restrict().enumeration(literals))
}

#[test]
fn enum_1_the_values_are_a_set_that_can_be_empty() {
    let sizes = enumerated(Datatype::Token, ["S", "M", "L", "M"]);
    assert_valid(&sizes, &["S", "M", "L"]);
    assert_refused_by(&sizes, FacetKind::Enumeration, &["XL", "s", ""]);
    let values = sizes.facets().enumeration().unwrap().iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(values, ["S", "M", "L", "M"]);
    assert_eq!(Datatype::Token.facets().enumeration(), None);

    for datatype in [Datatype::Token, Datatype::Integer, Datatype::QName, Datatype::NmTokens] {
        let none = enumerated(datatype, []);
        assert_eq!(none.facets().enumeration(), Some(&[][..]), "{datatype}");
        assert!(none.validate_in("1", &Context::new()).unwrap_err().is_violation(), "{datatype}");
    }
    assert_refused_by(&enumerated(Datatype::Integer, []), FacetKind::Enumeration, &["1", "0"]);
    // Several calls in one step add up to one set, and a further step replaces it.
    let two = built(Datatype::Integer.restrict().enumeration([1]).enumeration([2]));
    assert_valid(&two, &["1", "2"]);
    let one = built(two.restrict().enumeration([2]));
    assert_refused_by(&one, FacetKind::Enumeration, &["1"]);
    assert_eq!(one.facets().enumeration(), Some(&[Value::from(2_u8)][..]));
}

#[test]
fn enum_2_a_value_is_equal_or_identical_to_an_enumerated_one() {
    for datatype in [Datatype::Float, Datatype::Double] {
        let nan = enumerated(datatype, ["NaN", "1.5"]);
        assert_valid(&nan, &["NaN", "1.5", "15E-1"]);
        assert_refused_by(&nan, FacetKind::Enumeration, &["0", "INF"]);
    }
    let noon = enumerated(Datatype::Time, ["12:00:00Z"]);
    assert_valid(&noon, &["12:00:00Z", "13:00:00+01:00", "12:00:00.000-00:00"]);
    assert_refused_by(&noon, FacetKind::Enumeration, &["12:00:00", "12:00:01Z"]);
    assert_valid(&enumerated(Datatype::Decimal, ["1.50"]), &["1.5", "+01.500"]);
    assert_valid(&enumerated(Datatype::HexBinary, ["0f"]), &["0F", "0f"]);
    assert_valid(&enumerated(Datatype::Duration, ["P1Y"]), &["P12M"]);
    assert_refused_by(&enumerated(Datatype::Duration, ["P1M"]), FacetKind::Enumeration, &["P30D", "P31D"]);
    // A list is equal to another one or identical to it, and never the one here and the other there.
    let list = SimpleType::list_of(Datatype::Double).unwrap();
    let list = enumerated(list, ["0 NaN", "0 1"]);
    assert_valid(&list, &["0 NaN", "-0 1", "0 1"]);
    assert_refused_by(&list, FacetKind::Enumeration, &["-0 NaN", "0", "0 1 1", "NaN 0"]);
}

#[test]
fn flt_19_either_zero_stands_for_both() {
    for datatype in [Datatype::Float, Datatype::Double] {
        for zero in ["0", "-0"] {
            assert_valid(&enumerated(datatype, [zero]), &["0", "-0", "0.0E5"]);
            assert_valid(&built(datatype.restrict().min_inclusive(zero).max_inclusive(zero)), &["0", "-0"]);
            let positive = built(datatype.restrict().min_exclusive(zero));
            assert_refused_by(&positive, FacetKind::MinExclusive, &["0", "-0"]);
        }
    }
}

#[test]
fn enum_3_a_list_of_one_item_is_that_item() {
    let list = SimpleType::list_of(Datatype::Integer).unwrap();
    let one = built(list.restrict().enumeration([Value::from(Decimal::from(7))]));
    assert_valid(&one, &["7", "+7"]);
    assert_refused_by(&one, FacetKind::Enumeration, &["", "7 7"]);
    let item = Datatype::NmTokens.parse("a").unwrap();
    assert_valid(&built(Datatype::NmToken.restrict().enumeration([item])), &["a"]);
    // A list that is given as the iterator enumerates each of its items. A list in an array is one value.
    let numbers = [1, 2, 3].into_iter().map(|number| Value::from(Decimal::from(number))).collect::<List>();
    let each = built(list.restrict().enumeration(numbers.clone()));
    assert_valid(&each, &["1", "2", "3"]);
    assert_refused_by(&each, FacetKind::Enumeration, &["1 2 3", "1 2"]);
    let whole = built(list.restrict().enumeration([numbers]));
    assert_valid(&whole, &["1 2 3", "+1 2 3"]);
    assert_refused_by(&whole, FacetKind::Enumeration, &["1", "1 2"]);
}

#[test]
fn many_values_are_found_as_few_are() {
    for count in [15, 16, 17, 40] {
        let numbers = (0..count).map(|number| format!("{number}.50")).collect::<Vec<_>>();
        let decimals = built(Datatype::Decimal.restrict().enumeration(&numbers));
        let words = built(Datatype::AnyUri.restrict().enumeration(numbers.iter().rev()));
        for number in &numbers {
            assert_valid(&decimals, &[number, &format!("{number}0")]);
            assert_valid(&words, &[number]);
        }
        assert_refused_by(&decimals, FacetKind::Enumeration, &["0", &format!("{count}.5"), "-1.5"]);
        assert_refused_by(&words, FacetKind::Enumeration, &["", "0", "0.5", "0.500", &format!("{count}.50"), "~"]);
        let floats = built(Datatype::Double.restrict().enumeration(&numbers).enumeration(["NaN", "-0"]));
        assert_valid(&floats, &["NaN", "0", "-0", "1.5"]);
        assert_refused_by(&floats, FacetKind::Enumeration, &["1", "INF"]);
        let without_nan = built(Datatype::Double.restrict().enumeration(&numbers));
        assert_refused_by(&without_nan, FacetKind::Enumeration, &["NaN"]);
    }
}

#[test]
fn enum_4_every_enumerated_value_is_one_of_the_base_type() {
    let size = built(Datatype::Integer.restrict().min_inclusive(8).max_inclusive(12));
    let error = refusal(size.restrict().enumeration(["8", "9", "13", "x"]));
    assert_eq!(
        (error.kind(), error.facet(), error.index()),
        (RefusedValue, Some(FacetKind::Enumeration), Some(2))
    );
    assert_eq!(error.code(), Some(RESTRICTION));
    assert_eq!(
        error.to_string(),
        "enumerated value 3 of a restriction of xs:integer is refused, because in the base type the largest value is 12"
    );
    let reason = source(&error).to_string();
    assert_eq!(reason, "not allowed by a restriction of xs:integer, because the largest value is 12");
    assert_breaks(
        RESTRICTION,
        RefusedValue,
        FacetKind::Enumeration,
        Datatype::Token.restrict().enumeration(["a", " b"]),
    );
    assert_breaks(RESTRICTION, RefusedValue, FacetKind::Enumeration, Datatype::Byte.restrict().enumeration([128]));
    let shape = refusal(Datatype::Integer.restrict().enumeration(["1x"]));
    assert_eq!(shape.position(), Some(1));

    // A value is taken as it is and never written and read again.
    let integer_or_token = SimpleType::union_of([Datatype::Integer, Datatype::Token]).unwrap();
    let agent = Token::try_from("007").unwrap();
    let agents = built(integer_or_token.restrict().enumeration([&agent]));
    assert_eq!(agents.facets().enumeration(), Some(&[Value::from(agent)][..]));
    assert_refused_by(&agents, FacetKind::Enumeration, &["7", "007"]);
    let red = QName::new("http://example.org/", "red").unwrap();
    let colour = built(Datatype::QName.restrict().enumeration([red]));
    let document = Context::new().default_namespace("http://example.org/");
    assert_eq!(colour.validate_in("red", &document), Ok(()));
}

#[cfg(feature = "patterns")]
#[test]
fn enum_4_a_pattern_hides_a_value_with_several_literals_alone() {
    // The five digits of one postal code and the form of another one.
    let german = built(Datatype::Token.restrict().pattern("[0-9]{5}"));
    let dutch = built(Datatype::Token.restrict().pattern("[0-9]{4} [A-Z]{2}"));
    let text = Datatype::Token.parse("1234 AB").unwrap();
    assert_eq!(german.contains(&text), Ok(false));
    assert_eq!(dutch.contains(&text), Ok(true));
    let error = TypedValue::new(&german, text.clone()).unwrap_err();
    assert_eq!((error.kind(), error.is_violation()), (ErrorKind::ValueSpace, true));
    let error = refusal(german.restrict().enumeration([text.clone()]));
    assert_eq!((error.kind(), error.is_violation()), (RefusedValue, true));
    assert_eq!(source(&error).kind(), ErrorKind::ValueSpace);
    let either = SimpleType::union_of([&german, &dutch]).unwrap();
    assert_eq!(either.canonicalize("1234 AB").as_deref(), Ok("1234 AB"));
    assert_eq!(either.canonical_text(&text).as_deref(), Ok("1234 AB"));

    let price = built(Datatype::Decimal.restrict().pattern(r"[0-9]+\.[0-9]{2}"));
    let value = price.parse("12.50").unwrap();
    assert_eq!(price.contains(&value).unwrap_err().kind(), ErrorKind::NoCanonicalForm);
    let error = refusal(price.restrict().enumeration([value]));
    assert_eq!((error.kind(), error.is_violation(), error.code()), (RefusedValue, false, None));
    assert!(error.to_string().contains("a literal in place of the value"), "{error}");
    assert_valid(&enumerated(price, ["12.50"]), &["12.50", "0012.50"]);
}

#[test]
fn enum_5_an_enumeration_gives_no_order() {
    let sizes = enumerated(Datatype::Token, ["S", "M", "L"]);
    assert_eq!(sizes.ordered(), Some(Ordered::False));
    let (small, medium) = (sizes.parse("S").unwrap(), sizes.parse("M").unwrap());
    assert_eq!(small.partial_cmp(&medium), None);
    assert_eq!(enumerated(Datatype::Integer, ["2", "1"]).ordered(), Some(Ordered::Total));
}

#[test]
fn enum_7_the_values_of_notations_and_names_are_resolved_where_they_are_written() {
    let context = names();
    let format = built(Datatype::Notation.restrict_in(&context).enumeration(["p:gif", "p:png"]));
    let document = Context::new().default_namespace("http://example.org/");
    assert_eq!(format.validate_in("gif", &document), Ok(()));
    assert_eq!(format.validate_in("tiff", &document).unwrap_err().facet(), Some(FacetKind::Enumeration));
    let name = QName::new("http://example.org/", "gif").unwrap();
    assert_eq!(format.parse_in("gif", &document), Ok(Value::from(Notation::assume_declared(name))));

    // A name that is no declared notation, and one that nobody knows.
    for datatype in [Datatype::Notation, Datatype::QName] {
        let error = refusal(datatype.restrict_in(&context).enumeration(["q:gif"]));
        assert_eq!((error.kind(), error.is_violation(), error.index()), (RefusedValue, true, Some(0)), "{datatype}");
        let error = refusal(datatype.restrict().enumeration(["p:gif"]));
        assert_eq!((error.kind(), error.is_violation()), (DefinitionErrorKind::NeedsContext, false), "{datatype}");
    }
    let error = refusal(Datatype::Notation.restrict_in(&context).enumeration(["p:tiff"]));
    assert_eq!((error.kind(), error.is_violation()), (RefusedValue, true));
    assert_eq!(
        built(Datatype::QName.restrict_in(&context).enumeration(["p:tiff"]))
            .facets()
            .enumeration()
            .map(<[_]>::len),
        Some(1)
    );
}

#[test]
fn an_enumerated_entity_belongs_to_no_document() {
    let images = enumerated(Datatype::Entity, ["logo", "photo"]);
    assert_eq!(images.validate("logo"), Ok(()));
    assert_eq!(images.validate("map").unwrap_err().facet(), Some(FacetKind::Enumeration));
    let document = Context::new().unparsed_entity("logo");
    assert!(images.parse_in("logo", &document).is_ok());
    assert_eq!(images.parse_in("photo", &document).unwrap_err().kind(), ErrorKind::Undeclared);
    assert_eq!(images.parse("logo").unwrap_err().kind(), ErrorKind::NeedsContext);
    let name = "logo".parse::<NcName>().unwrap();
    assert!(Datatype::Entity.restrict().enumeration([name]).build().is_ok());
    assert!(enumerated(Datatype::Entities, ["logo photo"]).validate("logo photo").is_ok());
}

#[test]
fn ctx_5_a_name_for_an_entity_in_a_union_is_not_checked_either() {
    let logo = || "logo".parse::<NcName>().unwrap();
    let entity = SimpleType::union_of([Datatype::Entity]).unwrap();
    let nested = SimpleType::union_of([&entity, &Datatype::Date.into()]).unwrap();
    let list = SimpleType::list_of(&nested).unwrap();
    let context = Context::new();
    for base in [
        entity,
        SimpleType::union_of([Datatype::Integer, Datatype::Entity]).unwrap(),
        SimpleType::union_of([Datatype::Entity, Datatype::String]).unwrap(),
        nested,
        list,
    ] {
        for step in [base.restrict(), base.restrict_in(&context)] {
            let of_literal = built(step.clone().enumeration(["logo"]));
            let of_value = built(step.enumeration([logo()]));
            assert_eq!(of_literal.facets().enumeration(), of_value.facets().enumeration(), "{base}");
            // The literals of the new datatype are checked where they are read.
            let document = Context::new().unparsed_entity("logo");
            assert!(of_literal.parse_in("logo", &document).is_ok(), "{base}");
        }
    }
    // The name is a value of `xs:ENTITY`, which is a text and no address.
    let either = SimpleType::union_of([Datatype::Entity, Datatype::AnyUri]).unwrap();
    let either = built(either.restrict_in(&context).enumeration(["logo"]));
    assert_eq!(either.facets().enumeration(), Some(&[Value::from(logo())][..]));
    // What is no name of the union stays refused.
    let error = refusal(SimpleType::union_of([Datatype::Entity]).unwrap().restrict().enumeration(["1"]));
    assert_eq!((error.kind(), error.is_violation()), (RefusedValue, true));
}

#[test]
fn a_step_enumerates_at_most_a_million_values() {
    // The iterator has no end.
    let error = refusal(Datatype::Integer.restrict().enumeration(iter::repeat(1)));
    assert_eq!((error.kind(), error.limit()), (DefinitionErrorKind::Unsupported, Some(Limit::EnumeratedValues)));
    assert_eq!((error.facet(), error.is_violation()), (Some(FacetKind::Enumeration), false));
    // The values of two calls count together, and one more than a million shows that the limit is exceeded.
    let mut read = 0;
    let endless = iter::repeat_with(|| {
        read += 1;
        1
    });
    let error = refusal(Datatype::Integer.restrict().enumeration(0..600_000).enumeration(endless));
    assert_eq!((error.limit(), read), (Some(Limit::EnumeratedValues), 400_001));
}
