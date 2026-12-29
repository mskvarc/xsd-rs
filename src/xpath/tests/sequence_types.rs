//! The types of items and sequences, and the expressions on them (XPath 2.0 sections 2.5, 3.1.5 and 3.10).

use crate::{
    Context,
    Datatype,
    SimpleType,
    Value,
    definition::Limits,
    facet::Variety,
    text::XmlString,
    value::assessed::{Assessed, Members},
    xpath::{
        clock::Clock,
        dynamic_context::DynamicContext,
        evaluator::Evaluation,
        item::AtomicType,
        sequence::Sequence,
        sequence_type::{ItemType, Occurrence},
        tests::{assert_results, result, shown, values_of},
    },
};
use std::{format, vec::Vec};

/// The atomic datatypes among the built-in ones.
fn atomic_datatypes() -> impl Iterator<Item = Datatype> {
    Datatype::all().into_iter().filter(|datatype| datatype.variety() == Some(Variety::Atomic))
}

#[test]
fn xp_9_a_type_derives_from_those_above_it_in_the_hierarchy() {
    // The hierarchy of XSD 1.1 Part 2 section 3, with `untypedAtomic` next to the primitive datatypes.
    for (datatype, ancestors) in [
        ("byte", ["short", "int", "long", "integer", "decimal"].as_slice()),
        (
            "unsignedByte",
            &["unsignedShort", "unsignedInt", "unsignedLong", "nonNegativeInteger", "integer", "decimal"],
        ),
        ("negativeInteger", &["nonPositiveInteger", "integer", "decimal"]),
        ("ID", &["NCName", "Name", "token", "normalizedString", "string"]),
        ("dateTimeStamp", &["dateTime"]),
        ("yearMonthDuration", &["duration"]),
        ("dayTimeDuration", &["duration"]),
        ("anyURI", &[]),
        ("untypedAtomic", &[]),
    ] {
        let of_name = |name: &str| match name {
            "untypedAtomic" => AtomicType::UntypedAtomic,
            name => AtomicType::BuiltIn(Datatype::from_name(name).unwrap()),
        };
        let actual = of_name(datatype);
        for other in atomic_datatypes().map(AtomicType::BuiltIn).chain([AtomicType::UntypedAtomic]) {
            let AtomicType::BuiltIn(name) = other else {
                assert_eq!(actual.is(other), datatype == "untypedAtomic", "{datatype}");
                continue;
            };
            let expected = name.name() == datatype || name == Datatype::AnyAtomicType || ancestors.contains(&name.name());
            assert_eq!(actual.is(other), expected, "{datatype} and {name}");
        }
    }
}

#[test]
fn xp_7_atomic_items_are_their_own_typed_values() {
    // Atomization changes neither the value nor the type.
    assert_results(&[
        ("(xs:byte('1'), 'a', 1.5)", "(xs:byte(1), \"a\", xs:decimal(1.5))"),
        ("(xs:token('a')) instance of xs:token", "(true)"),
        ("(for $x in xs:byte('1') return $x) instance of xs:byte", "(true)"),
        ("(xs:byte('1'))[. = 1] instance of xs:byte", "(true)"),
    ]);
}

#[test]
fn xp_10_a_sequence_type_is_matched_by_number_and_by_type() {
    assert_results(&[
        ("() instance of empty-sequence()", "(true)"),
        ("1 instance of empty-sequence()", "(false)"),
        ("() instance of item()", "(false)"),
        ("() instance of item()?", "(true)"),
        ("() instance of item()*", "(true)"),
        ("() instance of item()+", "(false)"),
        ("1 instance of item()", "(true)"),
        ("(1, 2) instance of item()", "(false)"),
        ("(1, 2) instance of item()?", "(false)"),
        ("(1, 'a') instance of item()+", "(true)"),
        ("(1, 'a') instance of xs:integer+", "(false)"),
        ("(5, 6) instance of xs:integer+", "(true)"),
        ("5 instance of xs:decimal", "(true)"),
        ("5.0 instance of xs:integer", "(false)"),
        ("xs:byte('5') instance of xs:integer", "(true)"),
        ("5 instance of xs:byte", "(false)"),
        ("1e0 instance of xs:decimal", "(false)"),
        ("'a' instance of xs:anyAtomicType", "(true)"),
        ("xs:untypedAtomic('a') instance of xs:string", "(false)"),
        ("xs:untypedAtomic('a') instance of xs:anyAtomicType", "(true)"),
        ("(1 to 1000000000000) instance of xs:integer+", "(true)"),
        ("(1 to 1000000000000) instance of xs:string+", "(false)"),
        ("(2 to 1) instance of xs:string*", "(true)"),
        ("(2 to 1) instance of empty-sequence()", "(true)"),
    ]);
    for kind_test in [
        "node()",
        "text()",
        "comment()",
        "processing-instruction()",
        "processing-instruction(a)",
        "element()",
        "element(a, xs:string?)",
        "attribute(*)",
        "document-node(element(a))",
    ] {
        assert_eq!(result(&format!("1 instance of {kind_test}")), "(false)", "{kind_test}");
        assert_eq!(result(&format!("() instance of {kind_test}*")), "(true)", "{kind_test}");
        assert_eq!(result(&format!("(1, 2) treat as {kind_test}+")), "XPDY0050", "{kind_test}");
    }
}

