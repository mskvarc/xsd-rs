//! Qualified names in a document.

use crate::Outcome;
use roxmltree::{Document, Node};
use xsd_rs::{Context, Error, error::ErrorKind, name::QName};

/// The name of a type in a document, or `None` for a prefix that the document does not bind.
fn type_name(literal: &str, bindings: &[(&str, &str)]) -> Result<Option<QName>, Error> {
    let context = bindings.iter().fold(Context::new(), |context, (prefix, name)| context.namespace(prefix, name));
    match xsd_rs::parse_in(literal, &context) {
        Ok(name) => Ok(Some(name)),
        Err(error) if error.kind() == ErrorKind::Undeclared => Ok(None),
        Err(error) => Err(error),
    }
}

/// A prefix stands for the namespace that the document gives it.
pub(crate) fn a_prefix_is_resolved() -> Outcome {
    let bindings = [("xs", "http://www.w3.org/2001/XMLSchema"), ("ex", "http://example.org/")];
    let name = type_name("ex:colour", &bindings)?;
    assert_eq!(name, Some(QName::new("http://example.org/", "colour")?));
    assert_eq!(name.as_ref().map(QName::local_part), Some("colour"));
    assert_eq!(type_name("dc:title", &bindings)?, None);
    assert!(type_name("ex:", &bindings).is_err());
    Ok(())
}

/// Each element with the context of its place. The contexts borrow every prefix and every namespace name.
fn elements_in_context<'a>(document: &'a Document<'_>) -> Vec<(Node<'a, 'a>, Context<'a>)> {
    let elements = document.descendants().filter(Node::is_element);
    elements
        .map(|element| {
            let context = element.namespaces().fold(Context::new(), |context, namespace| {
                context.namespace(namespace.name().unwrap_or_default(), namespace.uri())
            });
            (element, context)
        })
        .collect()
}

/// A document binds one prefix to two namespaces, and each element keeps its own context.
pub(crate) fn every_element_keeps_its_context() -> Outcome {
    let text = r#"<order xmlns="http://example.org/" xmlns:t="http://example.org/one" type="t:colour">
        <item xmlns:t="http://example.org/two" type="t:colour"/>
        <item type="colour"/>
    </order>"#;
    let document = Document::parse(text)?;
    let elements = elements_in_context(&document);

    let mut types = Vec::new();
    for (element, context) in &elements {
        let literal = element.attribute("type").ok_or("an element without a type")?;
        types.push(xsd_rs::parse_in::<QName>(literal, context)?);
    }
    let namespaces = types.iter().map(QName::namespace).collect::<Vec<_>>();
    let expected = ["http://example.org/one", "http://example.org/two", "http://example.org/"];
    assert_eq!(namespaces, expected.map(Some));
    Ok(())
}
