//! How the work of a test is shared among threads.

use crate::shard::Shard;
use std::{
    sync::{Mutex, PoisonError},
    thread,
    time::Instant,
};

/// The most threads that run at the same time, so that other work goes on beside a test.
const MOST_THREADS: usize = 6;

/// Calls `work` for every number below `parts` that this run takes, and prints how long that takes. Returns how many they are.
///
/// The tests of this target run at the same time, and each waits here for its turn.
pub(crate) fn share(name: &str, parts: u32, work: impl Fn(u32) + Sync) -> u32 {
    static TURN: Mutex<()> = Mutex::new(());
    // A test that failed on its turn says so itself.
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let threads = thread::available_parallelism().map_or(1, usize::from).min(MOST_THREADS);
    let shard = Shard::of_this_run();
    let numbers = (0..parts).filter(|number| shard.takes(usize::try_from(*number).unwrap()));
    let taken = u32::try_from(numbers.clone().count()).unwrap();
    let (start, numbers) = (Instant::now(), Mutex::new(numbers));
    let next = || numbers.lock().unwrap_or_else(PoisonError::into_inner).next();
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(number) = next() {
                    work(number);
                }
            });
        }
    });
    println!("{name}: {taken} of {parts} parts in {:.1?} on {threads} threads", start.elapsed());
    taken
}
