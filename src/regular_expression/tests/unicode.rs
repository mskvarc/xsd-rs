//! The blocks of this crate and the general categories of the crate `regex` against one version of the Unicode Character
//! Database.

use crate::regular_expression::{
    blocks::block,
    tests::{compiled, matches, source},
};
use std::{collections::BTreeMap, format, fs, path::Path, string::String, vec::Vec};

/// A negative class, the general categories that it excludes, and a function for the other code points that it excludes.
type NegativeClass = (&'static str, &'static [&'static str], fn(u32) -> bool);

/// A file of the database.
struct Table {
    /// The Unicode version in the first line.
    version: String,
    /// The first and the last code point of each row, with their property value.
    rows: Vec<(u32, u32, String)>,
}

impl Table {
    /// Reads the file with this name, whose first line repeats the name with the version.
    fn read(directory: &Path, name: &str) -> Table {
        let text = fs::read_to_string(directory.join(format!("{name}.txt"))).unwrap();
        let version = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(&format!("# {name}-"))?.strip_suffix(".txt"));
        let row = |line: &str| {
            let (codes, value) = line.split('#').next()?.split_once(';')?;
            let (first, last) = codes.trim().split_once("..").unwrap_or((codes.trim(), codes.trim()));
            let code = |digits| u32::from_str_radix(digits, 16).unwrap();
            Some((code(first), code(last), String::from(value.trim())))
        };
        Table {
            version: String::from(version.unwrap()),
            rows: text.lines().filter_map(row).collect(),
        }
    }
}

#[test]
fn every_block_has_the_characters_of_the_database() {
    let Some(directory) = source("ucd") else { return };
    let blocks = Table::read(&directory, "Blocks");
    assert_eq!(blocks.rows.len(), 338);
    for (first, last, name) in blocks.rows {
        let normalized = name.replace([' ', '_'], "");
        let characters = char::from_u32(first).zip(char::from_u32(last));
        // Only the three blocks of surrogates have no characters.
        assert_eq!(characters.is_none(), name.contains("Surrogates"), "{name}");
        assert_eq!(block(&normalized), Some(characters.as_slice()), "{name}");
    }
}

#[test]
fn a_negative_class_matches_every_character_outside_its_categories() {
    let Some(directory) = source("ucd") else { return };
    let categories = Table::read(&directory, "DerivedGeneralCategory").rows;
    let mut names = BTreeMap::<u32, String>::new();
    for (first, last, name) in categories {
        names.extend((first..=last).map(|code| (code, name.clone())));
    }
    let is_private_use = |code| matches!(code, 0xe000..=0xf8ff | 0xf_0000..=0xf_fffd | 0x10_0000..=0x10_fffd);
    let classes: [NegativeClass; 11] = [
        (r"[^\p{Cn}\p{Co}]", &["Cn", "Co"], |_| false),
        (r"[^\p{C}]", &["C"], |_| false),
        (r"[^\p{Cn}\p{IsPrivateUse}]", &["Cn"], is_private_use),
        ("[^\\p{Co}\u{d7ff}]", &["Co"], |code| code == 0xd7ff),
        ("[^\\p{Cn}\u{e000}]", &["Cn"], |code| code == 0xe000),
        (r"[^\p{L}\p{Nd}_]", &["L", "Nd"], |code| code == 0x5f),
        (r"[^\W]", &["P", "Z", "C"], |_| false),
        (r"[^\W\d]", &["P", "Z", "C", "Nd"], |_| false),
        (r"\w", &["P", "Z", "C"], |_| false),
        (r"\P{C}", &["C"], |_| false),
        (r"\D", &["Nd"], |_| false),
    ];
    for (class, excluded, is_excluded) in classes {
        let compiled = compiled(class);
        for (code, name) in &names {
            let Some(character) = char::from_u32(*code) else { continue };
            let expected = !excluded.iter().any(|category| name.starts_with(category)) && !is_excluded(*code);
            assert_eq!(matches(&compiled, &String::from(character)), expected, "{class} and U+{code:04X}");
        }
    }
}

#[test]
fn every_category_has_the_characters_of_the_database() {
    let Some(directory) = source("ucd") else { return };
    let categories = Table::read(&directory, "DerivedGeneralCategory");
    let blocks = Table::read(&directory, "Blocks");
    assert_eq!((categories.version.as_str(), blocks.version.as_str()), ("16.0.0", "16.0.0"));
    let mut names = BTreeMap::<u32, String>::new();
    for (first, last, name) in categories.rows {
        names.extend((first..=last).map(|code| (code, name.clone())));
    }
    assert_eq!(names.len(), 0x11_0000);
    let mut of_name = BTreeMap::<&str, usize>::new();
    for name in names.values() {
        *of_name.entry(name).or_default() += 1;
    }
    assert_eq!(of_name.remove("Cs"), Some(2_048));
    assert_eq!(of_name.len(), 29);
    let groups = ["L", "M", "N", "P", "Z", "S", "C"];
    for name in of_name.into_keys().chain(groups) {
        // One text has all characters of the category, and the other one has all remaining characters.
        let characters = names.iter().filter_map(|(code, category)| Some((char::from_u32(*code)?, category)));
        let (inside, outside): (Vec<_>, Vec<_>) = characters.partition(|(_, category)| category.starts_with(name));
        let text = |characters: Vec<(char, _)>| characters.into_iter().map(|(character, _)| character).collect::<String>();
        let (inside, outside) = (text(inside), text(outside));
        assert!(compiled(&format!(r"\p{{{name}}}*")).matches(&inside), "{name}");
        assert!(compiled(&format!(r"\P{{{name}}}*")).matches(&outside), "{name}");
        assert!(
            !compiled(&format!(r".*\p{{{name}}}.*|[\n\r]")).matches(&outside.replace(['\n', '\r'], "")),
            "{name}"
        );
    }
}
