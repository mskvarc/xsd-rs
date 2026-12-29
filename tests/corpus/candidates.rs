//! Whether every row of a source became a vector or is listed as unread with a reason.
//!
//! The scripts know the rows that they look for. Here the rows are found once more, by the text of a line or of a tag alone, so
//! a row that a script passes over is noticed. The numbers show that this search finds what it found before.

use crate::{
    expressions::ExpressionVector,
    importer::{corpus, directory, imported, sources},
    vector::Vector,
};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// How the rows of a source are found.
enum Search {
    /// A row begins at each line that the function accepts, below the first line with the text. The lines that stand further to
    /// the right below it belong to it. A row is named after its file and the number of a line. A path with a slash at its end
    /// stands for the files of a directory.
    Lines(&'static [&'static str], &'static str, fn(&str) -> bool),
    /// The function gives the names of the rows.
    Names(fn(&Path) -> Vec<String>),
}

/// The rows of each source, with their number.
const CANDIDATES: [(&str, Search, usize); 31] = [
    ("csvw", Search::Names(of_csvw), 282),
    ("data-shapes", Search::Names(of_shacl), 271),
    ("dectest", Search::Names(of_dectest), 65_127),
    ("dotnet", Search::Lines(DOTNET, "", in_csharp), 176),
    ("double-conversion", Search::Names(of_shortest_digits), 110_000),
    ("elementpath", Search::Lines(ELEMENTPATH, "", in_python), 3_922),
    (
        "fxx",
        Search::Lines(&["freetype-2-7.txt", "tencent-rapidjson.txt"], "", |line| !line.is_empty()),
        7_129,
    ),
    ("iana", Search::Names(of_subtags), 9_301),
    ("jena", Search::Lines(JENA, "", in_jena), 1_042),
    ("jing-trang", Search::Names(of_jing), 385),
    (
        "libxml2",
        Search::Lines(&["result/regexp/"], "", |line| {
            [": Ok", ": Fail", "failed to compile"].iter().any(|end| line.ends_with(end))
        }),
        173,
    ),
    ("libxml2", Search::Names(of_libxml2), 232),
    (
        "oxsdatatypes",
        Search::Lines(OXSDATATYPES, "mod tests", |line| line.trim_start().starts_with("assert")),
        515,
    ),
    ("pyxb", Search::Lines(&["tests/datatypes/"], "", in_python), 391),
    ("pyxb", Search::Names(of_pyxb), 12),
    (
        "rdf-literal-js",
        Search::Lines(&["test/index-test.ts"], "", |line| line.contains("literal(")),
        109,
    ),
    ("rdf-tests", Search::Names(of_rdf), 119),
    (
        "rdf-validate-datatype",
        Search::Lines(&["test/test-validate-term.ts"], "testCases", |line| line.trim_start().starts_with('[')),
        386,
    ),
    ("rdf-xsd", Search::Lines(&["spec/duration_spec.rb", "spec/numeric_spec.rb"], "", in_ruby), 297),
    ("rdf-xsd", Search::Names(of_ruby_lists), 142),
    ("rdf4j", Search::Lines(&["XMLDatatypeUtilTest.java"], "", in_java), 12),
    ("rdflib", Search::Lines(RDFLIB, "", in_python), 63),
    ("shexTest", Search::Names(of_shex), 1_309),
    ("spec", Search::Names(of_spec), 251),
    ("threetenbp", Search::Lines(THREETEN, "", in_java), 1_176),
    ("ucd", Search::Names(of_ucd), 4_437),
    ("xerces-c", Search::Lines(&["XSValueTest.cpp"], "", in_xerces), 781),
    ("xerces-j", Search::Lines(XERCES_J, "", in_java), 54),
    ("xmlschema", Search::Lines(XMLSCHEMA, "", in_python), 463),
    ("xmlts", Search::Names(of_xmlts), 855),
    ("xsdata", Search::Lines(&["tests/models/test_datatype.py"], "", in_python), 154),
];

