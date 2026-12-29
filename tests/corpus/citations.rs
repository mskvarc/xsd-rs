//! Tests of the vectors as they are written, of their merging, and of the rulings.

use crate::{
    collection::Collection,
    expressions::{ExpressionVector, Outcome, answers},
    identifiers::is_rule,
    importer::{corpus, directory, sources},
    rulings::Rulings,
    vector::{Relation, Subject, Vector},
};
use std::{collections::BTreeSet, fs};

/// The source of a test, which stands before the first colon.
fn source_of(test: &str) -> &str {
    test.split_once(": ").map_or(test, |(source, _)| source)
}

/// The text of a standard without markup, whitespace and the dots that it puts around its defined terms.
fn squeezed(text: &str) -> String {
    let mut plain = String::new();
    let mut is_markup = false;
    for character in text.chars() {
        match character {
            '<' => is_markup = true,
            '>' if is_markup => is_markup = false,
            other if !is_markup && !other.is_whitespace() => plain.push(other),
            _markup_or_space => {}
        }
    }
    let entities = [
        ("&#183;", ""),
        ("\u{b7}", ""),
        ("&#160;", ""),
        ("&#8722;", "\u{2212}"),
        ("&#8800;", "\u{2260}"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
    ];
    entities.iter().fold(plain, |text, (entity, character)| text.replace(entity, character))
}

#[test]
fn cor_3_a_vector_is_a_line_with_a_datatype_a_literal_and_its_tests() {
    let line = r#"{"datatype":"time","literal":"12:00:00","valid":true,"canonical":"12:00:00","greater":{"time":["11:00:00"]},"tests":{"s":["a"]}}"#;
    let vector = Vector::from_line(line).unwrap();
    assert_eq!(
        (vector.literal.as_deref(), vector.is_valid, vector.canonical.as_deref()),
        (Some("12:00:00"), true, Some("12:00:00"))
    );
    assert_eq!(vector.subject.to_string(), "time");
    assert_eq!(
        vector
            .relations
            .iter()
            .map(|(relation, other)| (*relation, other.to_string()))
            .collect::<Vec<_>>(),
        [(Relation::Greater, r#""11:00:00"^^time"#.to_owned())]
    );
    assert_eq!(vector.tests, ["s: a"]);

    let faults = [
        r#"{"literal":"1","valid":true,"tests":{"s":["a"]}}"#,
        r#"{"datatype":"time","literal":"1","tests":{"s":["a"]}}"#,
        r#"{"datatype":"time","literal":"1","valid":true}"#,
        r#"{"datatype":"time","literal":1,"valid":true,"tests":{"s":["a"]}}"#,
        r#"{"datatype":"time","literal":"1","valid":true,"bigger":{"time":["0"]},"tests":{"s":["a"]}}"#,
        r#"{"datatype":"time","definition":{"item":"time"},"literal":"1","valid":true,"tests":{"s":["a"]}}"#,
        r#"{"datatype":"time""#,
    ];
    for fault in faults {
        assert!(Vector::from_line(fault).is_err(), "{fault}");
    }
}

#[test]
fn cor_3_a_vector_about_an_expression_has_its_outcome_and_its_tests() {
    let line = r#"{"expression":"$x + 1","variables":{"x":"2"},"timezone":"-05:00","base_uri":"urn:b","result":[["number","3"]],"tests":{"s":["a"]}}"#;
    let vector = ExpressionVector::from_line(line).unwrap();
    assert_eq!((vector.subject.expression.as_str(), vector.subject.variables["x"].as_str()), ("$x + 1", "2"));
    assert_eq!(
        (vector.subject.timezone.as_deref(), vector.subject.base_uri.as_deref()),
        (Some("-05:00"), Some("urn:b"))
    );
    assert_eq!(vector.outcome, Outcome::Items(vec![("number".to_owned(), "3".to_owned())]));
    assert_eq!(vector.tests, ["s: a"]);
    let error = ExpressionVector::from_line(r#"{"expression":"(","error":["XPST0003"],"tests":{"s":["a"]}}"#).unwrap();
    assert_eq!(error.outcome, Outcome::Error(vec!["XPST0003".to_owned()]));

    let faults = [
        r#"{"result":[],"tests":{"s":["a"]}}"#,
        r#"{"expression":"1","tests":{"s":["a"]}}"#,
        r#"{"expression":"1","result":[]}"#,
        r#"{"expression":"1","result":[],"error":[],"tests":{"s":["a"]}}"#,
        r#"{"expression":"1","result":[["number"]],"tests":{"s":["a"]}}"#,
        r#"{"expression":"1","result":[],"collation":"c","tests":{"s":["a"]}}"#,
        r#"{"expression":"1","variables":{"x":1},"result":[],"tests":{"s":["a"]}}"#,
        r#"{"expression":"1""#,
    ];
    for fault in faults {
        assert!(ExpressionVector::from_line(fault).is_err(), "{fault}");
    }
}

#[test]
fn a_ruling_on_an_expression_is_written_as_a_vector_without_its_tests() {
    let table = |text: &str| toml::from_str(text).unwrap();
    let given = answers(&table(r#"expressions = ['{"expression":"1 +","error":["XPST0003"]}']"#)).unwrap();
    let vector = ExpressionVector::from_line(r#"{"expression":"1 +","error":["XPST0003"],"tests":{"s":["a"]}}"#).unwrap();
    assert_eq!(given, [(vector.subject, vector.outcome)]);
    assert_eq!(answers(&table("id = 'a'")).unwrap(), []);
    assert!(answers(&table(r#"expressions = ['{"expression":"1","result":[],"tests":{}}']"#)).is_none());
    assert!(answers(&table(r#"expressions = ["1"]"#)).is_none());
}

#[test]
fn a_definition_and_the_declarations_of_a_vector_are_read() {
    let line =
        r#"{"definition":{"base":{"members":["int",{"item":"QName"}]},"facets":[["pattern","a"],["length","2","fixed"]]},"valid":false,"tests":{"s":["a"]}}"#;
    assert_eq!(
        Vector::from_line(line).unwrap().subject.to_string(),
        r#"union of (int, list of QName)[pattern "a", length "2"]"#
    );
    let line = r#"{"datatype":"QName","context":{"namespaces":{"p":"urn:a"},"entities":["e"]},"literal":"p:a","valid":true,"tests":{"s":["a"]}}"#;
    assert_eq!(
        Vector::from_line(line).unwrap().subject.to_string(),
        r#"QName with the namespaces {"p": "urn:a"} with the entities ["e"]"#
    );
}

#[test]
fn cor_4_a_literal_of_several_sources_is_merged_and_keeps_their_names() {
    let mut collection = Collection::default();
    for line in [
        r#"{"datatype":"int","literal":"1","valid":true,"canonical":"1","tests":{"s":["a"]}}"#,
        r#"{"datatype":"int","literal":"1","valid":true,"less":{"int":["2"]},"tests":{"t":["b","c"]}}"#,
        r#"{"datatype":"long","literal":"1","valid":true,"tests":{"t":["d"]}}"#,
    ] {
        collection.add(Vector::from_line(line).unwrap());
    }
    let literals: Vec<_> = collection.literals_of("int").collect();
    let [(subject, literal, entry)] = literals.as_slice() else {
        panic!("{literals:?}");
    };
    assert_eq!((subject.to_string().as_str(), *literal), ("int", "1"));
    assert_eq!(entry.tests().collect::<Vec<_>>(), ["s: a", "t: b", "t: c"]);
    assert_eq!((entry.canonical.len(), entry.relations.len()), (1, 1));

    // The empty `hexBinary` is in several files.
    let stored = Collection::stored().unwrap();
    let (_, _, entry) = stored.literals_of("hexBinary").find(|(_, literal, _)| literal.is_empty()).unwrap();
    assert!(entry.tests().map(|test| source_of(test)).collect::<BTreeSet<_>>().len() > 1);
}

#[test]
fn cor_5_tests_that_disagree_have_a_ruling() {
    let disagreements = Collection::load().unwrap().disagreements(&Rulings::load().unwrap());
    assert!(disagreements.is_empty(), "{}", disagreements.join("\n"));
}

#[test]
fn cor_5_a_disagreement_is_found_from_either_side() {
    let find = |lines: &[&str]| {
        let mut collection = Collection::default();
        for line in lines {
            collection.add(Vector::from_line(line).unwrap());
        }
        collection.disagreements(&Rulings::default()).len()
    };
    let one = r#"{"datatype":"int","literal":"1","valid":true,"canonical":"1","less":{"int":["2"]},"tests":{"s":["a"]}}"#;
    assert_eq!(
        find(&[
            one,
            r#"{"datatype":"int","literal":"2","valid":true,"greater":{"int":["1"]},"tests":{"t":["b"]}}"#
        ]),
        0
    );
    assert_eq!(find(&[one, r#"{"datatype":"int","literal":"1","valid":false,"tests":{"t":["b"]}}"#]), 1);
    assert_eq!(
        find(&[one, r#"{"datatype":"int","literal":"1","valid":true,"canonical":"+1","tests":{"t":["b"]}}"#]),
        1
    );
    assert_eq!(
        find(&[
            one,
            r#"{"datatype":"int","literal":"1","valid":true,"equal":{"int":["2"]},"tests":{"t":["b"]}}"#
        ]),
        1
    );
    assert!(find(&[one, r#"{"datatype":"int","literal":"2","valid":true,"less":{"int":["1"]},"tests":{"t":["b"]}}"#]) > 0);
}

#[test]
fn cor_5_every_answer_of_a_ruling_goes_against_a_test() {
    let collection = Collection::load().unwrap();
    let rulings = Rulings::load().unwrap();
    for ruling in &rulings.list {
        assert!(ruling.len() > 0, "{} answers nothing", ruling.id);
        for (question, tests) in ruling.contradicted(&collection) {
            assert!(!tests.is_empty(), "no test needs the answer of {} to {question}", ruling.id);
        }
    }
}

#[test]
fn cor_5_a_ruling_names_a_rule_and_quotes_the_standard() {
    let corpus = corpus();
    if corpus.is_none() {
        println!("XSD_CORPUS is not set, so the quotations are not looked up");
    }
    for ruling in Rulings::load().unwrap().list {
        assert!(is_rule(&ruling.rule), "{} names the rule {}", ruling.id, ruling.rule);
        if let Some(corpus) = &corpus {
            let standard = fs::read_to_string(corpus.join(format!("spec/{}.html", ruling.standard))).unwrap();
            assert!(
                squeezed(&standard).contains(&squeezed_quotation(&ruling.text)),
                "{} does not say {:?}",
                ruling.standard,
                ruling.text
            );
        }
    }
}

/// A quotation as it stands in the squeezed text of a standard. It has no markup, so `<` is only a character.
fn squeezed_quotation(text: &str) -> String {
    text.chars().filter(|character| !character.is_whitespace()).collect()
}

#[test]
fn cor_6_what_xsd_10_did_differently_is_ruled_as_groups() {
    let collection = Collection::load().unwrap();
    let sources = sources().unwrap();
    let old: BTreeSet<_> = sources
        .iter()
        .filter(|source| source.is_for_xsd_10)
        .map(|source| source.name.as_str())
        .collect();
    let rulings = Rulings::load().unwrap();
    let groups: Vec<_> = rulings.list.iter().filter(|ruling| ruling.is_difference_of_editions).collect();
    for known in ["year-zero", "plus-infinity", "hyphen-after-a-range"] {
        assert!(
            groups.iter().any(|ruling| ruling.id == known),
            "{known} is not ruled as a difference of the editions"
        );
    }
    for ruling in groups {
        for test in ruling.contradicted(&collection).into_iter().flat_map(|(_, tests)| tests) {
            assert!(
                old.contains(source_of(&test)),
                "{test} is of no source for XSD 1.0, so {} is no difference of the editions",
                ruling.id
            );
        }
    }
}

#[test]
fn cor_7_a_literal_that_a_source_judges_by_its_own_rules_stays_with_a_ruling() {
    let collection = Collection::stored().unwrap();
    let rulings = Rulings::load().unwrap();
    let refused = collection.literals_of("anyURI").find(|(_, literal, _)| *literal == "f%oobar");
    let (subject, literal, entry) = refused.unwrap();
    assert!(entry.validity[&false].iter().all(|test| source_of(test) == "jing-trang"));
    assert_eq!(rulings.validity(subject, Some(literal)), Some(true));
}

#[test]
fn a_ruling_says_nothing_about_a_literal_with_declarations() {
    let text = "[[ruling]]\nid = \"a\"\nrule = \"QN-2\"\nstandard = \"s\"\ntext = \"t\"\nvalid.QName = [\"p:a\"]\n";
    let rulings = Rulings::from_text(text).unwrap();
    let subject = |line| -> Subject { Vector::from_line(line).unwrap().subject };
    let bare = subject(r#"{"datatype":"QName","literal":"p:a","valid":true,"tests":{"s":["a"]}}"#);
    let declared = subject(r#"{"datatype":"QName","context":{"namespaces":{}},"literal":"p:a","valid":false,"tests":{"s":["a"]}}"#);
    assert_eq!(rulings.validity(&bare, Some("p:a")), Some(true));
    assert_eq!(rulings.validity(&declared, Some("p:a")), None);
    assert!(Rulings::from_text("[[ruling]]\nid = \"a\"\n").is_err());
}

#[test]
fn every_vector_of_this_crate_is_named_after_a_rule() {
    let text = fs::read_to_string(directory().join("vectors/xsd-rs.jsonl")).unwrap();
    let names: BTreeSet<_> = text.lines().flat_map(|line| Vector::from_line(line).unwrap().tests).collect();
    for name in names {
        let rule = name.strip_prefix("xsd-rs: ").unwrap();
        assert!(is_rule(rule), "{rule} is no rule");
    }
}