#[test]
fn xp_12_an_argument_is_converted_to_the_type_of_its_parameter() {
    // `fn:remove` has the parameters `item()*` and `xs:integer`.
    assert_results(&[
        ("remove((4, 5), 1)", "(5)"),
        ("remove((4, 5), xs:byte('1'))", "(5)"),
        ("remove((4, 5), xs:untypedAtomic(' 1 '))", "(5)"),
        ("remove((4, 5), xs:untypedAtomic('a'))", "FORG0001"),
        ("remove((4, 5), xs:untypedAtomic('1.0'))", "FORG0001"),
        ("remove((4, 5), 1.0)", "XPTY0004"),
        ("remove((4, 5), '1')", "XPTY0004"),
        ("remove((4, 5), ())", "XPTY0004"),
        ("remove((4, 5), (1, 2))", "XPTY0004"),
        ("not(1, 2)", "XPST0017 at 0"),
        ("not((1, 2))", "FORG0006"),
        ("string((1, 2))", "XPTY0004"),
        ("string(())", "(\"\")"),
    ]);
    let converted = |expression: &str, expected: ItemType, occurrence: Occurrence| {
        let compiled = super::read(expression).unwrap();
        let context = DynamicContext {
            variables: &[],
            limits: &Limits::new(),
            clock: &Clock::new(&Context::new()),
        };
        let value = compiled.evaluate(context).unwrap();
        let result = Evaluation::new(&compiled, context).converted(value, expected, occurrence);
        result.map(|items| items.iter().map(|item| shown(&item)).collect::<Vec<_>>().join(", "))
    };
    let atomic = |datatype| ItemType::Atomic(AtomicType::BuiltIn(datatype));
    for (expression, expected, result) in [
        // Numbers are only promoted from decimal to float to double.
        ("1.5", atomic(Datatype::Double), Some("xs:double(1.5)")),
        ("xs:byte('1')", atomic(Datatype::Float), Some("xs:float(1)")),
        ("xs:float('1.5')", atomic(Datatype::Double), Some("xs:double(1.5)")),
        ("1e0", atomic(Datatype::Float), None),
        ("1e0", atomic(Datatype::Decimal), None),
        ("xs:float('1')", atomic(Datatype::Integer), None),
        // An `anyURI` is promoted to a string, but a string is never promoted to an `anyURI`.
        ("xs:anyURI('a')", atomic(Datatype::String), Some("\"a\"")),
        ("'a'", atomic(Datatype::AnyUri), None),
        ("1", atomic(Datatype::String), None),
        ("xs:token('a')", atomic(Datatype::String), Some("xs:token(a)")),
        // An untyped value is cast to the type of the parameter. For `numeric` this is `xs:double`.
        ("xs:untypedAtomic(' 1.5 ')", ItemType::Numeric, Some("xs:double(1.5)")),
        ("xs:untypedAtomic('1')", atomic(Datatype::Boolean), Some("true")),
        ("xs:untypedAtomic('a')", ItemType::ANY_ATOMIC, Some("xs:untypedAtomic(a)")),
        ("xs:untypedAtomic('a')", ItemType::Node, None),
        ("(1, 1.5, 1e0)", ItemType::Numeric, Some("1, xs:decimal(1.5), xs:double(1)")),
        (
            "(1, xs:untypedAtomic('2'), 3)",
            atomic(Datatype::Double),
            Some("xs:double(1), xs:double(2), xs:double(3)"),
        ),
        ("(1, 'a')", ItemType::Numeric, None),
        ("1", ItemType::Node, None),
        ("()", ItemType::Node, Some("")),
    ] {
        assert_eq!(converted(expression, expected, Occurrence::ZeroOrMore).ok().as_deref(), result, "{expression}");
    }
    assert!(converted("()", ItemType::Any, Occurrence::OneOrMore).is_err());
}

