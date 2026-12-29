//! The functions on names, on nodes and on errors (XQuery 1.0 and XPath 2.0 Functions and Operators sections 2 to 4, 11,
//! 14 and 15.5).

use crate::{
    Datatype,
    Value,
    definition::Limits,
    name::QName,
    xpath::tests::{assert_results, result, result_with, values_of},
};
use std::format;

#[test]
fn xp_26_an_error_has_the_name_of_the_caller_and_a_trace_changes_nothing() {
    assert_results(&[
        ("error()", "FOER0000"),
        (
            "error(QName('http://www.example.com/HR', 'myerr:toohighsal'), 'too high')",
            "http://www.example.com/HR#toohighsal",
        ),
        ("error(QName('', 'a'))", "#a"),
        ("error((), 'without a name')", "FOER0000"),
        ("error((), 'without a name', (1, 2))", "FOER0000"),
        ("error(())", "XPTY0004"),
        ("error('a')", "XPTY0004"),
        ("true() or error()", "(true)"),
        ("trace((1, 'a'), 'label')", "(1, \"a\")"),
        ("trace((), 'label')", "()"),
        ("trace(1, ())", "XPTY0004"),
    ]);
}

#[test]
fn xp_39_a_name_has_the_parts_that_it_was_built_from() {
    let example = "http://www.example.com/example";
    let name = |literal: &str| format!("QName('{example}', '{literal}')");
    assert_eq!(result(&format!("local-name-from-QName({})", name("person"))), "(xs:NCName(person))");
    assert_eq!(
        result(&format!("namespace-uri-from-QName({})", name("person"))),
        format!("(xs:anyURI({example}))")
    );
    assert_eq!(result(&format!("prefix-from-QName({})", name("person"))), "()");
    assert_eq!(result(&format!("prefix-from-QName({})", name("ht:person"))), "(xs:NCName(ht))");
    // The prefix is not part of the value.
    assert_eq!(result(&format!("{} eq {}", name("ht:person"), name("person"))), "(true)");
    assert_eq!(result(&format!("{} eq {}", name(" ht:person "), name("Person"))), "(false)");
    assert_results(&[
        ("QName('', 'a'), QName((), 'a')", "(xs:QName(a), xs:QName(a))"),
        ("namespace-uri-from-QName(QName('', 'a'))", "(xs:anyURI())"),
        ("QName('', 'p:a')", "FOCA0002"),
        ("QName((), 'p:a')", "FOCA0002"),
        ("QName('http://a', '1a')", "FOCA0002"),
        ("QName('http://a', 'a:b:c')", "FOCA0002"),
        ("QName('http://a', '')", "FOCA0002"),
        ("local-name-from-QName(()), namespace-uri-from-QName(()), prefix-from-QName(())", "()"),
        ("local-name-from-QName('a')", "XPTY0004"),
        // No item is an element.
        ("resolve-QName('a', 'b')", "XPTY0004"),
        ("resolve-QName('a', ())", "XPTY0004"),
        ("in-scope-prefixes('a')", "XPTY0004"),
        ("namespace-uri-for-prefix('a', 'b')", "XPTY0004"),
    ]);
    // The checked value has no prefix, even if its literal had one.
    let value = [Value::from(QName::new(example, "person").unwrap())];
    let name = Datatype::QName.into();
    let value = || values_of(&value, &name);
    assert_eq!(result_with("prefix-from-QName($value)", value(), &Limits::new()), "()");
    assert_eq!(result_with("local-name-from-QName($value)", value(), &Limits::new()), "(xs:NCName(person))");
}

#[test]
fn xp_40_a_function_on_nodes_only_accepts_the_empty_sequence() {
    for (function, of_nothing) in [
        ("node-name", "()"),
        ("nilled", "()"),
        ("base-uri", "()"),
        ("document-uri", "()"),
        ("name", "(\"\")"),
        ("local-name", "(\"\")"),
        ("namespace-uri", "(xs:anyURI())"),
        ("root", "()"),
    ] {
        assert_eq!(result(&format!("{function}(())")), of_nothing, "{function}");
        assert_eq!(result(&format!("{function}('a')")), "XPTY0004", "{function}");
    }
    // Without the argument for a node these functions use the context item.
    for call in [
        "base-uri()",
        "name()",
        "local-name()",
        "namespace-uri()",
        "root()",
        "lang('en')",
        "id('a')",
        "idref('a')",
        "element-with-id('a')",
    ] {
        assert_eq!(result(call), "XPDY0002", "{call}");
        assert_eq!(result(&format!("1[{call}]")), "XPTY0004", "{call}");
    }
    assert_results(&[
        ("lang('en', 'a')", "XPTY0004"),
        ("lang('en', ())", "XPTY0004"),
        ("id('a', 1), idref('a', 1), element-with-id('a', 1)", "XPTY0004"),
    ]);
}

#[test]
fn xp_40_no_document_exists_and_the_default_collection_is_empty() {
    assert_results(&[
        ("doc(())", "()"),
        ("doc('http://www.example.com/a.xml')", "FODC0002"),
        ("doc('a.xml')", "FODC0002"),
        ("doc('%gg')", "FODC0005"),
        ("doc-available('http://www.example.com/a.xml'), doc-available(())", "(false, false)"),
        ("doc-available(':/')", "FODC0005"),
        ("collection(), collection(())", "()"),
        ("collection('a')", "FODC0004"),
    ]);
}

#[test]
fn a_value_is_its_own_data_and_a_number_when_it_can_be_one() {
    assert_results(&[
        ("data((1, 'a')), data(())", "(1, \"a\")"),
        ("number('15'), number(' 1e2 '), number(1.5)", "(xs:double(15), xs:double(100), xs:double(1.5))"),
        ("number('a'), number(()), number('')", "(xs:double(NaN), xs:double(NaN), xs:double(NaN))"),
        ("('15', '2')[number() = 15]", "(\"15\")"),
        ("number()", "XPDY0002"),
        ("number((1, 2))", "XPTY0004"),
    ]);
}
