//! A transcode run's progress: how far its pass has read the source.
//!
//! Every executor measures a run the same way, and this is the one place
//! that says how: the furthest source byte ffmpeg has read, out of the
//! source's size. A read again of bytes already read (an index near the end,
//! a seek back) does not move it. It is reported once it has moved on by
//! [`READ_PROGRESS_STEP`] since the last report, and once when the read
//! reaches the source's end, through
//! [`crate::AppUseCase::transcode_job_read_progress`].

/// How far reads move on before the job's progress is updated.
pub const READ_PROGRESS_STEP: u64 = 64 << 20;

/// The furthest source byte a run has read, and the one last reported.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceReadProgress {
    read_to: u64,
    reported: u64,
}

impl SourceReadProgress {
    /// Note a read of `length` bytes at `offset` of a source of `size`
    /// bytes. Returns the progress to report when one is due.
    pub fn note(&mut self, offset: u64, length: u64, size: u64) -> Option<u64> {
        self.read_to = self.read_to.max(offset.saturating_add(length).min(size));
        let due = self.read_to >= self.reported.saturating_add(READ_PROGRESS_STEP)
            || (self.read_to == size && self.reported < size);
        if due {
            self.reported = self.read_to;
            Some(self.read_to)
        } else {
            None
        }
    }

    /// The furthest source byte read.
    pub fn read_to(&self) -> u64 {
        self.read_to
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    const SIZE: u64 = 3 * READ_PROGRESS_STEP + 10;

    #[test]
    fn progress_is_the_furthest_byte_read_reported_in_steps_and_at_the_end() {
        let mut progress = SourceReadProgress::default();
        assert_eq!(progress.note(0, 1024, SIZE), None);
        assert_eq!(
            progress.note(1024, READ_PROGRESS_STEP - 1024, SIZE),
            Some(READ_PROGRESS_STEP)
        );
        // Bytes read again do not move it.
        assert_eq!(progress.note(0, READ_PROGRESS_STEP, SIZE), None);
        assert_eq!(progress.read_to(), READ_PROGRESS_STEP);
        assert_eq!(
            progress.note(READ_PROGRESS_STEP, 2 * READ_PROGRESS_STEP, SIZE),
            Some(3 * READ_PROGRESS_STEP)
        );
        // The end is reported even short of a step.
        assert_eq!(progress.note(3 * READ_PROGRESS_STEP, 10, SIZE), Some(SIZE));
        assert_eq!(progress.note(0, SIZE, SIZE), None);
    }

    #[test]
    fn a_read_past_the_end_counts_to_the_end_only() {
        let mut progress = SourceReadProgress::default();
        assert_eq!(progress.note(SIZE - 5, 50, SIZE), Some(SIZE));
        assert_eq!(progress.read_to(), SIZE);
    }
}
