//! The names of the static context (XPath 2.0 sections 2.1.1 and 2.3.1).

use crate::{
    Context,
    definition::Limits,
    xpath::{
        Expression,
        fault::Refusal,
        static_context::StaticContext,
        tests::{assert_results, result},
    },
};
use std::format;

#[test]
fn xp_4_a_name_that_the_static_context_does_not_define_is_a_static_error() {
    assert_results(&[
        // An unknown prefix, wherever the grammar allows a prefix.
        ("no:a", "XPST0081 at 0"),
        ("1, no:*", "XPST0081 at 3"),
        ("@no:a", "XPST0081 at 1"),
        ("$no:x", "XPST0081 at 1"),
        ("no:f()", "XPST0081 at 0"),
        ("1 cast as no:t", "XPST0081 at 10"),
        ("element(no:a)", "XPST0081 at 8"),
        ("element(a, no:t)", "XPST0081 at 11"),
        ("for $no:x in 1 return 1", "XPST0081 at 5"),
        ("xmlns:a", "XPST0081 at 0"),
        // An unknown variable. A variable is in scope after its own sequence, up to the end of its expression.
        ("$x", "XPST0008 at 1"),
        ("$ex:value", "XPST0008 at 1"),
        ("for $x in $x return 1", "XPST0008 at 11"),
        ("(for $x in 1 return $x) + $x", "XPST0008 at 27"),
        ("for $x in 1, $y in $x return $x + $y", "(2)"),
        ("for $ex:x in 1 return $ex:x", "(1)"),
        ("for $ex:x in 1 return $x", "XPST0008 at 23"),
        // An unknown function, or a known one with another number of arguments.
        ("f(1)", "XPST0017 at 0"),
        ("ex:true()", "XPST0017 at 0"),
        ("true(1)", "XPST0017 at 0"),
        ("not()", "XPST0017 at 0"),
        ("concat('a')", "XPST0017 at 0"),
        ("xs:integer()", "XPST0017 at 0"),
        ("xs:integer(1, 2)", "XPST0017 at 0"),
        ("xs:true()", "XPST0017 at 0"),
        ("xs:NOTATION('a')", "XPST0017 at 0"),
        ("xs:anyAtomicType('a')", "XPST0017 at 0"),
        ("xs:IDREFS('a')", "XPST0017 at 0"),
        // An unknown atomic type. A name without a prefix is in no namespace here.
        ("1 instance of xs:number", "XPST0051 at 14"),
        ("1 instance of integer", "XPST0051 at 14"),
        ("1 treat as xs:NMTOKENS", "XPST0051 at 11"),
        ("1 instance of xs:anySimpleType", "XPST0051 at 14"),
        ("1 castable as xs:untyped", "XPST0051 at 14"),
        // A type that no value has as its own type.
        ("1 cast as xs:NOTATION", "XPST0080 at 10"),
        ("1 castable as xs:anyAtomicType?", "XPST0080 at 14"),
        ("1 instance of xs:anyAtomicType", "(true)"),
        // An unknown type or declaration of a node.
        ("element(a, xs:number)", "XPST0008 at 11"),
        ("schema-element(a)", "XPST0008 at 15"),
        ("document-node(schema-element(a))", "XPST0008 at 29"),
        ("() instance of schema-attribute(a)", "XPST0008 at 32"),
        ("schema-element(no:a)", "XPST0081 at 15"),
        ("schema-element(xsi:type)", "XPST0008 at 15"),
        ("schema-attribute(no:type)", "XPST0081 at 17"),
        ("schema-attribute(type)", "XPST0008 at 17"),
        ("schema-attribute(xsi:kind)", "XPST0008 at 17"),
        // Four attributes and `xs:error` are part of every schema (XSD 1.1 Part 1 sections 3.2.7 and 3.16.7.3).
        ("1 instance of schema-attribute(xsi:type)", "(false)"),
        ("1 instance of schema-attribute(xsi:nil)", "(false)"),
        ("1 instance of schema-attribute(xsi:schemaLocation)", "(false)"),
        ("() instance of schema-attribute(xsi:noNamespaceSchemaLocation)?", "(true)"),
        ("schema-attribute(xsi:type)", "XPDY0002"),
        ("1 instance of element(*, xs:error)", "(false)"),
        ("1 instance of attribute(a, xs:error)", "(false)"),
        ("1 instance of xs:error", "XPST0051 at 14"),
        // An unknown prefix in a string literal that is cast to a name.
        ("xs:QName('no:a')", "FONS0004 at 0"),
        ("'no:a' cast as xs:QName", "FONS0004 at 15"),
    ]);
}

