//! The count of retired instructions, or the time where the system gives no count.
//!
//! macOS and Linux each have a program that runs another one and reports the instructions that it retired. The
//! benchmark starts itself below that program, once with no call and once with many, and takes the difference. This
//! needs no unsafe code, no other crate and no rights beyond those of the user.

use crate::{failure::Failure, literals::COUNT};
use std::{
    env::{consts::OS, current_exe},
    process::Command,
    time::Duration,
};

/// The word that asks the benchmark to run one row and print the time. The number of the row and that of the passes follow.
pub(crate) const RUN: &str = "--run";

/// What a process did that ran one row.
pub(crate) struct Load {
    /// The number of literals.
    pub(crate) items: usize,
    /// The time that the calls took, without that for making the literals.
    pub(crate) time: Duration,
}

/// The unit of a cost.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unit {
    /// Retired instructions.
    Instructions,
    /// Nanoseconds.
    Nanoseconds,
}

/// A program that reports the instructions of another one.
struct Counter {
    /// The program and its arguments, in front of those of the benchmark.
    command: &'static [&'static str],
    /// Finds the count in what the program writes to standard error.
    count: fn(&str) -> Option<u64>,
}

/// `time -l` of macOS, whose last lines are such as `  15570350  instructions retired`.
const TIME: Counter = Counter {
    command: &["/usr/bin/time", "-l"],
    count: |report| {
        report
            .lines()
            .find_map(|line| line.trim().strip_suffix("instructions retired")?.trim().parse().ok())
    },
};

/// `perf stat` of Linux, whose lines are such as `15570350,,instructions:u,4001250,100.00,,`. A processor with two kinds
/// of cores has a line for each.
const PERF: Counter = Counter {
    command: &["perf", "stat", "-x", ",", "-e", "instructions:u", "--"],
    count: |report| {
        report
            .lines()
            .filter(|line| line.contains("instructions"))
            .filter_map(|line| line.split(',').next()?.parse::<u64>().ok())
            .reduce(|all, count| all + count)
    },
};

/// How a cost is measured.
pub(crate) struct Instrument {
    /// The program that counts, or `None` for the clock.
    counter: Option<Counter>,
}

/// Measurements of each number. The least one counts, because an interrupt only adds to it.
const ROUNDS: usize = 3;

/// Passes of the run that says how many passes make the cost of the calls large beside that of the process.
const TRIAL: u64 = 10;

impl Instrument {
    /// The counter of this system if it counts here, and the clock if it does not. A virtual machine often has no counter.
    pub(crate) fn of_this_system() -> Instrument {
        let counter = match OS {
            "macos" => Some(TIME),
            "linux" => Some(PERF),
            _ => None,
        };
        let instrument = Instrument { counter };
        if instrument.reading(0, 0).is_ok() { instrument } else { Instrument::clock() }
    }

    /// The clock.
    pub(crate) fn clock() -> Instrument {
        Instrument { counter: None }
    }

    /// What the instrument counts.
    pub(crate) fn unit(&self) -> Unit {
        if self.counter.is_some() { Unit::Instructions } else { Unit::Nanoseconds }
    }

    /// What one process costs that makes this many passes over the row with this number.
    fn reading(&self, row: usize, passes: u64) -> Result<u64, Failure> {
        let benchmark = current_exe()?;
        let mut command = match self.counter.as_ref().and_then(|counter| counter.command.split_first()) {
            Some((program, arguments)) => {
                let mut command = Command::new(program);
                command.args(arguments).arg(benchmark);
                command
            }
            None => Command::new(benchmark),
        };
        let output = command.env("LC_ALL", "C").args([RUN, &row.to_string(), &passes.to_string()]).output()?;
        let report = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() {
            return Err(Failure::Stopped(report.trim().to_owned()));
        }
        match &self.counter {
            Some(counter) => (counter.count)(&report).filter(|count| *count > 0),
            None => String::from_utf8_lossy(&output.stdout).trim().parse().ok(),
        }
        .ok_or(Failure::NoReading)
    }

    /// The least of the readings.
    fn least(&self, row: usize, passes: u64) -> Result<u64, Failure> {
        let mut least = self.reading(row, passes)?;
        for _ in 1..ROUNDS {
            least = least.min(self.reading(row, passes)?);
        }
        Ok(least)
    }

    /// The cost of one call of the row with this number, the loop around it included, in thousandths of the unit.
    pub(crate) fn thousandths(&self, row: usize) -> Result<u64, Failure> {
        // A process alone costs about 16 million instructions on macOS, and that number varies by up to a million.
        let enough = match self.unit() {
            Unit::Instructions => 100_000_000,
            Unit::Nanoseconds => 20_000_000,
        };
        let start = self.least(row, 0)?;
        let trial = self.reading(row, TRIAL)?.saturating_sub(start).max(enough / 200);
        let passes = (TRIAL * enough / trial).max(TRIAL);
        let calls = self.least(row, passes)?.saturating_sub(start);
        Ok(calls * 1_000 / (passes * COUNT))
    }
}