/// The files of .NET.
const DOTNET: &[&str] = &["ToTypeTests.cs", "XmlConvertEndOfDayTests.cs", "VerifyNameTests1.cs"];
/// The files of elementpath.
const ELEMENTPATH: &[&str] = &[
    "tests/test_datatypes.py",
    "tests/test_regex.py",
    "tests/test_xpath1_parser.py",
    "tests/test_xpath2_constructors.py",
    "tests/test_xpath2_functions.py",
    "tests/test_xpath2_parser.py",
];
/// The files of Jena.
const JENA: &[&str] = &["TestTypedLiterals.java", "TestNodeValue.java", "TestXSDFuncOp.java", "TestCastXSD.java"];
/// The files of oxsdatatypes.
const OXSDATATYPES: &[&str] = &["date_time.rs", "duration.rs", "decimal.rs", "double.rs"];
/// The files of `RDFLib`.
const RDFLIB: &[&str] = &["test/test_literal/test_literal.py", "test/test_literal/test_special_doubles.py"];
/// The files of the `ThreeTen` backport.
const THREETEN: &[&str] = &[
    "src/test/java/org/threeten/bp/TestLocalDate.java",
    "src/test/java/org/threeten/bp/TestLocalTime.java",
    "src/test/java/org/threeten/bp/TestOffsetTime.java",
    "src/test/java/org/threeten/bp/TestLocalDateTime.java",
    "src/test/java/org/threeten/bp/TestOffsetDateTime.java",
];
/// The files of Xerces-J.
const XERCES_J: &[&str] = &[
    "tests/org/apache/xerces/impl/dv/xs/DateDVTest.java",
    "tests/org/apache/xerces/jaxp/datatype/XMLGregorianCalendarTest.java",
];
/// The files of xmlschema.
const XMLSCHEMA: &[&str] = &[
    "tests/validators/test_builtins.py",
    "tests/validators/test_facets.py",
    "tests/validators/test_simple_types.py",
];

/// Whether a line of Python is an assertion, or a call of one of the methods that elementpath and xmlschema check with.
fn in_python(line: &str) -> bool {
    let starts = [
        "self.assert",
        "self.check_",
        "self.wrong_",
        "with self.assertRaises",
        "with pytest.raises",
        "assert ",
    ];
    starts.iter().any(|start| line.trim_start().starts_with(start))
}

/// Whether a line of Java is an assertion or reads a text.
fn in_java(line: &str) -> bool {
    let statement = line.trim_start();
    statement.starts_with("assert") || statement.starts_with("fail(") || (statement.contains(".parse(") && !statement.contains("->"))
}

/// Whether a line of Java calls a method of the tests of Jena that makes an assertion. A test can stand on one line.
fn in_jena(line: &str) -> bool {
    let statement = line
        .split_once("() ")
        .map_or(line, |(_, body)| body.trim_start().trim_start_matches('{'))
        .trim_start();
    let (name, _) = statement
        .split_once(|character: char| !character.is_alphanumeric() && character != '_')
        .unwrap_or_default();
    let starts = [
        "assert",
        "check",
        "testCast",
        "testNoCast",
        "testCompare",
        "testEval",
        "testDateTimeCast",
        "doTest",
        "doDateTimeTest",
    ];
    starts.iter().any(|start| name.starts_with(start)) || name.starts_with("lex_decimal_") || ["divideDecimal", "fail"].contains(&name)
}

/// Whether a line of C# is an assertion, or a row with the arguments of one.
fn in_csharp(line: &str) -> bool {
    let starts = ["return TestValid(", "return TestInvalid(", "CError.Compare(", "Assert.", "[InlineData("];
    starts.iter().any(|start| line.trim_start().starts_with(start))
}

/// Whether a line calls one of the three macros of the test of Xerces-C.
fn in_xerces(line: &str) -> bool {
    let (name, _) = line.trim_start().split_once('(').unwrap_or_default();
    ["VALIDATE_TEST", "ACTVALUE_TEST", "CANREP_TEST"].contains(&name)
}

/// Whether a line of Ruby is a row of a table or the value of a case.
fn in_ruby(line: &str) -> bool {
    let row = line.trim_start();
    (row.starts_with(['"', '[', ':']) && row.contains("=>") && !row.ends_with('{')) || row.starts_with("value: ")
}

/// The text of a file, read as Latin-1 where it is no UTF-8.
fn text(path: &Path) -> String {
    let bytes = fs::read(path).unwrap();
    String::from_utf8(bytes).unwrap_or_else(|fault| fault.into_bytes().into_iter().map(char::from).collect())
}

/// The files of a directory, in the order of their names.
fn files(directory: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(directory).unwrap().map(|entry| entry.unwrap().path()).collect();
    files.sort();
    files
}

