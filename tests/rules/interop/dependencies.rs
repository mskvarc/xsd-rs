//! Where the crates are named that a conversion feature is named after.

use std::{collections::BTreeMap, fs, io, path::Path};

/// The conversion features with their entries in the dependencies.
const CONVERSIONS: [(&str, &str); 5] = [
    ("bigdecimal-0_4", "bigdecimal"),
    ("chrono-0_4", "chrono"),
    ("jiff-1", "jiff"),
    ("num-bigint-0_4", "num-bigint"),
    ("num-bigint-0_5", "num-bigint-0_5"),
];

/// The path and the content of each source file below `directory`.
fn sources(directory: &Path, found: &mut BTreeMap<String, String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            sources(&path, found)?;
        } else {
            found.insert(path.display().to_string().replace('\\', "/"), fs::read_to_string(&path)?);
        }
    }
    Ok(())
}

/// Whether a line of code, and not of a comment, starts a path with the crate.
fn names_crate(source: &str, name: &str) -> bool {
    let is_part_of_name = |character: char| character.is_alphanumeric() || matches!(character, '_' | ':');
    source.lines().filter(|line| !line.trim_start().starts_with("//")).any(|line| {
        let is_path = |(start, _)| !line.get(..start).is_some_and(|before: &str| before.ends_with(is_part_of_name));
        line.trim_start().starts_with(&format!("use {name};")) || line.match_indices(&format!("{name}::")).any(is_path)
    })
}

#[test]
fn iop_4_only_the_module_of_the_conversions_names_the_crates_of_the_features() {
    let mut found = BTreeMap::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut found).unwrap();
    for (_, name) in CONVERSIONS {
        let name = name.replace('-', "_");
        let files = found.iter().filter(|(_, source)| names_crate(source, &name)).map(|(path, _)| path);
        let (inside, outside) = files.partition::<Vec<_>, _>(|path| path.contains("/src/interop/"));
        assert!(!inside.is_empty(), "no file uses {name}");
        let outside = outside
            .into_iter()
            .filter(|path| name != "num_bigint" || !(path.contains("/src/xpath/") || path.ends_with("/src/numeric/decimal/unscaled.rs")))
            .collect::<Vec<_>>();
        assert!(outside.is_empty(), "{outside:?} name {name}");
    }
    let serde = found.iter().filter(|(_, source)| names_crate(source, "serde")).map(|(path, _)| path);
    assert!(serde.clone().count() > 0);
    assert!(serde.clone().all(|path| path.contains("/src/interop/serde")), "{:?}", serde.collect::<Vec<_>>());
}

#[test]
fn a_crate_is_found_in_code_alone() {
    for source in ["use jiff::civil;", "    let _ = jiff::Timestamp::MIN;", "use jiff;"] {
        assert!(names_crate(source, "jiff"), "{source}");
    }
    for source in [
        "/// use jiff::civil;",
        "//! `jiff::civil`",
        "crate::jiff::civil",
        "my_jiff::civil",
        "feature = \"jiff-1\"",
    ] {
        assert!(!names_crate(source, "jiff"), "{source}");
    }
}

#[test]
fn iop_4_a_feature_has_the_version_of_its_crate_in_its_name() {
    let manifest = include_str!("../../../Cargo.toml").parse::<toml::Table>().unwrap();
    for (feature, name) in CONVERSIONS {
        let version = manifest["dependencies"][name]["version"].as_str().unwrap();
        // The part of a version that changes with an incompatible release.
        let compatible = match version.split('.').collect::<Vec<_>>()[..] {
            ["0", minor, _] => format!("0_{minor}"),
            [major, _, _] => major.to_owned(),
            [..] => panic!("{version} is no full version"),
        };
        // A second version of a crate has an entry of another name.
        let package = manifest["dependencies"][name].get("package").map_or(name, |package| package.as_str().unwrap());
        assert_eq!(feature, format!("{package}-{compatible}"));
        let enabled = manifest["features"][feature].as_array().unwrap();
        assert!(enabled.contains(&format!("dep:{name}").into()), "{feature}");
        assert_eq!(manifest["dependencies"][name]["optional"].as_bool(), Some(true), "{name}");
    }
}
