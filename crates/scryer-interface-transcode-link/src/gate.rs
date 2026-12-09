//! Token buckets that bound how many hellos the link spends work on.

use std::sync::Mutex;
use std::time::Instant;

/// Hellos of any kind per second, and the burst allowed above it.
pub const HELLOS_PER_SECOND: f64 = 32.0;
pub const HELLO_BURST: f64 = 64.0;
/// Enrolling hellos per second, and their burst. An enrolling hello names
/// no known key, so it is the cheapest one to send in bulk.
pub const ENROLS_PER_SECOND: f64 = 4.0;
pub const ENROL_BURST: f64 = 8.0;

struct Bucket {
    tokens: f64,
    at: Instant,
}

/// One token bucket.
pub struct Gate {
    per_second: f64,
    burst: f64,
    bucket: Mutex<Option<Bucket>>,
}

impl Gate {
    pub const fn new(per_second: f64, burst: f64) -> Self {
        Self {
            per_second,
            burst,
            bucket: Mutex::new(None),
        }
    }

    /// Take one token as of `now`, or refuse.
    pub fn take(&self, now: Instant) -> bool {
        let mut bucket = self
            .bucket
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let bucket = bucket.get_or_insert(Bucket {
            tokens: self.burst,
            at: now,
        });
        let elapsed = now.saturating_duration_since(bucket.at).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * self.per_second).min(self.burst);
        bucket.at = now;
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// The overall gate and the tighter one for enrolling hellos.
pub struct HelloGates {
    all: Gate,
    enrol: Gate,
}

impl Default for HelloGates {
    fn default() -> Self {
        Self {
            all: Gate::new(HELLOS_PER_SECOND, HELLO_BURST),
            enrol: Gate::new(ENROLS_PER_SECOND, ENROL_BURST),
        }
    }
}

impl HelloGates {
    /// Whether to spend work on a hello as of `now`.
    pub fn admit(&self, enrol: bool, now: Instant) -> bool {
        if enrol && !self.enrol.take(now) {
            return false;
        }
        self.all.take(now)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_burst_is_admitted_then_refused_until_tokens_return() {
        let gate = Gate::new(2.0, 3.0);
        let start = Instant::now();
        assert!((0..3).all(|_| gate.take(start)));
        assert!(!gate.take(start));
        assert!(gate.take(start + Duration::from_millis(500)));
        assert!(!gate.take(start + Duration::from_millis(500)));
    }

    #[test]
    fn enrolling_hellos_have_their_own_tighter_bound() {
        let gates = HelloGates::default();
        let now = Instant::now();
        let enrols = (0..100).filter(|_| gates.admit(true, now)).count();
        assert_eq!(enrols, ENROL_BURST as usize);
        let rest = (0..100).filter(|_| gates.admit(false, now)).count();
        assert_eq!(rest, (HELLO_BURST - ENROL_BURST) as usize);
    }
}