#[test]
fn xp_22_the_expressions_on_types_follow_their_sections() {
    assert_results(&[
        // Section 3.10.2.
        ("'10' cast as xs:integer", "(10)"),
        ("' 10 ' cast as xs:integer", "(10)"),
        ("xs:untypedAtomic('1e0') cast as xs:double", "(xs:double(1))"),
        ("'a' cast as xs:integer", "FORG0001"),
        ("'2003-02-31' cast as xs:date", "FORG0001"),
        ("() cast as xs:integer?", "()"),
        ("() cast as xs:integer", "XPTY0004"),
        ("('1', '2') cast as xs:integer", "XPTY0004"),
        ("('1', '2') cast as xs:integer?", "XPTY0004"),
        ("xs:byte('1') cast as xs:integer", "(1)"),
        ("(1 cast as xs:string) instance of xs:string", "(true)"),
        ("xs:anyURI('a') cast as xs:string", "(\"a\")"),
        ("'a' cast as xs:untypedAtomic", "(xs:untypedAtomic(a))"),
        // No entity is declared here, and a cast does not require one (Functions and Operators section 17.4.1).
        ("'a' cast as xs:ENTITY", "(xs:ENTITY(a))"),
        ("xs:ENTITY('a b')", "FORG0001"),
        // Section 3.10.4.
        ("xs:integer(())", "()"),
        ("xs:integer('1') instance of xs:integer", "(true)"),
        ("xs:integer(('1', '2'))", "XPTY0004"),
        // Section 3.10.3.
        ("'10' castable as xs:integer", "(true)"),
        ("'a' castable as xs:integer", "(false)"),
        ("() castable as xs:integer?", "(true)"),
        ("() castable as xs:integer", "(false)"),
        ("('1', '2') castable as xs:integer?", "(false)"),
        ("(1 idiv 0) castable as xs:integer", "FOAR0001"),
        // It is unknown whether the text is a date, because its year exceeds a limit of the crate.
        ("'99999999999-01-01' castable as xs:date", "Year"),
        // Section 3.10.5.
        ("5 treat as xs:decimal", "(5)"),
        ("(5 treat as xs:decimal) instance of xs:integer", "(true)"),
        ("5 treat as xs:string", "XPDY0050"),
        ("() treat as item()", "XPDY0050"),
        ("(1, 2) treat as item()", "XPDY0050"),
        ("(1, 2) treat as xs:integer*", "(1, 2)"),
    ]);
}

#[test]
fn the_values_of_a_schema_type_have_their_datatypes() {
    let values = [Value::from(7_u8), Value::from(true), Value::from(8_u8), Value::from(9_u8)];
    let list = SimpleType::from(Datatype::NmTokens);
    let members = Members {
        member_type: list.clone(),
        item_types: [Datatype::UnsignedByte, Datatype::Boolean, Datatype::Integer, Datatype::Integer]
            .map(SimpleType::from)
            .into(),
    };
    let value = || Sequence::of_value(Assessed::new(&values, &list, Some(&members)));
    for (expression, expected) in [
        ("$value", "(xs:unsignedByte(7), true, 8, 9)"),
        ("$value[2]", "(true)"),
        ("$value[5]", "()"),
        ("count($value)", "(4)"),
        ("($value, 1)", "(xs:unsignedByte(7), true, 8, 9, 1)"),
        ("for $item in $value return $item instance of xs:byte", "(false, false, false, false)"),
        ("$value[1] instance of xs:unsignedShort", "(true)"),
        ("$value instance of xs:anyAtomicType+", "(true)"),
        ("$value instance of xs:integer+", "(false)"),
        ("$value[. instance of xs:integer] = 9", "(true)"),
    ] {
        assert_eq!(super::result_with(expression, value(), &Limits::new()), expected, "{expression}");
    }
    assert_eq!(super::result_with("$value", values_of(&[], &list), &Limits::new()), "()");
    // Without a union every item has the item type of the list, and an atomic value has its own type.
    let token = [Value::from("a".parse::<XmlString>().unwrap())];
    assert_eq!(super::result_with("$value", values_of(&token, &list), &Limits::new()), "(xs:NMTOKEN(a))");
    let token_type = Datatype::Token.into();
    assert_eq!(super::result_with("$value", values_of(&token, &token_type), &Limits::new()), "(xs:token(a))");
}
