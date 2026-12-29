//! Finds the source files that the compiler reads. A file that no `mod` line declares is not among them.

use std::{
    fs,
    io,
    path::{Path, PathBuf},
};

/// The sources of the library in `package` and of all its integration tests.
pub(crate) fn sources(package: &Path) -> io::Result<Vec<String>> {
    let mut roots = vec![package.join("src/lib.rs")];
    for entry in fs::read_dir(package.join("tests"))? {
        let path = entry?.path();
        let root = if path.is_dir() { path.join("main.rs") } else { path };
        if root.is_file() && root.extension().is_some_and(|extension| extension == "rs") {
            roots.push(root);
        }
    }
    let mut sources = Vec::new();
    for root in roots {
        let directory = directory_of(&root);
        add_sources(&root, &directory, &mut sources)?;
    }
    Ok(sources)
}

/// Adds the source in `file` and those of the modules it declares, whose files are in `directory`.
fn add_sources(file: &Path, directory: &Path, sources: &mut Vec<String>) -> io::Result<()> {
    let source = fs::read_to_string(file).map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", file.display())))?;
    for module in modules(&source) {
        match module {
            Module::Named(name) => add_sources(&directory.join(format!("{name}.rs")), &directory.join(name), sources)?,
            Module::At(path) => {
                let file = directory_of(file).join(path);
                add_sources(&file, &directory_of(&file), sources)?;
            }
        }
    }
    sources.push(source);
    Ok(())
}

/// The directory that holds `file`.
fn directory_of(file: &Path) -> PathBuf {
    file.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// A module whose content is in a file of its own.
#[derive(Debug, PartialEq)]
enum Module<'a> {
    /// `mod name;`
    Named(&'a str),
    /// The path in the attribute of `#[path = "file.rs"] mod name;`, relative to the file that holds the line.
    At(&'a str),
}

/// The modules that a source declares and does not contain.
fn modules(source: &str) -> Vec<Module<'_>> {
    let mut modules = Vec::new();
    let mut path = None;
    for line in source.lines().map(str::trim) {
        if let Some(attribute) = line.strip_prefix("#[path = \"") {
            path = attribute.strip_suffix("\"]");
        } else if let Some(name) = declared(line) {
            modules.push(path.take().map_or(Module::Named(name), Module::At));
        } else if !line.starts_with("#[") {
            path = None;
        }
    }
    modules
}

/// The name in a line such as `mod name;` or `pub(crate) mod name;`.
fn declared(line: &str) -> Option<&str> {
    let (visibility, name) = line.strip_suffix(';')?.split_once("mod ")?;
    matches!(visibility, "" | "pub " | "pub(crate) " | "pub(super) ").then_some(name)
}

#[test]
fn a_module_is_named_or_has_a_path() {
    let source = "mod a;\n#[cfg(test)]\npub(crate) mod b;\n    #[path = \"../c.rs\"]\n    #[cfg(test)]\n    mod c;\nmod d {\n}\n// mod e;\nuse f;\nmod g;\n";
    assert_eq!(
        modules(source),
        [Module::Named("a"), Module::Named("b"), Module::At("../c.rs"), Module::Named("g")]
    );
}

#[test]
fn only_declared_files_are_read() {
    let package = Path::new(env!("CARGO_TARGET_TMPDIR")).join("only_declared_files_are_read");
    let files = [
        ("src/lib.rs", "mod a;\n"),
        ("src/a.rs", "mod b;\n// a"),
        ("src/a/b.rs", "#[path = \"../../tests/suite/reader.rs\"]\nmod reader;\n// b"),
        ("src/a/orphan.rs", "// orphan"),
        ("tests/one.rs", "// one"),
        ("tests/suite/main.rs", "mod part;\n// main"),
        ("tests/suite/part.rs", "// part"),
        ("tests/suite/reader.rs", "mod entry;\n// reader"),
        ("tests/suite/entry.rs", "// entry"),
        ("tests/suite/orphan.rs", "// orphan"),
        ("tests/data/orphan.rs", "// orphan"),
    ];
    for (path, source) in files {
        let path = package.join(path);
        fs::create_dir_all(directory_of(&path)).unwrap();
        fs::write(path, source).unwrap();
    }
    let sources = sources(&package).unwrap();
    let mut last_lines = sources.iter().filter_map(|source| source.lines().last()).collect::<Vec<_>>();
    last_lines.sort_unstable();
    assert_eq!(last_lines, ["// a", "// b", "// entry", "// main", "// one", "// part", "// reader", "mod a;"]);
}

#[test]
fn a_module_without_a_file_is_an_error() {
    let package = Path::new(env!("CARGO_TARGET_TMPDIR")).join("a_module_without_a_file_is_an_error");
    fs::create_dir_all(package.join("src")).unwrap();
    fs::create_dir_all(package.join("tests")).unwrap();
    fs::write(package.join("src/lib.rs"), "mod missing;\n").unwrap();
    let error = sources(&package).unwrap_err();
    assert!(error.to_string().contains("missing.rs"), "{error}");
}
