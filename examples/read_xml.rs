//! How do I read the typed elements of an XML document?
//!
//! You need this when a document says in an attribute which datatype the text of an element has, as `xsi:type` does. This
//! example uses the parser `roxmltree`, and any other one works too.
//!
//! Two things are easy to forget. The text of an element often has line breaks and spaces around it, and no operation
//! removes them, so call `normalize_white_space` first. And `xs:date` is a name with a prefix. A document can choose any
//! prefix, so look up the namespace and don't compare the text with `xs:date`.

use roxmltree::{Document, Node};
use std::error::Error;
use xsd_rs::{Context, Datatype, Value, name::QName, numeric::Decimal, temporal::Date};

/// A document with two prefixes for the namespace of XSD.
const ORDER: &str = r#"<order xmlns:xs="http://www.w3.org/2001/XMLSchema">
    <day type="xs:date">
        2002-10-10
    </day>
    <price type="d:decimal" xmlns:d="http://www.w3.org/2001/XMLSchema"> 12.50 </price>
    <count type="xs:unsignedByte">300</count>
    <colour type="d:colour">red</colour>
</order>"#;

/// Returns the value of an element under the datatype that its attribute names.
fn read(element: Node<'_, '_>) -> Result<Value, Box<dyn Error>> {
    let context = element.namespaces().fold(Context::new(), |context, namespace| {
        context.namespace(namespace.name().unwrap_or_default(), namespace.uri())
    });
    let name: QName = xsd_rs::parse_in(element.attribute("type").ok_or("no type")?, &context)?;
    let datatype = Datatype::from_expanded_name(name.namespace().unwrap_or_default(), name.local_part());
    let datatype = datatype.ok_or("the datatype isn't one of XSD")?;
    let text = datatype.normalize_white_space(element.text().unwrap_or_default());
    // The context is for a value that is a name with a prefix itself.
    Ok(datatype.parse_in(&text, &context)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let document = Document::parse(ORDER)?;
    let mut elements = document.root_element().children().filter(Node::is_element).map(read);
    let mut next = || elements.next().ok_or("an element is missing")?;

    assert_eq!(next()?, Value::from(xsd_rs::parse::<Date>("2002-10-10")?));
    assert_eq!(next()?, Value::from(xsd_rs::parse::<Decimal>("12.5")?));
    for reason in ["the number is not an integer from 0 to 255", "the prefix is not declared"] {
        let message = next().err().ok_or("no error")?.to_string();
        assert!(message.ends_with(reason));
        println!("{message}");
    }
    Ok(())
}
