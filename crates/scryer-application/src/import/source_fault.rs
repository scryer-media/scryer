//! Why an import's source could not be read, carried typed from the disk to
//! the import's result.
//!
//! The disk service names the cause of a failed read. It becomes an
//! [`ImportSourceFault`] here, once, and travels beside the reason the failure
//! already has: that reason never changes.

use scryer_domain::ImportSourceFault;

use crate::disk::{PathFault, PathFaultCause};
use crate::error_reasons::import::SOURCE_FAULT_FACT;
use crate::{AppError, ImportReason, RefusalFact, RefusalFactValue};

/// The fault an import names for a cause the disk service gave.
pub fn import_source_fault_of(cause: PathFaultCause) -> ImportSourceFault {
    match cause {
        PathFaultCause::Missing => ImportSourceFault::Missing,
        PathFaultCause::AccessDenied => ImportSourceFault::AccessDenied,
        PathFaultCause::ShareNotConnected => ImportSourceFault::ShareNotConnected,
        PathFaultCause::HostUnreachable => ImportSourceFault::HostUnreachable,
        PathFaultCause::ConnectionRefused => ImportSourceFault::ConnectionRefused,
        PathFaultCause::TimedOut => ImportSourceFault::TimedOut,
        PathFaultCause::ConnectionLost => ImportSourceFault::ConnectionLost,
        PathFaultCause::SignInRefused => ImportSourceFault::SignInRefused,
        PathFaultCause::ShareNotFound => ImportSourceFault::ShareNotFound,
        PathFaultCause::Other => ImportSourceFault::Unreadable,
    }
}

/// The import reason for a cause the disk service gave. Only the disk's or the
/// server's own answer that nothing has the name says a file is missing: a
/// share that is not connected says nothing about its files.
pub fn import_read_reason_of(cause: PathFaultCause) -> ImportReason {
    match cause {
        PathFaultCause::Missing => ImportReason::FileNotFound,
        PathFaultCause::AccessDenied => ImportReason::PermissionDenied,
        PathFaultCause::ShareNotConnected
        | PathFaultCause::HostUnreachable
        | PathFaultCause::ConnectionRefused
        | PathFaultCause::TimedOut
        | PathFaultCause::ConnectionLost
        | PathFaultCause::SignInRefused
        | PathFaultCause::ShareNotFound
        | PathFaultCause::Other => ImportReason::IoFailed,
    }
}

/// The fault of an I/O error the disk service returned for a source's read.
pub fn import_source_fault_of_io(error: std::io::Error) -> ImportSourceFault {
    import_source_fault_of(PathFault::of(error).cause())
}

/// What a fault says, for a status that has no sentence of its own.
pub fn import_source_fault_sentence(fault: ImportSourceFault) -> &'static str {
    match fault {
        ImportSourceFault::Missing => "The finished download is not at its location.",
        ImportSourceFault::AccessDenied => "Access to the finished download was denied.",
        ImportSourceFault::ShareNotConnected => {
            "The network share with the finished download is not connected."
        }
        ImportSourceFault::HostUnreachable => {
            "The server with the finished download cannot be reached."
        }
        ImportSourceFault::ConnectionRefused => {
            "The server with the finished download refused the connection."
        }
        ImportSourceFault::TimedOut => "Reading the finished download timed out.",
        ImportSourceFault::ConnectionLost => {
            "The connection to the server was lost while reading the finished download."
        }
        ImportSourceFault::SignInRefused => "The server refused the sign-in to the network share.",
        ImportSourceFault::ShareNotFound => "The server has no network share with that name.",
        ImportSourceFault::FolderShared => {
            "The download client put this download in a folder other downloads may use, and does not say which files belong to it."
        }
        ImportSourceFault::FilesNotReported => {
            "The download client has not said yet which files belong to this download."
        }
        ImportSourceFault::Unreadable => "The finished download could not be read.",
    }
}

/// A fault as the fact a failure carries, published under
/// [`SOURCE_FAULT_FACT`].
pub fn import_source_fault_fact(fault: ImportSourceFault) -> RefusalFact {
    RefusalFact::new(SOURCE_FAULT_FACT, fault.code())
}

impl AppError {
    /// Why the source of an import could not be read, when that is what
    /// failed.
    pub fn import_source_fault(&self) -> Option<ImportSourceFault> {
        match self {
            Self::ImportSourceInspection { fault, .. }
            | Self::ImportSourceChanged { fault, .. } => *fault,
            _ => self.refusal_facts().iter().find_map(|fact| match fact {
                RefusalFact {
                    key: SOURCE_FAULT_FACT,
                    value: RefusalFactValue::Text(code),
                } => ImportSourceFault::parse(code),
                _ => None,
            }),
        }
    }

