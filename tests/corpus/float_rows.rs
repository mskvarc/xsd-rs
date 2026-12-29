//! The numerals of parse-number-fxx-test-data with the bits of the `f32` and the `f64` that they stand for.

use crate::importer::corpus;
use std::{fs, path::Path};

/// A numeral and the numbers nearest to it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FloatRow<'a> {
    /// The numeral, which is in the lexical space of `float` and of `double`.
    pub(crate) literal: &'a str,
    /// The bits of the `f32`.
    pub(crate) single: u32,
    /// The bits of the `f64`.
    pub(crate) double: u64,
}

/// The files with the number of their rows.
const FILES: [(&str, usize); 4] = [
    ("freetype-2-7.txt", 3_566),
    ("google-double-conversion.txt", 564_745),
    ("ibm-fpgen.txt", 102_792),
    ("tencent-rapidjson.txt", 3_563),
];

impl<'a> FloatRow<'a> {
    /// Reads a row, which holds the bits of an `f16`, an `f32` and an `f64` in hexadecimal digits, and the numeral.
    pub(crate) fn from_line(line: &'a str) -> Option<Self> {
        let mut parts = line.splitn(4, ' ');
        let (_half, single, double, literal) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        Some(Self {
            literal,
            single: u32::from_str_radix(single, 16).ok()?,
            double: u64::from_str_radix(double, 16).ok()?,
        })
    }
}

/// Calls `check` for every row of every file, and gives the number of rows. A row that cannot be read is an error.
pub(crate) fn for_each_row(corpus: &Path, mut check: impl FnMut(&FloatRow<'_>)) -> Result<usize, String> {
    let mut total = 0;
    for (name, count) in FILES {
        let text = fs::read_to_string(corpus.join("fxx").join(name)).map_err(|fault| format!("{name}: {fault}"))?;
        for line in text.lines() {
            check(&FloatRow::from_line(line).ok_or_else(|| format!("{name} has the row {line}"))?);
        }
        let rows = text.lines().count();
        if rows != count {
            return Err(format!("{name} has {rows} rows and not {count}"));
        }
        total += rows;
    }
    Ok(total)
}

#[test]
fn every_row_agrees_with_the_standard_library() {
    let Some(corpus) = corpus() else {
        println!("XSD_CORPUS is not set, so no row is read");
        return;
    };
    let mut wrong = Vec::new();
    let rows = for_each_row(&corpus, |row| {
        let numbers = (row.literal.parse().map(f32::to_bits), row.literal.parse().map(f64::to_bits));
        if numbers != (Ok(row.single), Ok(row.double)) {
            wrong.push(row.literal.to_owned());
        }
    });
    assert_eq!(rows, Ok(674_666));
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn a_row_with_a_missing_part_is_refused() {
    let row = FloatRow {
        literal: "1.5e0",
        single: 0x3FC0_0000,
        double: 0x3FF8_0000_0000_0000,
    };
    assert_eq!(FloatRow::from_line("3E00 3FC00000 3FF8000000000000 1.5e0"), Some(row));
    assert_eq!(FloatRow::from_line("3E00 3FC00000 3FF8000000000000"), None);
    assert_eq!(FloatRow::from_line("3E00 3FC0000G 3FF8000000000000 1"), None);
}
