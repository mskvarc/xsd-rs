//! What each operation on a literal costs, in retired instructions.
//!
//! ```sh
//! cargo bench --bench cost                        # every table
//! cargo bench --bench cost -- dateTime duration   # the inputs and operations whose name has one of the words
//! cargo bench --bench cost -- --clock             # nanoseconds
//! cargo test --bench cost                         # makes every call once and measures nothing
//! ```
//!
//! The tables are Markdown on standard output. Every input is 2,000 valid literals that are the same in every run.

mod assertions;
mod codecs;
mod datatypes;
mod draw;
mod failure;
mod instrument;
mod length;
mod literals;
mod mix;
mod patterns;
#[path = "../../tests/exhaustive/random.rs"]
mod random;
mod restrictions;
mod row;
mod section;
mod standard_library;
mod writing;

use crate::{
    failure::Failure,
    instrument::{Instrument, RUN, Unit},
    row::Row,
    section::{Costs, Section},
};
use std::{collections::BTreeMap, env, error::Error};

/// The tables in the order of the report.
fn sections() -> Result<Vec<Section>, Box<dyn Error>> {
    let mut sections = vec![mix::section()];
    sections.extend(datatypes::sections());
    sections.extend([
        standard_library::section(),
        codecs::section(),
        writing::texts(),
        writing::of_keys(),
        length::section(),
        restrictions::facets()?,
        restrictions::bounds()?,
        patterns::section()?,
        assertions::section()?,
    ]);
    Ok(sections)
}

/// Runs the row with this number and prints the nanoseconds of the calls. The rows count from 1, and 0 is the empty loop.
fn run(row: &str, passes: &str, sections: &[Section]) -> Result<(), Box<dyn Error>> {
    let passes = passes.parse()?;
    let load = match row.parse::<usize>()?.checked_sub(1) {
        None => Row::empty().run(passes)?,
        Some(index) => sections
            .iter()
            .flat_map(|section| &section.rows)
            .nth(index)
            .ok_or(Failure::NoRow)?
            .run(passes)?,
    };
    println!("{}", load.time.as_nanos());
    Ok(())
}

/// Makes every call once on every literal.
fn check(sections: &[Section]) -> Result<(), Box<dyn Error>> {
    for row in sections.iter().flat_map(|section| &section.rows) {
        let load = row.run(1).map_err(|failure| format!("{} on {}: {failure}", row.operation, row.input))?;
        if u64::try_from(load.items)? != literals::COUNT {
            return Err(format!("{} has {} literals", row.input, load.items).into());
        }
    }
    println!("every call accepts its input");
    Ok(())
}

/// Measures the rows that the words pick, and prints their tables.
fn measure(instrument: &Instrument, words: &[String], sections: &[Section]) -> Result<(), Box<dyn Error>> {
    println!(
        "{} for each literal",
        match instrument.unit() {
            Unit::Instructions => "Retired instructions",
            Unit::Nanoseconds => "Nanoseconds",
        }
    );
    let empty = instrument.thousandths(0)?;
    let mut number = 0;
    for section in sections {
        let mut thousandths = BTreeMap::new();
        for row in &section.rows {
            number += 1;
            if row.is_picked(words) {
                thousandths.insert((row.operation, row.input.clone()), instrument.thousandths(number)?.saturating_sub(empty));
            }
        }
        let costs = Costs {
            unit: instrument.unit(),
            thousandths,
        };
        let mut table = String::new();
        section.write(&costs, &mut table)?;
        print!("{table}");
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    let sections = sections()?;
    if let [word, row, passes] = arguments.as_slice()
        && word == RUN
    {
        return run(row, passes, &sections);
    }
    let has = |option: &str| arguments.iter().any(|argument| argument == option);
    // `cargo bench` adds this argument, and `cargo test` does not.
    if !has("--bench") {
        return check(&sections);
    }
    let instrument = if has("--clock") { Instrument::clock() } else { Instrument::of_this_system() };
    let words = arguments.into_iter().filter(|argument| !argument.starts_with("--")).collect::<Vec<_>>();
    measure(&instrument, &words, &sections)
}
