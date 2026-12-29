//! Reads the text of an XML document so that `roxmltree` can parse it.

use roxmltree::{Document, Error, Node, ParsingOptions};
use std::{collections::BTreeMap, fs, path::Path};

/// How often the references in the text of a document are replaced. Entities of the suite are nested about ten times.
const DEPTH: usize = 32;

/// The longest text that references may grow to.
const LONGEST: usize = 1 << 20;

/// The text of a document in UTF-8 or UTF-16.
fn decoded(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|fault| format!("a document cannot be read, {fault}"))?;
    let units = |to_unit: fn([u8; 2]) -> u16| {
        let units = bytes.as_chunks().0.iter().skip(1).copied().map(to_unit);
        String::from_utf16(&units.collect::<Vec<_>>()).map_err(|fault| fault.to_string())
    };
    match bytes.as_slice() {
        [0xFF, 0xFE, ..] => units(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => units(u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, text @ ..] => String::from_utf8(text.to_vec()).map_err(|fault| fault.to_string()),
        text => String::from_utf8(text.to_vec()).map_err(|fault| fault.to_string()),
    }
}

/// The text of a document that [`parsed`] takes.
///
/// `roxmltree` refuses deeply nested entities, because they can be an attack. Those of the suite are written by hand and
/// replaced here, within limits.
pub(crate) fn read(path: &Path) -> Result<String, String> {
    let text = decoded(path)?;
    match Document::parse_with_options(&text, options()).map(|_| ()) {
        Err(Error::EntityReferenceLoop(_)) => expanded(&text).ok_or_else(|| "the entities are nested too deeply".to_owned()),
        Ok(()) => Ok(text),
        Err(fault) => Err(format!("no document of XML 1.0, {fault}")),
    }
}

/// Some documents of the suite declare entities.
fn options<'a>() -> ParsingOptions<'a> {
    ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    }
}

/// Parses the text of a document.
pub(crate) fn parsed(text: &str) -> Result<Document<'_>, String> {
    Document::parse_with_options(text, options()).map_err(|fault| fault.to_string())
}

/// The namespace names in scope at an element by prefix, with an empty prefix for the default namespace.
pub(crate) fn namespaces(node: Node<'_, '_>) -> BTreeMap<String, String> {
    let bindings = node.namespaces().map(|namespace| (namespace.name().unwrap_or_default(), namespace.uri()));
    // `xmlns=""` takes the default namespace away.
    let bindings = bindings.filter(|(_, uri)| !uri.is_empty());
    bindings.map(|(prefix, uri)| (prefix.to_owned(), uri.to_owned())).collect()
}

/// A document without its document type declaration, and with the references to the entities that it declares replaced.
fn expanded(text: &str) -> Option<String> {
    let (before, rest) = text.split_once("<!DOCTYPE")?;
    let (subset, body) = rest.split_once('[')?.1.split_once("]>")?;
    let mut entities = BTreeMap::new();
    for declaration in without_comments(subset).split("<!ENTITY").skip(1) {
        let (name, value) = declaration.trim_start().split_once(char::is_whitespace)?;
        let quote = value.trim_start().chars().next().filter(|character| "\"'".contains(*character))?;
        let value = value.split(quote).nth(1)?;
        // The first declaration of an entity is the one that counts.
        entities.entry(name.to_owned()).or_insert_with(|| value.to_owned());
    }
    let mut body = body.to_owned();
    for _ in 0..DEPTH {
        let next = replaced(&body, &entities);
        if next == body {
            return Some(format!("{before}{body}"));
        }
        if next.len() > LONGEST {
            return None;
        }
        body = next;
    }
    None
}

/// The text outside comments.
fn without_comments(text: &str) -> String {
    let mut parts = text.split("<!--");
    let first = parts.next().unwrap_or_default().to_owned();
    parts.filter_map(|part| part.split_once("-->")).fold(first, |text, (_, after)| text + after)
}

/// The text with each reference to a declared entity replaced once.
fn replaced(text: &str, entities: &BTreeMap<String, String>) -> String {
    let mut parts = text.split('&');
    let mut result = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        if let Some((value, after)) = part.split_once(';').and_then(|(name, after)| Some((entities.get(name)?, after))) {
            result.push_str(value);
            result.push_str(after);
        } else {
            result.push('&');
            result.push_str(part);
        }
    }
    result
}

#[test]
fn nested_entities_are_replaced_by_their_first_declaration() {
    let text = "<!DOCTYPE a [<!ENTITY x \"1\"> <!-- <!ENTITY y '9'> --> <!ENTITY y '&x;&x;'><!ENTITY x \"2\">]><a b=\"&y;\">&lt;&z;</a>";
    assert_eq!(expanded(text).as_deref(), Some("<a b=\"11\">&lt;&z;</a>"));
    assert_eq!(expanded("<!DOCTYPE a [<!ENTITY x '&x;&x;'>]><a>&x;</a>"), None);
}