#[test]
fn a_static_error_is_reported_where_the_expression_is_never_evaluated() {
    assert_results(&[
        ("if (true()) then 1 else $x", "XPST0008 at 25"),
        ("()/no:a", "XPST0081 at 3"),
        ("a[f()]", "XPST0017 at 2"),
        ("true() or $x", "XPST0008 at 11"),
        // A failed cast of a literal is known early, but it is still a dynamic error.
        ("if (true()) then 1 else xs:QName('1')", "(1)"),
        ("xs:QName('1')", "FORG0001"),
    ]);
}

#[test]
fn a_type_without_a_prefix_is_in_the_default_namespace() {
    let evaluate = |namespaces: &Context<'_>, expression: &str| {
        let context = StaticContext {
            namespaces,
            variables: &[],
            base_uri: None,
            limits: &Limits::new(),
        };
        match Expression::new(expression, context) {
            Ok(_) => None,
            Err(Refusal::Fault(fault)) => Some(fault.rule.code()),
            Err(Refusal::Limit(limit)) => panic!("{limit:?}"),
        }
    };
    let schema = Context::new().default_namespace("http://www.w3.org/2001/XMLSchema");
    for expression in ["1 instance of integer", "1 cast as untypedAtomic", "element(a, anyType)"] {
        assert_eq!(evaluate(&schema, expression), None, "{expression}");
        assert!(evaluate(&Context::new(), expression).is_some(), "{expression}");
    }
    // The default namespace does not apply to functions and variables.
    assert_eq!(evaluate(&schema, "integer(1)"), Some("XPST0017"));
    assert_eq!(evaluate(&schema, "true()"), None);
    assert_eq!(evaluate(&schema, "for $x in 1 return $x"), None);
}

#[test]
fn a_literal_becomes_a_name_with_its_prefix() {
    assert_results(&[
        ("xs:QName('ex:a')", "(xs:QName(ex:a))"),
        ("xs:QName(' ex:a ')", "(xs:QName(ex:a))"),
        ("'a' cast as xs:QName", "(xs:QName(a))"),
        ("xs:QName('ex:a') eq xs:QName('ex:a')", "(true)"),
        ("xs:QName('ex:a') eq xs:QName('a')", "(false)"),
        ("xs:QName('ex:a') lt xs:QName('ex:b')", "XPTY0004"),
        ("for $x in xs:QName('ex:a') return string($x)", "(\"ex:a\")"),
        // Only a string literal can be cast to a name.
        ("xs:QName(concat('ex:', 'a'))", "XPTY0004"),
        ("xs:QName(xs:QName('ex:a'))", "(xs:QName(ex:a))"),
        ("'ex:a' castable as xs:QName", "(true)"),
        ("'no:a' castable as xs:QName", "(false)"),
        ("'1' castable as xs:QName", "(false)"),
        ("concat('ex:', 'a') castable as xs:QName", "(false)"),
    ]);
}

#[test]
fn a_variable_hides_an_outer_one_with_the_same_name() {
    assert_eq!(result("$value"), "(7)");
    assert_eq!(result(&format!("{}$x", "for $x in 1, $x in $x + 1 return ".repeat(3))), "(2)");
}
