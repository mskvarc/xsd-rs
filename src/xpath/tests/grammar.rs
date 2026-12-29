//! The productions of XPath 2.0 appendix A.1, its lexical structure and the precedence of its operators.

use crate::xpath::{
    fault::{Refusal, StaticRule},
    tests::{assert_results, read},
};
use std::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// One or more valid expressions for each production of the grammar.
const ACCEPTED: &[(&str, &[&str])] = &[
    ("1 XPath, 2 Expr", &["1", "1, 2", " 1 ,2 "]),
    (
        "3 ExprSingle",
        &["for $x in 1 return 1", "some $x in 1 satisfies 1", "if (1) then 1 else 1", "1 or 1"],
    ),
    (
        "4 ForExpr, 5 SimpleForClause",
        &["for $x in 1 return $x", "for $x in 1, $ex:y in $x return $ex:y", "for$x in 1 return 1"],
    ),
    ("6 QuantifiedExpr", &["some $x in 1 satisfies $x", "every $x in 1, $y in $x satisfies $y"]),
    ("7 IfExpr", &["if (1, 2) then 1 else 2", "if(1)then 1 else if (2) then 3 else 4"]),
    ("8 OrExpr, 9 AndExpr", &["1 or 0 or 1", "1 and 0 and 1"]),
    ("10 ComparisonExpr, 22 GeneralComp", &["1 = 2", "1 != 2", "1 < 2", "1 <= 2", "1 > 2", "1 >= 2"]),
    (
        "23 ValueComp, 24 NodeComp",
        &["1 eq 2", "1 ne 2", "1 lt 2", "1 le 2", "1 gt 2", "1 ge 2", "() is ()", "() << ()", "() >> ()"],
    ),
    ("11 RangeExpr", &["1 to 2"]),
    ("12 AdditiveExpr, 13 MultiplicativeExpr", &["1 + 2 - 3", "1 * 2 div 3 idiv 4 mod 5"]),
    ("14 UnionExpr, 15 IntersectExceptExpr", &["() union () | ()", "() intersect () except ()"]),
    ("16 InstanceofExpr, 17 TreatExpr", &["1 instance of item()", "1 treat as item()"]),
    (
        "18 CastableExpr, 19 CastExpr, 49 SingleType",
        &[
            "1 castable as xs:string",
            "1 castable as xs:string?",
            "1 cast as xs:string",
            "1 cast as xs:string ?",
        ],
    ),
    ("20 UnaryExpr, 21 ValueExpr", &["-1", "+1", "- + --1"]),
    (
        "25 PathExpr, 26 RelativePathExpr",
        &["/", "/a", "//a", "a/b//c", "/a/b", "5 * /", "(/) * 5", "(1)/(2)"],
    ),
    ("27 StepExpr, 28 AxisStep, 39 PredicateList", &["a", "a[1]", "a[1][2]", "(1)[1][1]/a[1]"]),
    (
        "29 ForwardStep, 30 ForwardAxis",
        &[
            "child::a",
            "descendant::a",
            "attribute::a",
            "self::a",
            "descendant-or-self::a",
            "following-sibling::a",
            "following::a",
            "namespace::a",
            "child :: a",
        ],
    ),
    ("31 AbbrevForwardStep", &["@a", "@*", "@ex:a", "a"]),
    (
        "32 ReverseStep, 33 ReverseAxis, 34 AbbrevReverseStep",
        &[
            "parent::a",
            "ancestor::a",
            "preceding-sibling::a",
            "preceding::a",
            "ancestor-or-self::a",
            "..",
            "../a",
        ],
    ),
    (
        "35 NodeTest, 36 NameTest, 37 Wildcard",
        &["child::text()", "ex:a", "*", "ex:*", "*:a", "child::*", "child::element"],
    ),
    (
        "38 FilterExpr, 40 Predicate",
        &["(1, 2)[2]", "$value[1, 2]", "1[1]", "'a'[1]", "not(1)[1]", ".[1]"],
    ),
    (
        "41 PrimaryExpr, 46 ParenthesizedExpr, 47 ContextItemExpr",
        &["1", "$value", "()", "((1, 2), 3)", ".", "not(1)"],
    ),
    (
        "42 Literal, 43 NumericLiteral, 71 to 73",
        &["1", "007", "1.", ".5", "1.50", "1e0", "1.e+3", ".5E-3", "1.5e03"],
    ),
    (
        "74 StringLiteral, 75 EscapeQuot, 76 EscapeApos",
        &["''", "\"\"", "'it''s'", "\"a \"\"b\"\"\"", "'\"'"],
    ),
    ("44 VarRef, 45 VarName", &["$value", "$ value", "$(: a comment :)value"]),
    ("48 FunctionCall", &["true()", "true ( )", "fn:not(1)", "concat(1, 2, 3)", "xs:string((1, 2))"]),
    (
        "50 SequenceType, 51 OccurrenceIndicator",
        &[
            "() instance of empty-sequence()",
            "1 instance of item()?",
            "1 instance of item() *",
            "1 instance of item()+",
        ],
    ),
    (
        "52 ItemType, 53 AtomicType, 55 AnyKindTest",
        &["1 instance of xs:integer", "1 instance of node()"],
    ),
    ("56 DocumentTest", &["document-node()", "document-node(element(a))"]),
    (
        "57 TextTest, 58 CommentTest, 59 PITest",
        &[
            "text()",
            "comment()",
            "processing-instruction()",
            "processing-instruction(a)",
            "processing-instruction('a')",
        ],
    ),
    (
        "60 AttributeTest, 61 AttribNameOrWildcard, 68 to 70",
        &[
            "attribute()",
            "attribute(*)",
            "attribute(a)",
            "attribute(ex:a, xs:string)",
            "attribute(*, xs:IDREFS)",
        ],
    ),
    (
        "64 ElementTest, 65 ElementNameOrWildcard",
        &["element()", "element(*)", "element(a, xs:string)", "element(*, xs:anyType?)"],
    ),
    (
        "77 Comment",
        &[
            "1 (: a :)",
            "(: a (: b :) c :) 1",
            "1 (:::) + (:(:):):) 1",
            "5 instance (: strange place for a comment :) of xs:integer",
        ],
    ),
    (
        "78 QName, 79 NCName",
        &["ex:a", "a.b-c", "_1", "\u{e9}t\u{e9}", "a-1", "div", "for", "if", "or or or"],
    ),
];

