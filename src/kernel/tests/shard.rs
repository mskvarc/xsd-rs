//! How several runs of the tests share the work of the largest ones.

use std::env;

/// One of the runs that share the work.
pub(crate) struct Shard {
    /// The number of this run, counted from 0.
    run: usize,
    /// How many runs there are.
    runs: usize,
}

impl Shard {
    /// The shard that `XSD_SHARD` names.
    ///
    /// With `XSD_SHARD=2/8` this is the third of eight runs, which go from `0/8` to `7/8`. Without the variable one run does
    /// all of the work.
    pub(crate) fn of_this_run() -> Shard {
        let Some(shard) = env::var_os("XSD_SHARD") else {
            return Shard { run: 0, runs: 1 };
        };
        let shard = shard.into_string().expect("XSD_SHARD is text");
        let (run, runs) = shard.split_once('/').expect("XSD_SHARD has a slash, as in 2/8");
        let shard = Shard {
            run: run.parse().expect("the first part of XSD_SHARD is a number"),
            runs: runs.parse().expect("the second part of XSD_SHARD is a number"),
        };
        assert!(shard.run < shard.runs, "the runs of XSD_SHARD are counted from 0");
        shard
    }

    /// Whether this run does a part of the work. Each part has a number, and exactly one of the runs takes it.
    pub(crate) fn takes(&self, part: usize) -> bool {
        part % self.runs == self.run
    }
}

#[test]
fn exactly_one_of_the_runs_takes_each_part() {
    for runs in 1..=12 {
        for part in 0..100 {
            let takers = (0..runs).filter(|run| Shard { run: *run, runs }.takes(part));
            assert_eq!(takers.count(), 1, "part {part} of {runs} runs");
        }
    }
}
