//! Bounds a warning that a damaged row could repeat once per row read.

/// Lets one warning through per interval and counts the ones it held back.
/// Fixed size: two counters, whatever the number of warnings.
pub struct WarningThrottle {
    interval: std::time::Duration,
    origin: std::sync::OnceLock<std::time::Instant>,
    /// Milliseconds after `origin` of the last warning let through, plus one;
    /// zero before the first.
    last_admitted: std::sync::atomic::AtomicU64,
    suppressed: std::sync::atomic::AtomicU64,
}

impl WarningThrottle {
    pub const fn new(interval: std::time::Duration) -> Self {
        Self {
            interval,
            origin: std::sync::OnceLock::new(),
            last_admitted: std::sync::atomic::AtomicU64::new(0),
            suppressed: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// `Some(held back since the last one)` when a warning at `now` should be
    /// written, `None` when it falls inside the interval.
    pub fn admit(&self, now: std::time::Instant) -> Option<u64> {
        use std::sync::atomic::Ordering;
        let origin = *self.origin.get_or_init(|| now);
        let stamp = u64::try_from(now.saturating_duration_since(origin).as_millis())
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        let interval = u64::try_from(self.interval.as_millis()).unwrap_or(u64::MAX);
        let last = self.last_admitted.load(Ordering::Relaxed);
        let due = last == 0 || stamp.saturating_sub(last) >= interval;
        if due
            && self
                .last_admitted
                .compare_exchange(last, stamp, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
        {
            return Some(self.suppressed.swap(0, Ordering::Relaxed));
        }
        self.suppressed.fetch_add(1, Ordering::Relaxed);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_warning_throttle_lets_one_through_per_interval_and_counts_the_rest() {
        let throttle = WarningThrottle::new(std::time::Duration::from_secs(60));
        let start = std::time::Instant::now();
        assert_eq!(throttle.admit(start), Some(0));
        assert_eq!(
            throttle.admit(start + std::time::Duration::from_secs(1)),
            None
        );
        assert_eq!(
            throttle.admit(start + std::time::Duration::from_secs(59)),
            None
        );
        assert_eq!(
            throttle.admit(start + std::time::Duration::from_secs(61)),
            Some(2)
        );
        assert_eq!(
            throttle.admit(start + std::time::Duration::from_secs(62)),
            None
        );
    }
}
