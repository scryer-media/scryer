//! Record changes a push pass gathers for one page and writes in one
//! transaction: poster push records and season and episode badge rows alike.

use crate::AppError;

/// A stored record of one item on a media server, which a pass saves,
/// deletes by key, or marks with the error it last failed with.
pub(super) trait PushRecord: PartialEq {
    type Key;

    fn record_key(&self) -> Self::Key;
    fn last_error(&self) -> Option<&str>;
    fn set_last_error(&mut self, error: Option<String>);
}

/// Records to save and keys to delete, written together.
pub(super) struct RecordWrites<R: PushRecord> {
    pub(super) saved: Vec<R>,
    pub(super) deleted: Vec<R::Key>,
}

impl<R: PushRecord> Default for RecordWrites<R> {
    fn default() -> Self {
        Self {
            saved: Vec::new(),
            deleted: Vec::new(),
        }
    }
}

impl<R: PushRecord> RecordWrites<R> {
    pub(super) fn save(&mut self, record: R) {
        self.saved.push(record);
    }

    /// Drop the record and nothing else.
    pub(super) fn forget(&mut self, record: &R) {
        self.deleted.push(record.record_key());
    }

    /// A record failed as it is stored. It is written only when it does not
    /// already record this failure, so an item failing the same way each
    /// pass writes once.
    pub(super) fn fail(&mut self, mut record: R, error: &AppError) {
        let message = error.to_string();
        if record.last_error() != Some(message.as_str()) {
            record.set_last_error(Some(message));
            self.saved.push(record);
        }
    }

    /// A record failed after work on it began: written unless it ends up
    /// exactly as `stored`.
    pub(super) fn fail_after(&mut self, mut record: R, stored: Option<&R>, error: &AppError) {
        record.set_last_error(Some(error.to_string()));
        if stored != Some(&record) {
            self.saved.push(record);
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.saved.is_empty() && self.deleted.is_empty()
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Row {
        id: &'static str,
        value: u32,
        last_error: Option<String>,
    }

    impl PushRecord for Row {
        type Key = &'static str;

        fn record_key(&self) -> Self::Key {
            self.id
        }

        fn last_error(&self) -> Option<&str> {
            self.last_error.as_deref()
        }

        fn set_last_error(&mut self, error: Option<String>) {
            self.last_error = error;
        }
    }

    fn row(id: &'static str, value: u32, last_error: Option<&str>) -> Row {
        Row {
            id,
            value,
            last_error: last_error.map(str::to_string),
        }
    }

    fn failure() -> AppError {
        AppError::Repository("fixture failure".into())
    }

    #[test]
    fn a_failure_already_recorded_is_not_written_again() {
        let recorded = failure().to_string();
        let mut writes = RecordWrites::default();
        writes.fail(row("row-1", 1, Some(&recorded)), &failure());
        assert!(writes.is_empty());

        writes.fail(row("row-2", 1, Some("an earlier failure")), &failure());
        writes.fail(row("row-3", 1, None), &failure());
        assert_eq!(
            writes.saved,
            vec![
                row("row-2", 1, Some(&recorded)),
                row("row-3", 1, Some(&recorded)),
            ]
        );
        assert!(writes.deleted.is_empty());
    }

    #[test]
    fn a_failure_after_work_is_written_unless_the_record_ends_as_stored() {
        let recorded = failure().to_string();
        let stored = row("row-1", 1, Some(&recorded));
        let mut writes = RecordWrites::default();
        writes.fail_after(row("row-1", 1, None), Some(&stored), &failure());
        assert!(writes.is_empty());

        writes.fail_after(row("row-1", 2, None), Some(&stored), &failure());
        writes.fail_after(row("row-2", 1, None), None, &failure());
        assert_eq!(
            writes.saved,
            vec![
                row("row-1", 2, Some(&recorded)),
                row("row-2", 1, Some(&recorded)),
            ]
        );
    }

    #[test]
    fn saved_and_forgotten_records_make_the_write() {
        let mut writes = RecordWrites::default();
        assert!(writes.is_empty());
        writes.forget(&row("row-1", 1, None));
        assert!(!writes.is_empty());
        writes.save(row("row-2", 1, None));
        assert_eq!(writes.deleted, vec!["row-1"]);
        assert_eq!(writes.saved, vec![row("row-2", 1, None)]);
    }
}
