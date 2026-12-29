//! The vectors of `float` and of `double`, and two tables of numerals, run against the crate.

use crate::{collection::Collection, float_rows::for_each_row, importer::corpus, ordered::assert_vectors, rulings::Rulings};
use std::{fmt::Debug, fs};
use xsd_rs::{
    XsdType,
    numeric::{Double, Float},
};

#[test]
fn every_vector_of_a_floating_point_number_passes_or_is_ruled() {
    let (collection, rulings) = (Collection::load().unwrap(), Rulings::load().unwrap());
    // The tables of shortest digits are read where the sources are.
    let (floats, doubles) = if corpus().is_some() { (20_000, 200_000) } else { (1_000, 1_000) };
    let reports = [
        assert_vectors::<Float>(&collection, &rulings, floats),
        assert_vectors::<Double>(&collection, &rulings, doubles),
    ];
    assert!(reports.iter().all(|report| report.unanswered == 0));
}

#[test]
fn every_numeral_of_the_tables_has_the_value_of_its_bits() {
    let Some(corpus) = corpus() else {
        println!("XSD_CORPUS is not set, so no row is read");
        return;
    };
    let mut wrong = Vec::new();
    let rows = for_each_row(&corpus, |row| {
        let single = xsd_rs::parse::<Float>(row.literal).map(|value| value.get().to_bits());
        let double = xsd_rs::parse::<Double>(row.literal).map(|value| value.get().to_bits());
        if (single, double) != (Ok(row.single), Ok(row.double)) {
            wrong.push(row.literal.to_owned());
        }
    });
    assert_eq!(rows, Ok(674_666));
    assert_eq!(wrong, Vec::<String>::new());
}

/// Asserts that each number of a table of double-conversion prints with its digits. Returns the number of rows, and of
/// those whose number the table rounds down from the middle between two texts.
///
/// A row is `{4.1e-3f, "41", -2},` with the power of ten above the first digit at the end.
fn assert_shortest<T: Debug + XsdType>(file: &str, exact: impl Fn(&T) -> f64) -> (usize, usize) {
    let rows = file.lines().filter_map(|line| line.strip_prefix("  {")?.split_once('}')?.0.split_once(", \""));
    let (mut count, mut middles) = (0, 0);
    for (literal, rest) in rows {
        let (digits, point) = rest.split_once("\", ").unwrap();
        let value = xsd_rs::parse::<T>(literal.trim_end_matches('f')).unwrap();
        // No finite `f64` has more than 1,074 digits behind the point, so the numeral is exact.
        let numeral = format!("{:.1074e}", exact(&value)).replace('.', "");
        let exact = numeral.split('e').next().unwrap().trim_end_matches('0');
        let is_middle = exact.strip_suffix('5') == Some(digits);
        // The table rounded this one down to an even digit, and section E.1 of the Recommendation rounds it up.
        let digits = (digits.parse::<u64>().unwrap() + u64::from(is_middle)).to_string();
        let (first, others) = digits.split_at(1);
        let others = if others.is_empty() { "0" } else { others };
        let expected = format!("{first}.{others}E{}", point.parse::<i32>().unwrap() - 1);
        assert_eq!(value.to_string(), expected, "{literal}");
        (count, middles) = (count + 1, middles + usize::from(is_middle));
    }
    (count, middles)
}

#[test]
fn every_number_of_the_tables_has_the_shortest_digits() {
    let Some(corpus) = corpus() else {
        println!("XSD_CORPUS is not set, so no row is read");
        return;
    };
    let read = |name| fs::read_to_string(corpus.join("double-conversion").join(name)).unwrap();
    assert_eq!(assert_shortest::<Double>(&read("gay-shortest.cc"), |value| value.get()), (100_000, 26));
    assert_eq!(
        assert_shortest::<Float>(&read("gay-shortest-single.cc"), |value| value.get().into()),
        (10_000, 22)
    );
}
