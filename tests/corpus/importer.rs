//! The table of sources, and the scripts that turn a source into vectors.

use std::{
    env,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, OnceLock},
    thread,
};

/// A row of the first table of `sources.md`.
#[derive(Clone, Debug)]
pub(crate) struct Source {
    /// The name of the source, of its directory in `XSD_CORPUS` and of its script.
    pub(crate) name: String,
    /// The SHA-256 over the files of the source.
    pub(crate) hash: String,
    /// The licence, with links to its text for a stored source.
    pub(crate) licence: String,
    /// Whether the source follows XSD 1.0, alone or beside 1.1.
    pub(crate) is_for_xsd_10: bool,
    /// Whether the vectors are in the repository.
    pub(crate) is_stored: bool,
}

/// The directory with the vectors, the rulings and the table of sources.
pub(crate) fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus")
}

/// Every source that has a script.
pub(crate) fn sources() -> Result<Vec<Source>, String> {
    let text = fs::read_to_string(directory().join("sources.md")).map_err(|fault| fault.to_string())?;
    let rows = text.lines().filter_map(|line| line.strip_prefix("| `")?.strip_suffix(" |"));
    let cells = rows.map(|row| row.split(" | ").collect::<Vec<_>>());
    let sources = cells.filter_map(|cells| match cells.as_slice() {
        [name, _content, _address, _version, hash, licence, edition, stored] => Some(Source {
            name: name.trim_matches('`').to_owned(),
            hash: hash.trim_matches('`').to_owned(),
            licence: (*licence).to_owned(),
            is_for_xsd_10: edition.contains("1.0"),
            is_stored: *stored == "yes",
        }),
        _other => None,
    });
    Ok(sources.collect())
}

/// The sources outside the repository, or `None` when `XSD_CORPUS` does not name them.
pub(crate) fn corpus() -> Option<PathBuf> {
    env::var_os("XSD_CORPUS").map(PathBuf::from)
}

/// Imports the sources into `output`, a few at a time.
pub(crate) fn import(corpus: &Path, output: &Path, sources: &[Source]) -> Result<(), String> {
    let waiting = Mutex::new(sources.iter());
    let faults = Mutex::new(Vec::new());
    let next = || waiting.lock().ok()?.next();
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(source) = next() {
                    if let (Err(fault), Ok(mut faults)) = (run(corpus, output, source), faults.lock()) {
                        faults.push(fault);
                    }
                }
            });
        }
    });
    let faults = faults.into_inner().map_err(|fault| fault.to_string())?;
    if faults.is_empty() { Ok(()) } else { Err(faults.join("\n")) }
}

/// Runs the script for one source. `-I` keeps Python from loading code from the environment or the current directory.
fn run(corpus: &Path, output: &Path, source: &Source) -> Result<(), String> {
    let mut command = Command::new("python3");
    command
        .arg("-I")
        .arg(directory().join("import/run.py"))
        .arg(corpus)
        .arg(output)
        .arg(&source.name);
    let result = command.output().map_err(|fault| format!("python3 does not run: {fault}"))?;
    if result.status.success() {
        Ok(())
    } else {
        Err(format!("{}: {}", source.name, String::from_utf8_lossy(&result.stderr)))
    }
}

/// The directory with a fresh import of every source, made once for each run of the tests, or `None` without the sources.
pub(crate) fn imported() -> Result<Option<PathBuf>, String> {
    static IMPORTED: OnceLock<Result<Option<PathBuf>, String>> = OnceLock::new();
    let make = || {
        let Some(corpus) = corpus() else {
            return Ok(None);
        };
        let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join("first-import");
        import(&corpus, &output, &sources()?).map(|()| Some(output))
    };
    IMPORTED.get_or_init(make).clone()
}