/// The name of a file.
fn name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// The texts between two others, each found behind the one before.
fn between<'a>(text: &'a str, start: &'a str, end: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(start).skip(1).filter_map(move |rest| Some(rest.split_once(end)?.0))
}

/// The tests in the manifest of CSV on the Web.
fn of_csvw(directory: &Path) -> Vec<String> {
    let text = text(&directory.join("tests/manifest-validation.ttl"));
    text.lines()
        .filter_map(|line| Some(line.strip_prefix(':')?.split_once(" a csvt:")?.0.to_owned()))
        .collect()
}

/// The files of SHACL that hold a test, each with its suite and its directory.
fn of_shacl(directory: &Path) -> Vec<String> {
    let mut rows = Vec::new();
    for suite in ["data-shapes-test-suite", "shacl12-test-suite"] {
        for part in files(&directory.join(suite).join("tests/core")).iter().filter(|path| path.is_dir()) {
            for file in files(part).iter().filter(|file| text(file).contains("sht:Validate")) {
                rows.push(format!("{suite}/{}/{}", name(part), name(file).trim_end_matches(".ttl")));
            }
        }
    }
    rows
}

/// The cases of the General Decimal Arithmetic tests.
fn of_dectest(directory: &Path) -> Vec<String> {
    let files = files(&directory.join("cases"));
    let texts = files.iter().filter(|path| name(path).ends_with(".decTest")).map(|path| text(path));
    texts
        .flat_map(|text| {
            let cases = text.lines().filter(|line| line.contains("->") && !line.trim_start().starts_with("--"));
            cases.filter_map(|line| Some(line.split_whitespace().next()?.to_owned())).collect::<Vec<_>>()
        })
        .collect()
}

/// The rows of the two tables of double-conversion.
fn of_shortest_digits(directory: &Path) -> Vec<String> {
    let mut rows = Vec::new();
    for file in ["gay-shortest.cc", "gay-shortest-single.cc"] {
        let text = text(&directory.join(file));
        let count = text.lines().filter(|line| line.starts_with("  {") && line.contains('"')).count();
        rows.extend((0..count).map(|at| format!("{file}[{at}]")));
    }
    rows
}

/// The records of the registry of language subtags.
fn of_subtags(directory: &Path) -> Vec<String> {
    let text = text(&directory.join("language-subtag-registry"));
    let mut rows = Vec::new();
    let mut kind = "";
    for line in text.lines() {
        match line.split_once(": ") {
            Some(("Type", value)) => kind = value,
            Some(("Subtag" | "Tag", value)) => rows.push(format!("{kind} {value}")),
            _other => {}
        }
    }
    rows
}

/// The elements of the test of jing that say something about a literal, counted by datatype and name.
fn of_jing(directory: &Path) -> Vec<String> {
    let text = text(&directory.join("mod/xsd-datatype/test/xsdtest.xml"));
    let mut rows: Vec<String> = Vec::new();
    let mut datatype = "";
    for tag in text.split('<').skip(1) {
        let element = tag.split([' ', '>', '\n', '/']).next().unwrap_or_default();
        if element == "datatype" {
            datatype = tag.split('"').nth(1).unwrap_or_default();
        } else if ["valid", "invalid", "length", "class", "lessThan", "incomparable", "equiv"].contains(&element) {
            let start = format!("{datatype}/{element}[");
            let at = rows.iter().filter(|row| row.starts_with(&start)).count() + 1;
            rows.push(format!("{start}{at}]"));
        }
    }
    rows
}

/// The results of the schemas of libxml2.
fn of_libxml2(directory: &Path) -> Vec<String> {
    let files = files(&directory.join("result/schemas"));
    let is_result = |path: &&PathBuf| path.extension().is_some_and(|extension| extension == "err");
    files.iter().filter(is_result).map(|path| name(path)).collect()
}

/// The classes of `PyXB` for integers with bounds.
fn of_pyxb(directory: &Path) -> Vec<String> {
    let file = "test-IntegerTypes.py";
    let text = text(&directory.join("tests/datatypes").join(file));
    between(&text, "\nclass Test_", " (").map(|class| format!("{file}:Test_{class}")).collect()
}