/// Expressions with a syntax error. A `^` marks the token at which it is found.
const REFUSED: &[&str] = &[
    "^",
    " ^",
    "1,^,",
    "1 ^if (1) then 2 else 3",
    "1 + ^if (1) then 2 else 3",
    // The star is an operator, because no name follows the colon.
    "1 *^:2",
    "^:f()",
    "for $x in 1^",
    "for $x in 1, ^y in 1 return 1",
    "for $x ^return 1",
    "every $x in 1 ^return $x",
    "if (1) then 2^",
    "if (1) ^else 2",
    "if (^) then 1 else 2",
    "1 or^",
    "1 and^",
    "1 = 2 ^= 3",
    "1 eq 2 ^lt 3",
    "1 = 2 ^eq 3",
    "1 to 2 ^to 3",
    "1 +^",
    "1 div^",
    "() |^",
    "() except^",
    "1 instance ^xs:integer",
    "1 instance of xs:integer ^instance of xs:integer",
    "1 instance of xs:integer ^cast as xs:string",
    "1 treat ^item()",
    "1 castable as item^()",
    "1 cast as xs:string *^",
    "1 cast as xs:string ^cast as xs:string",
    "-^",
    "1 ^! 2",
    "1 eq eq ^2",
    "() < ^< ()",
    "//^",
    "//^/",
    "/*^5",
    "/^[1]",
    "/ ^/a",
    "/ ^//a",
    "-/^[1]",
    "1 + /^[1]/a",
    "1 ^'abc",
    "(1 ^'abc",
    "1 ^2.3.4",
    "/'abc^",
    "a/ ^/b",
    "processing-instruction('abc^",
    "4 + / * ^5",
    "a/^",
    "a[^]",
    "child::^",
    "child::^1",
    "^sibling::a",
    "@^",
    "..^.",
    "ex^: a",
    "* ^:a",
    "ex ^:*",
    "(1, 2)[2^",
    "1^]",
    "^{1}",
    "1 ^2",
    "1.5^.2",
    "$^",
    "$^1",
    "(^",
    "(1^",
    "^)",
    "not(1^",
    "concat(1,^)",
    "() instance of empty-sequence(^1)",
    "() instance of empty-sequence()^?",
    "1 instance of item()+ +^",
    "1 instance of ^1",
    "text(^1)",
    "document-node(^attribute())",
    "attribute(a, xs:string^?)",
    "element(a,^)",
    "schema-element(^*)",
    "processing-instruction(^*)",
];

/// The position and the rule of the static error in an expression.
fn fault(expression: &str) -> (usize, StaticRule) {
    match read(expression) {
        Err(Refusal::Fault(fault)) => (fault.position, fault.rule),
        other => panic!("{expression:?}: {other:?}"),
    }
}

