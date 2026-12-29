//! Whether the literals that the standards write as examples are among the vectors.

use crate::{
    collection::Collection,
    definition::Definition,
    importer::corpus,
    vector::{Context, Subject},
};
use std::{collections::BTreeSet, fs};

/// The text of a standard without its tags, with an ASCII minus sign and without the dots around its defined terms.
fn plain(source: &str) -> String {
    let mut text = String::new();
    let mut is_tag = false;
    // Markup inside a literal joins its parts, and the end of a block or of a cell separates two literals.
    let blocks = ["</td>", "</p>", "</div>", "</li>", "<div", "<p>"];
    let source = blocks
        .into_iter()
        .fold(source.replace("&#8722;", "-"), |source, tag| source.replace(tag, &format!(" {tag}")));
    for character in source.chars() {
        match character {
            '<' => is_tag = true,
            '>' if is_tag => is_tag = false,
            '\u{2212}' if !is_tag => text.push('-'),
            other if !is_tag => text.push(other),
            _inside_a_tag => {}
        }
    }
    text
}

/// Whether a word has the form of a `dateTime` or of a `duration` with a time, which no other word has.
fn is_moment_or_duration(word: &str) -> bool {
    let Some((date, time)) = word.split_once('T') else {
        return false;
    };
    let has = |text: &str, character, count| text.matches(character).count() == count;
    let is_number = |text: &str| text.starts_with(|first: char| first.is_ascii_digit()) && text.contains(|last: char| last.is_ascii_digit());
    // Functions and Operators writes `1972-xx-ddT00:00:00` for a dateTime with parts that are filled in.
    let has_all_parts = date.chars().all(|character| character == '-' || character.is_ascii_digit());
    let is_moment =
        has_all_parts && has(date.trim_start_matches('-'), '-', 2) && is_number(date.trim_start_matches('-')) && is_number(time) && time.contains(':');
    is_moment || (date.trim_start_matches('-').starts_with('P') && is_number(time) && time.ends_with(['H', 'M', 'S']))
}

#[test]
fn the_dates_and_durations_that_the_standards_write_are_literals() {
    let Some(corpus) = corpus() else {
        println!("XSD_CORPUS is not set, so no standard is read");
        return;
    };
    let collection = Collection::load().unwrap();
    let literals: BTreeSet<_> = collection.entries.keys().filter_map(|(_, literal)| literal.as_deref()).collect();
    for (standard, least) in [("xmlschema11-2", 10), ("xpath-functions-20101214", 100)] {
        let text = plain(&fs::read_to_string(corpus.join(format!("spec/{standard}.html"))).unwrap());
        let is_part = |character: char| character.is_ascii_alphanumeric() || "-+:.".contains(character);
        let words = text.split(|character| !is_part(character)).map(|word| word.trim_end_matches(['.', ':', '-']));
        let words: BTreeSet<_> = words.filter(|word| is_moment_or_duration(word)).collect();
        let missing: Vec<_> = words.iter().filter(|word| !literals.contains(*word)).collect();
        assert!(words.len() >= least, "{standard} has only {words:?}");
        assert!(missing.is_empty(), "{standard} writes {missing:?}");
    }
}

#[test]
fn the_comparisons_of_times_around_the_end_of_a_day_have_their_answers() {
    let collection = Collection::stored().unwrap();
    let time = |literal: &str| {
        let subject = Subject {
            datatype: Definition::BuiltIn("time".to_owned()),
            context: Context::default(),
        };
        collection.entries.get(&(subject, Some(literal.to_owned())))
    };
    // Functions and Operators section 10.4.13 calls the first time not less than the second one, which is midnight.
    let relations: Vec<_> = time("23:59:59")
        .unwrap()
        .relations
        .keys()
        .map(|(relation, other)| format!("{} {other}", relation.name()))
        .collect();
    assert!(relations.contains(&r#"greater "24:00:00"^^time"#.to_owned()), "{relations:?}");
}