/// The entailment tests of RDF, the casts of SPARQL and its queries over literals.
fn of_rdf(directory: &Path) -> Vec<String> {
    let manifest = text(&directory.join("rdf/rdf11/rdf-mt/manifest.ttl"));
    let tests = manifest.lines().filter_map(|line| line.strip_prefix("<#")?.split_once("> a mf:"));
    let mut rows: Vec<_> = tests
        .filter(|(_, kind)| kind.starts_with("PositiveEntailmentTest") || kind.starts_with("NegativeEntailmentTest"))
        .map(|(name, _)| name.to_owned())
        .collect();
    for part in ["cast", "expr-equals", "open-world", "type-promotion"] {
        for file in files(&directory.join("sparql/sparql10").join(part)) {
            let file = name(&file);
            if let Some(query) = file.strip_suffix(".rq") {
                rows.push(if part == "cast" { query.to_owned() } else { format!("{part}/{query}") });
            }
        }
    }
    rows
}

/// The lines of the lists of words in the specs of rdf-xsd.
fn of_ruby_lists(directory: &Path) -> Vec<String> {
    let mut rows = Vec::new();
    for file in ["any_uri_spec.rb", "binary_spec.rb", "date_spec.rb", "duration_spec.rb"] {
        let mut is_inside = false;
        for (at, line) in text(&directory.join("spec").join(file)).lines().enumerate() {
            if line.trim() == ")" {
                is_inside = false;
            } else if is_inside && !line.trim().is_empty() {
                rows.push(format!("{file}:{}", at + 1));
            } else if line.ends_with("%w(") {
                is_inside = true;
            }
        }
    }
    rows
}

/// The tests in the manifest of `ShEx`.
fn of_shex(directory: &Path) -> Vec<String> {
    let manifest = text(&directory.join("validation/manifest.jsonld"));
    between(&manifest, "\"name\": \"", "\"").map(str::to_owned).collect()
}

/// The constructor functions with a text in Functions and Operators.
fn of_spec(directory: &Path) -> Vec<String> {
    let name = "xpath-functions-20101214";
    let text = text(&directory.join(format!("{name}.html")));
    let is_constructor = |call: &&str| {
        let (function, argument) = call.split_once('(').unwrap_or_default();
        function.chars().all(char::is_alphanumeric) && argument.trim_start().starts_with('"')
    };
    let calls = between(&text, "xs:", ")").filter(is_constructor).enumerate();
    calls.map(|(at, _)| format!("{name} constructor[{}]", at + 1)).collect()
}

/// The rows of the two files of the Unicode Character Database.
fn of_ucd(directory: &Path) -> Vec<String> {
    let mut rows = Vec::new();
    for file in ["Blocks.txt", "DerivedGeneralCategory.txt"] {
        let text = text(&directory.join(file));
        for (range, value) in text.lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split_once(';')) {
            let first = range.split(['.', ' ']).next().unwrap_or_default();
            rows.push(format!("{file} {}", if file == "Blocks.txt" { value.trim() } else { first }));
        }
    }
    rows
}

/// The tests of the XML conformance suite about characters and names, in the catalogs for XML 1.0.
fn of_xmlts(directory: &Path) -> Vec<String> {
    let catalogs = [
        "eduni/errata-4e/errata4e.xml",
        "ibm/ibm_oasis_not-wf.xml",
        "ibm/ibm_oasis_valid.xml",
        "oasis/oasis.xml",
        "xmltest/xmltest.xml",
    ];
    let mut rows = Vec::new();
    for catalog in catalogs {
        let text = text(&directory.join("xmlconf").join(catalog));
        for test in between(&text, "<TEST ", "</TEST>") {
            let value = |name| between(test, name, "\"").next().unwrap_or_default();
            let sections = value("SECTIONS=\"");
            let is_section = |start| {
                sections
                    .strip_prefix(start)
                    .is_some_and(|rest: &str| !rest.starts_with(|next: char| next == '.' || next.is_ascii_digit()))
            };
            if is_section("2.2") || is_section("2.3") || sections.starts_with("B.") {
                rows.push(value("ID=\"").to_owned());
            }
        }
    }
    rows
}