/// The tree of an expression as a text, to compare it with another one.
fn tree(expression: &str) -> String {
    format!("{:?}", read(expression).unwrap_or_else(|refusal| panic!("{expression}: {refusal:?}")))
}

#[test]
fn xp_1_every_production_accepts_some_expressions_and_refuses_others() {
    for (production, expressions) in ACCEPTED {
        for expression in *expressions {
            if let Err(refusal) = read(expression) {
                panic!("{production}: {expression}: {refusal:?}");
            }
        }
    }
    for marked in REFUSED {
        let (before, after) = marked.split_once('^').unwrap();
        let (position, rule) = fault(&format!("{before}{after}"));
        assert_eq!((position, rule.code()), (before.len(), "XPST0003"), "{marked}: {rule}");
    }
}

#[test]
fn xp_1_whitespace_and_comments_separate_tokens() {
    // The examples of section A.2.4.1, of section A.1.3 and of section A.2.2.
    assert_eq!(fault("foo- foo").1.code(), "XPST0003");
    assert_eq!(tree("foo -foo"), tree("foo - foo"));
    assert_eq!(tree("foo(: This is a comment :)- foo"), tree("foo - foo"));
    for expression in ["10div 3", "10 div3", "10div3", "10 div 3.a", "1.2.3"] {
        assert_eq!(fault(expression).1.code(), "XPST0003", "{expression}");
    }
    assert_results(&[
        ("for (: set up loop :) $i in 3 return $i", "(3)"),
        ("(: commenting out a (: comment :) may be confusing, but often helpful :) 1", "(1)"),
        ("\"this is just a string :)\"", "(\"this is just a string :)\")"),
        ("(: \"this is just a string :)\" :)", "XPST0003 at 32"),
        ("\"this is another string (:\"", "(\"this is another string (:\")"),
        ("(: \"this is another string (:\" :)", "XPST0003 at 33"),
        ("10 div(: a comment is no operand :)5", "(xs:decimal(2))"),
        ("\t1\r\n+\n1 ", "(2)"),
    ]);
}

#[test]
fn xp_1_the_position_of_an_error_inside_a_token_is_exact() {
    assert_eq!(fault("1 + 'abc"), (8, StaticRule::StringLiteral));
    // Of two errors the first one is reported.
    assert_eq!(fault("1 + ) 'abc"), (4, StaticRule::Operand));
    assert_eq!(fault("1 (: a (: b :)"), (14, StaticRule::Comment));
    assert_eq!(fault("1 (:"), (4, StaticRule::Comment));
    assert_eq!(fault("'a\u{1}'"), (2, StaticRule::XmlCharacter));
    assert_eq!(fault("1 (: \u{fffe} :)"), (5, StaticRule::XmlCharacter));
    assert_eq!(fault("1 # 2"), (2, StaticRule::Token));
    assert_eq!(fault("12ab"), (2, StaticRule::NumberEnd));
    assert_eq!(fault("1.5.2"), (3, StaticRule::NumberEnd));
    assert_eq!(fault("1e+ 2"), (1, StaticRule::NumberEnd));
    assert_eq!(fault("\u{e9} \u{e9}"), (3, StaticRule::Operator));
}

#[test]
fn xp_2_operators_bind_as_the_table_of_the_grammar_says() {
    // Each pair combines an operator with the next one of the table, in both orders where the grammar allows it.
    for (plain, grouped) in [
        ("1 or 0 and 0", "1 or (0 and 0)"),
        ("0 and 0 or 1", "(0 and 0) or 1"),
        ("0 and 1 = 1", "0 and (1 = 1)"),
        ("1 eq 1 and 0", "(1 eq 1) and 0"),
        ("1 = 1 to 2", "1 = (1 to 2)"),
        ("1 to 2 = 1", "(1 to 2) = 1"),
        ("1 to 1 + 1", "1 to (1 + 1)"),
        ("1 - 1 to 1", "(1 - 1) to 1"),
        ("1 + 2 * 3", "1 + (2 * 3)"),
        ("1 div 2 - 3", "(1 div 2) - 3"),
        ("1 * a | b", "1 * (a | b)"),
        ("a union b mod 1", "(a union b) mod 1"),
        ("a | b intersect c", "a | (b intersect c)"),
        ("a except b | c", "(a except b) | c"),
        ("a intersect b instance of item()", "a intersect (b instance of item())"),
        ("1 treat as item() instance of item()", "(1 treat as item()) instance of item()"),
        ("1 castable as xs:string treat as item()", "(1 castable as xs:string) treat as item()"),
        ("1 cast as xs:string castable as xs:string", "(1 cast as xs:string) castable as xs:string"),
        ("-1 cast as xs:string", "(-1) cast as xs:string"),
        ("-$value[1]", "-($value[1])"),
        ("-$value/a", "-($value/a)"),
        ("1, 2 or 3", "1, (2 or 3)"),
        ("1 or 0, 2", "(1 or 0), 2"),
        ("for $x in 1 return 1 or 0", "for $x in 1 return (1 or 0)"),
        ("for $x in 1 return 1, 2", "(for $x in 1 return 1), 2"),
        ("if (1) then 2 else 3 + 4", "if (1) then 2 else (3 + 4)"),
        ("some $x in 1 satisfies 1 = 1", "some $x in 1 satisfies (1 = 1)"),
        ("4 treat as item() + - 5", "(4 treat as item()+) - 5"),
        ("4 cast as xs:integer? * 5", "(4 cast as xs:integer?) * 5"),
    ] {
        assert_eq!(tree(plain), tree(grouped), "{plain}");
    }
    // Operators of one precedence are applied from left to right.
    assert_results(&[
        ("10 - 2 - 3", "(5)"),
        ("10 - 2 + 3", "(11)"),
        ("100 div 10 div 5", "(xs:decimal(2))"),
        ("2 * 7 mod 4 idiv 2", "(1)"),
        ("10 - (2 - 3)", "(11)"),
        ("- - 1 + -+-1", "(2)"),
    ]);
}

