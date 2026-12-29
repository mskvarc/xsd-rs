//! Test vectors from other projects and from this one, and how to run them against an implementation.
//!
//! `vectors/` holds one file for each source, with a vector on each line. `import/vectors.py` describes the keys of a vector,
//! `sources.md` lists the sources, and `rulings.toml` holds the right answer wherever a source gives a wrong one. The files are
//! merged by datatype and literal when they are read, so a literal keeps the tests of all its sources.
//!
//! # Running the vectors of one datatype
//!
//! Write an [`Implementation`](runner::Implementation) that answers three questions about the literals of the datatype, and give
//! it to [`run`](runner::run):
//!
//! ```text
//! let collection = Collection::load()?;
//! let report = run(&collection, &Rulings::load()?, "decimal", &Decimals);
//! assert!(report.failed.is_empty(), "{report}");
//! ```
//!
//! The report counts the answers that agree with every test, those that differ from a test because of a ruling, and the
//! questions without an answer. It lists every wrong answer with the tests that expect another one. A wrong answer is a
//! defect, or it needs a ruling with a citation. `boolean.rs` is a complete example.
//!
//! A literal with a [`Context`](vector::Context) is valid when it has a value where these declarations are in scope. A literal
//! of `ENTITY` or `QName` without a context is valid when it is in the lexical space. The implementation of `NOTATION` has to
//! answer the same way, although the datatype itself validates nothing. A context says nothing about a kind of declaration
//! that it leaves out. One with `notations` lists every notation, so a name of `NOTATION` that is not there has no value. The
//! questions about canonical representations and relations come with the context too, since the value of a name depends on it.
//!
//! User-defined datatypes are the entries of a [`Collection`](collection::Collection) whose
//! [`Definition`](definition::Definition) is not `BuiltIn`. An entry without a literal says whether the definition itself is
//! valid. No vector has a literal under a definition that cannot be made, as far as `definitions.rs` sees it.
//!
//! # Expressions of XPath
//!
//! `expressions/` holds what a source says about expressions of XPath 2.0, in a file of the same form for each source. The
//! evaluator is private, so `src/xpath/tests/corpus.rs` runs them as a unit test. A right answer stands in `rulings.toml` here
//! too. Many tests of other projects are examples of the standards, whose licence allows no copy, or copies from a test suite
//! of W3C. `import/examples.py` prints those from the sources, and the unit test runs them with the others.
//!
//! # With and without the sources
//!
//! `XSD_CORPUS` names a directory that `fetch.sh` has filled. With it `Collection::load` adds the sources whose vectors are not
//! in the repository, a test imports everything again, and `float_rows.rs` reads every numeral with its bits. `candidates.rs`
//! looks for the rows of each source once more, so a row that a script passes over without a reason is noticed. Without it the
//! tests that need a source say so and pass.

mod boolean;
mod candidates;
mod citations;
mod collection;
#[cfg(feature = "assertions")]
mod construction;
mod counts;
mod coverage;
#[cfg(feature = "assertions")]
mod defined;
mod definition;
mod definitions;
mod dispatch;
mod examples;
#[path = "../../src/xpath/tests/corpus/reader.rs"]
mod expressions;
mod float_rows;
mod floating_point;
#[path = "../rules/identifiers.rs"]
mod identifiers;
mod importer;
mod numeric;
mod ordered;
mod qname;
mod rounding;
mod rulings;
mod runner;
mod sources;
mod temporal;
mod unordered;
mod validity;
mod vector;
