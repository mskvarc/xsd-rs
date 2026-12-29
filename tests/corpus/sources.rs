//! Tests of the table of sources and of the import.

use crate::importer::{corpus, directory, import, imported, sources};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// The licences that are kept, each with the file of a source that it is a copy of. The other ones have an address in
/// `sources.md`, or a page of W3C that `rdf-tests` points to.
const LICENCES: [(&str, &str); 14] = [
    ("apache-2.0.txt", "pyxb/LICENSE"),
    ("elementpath.txt", "elementpath/LICENSE"),
    ("jing-trang.txt", "jing-trang/copying.txt"),
    ("libxml2.txt", "libxml2/Copyright"),
    ("pyxb-notice.txt", "pyxb/NOTICE"),
    ("rdf-literal-js.txt", "rdf-literal-js/LICENSE.txt"),
    ("rdf-validate-datatype.txt", "rdf-validate-datatype/LICENSE"),
    ("rdf-xsd.txt", "rdf-xsd/UNLICENSE"),
    ("rdflib.txt", "rdflib/LICENSE"),
    ("threetenbp.txt", "threetenbp/LICENSE.txt"),
    ("w3c-software-and-document.txt", "shexTest/LICENSE"),
    ("xerces-j-notice.txt", "xerces-j/NOTICE"),
    ("xmlschema.txt", "xmlschema/LICENSE"),
    ("xsdata.txt", "xsdata/LICENSE"),
];

/// The names of the files in a directory beside this one.
fn kept(name: &str) -> BTreeSet<String> {
    let entries = fs::read_dir(directory().join(name)).unwrap();
    entries.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect()
}

/// The links to the texts below `licenses/` in a cell of the table.
fn licence_files(cell: &str) -> Vec<&str> {
    let links = cell.split("](licenses/").skip(1);
    links.filter_map(|link| link.split_once(')')).map(|(file, _)| file).collect()
}

#[test]
fn cor_1_every_source_has_its_pin_and_its_licence() {
    let pins = fs::read_to_string(directory().join("fetch.sha256")).unwrap();
    let pins: BTreeMap<&str, &str> = pins.lines().filter_map(|line| line.split_once("  ")).map(|(hash, name)| (name, hash)).collect();
    let document = fs::read_to_string(directory().join("sources.md")).unwrap();
    for (name, hash) in &pins {
        let row = document.lines().find(|line| line.starts_with(&format!("| `{name}` |")));
        assert!(
            row.is_some_and(|row| row.contains(hash)),
            "sources.md does not list {name} with the hash {hash}"
        );
    }
    let mut linked = BTreeSet::new();
    for source in sources().unwrap() {
        assert!(
            source.name == "xsd-rs" || pins.contains_key(source.name.as_str()),
            "{} is not pinned",
            source.name
        );
        assert!(source.name == "xsd-rs" || source.hash.len() == 64, "{} has no hash", source.name);
        let script = directory().join(format!("import/{}.py", source.name.replace('-', "_")));
        assert!(script.is_file(), "{} has no script", source.name);
        let is_kept = directory().join(format!("vectors/{}.jsonl", source.name)).exists();
        assert_eq!(is_kept, source.is_stored, "the vectors of {}", source.name);
        let files = licence_files(&source.licence);
        assert!(
            !source.is_stored || source.name == "xsd-rs" || !files.is_empty(),
            "{} is stored without the text of its licence",
            source.name
        );
        linked.extend(files.into_iter().map(str::to_owned));
    }
    assert_eq!(kept("licenses"), linked, "the licences that are kept and those that the table links");
}

#[test]
fn cor_1_no_file_is_there_without_a_source() {
    let sources = sources().unwrap();
    for (directory, extension) in [("vectors", "jsonl"), ("unread", "txt")] {
        let stored = sources.iter().filter(|source| source.is_stored);
        let expected: BTreeSet<_> = stored.map(|source| format!("{}.{extension}", source.name)).collect();
        assert_eq!(kept(directory), expected, "the files below {directory}/ and the stored sources");
    }
    let of_expressions = kept("expressions");
    let has_source = |file: &String| sources.iter().any(|source| source.is_stored && *file == format!("{}.jsonl", source.name));
    assert!(
        of_expressions.iter().all(has_source),
        "a file below expressions/ has no source: {of_expressions:?}"
    );
    let scripts = kept("import");
    // These read a language, a format or the standards, or a part of a source.
    let shared = [
        "c_like.py",
        "elementpath_expressions.py",
        "examples.py",
        "jena_operations.py",
        "oxsdatatypes_operations.py",
        "patterns.py",
        "python_tests.py",
        "run.py",
        "schema_types.py",
        "turtle.py",
        "vectors.py",
        "xpath_text.py",
        "xsd_rs_temporal.py",
    ];
    let expected = sources.iter().map(|source| format!("{}.py", source.name.replace('-', "_")));
    assert_eq!(scripts, expected.chain(shared.map(str::to_owned)).collect(), "the scripts and the sources");
}

#[test]
fn cor_1_a_licence_is_the_one_of_its_source() {
    let Some(corpus) = corpus() else {
        println!("XSD_CORPUS is not set, so no licence is compared");
        return;
    };
    for (kept, original) in LICENCES {
        let copy = fs::read(directory().join("licenses").join(kept)).unwrap();
        assert!(copy == fs::read(corpus.join(original)).unwrap(), "{kept} is not {original}");
    }
    let document = fs::read_to_string(directory().join("sources.md")).unwrap();
    // The short notice of the W3C licence names a year.
    let notice = document.lines().filter_map(|line| line.split_once("Copyright \u{a9} "));
    let years: Vec<_> = notice.map(|(_, rest)| rest.chars().take(9).collect::<String>()).collect();
    assert_eq!(years, ["2026 W3C\u{ae}"]);
}

#[test]
fn cor_2_a_second_import_gives_the_same_bytes() {
    let (Some(corpus), Some(first)) = (corpus(), imported().unwrap()) else {
        println!("XSD_CORPUS is not set, so nothing is imported");
        return;
    };
    let (stored, others): (Vec<_>, Vec<_>) = sources().unwrap().into_iter().partition(|source| source.is_stored);
    // What the repository holds is the result of an earlier import. The other sources are imported a second time.
    let second = Path::new(env!("CARGO_TARGET_TMPDIR")).join("second-import");
    import(&corpus, &second, &others).unwrap();
    for (sources, earlier) in [(stored, directory()), (others, second)] {
        for source in sources {
            for file in [format!("vectors/{}.jsonl", source.name), format!("unread/{}.txt", source.name)] {
                let is_same = fs::read(earlier.join(&file)).unwrap() == fs::read(first.join(&file)).unwrap();
                assert!(is_same, "{file} is not what a new import gives");
            }
            // Only some sources have expressions.
            let file = format!("expressions/{}.jsonl", source.name);
            let is_same = fs::read(earlier.join(&file)).ok() == fs::read(first.join(&file)).ok();
            assert!(is_same, "{file} is not what a new import gives");
        }
    }
}
