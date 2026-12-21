//! Measures one decode closure over one input.

use std::fmt;
use std::hint::black_box;
use std::time::{Duration, Instant};

use crate::alloc;

/// What one decode costs.
#[derive(Clone, Debug)]
pub struct Report {
    pub name: String,
    pub input_bytes: usize,
    /// Highest live heap during the decode, above what was live before it
    /// (the input is already allocated, so this excludes it).
    pub peak_above_input: usize,
    /// Bytes requested from the allocator during the decode, freed or not.
    pub total_allocated: usize,
    /// Allocator calls (alloc, alloc_zeroed, realloc) during the decode.
    pub allocations: usize,
    /// Live heap still held by the decode's result when it returns.
    pub retained: usize,
    /// Median wall time of the timed runs.
    pub median: Duration,
    pub runs: usize,
}

/// Run `decode` once under the allocation counters, then `runs` more times
/// for timing. The result of each call is kept until measured, then dropped.
///
/// The result may borrow from `input`.
pub fn measure<'i, R>(
    name: &str,
    input: &'i [u8],
    runs: usize,
    mut decode: impl FnMut(&'i [u8]) -> R,
) -> Report {
    let before = alloc::snapshot();
    alloc::reset_peak();
    let result = black_box(decode(black_box(input)));
    let after = alloc::snapshot();
    let peak = alloc::peak();
    drop(result);

    let mut times = Vec::with_capacity(runs.max(1));
    for _ in 0..runs.max(1) {
        let start = Instant::now();
        let result = black_box(decode(black_box(input)));
        let elapsed = start.elapsed();
        drop(result);
        times.push(elapsed);
    }
    times.sort_unstable();

    Report {
        name: name.to_owned(),
        input_bytes: input.len(),
        peak_above_input: peak.saturating_sub(before.live),
        total_allocated: after.total - before.total,
        allocations: after.count - before.count,
        retained: after.live.saturating_sub(before.live),
        median: times[times.len() / 2],
        runs: times.len(),
    }
}

fn mib(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

impl Report {
    pub fn header() -> &'static str {
        "case                          input MiB   peak MiB  total MiB      allocs  retained MiB   median ms   runs"
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:<28} {:>10.2} {:>10.2} {:>10.2} {:>11} {:>13.2} {:>11.3} {:>6}",
            self.name,
            mib(self.input_bytes),
            mib(self.peak_above_input),
            mib(self.total_allocated),
            self.allocations,
            mib(self.retained),
            self.median.as_secs_f64() * 1000.0,
            self.runs,
        )
    }
}