    /// This failure with the fault that kept the import's source from being
    /// read. Its reason and sentence stay as they are; a failure without a
    /// reason of its own is unchanged.
    pub fn with_import_source_fault(self, fault: ImportSourceFault) -> Self {
        match self {
            Self::RepositoryFailed { message, reason } => Self::RepositoryFailedWithFacts {
                message,
                reason,
                facts: vec![import_source_fault_fact(fault)],
            },
            other => other,
        }
    }
}

/// The fault a multi-file import reports: one that needs the operator before
/// one that can clear by itself, then the first met.
pub(crate) fn more_pressing_fault(
    held: Option<ImportSourceFault>,
    met: Option<ImportSourceFault>,
) -> Option<ImportSourceFault> {
    match (held, met) {
        (Some(held), Some(met)) if met.needs_operator() && !held.needs_operator() => Some(met),
        (Some(held), _) => Some(held),
        (None, met) => met,
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_code_is_distinct_and_reads_back_as_its_fault() {
        let codes: HashSet<_> = ImportSourceFault::ALL.iter().map(|f| f.code()).collect();
        assert_eq!(codes.len(), ImportSourceFault::ALL.len());
        for fault in ImportSourceFault::ALL {
            assert!(fault.code().starts_with("IMPORT_SOURCE_"), "{fault:?}");
            assert!(
                !crate::error_reasons::import::ALL.contains(&fault.code()),
                "{fault:?} repeats a reason of the area"
            );
            assert_eq!(ImportSourceFault::parse(fault.code()), Some(fault));
        }
        assert_eq!(ImportSourceFault::parse("IMPORT_SOURCE_FROM_LATER"), None);
        assert_eq!(ImportSourceFault::parse(""), None);
    }

    #[test]
    fn each_disk_cause_becomes_its_own_fault() {
        use PathFaultCause as Cause;
        let causes = [
            (Cause::Missing, ImportSourceFault::Missing),
            (Cause::AccessDenied, ImportSourceFault::AccessDenied),
            (
                Cause::ShareNotConnected,
                ImportSourceFault::ShareNotConnected,
            ),
            (Cause::HostUnreachable, ImportSourceFault::HostUnreachable),
            (
                Cause::ConnectionRefused,
                ImportSourceFault::ConnectionRefused,
            ),
            (Cause::TimedOut, ImportSourceFault::TimedOut),
            (Cause::ConnectionLost, ImportSourceFault::ConnectionLost),
            (Cause::SignInRefused, ImportSourceFault::SignInRefused),
            (Cause::ShareNotFound, ImportSourceFault::ShareNotFound),
            (Cause::Other, ImportSourceFault::Unreadable),
        ];
        for (cause, fault) in causes {
            assert_eq!(import_source_fault_of(cause), fault);
        }
        let reached: HashSet<_> = causes.iter().map(|(_, fault)| *fault).collect();
        // No read of the disk says these two; the download client's answer does.
        let from_the_client = [
            ImportSourceFault::FolderShared,
            ImportSourceFault::FilesNotReported,
        ];
        assert!(from_the_client.iter().all(|fault| !reached.contains(fault)));
        assert_eq!(
            reached.len() + from_the_client.len(),
            ImportSourceFault::ALL.len()
        );
    }

    #[test]
    fn only_a_refusal_the_operator_must_settle_stops_the_import() {
        let stops: Vec<_> = ImportSourceFault::ALL
            .into_iter()
            .filter(|fault| fault.needs_operator())
            .collect();
        assert_eq!(
            stops,
            [
                ImportSourceFault::AccessDenied,
                ImportSourceFault::SignInRefused,
                ImportSourceFault::ShareNotFound,
                ImportSourceFault::FolderShared,
            ]
        );
    }

    #[test]
    fn a_failure_keeps_its_reason_beside_the_fault() {
        let failed = AppError::RepositoryFailed {
            message: "the source could not be read".into(),
            reason: crate::ImportReason::IoFailed.code(),
        };
        assert_eq!(failed.import_source_fault(), None);
        let failed = failed.with_import_source_fault(ImportSourceFault::SignInRefused);
        assert_eq!(failed.reason(), Some(crate::ImportReason::IoFailed.code()));
        assert_eq!(
            failed.import_source_fault(),
            Some(ImportSourceFault::SignInRefused)
        );
    }

    #[test]
    fn a_fault_that_needs_the_operator_outranks_one_that_can_clear() {
        let lost = Some(ImportSourceFault::ConnectionLost);
        let denied = Some(ImportSourceFault::AccessDenied);
        assert_eq!(more_pressing_fault(None, lost), lost);
        assert_eq!(more_pressing_fault(lost, None), lost);
        assert_eq!(more_pressing_fault(lost, denied), denied);
        assert_eq!(more_pressing_fault(denied, lost), denied);
    }
}
