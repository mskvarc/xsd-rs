//! A table of the report.

use crate::{instrument::Unit, row::Row};
use std::{collections::BTreeMap, fmt};

/// A column of a table.
pub(crate) enum Column {
    /// The cost of this operation.
    Cost(&'static str),
    /// How many times the cost of the second operation the first one costs.
    Ratio(&'static str, &'static str),
}

/// A table, with a line for each input.
pub(crate) struct Section {
    /// The heading.
    pub(crate) title: &'static str,
    /// What the inputs are.
    pub(crate) input: &'static str,
    /// The columns behind the input.
    pub(crate) columns: Vec<Column>,
    /// What is measured for the table.
    pub(crate) rows: Vec<Row>,
}

/// The costs of a section in thousandths of a unit, by operation and input.
pub(crate) struct Costs {
    /// The unit.
    pub(crate) unit: Unit,
    /// The costs.
    pub(crate) thousandths: BTreeMap<(&'static str, String), u64>,
}

impl Costs {
    /// The cost of an operation on an input, if it was measured.
    fn of(&self, operation: &'static str, input: &str) -> Option<u64> {
        self.thousandths.get(&(operation, input.to_owned())).copied()
    }

    /// The text of one cell, which is empty where nothing was measured.
    fn cell(&self, column: &Column, input: &str) -> String {
        match *column {
            Column::Cost(operation) => match (self.unit, self.of(operation, input)) {
                (_, None) => String::new(),
                (Unit::Instructions, Some(cost)) => (cost + 500).div_euclid(1_000).to_string(),
                (Unit::Nanoseconds, Some(cost)) => with_places(cost + 50, 100, 1),
            },
            Column::Ratio(operation, base) => match (self.of(operation, input), self.of(base, input)) {
                (Some(cost), Some(base)) if base > 0 => with_places(cost * 100 + base / 2, base, 2),
                (_, _) => String::new(),
            },
        }
    }
}

/// The quotient of the two numbers, with the point in front of its last `places` digits, 1 or 2 of them.
///
/// `with_places(125, 1, 2)` is `1.25`.
fn with_places(number: u64, divisor: u64, places: u32) -> String {
    let (quotient, scale) = (number / divisor, 10_u64.pow(places));
    let width = usize::from(places > 1) + 1;
    format!("{}.{:0width$}", quotient / scale, quotient % scale)
}

impl Section {
    /// Writes the table as Markdown, with a line for each input that has a cost.
    pub(crate) fn write(&self, costs: &Costs, out: &mut impl fmt::Write) -> fmt::Result {
        let mut inputs: Vec<&str> = Vec::new();
        for row in &self.rows {
            if costs.of(row.operation, &row.input).is_some() && !inputs.contains(&row.input.as_str()) {
                inputs.push(&row.input);
            }
        }
        if inputs.is_empty() {
            return Ok(());
        }
        write!(out, "\n## {}\n\n| {} |", self.title, self.input)?;
        for column in &self.columns {
            match column {
                Column::Cost(operation) => write!(out, " {operation} |")?,
                Column::Ratio(..) => out.write_str(" ratio |")?,
            }
        }
        write!(out, "\n| --- |{}", " ---: |".repeat(self.columns.len()))?;
        for input in inputs {
            write!(out, "\n| {input} |")?;
            for column in &self.columns {
                write!(out, " {} |", costs.cell(column, input))?;
            }
        }
        out.write_char('\n')
    }
}