#[test]
fn xp_3_a_reserved_name_is_not_a_function() {
    for name in ["empty-sequence", "if", "item", "typeswitch"] {
        // An `if` only starts a conditional expression where the grammar allows an `ExprSingle`.
        assert_eq!(fault(&format!("1 + {name}()")), (4, StaticRule::ReservedName), "{name}");
        assert_eq!(fault(&format!("ex:{name}()")), (0, StaticRule::Function), "{name}");
    }
    for name in [
        "attribute",
        "comment",
        "document-node",
        "element",
        "node",
        "processing-instruction",
        "schema-attribute",
        "schema-element",
        "text",
    ] {
        // Without a prefix these names start a kind test, which cannot contain a number.
        assert_eq!(fault(&format!("{name}(1)")).1.code(), "XPST0003", "{name}");
        assert_eq!(fault(&format!("fn:{name}(1)")), (0, StaticRule::Function), "{name}");
        assert!(read(name).is_ok(), "{name} is the name of an element too");
    }
}

#[test]
fn xp_11_a_literal_has_the_type_of_its_form() {
    assert_results(&[
        ("007", "(7)"),
        ("1.50", "(xs:decimal(1.5))"),
        ("5.", "(xs:decimal(5))"),
        ("125E2", "(xs:double(12500))"),
        ("1e400", "(xs:double(INF))"),
        (
            "12345678901234567890123456789012345678901234567890",
            "(12345678901234567890123456789012345678901234567890)",
        ),
        ("\"He said, \"\"I don't like it.\"\"\"", "(\"He said, \\\"I don't like it.\\\"\")"),
        ("'it''s '''''", "(\"it's ''\")"),
        ("'a\"\"b'", "(\"a\\\"\\\"b\")"),
        // Every line break becomes a line feed (section A.2.3.1).
        ("'a\r\nb\rc\n\r'", "(\"a\\nb\\nc\\n\\n\")"),
    ]);
}

#[test]
fn an_unknown_name_is_only_reported_when_there_is_no_syntax_error() {
    assert_results(&[("$x + $y", "XPST0008 at 1"), ("$x + 'a", "XPST0003 at 7"), ("1 + ex:f($x)", "XPST0008 at 10")]);
}

#[test]
fn every_rule_has_a_clause_of_its_own() {
    let rules = [
        StaticRule::Token,
        StaticRule::XmlCharacter,
        StaticRule::Comment,
        StaticRule::StringLiteral,
        StaticRule::NumberEnd,
        StaticRule::Operand,
        StaticRule::Operator,
        StaticRule::Associativity,
        StaticRule::Expected("then"),
        StaticRule::Name,
        StaticRule::NodeTest,
        StaticRule::Axis,
        StaticRule::ReservedName,
        StaticRule::Prefix,
        StaticRule::PrefixInLiteral,
        StaticRule::Variable,
        StaticRule::Function,
        StaticRule::AtomicType,
        StaticRule::TargetType,
        StaticRule::SchemaType,
        StaticRule::Declaration,
    ];
    let mut clauses = rules.iter().map(ToString::to_string).collect::<Vec<_>>();
    clauses.sort();
    clauses.dedup();
    assert_eq!(clauses.len(), rules.len());
    assert!(clauses.iter().all(|clause| !clause.is_empty()));
}