/// The names of all rows that a source has a vector or a reason for, in order. Two groups of rows can have the same name.
fn known(source: &str, is_stored: bool) -> Option<Vec<String>> {
    let from = if is_stored { directory() } else { imported().unwrap()? };
    let vectors = text(&from.join(format!("vectors/{source}.jsonl")));
    let unread = text(&from.join(format!("unread/{source}.txt")));
    let expressions = fs::read_to_string(from.join(format!("expressions/{source}.jsonl"))).unwrap_or_default();
    let of_expressions = expressions.lines().flat_map(|line| ExpressionVector::from_line(line).unwrap().tests);
    let tests = vectors.lines().flat_map(|line| Vector::from_line(line).unwrap().tests).chain(of_expressions);
    let prefix = format!("{source}: ");
    let read = tests.map(|test| test.strip_prefix(&prefix).unwrap().to_owned());
    let listed = unread.lines().map(|line| line.split_once('\t').unwrap().0.to_owned());
    let mut names: Vec<_> = read.chain(listed).collect();
    names.sort();
    Some(names)
}

/// The rows of a file that start at a line without a trace. `known` holds the names, and a name such as `a.py (3 rows)` stands for
/// three of them.
fn without_trace(file: &str, text: &str, start: &str, is_row: fn(&str) -> bool, known: &[String]) -> (usize, Vec<usize>) {
    let numbers = |before: &str| -> Vec<usize> {
        let rests = known.iter().filter_map(|name| name.strip_prefix(&format!("{file}{before}")));
        let number = |rest: &str| rest.chars().take_while(char::is_ascii_digit).collect::<String>().parse();
        rests.filter_map(|rest| number(rest).ok()).collect()
    };
    let (seen, together): (BTreeSet<_>, usize) = (numbers(":").into_iter().collect(), numbers(" (").iter().sum());
    let lines: Vec<_> = text.lines().collect();
    let depth = |line: &str| line.len() - line.trim_start().len();
    let first = lines.iter().position(|line| line.contains(start)).unwrap();
    let (mut count, mut lost) = (0, Vec::new());
    for (at, line) in lines.iter().enumerate().skip(first).filter(|(_, line)| is_row(line)) {
        let below = lines[at + 1..]
            .iter()
            .take_while(|next| next.trim().is_empty() || depth(next) > depth(line))
            .count();
        count += 1;
        if seen.range(at + 1..=at + 1 + below).next().is_none() {
            lost.push(at + 1);
        }
    }
    if lost.len() == together {
        lost.clear();
    }
    (count, lost)
}

/// Whether a row is known by its name, or by the name of a part of it such as `name[1]` or `name/part`.
fn has_trace(row: &str, known: &[String]) -> bool {
    let has_part = |mark: &str| {
        let start = format!("{row}{mark}");
        let next = known.partition_point(|name| *name < start);
        known.get(next).is_some_and(|name| name.starts_with(&start))
    };
    known.binary_search_by(|name| name.as_str().cmp(row)).is_ok() || ["[", "/", " "].into_iter().any(has_part)
}

