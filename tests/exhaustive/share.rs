//! How the work of a test is shared among threads.

use std::{
    sync::{
        Mutex,
        PoisonError,
        atomic::{AtomicU32, Ordering},
    },
    thread,
    time::Instant,
};

/// The most threads that run at the same time, so that other work goes on beside a test.
const MOST_THREADS: usize = 6;

/// Calls `work` for every number below `parts`, and prints how long that takes.
///
/// The tests of this target run at the same time, and each waits here for its turn.
pub(crate) fn share(name: &str, parts: u32, work: impl Fn(u32) + Sync) {
    static TURN: Mutex<()> = Mutex::new(());
    // A test that failed on its turn says so itself.
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let threads = thread::available_parallelism().map_or(1, usize::from).min(MOST_THREADS);
    let (start, next) = (Instant::now(), AtomicU32::new(0));
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let part = next.fetch_add(1, Ordering::Relaxed);
                    if part >= parts {
                        break;
                    }
                    work(part);
                }
            });
        }
    });
    println!("{name}: {:.1?} on {threads} threads", start.elapsed());
}
