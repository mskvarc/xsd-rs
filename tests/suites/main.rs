//! The two W3C suites that run whole, read into definitions, literals, expressions and expected results.
//!
//! `XSD_CORPUS` names a directory with the suites, which `tests/corpus/fetch.sh` fills. Without it the tests that need a suite
//! say so and pass. Every number of the tests in a suite is a constant here, so a suite that is only read in part fails.
//!
//! # The XML Schema test suite
//!
//! [`TestSet::read`](xsdtests::metadata::TestSet::read) reads the metadata of one set, and [`cases`](xsdtests::cases::cases)
//! turns its groups into cases. A case is either a schema with its simple types and the values that it fixes, or an instance
//! with the text of each element and attribute that has a simple type. Each case has the result that the suite expects of XSD
//! 1.1, or the reason why it does not run. An assertion, and an enumeration of names, comes with the namespace declarations at
//! its place in the schema.
//!
//! The reader keeps nothing about the order and the number of child elements, or about identity constraints. A test that
//! expects a fault from such a rule does not run where the reader sees that. Eight tests in the sets about datatypes need a
//! name in `OTHER_RULES` for that. In the other sets some tests expect a fault that the case does not hold.
//!
//! The reader knows elements, attributes and types by their local names, and one declaration for each name in a complex type.
//! So in the other sets a few valid instances have a text with a wrong type, such as `elemZ020.v` with two elements `foo` of
//! different namespaces.
//!
//! `xsdtests/expected-differences.md` lists the tests whose expected result does not follow from the standard, and
//! [`differences`](xsdtests::expected_differences::differences) reads them.
//!
//! `xsdtests.rs` lists the sets that are about datatypes, so a part of the suite runs as a loop over one set:
//!
//! ```text
//! let set = TestSet::read(&corpus.join("xsdtests"), "ibmMeta/time.testSet")?;
//! for case in cases(&set) {
//!     match case.content {
//!         // Every definition can be made and every constraint is valid exactly when `case.is_valid`.
//!         Content::Definitions { definitions, constraints, notations } => {}
//!         // Every text is valid and has the value that is fixed for it exactly when `case.is_valid`.
//!         Content::Values { texts, notations } => {}
//!         Content::Refused(_) | Content::NotRun(_) => {}
//!     }
//! }
//! ```
//!
//! # The XPath test suite
//!
//! The evaluator is private, so its suite runs as a unit test. The reader of the catalog stands beside that test, in
//! `src/xpath/tests/qt3/`, and names nothing of the crate. `qt3.rs` includes the same file with `#[path]` and counts what it
//! reads.

#[cfg(feature = "assertions")]
#[path = "../corpus/construction.rs"]
mod construction;
#[path = "../corpus/definition.rs"]
mod definition;
#[path = "../rules/identifiers.rs"]
mod identifiers;
mod qt3;
mod xsdtests;

use std::{env, path::PathBuf};

/// The text of a standard without its tags and the dots around its defined terms, with single spaces.
fn plain(source: &str) -> String {
    let parts = source.split('<').map(|part| part.split_once('>').map_or(part, |(_, text)| text));
    let entities = [("&#183;", ""), ("&#160;", " "), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")];
    let text = entities
        .iter()
        .fold(parts.collect::<String>(), |text, (entity, character)| text.replace(entity, character));
    text.replace('\u{b7}', "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The directory of a suite, or `None` with a message when `XSD_CORPUS` is not set.
fn suite(name: &str) -> Option<PathBuf> {
    let corpus = env::var_os("XSD_CORPUS");
    if corpus.is_none() {
        println!("XSD_CORPUS is not set, so {name} is not read");
    }
    Some(PathBuf::from(corpus?).join(name))
}