#[test]
fn cor_8_every_row_of_a_source_is_read_or_listed() {
    let Some(corpus) = corpus() else {
        println!("XSD_CORPUS is not set, so no row is looked for");
        return;
    };
    let mut faults = Vec::new();
    let sources = sources().unwrap();
    for source in &sources {
        let is_searched = CANDIDATES.iter().any(|(name, ..)| *name == source.name);
        assert!(is_searched || source.name == "xsd-rs", "nothing looks for the rows of {}", source.name);
    }
    for (source, search, expected) in &CANDIDATES {
        let is_stored = sources.iter().any(|row| row.name == *source && row.is_stored);
        let known = known(source, is_stored).unwrap();
        let place = corpus.join(source);
        let count = match search {
            Search::Lines(paths, start, is_row) => {
                let expand = |path: &&str| {
                    if path.ends_with('/') {
                        files(&place.join(path))
                    } else {
                        vec![place.join(path)]
                    }
                };
                let mut count = 0;
                for path in paths.iter().flat_map(expand).filter(|path| path.is_file()) {
                    let (rows, lost) = without_trace(&name(&path), &text(&path), start, *is_row, &known);
                    count += rows;
                    if !lost.is_empty() {
                        faults.push(format!("{source}: {} has rows without a trace at {lost:?}", name(&path)));
                    }
                }
                count
            }
            Search::Names(names) => {
                let rows = names(&place);
                let lost: Vec<_> = rows.iter().filter(|row| !has_trace(row, &known)).collect();
                if !lost.is_empty() {
                    faults.push(format!("{source}: the rows {lost:?} left no trace"));
                }
                rows.len()
            }
        };
        if count != *expected {
            faults.push(format!("{source}: {count} rows and not {expected}"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn a_row_without_a_trace_is_found() {
    let text = "class A:\n    assert 1\n    with raises:\n        call()\n    assert 2\n    assert 3\n";
    let is_row = |line: &str| line.trim_start().starts_with(['a', 'w']);
    let known = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        without_trace("a.py", text, "class", is_row, &known(&["a.py:2", "a.py:4", "b.py:5"])),
        (4, vec![5, 6])
    );
    assert_eq!(
        without_trace("a.py", text, "class", is_row, &known(&["a.py:2", "a.py:4", "a.py (2 rows)"])),
        (4, vec![])
    );
    assert_eq!(
        without_trace("a.py", text, "class", is_row, &known(&["a.py:2", "a.py:4", "a.py (1 row)"])),
        (4, vec![5, 6])
    );
    assert_eq!(without_trace("a.py", text, "call", is_row, &known(&["a.py:5"])), (2, vec![6]));
}

/// The rows of a stored source that became a vector.
fn read(source: &str) -> BTreeSet<String> {
    let vectors = text(&directory().join(format!("vectors/{source}.jsonl")));
    vectors.lines().flat_map(|line| Vector::from_line(line).unwrap().tests).collect()
}

#[test]
fn the_shex_tests_of_built_in_datatypes_are_vectors() {
    let Some(corpus) = corpus() else {
        println!("XSD_CORPUS is not set, so the tests of ShEx are not counted");
        return;
    };
    let manifest = text(&corpus.join("shexTest/validation/manifest.jsonld"));
    let read = read("shexTest");
    let entries = manifest.split("\"@id\": ").filter(|entry| entry.contains("schemas/datatypes.shex\""));
    let names: Vec<_> = entries.filter_map(|entry| between(entry, "\"name\": \"", "\"").next()).collect();
    assert_eq!(names.len(), 121);
    let lost: Vec<_> = names.into_iter().filter(|name| !read.contains(&format!("shexTest: {name}"))).collect();
    // This one names `integer-empty.0`, and the data has the node `integer-empty`. So it says nothing about the empty literal.
    assert_eq!(lost, ["integer-empty_fail"]);
}

#[test]
fn a_row_that_asks_about_a_literal_is_a_vector() {
    let jena = read("jena");
    // The literals `1000` and `-2` are asked as decimals and integers, and two texts as a `string`.
    let lines = (830..=840).chain(844..=854).filter(|line| ![838, 852].contains(line)).chain([868, 873]);
    let lost: Vec<_> = lines.filter(|line| !jena.contains(&format!("jena: TestTypedLiterals.java:{line}"))).collect();
    assert_eq!(lost, Vec::<i32>::new(), "lines of TestTypedLiterals.java");
    let dotnet = read("dotnet");
    let lines = (268..=271).chain([279, 280]);
    let lost: Vec<_> = lines
        .filter(|line| !dotnet.contains(&format!("dotnet: XmlConvertEndOfDayTests.cs:{line}")))
        .collect();
    assert_eq!(lost, Vec::<i32>::new(), "lines of XmlConvertEndOfDayTests.cs");
}

#[test]
fn a_reason_is_not_found_in_a_part_of_a_name() {
    let reasons = |source: &str, file: &str| -> Vec<(String, String)> {
        let unread = text(&directory().join(format!("unread/{source}.txt")));
        let rows = unread.lines().filter_map(|line| line.split_once('\t'));
        rows.filter(|(row, _)| row.starts_with(file))
            .map(|(row, reason)| (row.to_owned(), reason.to_owned()))
            .collect()
    };
    // `wrong_type(` is no call of `type(`, and `"one"` is not the name `one`.
    let constructors = reasons("elementpath", "test_xpath2_constructors.py");
    assert!(
        constructors.iter().all(|(_, reason)| reason != "asks for a class of Python"),
        "{constructors:?}"
    );
    for file in ["test-ENTITIES.py", "test-IDREFS.py", "test-NMTOKENS.py"] {
        let rows = reasons("pyxb", file);
        assert!(!rows.is_empty() && rows.iter().all(|(_, reason)| !reason.contains("decimals")), "{rows:?}");
    }
    let base64 = reasons("pyxb", "test-base64Binary.py");
    assert!(base64.iter().all(|(_, reason)| !reason.contains("contradicts")), "{base64:?}");
}
