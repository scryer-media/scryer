//! Optical import policy and navigation inspection.

mod access;
mod avif;
pub mod chosen_titles;
mod draft;
#[cfg(all(test, feature = "runtime-media-analysis"))]
pub(crate) mod dvd_fixture;
pub mod early_menu;
pub mod early_previews;
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
mod episode_names;
#[cfg(feature = "runtime-media-analysis")]
mod episodes;
pub mod folder;
pub(crate) mod held_copy;
mod indexes;
#[cfg(feature = "runtime-media-analysis")]
mod inspection;
pub mod inventory;
mod keys;
pub mod makemkv_key;
pub mod menu;
#[cfg(all(test, feature = "runtime-media-analysis"))]
mod menu_fixture;
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
mod menu_match;
pub mod menu_pages;
mod menu_painted;
pub mod menu_targets;
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
mod menu_text;
#[cfg(feature = "runtime-media-analysis")]
mod navigation;
mod placement;
mod preflight;
mod preview_availability;
pub mod preview_tickets;
pub mod previews;
mod progress;
mod read;
mod read_cause;
#[cfg(feature = "runtime-media-analysis")]
mod read_evidence;
mod records;
pub mod refusal;
pub mod settings;
mod starts_waiting;
mod suggestions;
#[cfg(test)]
pub(crate) mod test_harness;
mod title_episodes;
mod title_pieces;
#[cfg(feature = "runtime-media-analysis")]
pub mod titles;

use std::time::Duration;

use scryer_transcode_link::early_previews::PREVIEWS_BOUND;
use scryer_transcode_link::menu_clips::MENU_BOUND;

pub use access::{
    OpticalDiscTitlePage, OpticalImportPage, OpticalImportViewer, OpticalImportsFilter,
    OpticalWorkerReading, OpticalWorkerView, disc_title_reason_facts, optical_attention_facts,
    optical_readers_tried,
};
pub use chosen_titles::{
    OpticalCopyChoices, OpticalTitleNotOffered, OpticalTitleNotOfferedReason,
    OpticalTitlesNotOfferedPage, unmapped_reason,
};
pub use draft::OpticalDraftTitleEdit;
pub use keys::{OpticalKeyFileView, UnrecordedKeyFile, valid_key_file_name};
pub use menu::{
    OpticalDiscMenu, OpticalMenuAspect, OpticalMenuBackground, OpticalMenuButton,
    OpticalMenuButtonRef, OpticalMenuButtonState, OpticalMenuDependsOn, OpticalMenuEdge,
    OpticalMenuOrigin, OpticalMenuPage, OpticalMenuPicture, OpticalMenuPictureFile,
    OpticalMenuRect, OpticalMenuStatus, OpticalMenuTarget, OpticalMenuTargetKind,
    OpticalMenuTextRead, OpticalMenuTitleButtons, OpticalMenuWideFit,
};
pub use menu_pages::{OpticalMenuPagesFault, OpticalMenuPagesPartial, OpticalMenuPagesState};
pub use menu_painted::{OpticalMenuWordsPlace, OpticalPaintedWords};
pub use menu_targets::ResolvedMenuTarget;
pub use menu_text::OpticalMenuTextStatus;
pub use preflight::{
    OpticalPlannedWork, OpticalStartCheck, OpticalStartProfile, OpticalStartRefusal,
    OpticalStartWarning,
};
pub use preview_availability::{
    MAX_PREVIEW_AVAILABILITY_TITLES, OpticalPreviewAvailability, OpticalTitlePreviewAvailability,
};
pub use preview_tickets::{MAX_PREVIEW_TICKETS, OpticalPreviewTicket, PREVIEW_TICKET_LIFETIME};
pub use previews::{
    OpticalPreview, OpticalPreviewFile, OpticalPreviewRequest, OpticalPreviewStart,
    OpticalPreviewState, is_preview_job,
};
pub use progress::{
    OpticalImportOverall, OpticalImportProgress, OpticalImportTitleParts, OpticalImportTitleView,
    OpticalTitleProgress, OpticalTitleStage,
};
pub use read::{OpticalAnswersInput, OpticalReadChoice, OpticalStartOutcome};
pub use read_cause::{read_cause, with_navigation_fault};
pub use records::OpticalImportChangeFilter;
pub use refusal::OpticalReason;
pub use scryer_domain::{
    OpticalAnswerGiven, OpticalAnswers, OpticalAnswersGiven, OpticalCheckOutcome, OpticalCheckRan,
    OpticalCopyMode, OpticalDescrambleCounts, OpticalDiscPlace, OpticalEarlyPreviewFault,
    OpticalEarlyPreviewsState, OpticalEjectCode, OpticalExistingFiles, OpticalFileDoubt,
    OpticalHeldCopy, OpticalHeldFile, OpticalIoFaultKind, OpticalMenuFetch,
    OpticalNavigationFaultKind, OpticalPlace, OpticalReadCause, OpticalReadCauseKind,
    OpticalReadCheck, OpticalReadEvidence, OpticalReadReport, OpticalReaderKind,
    OpticalReaderPhase, OpticalReaderProgress, OpticalReaderTried, OpticalReread,
    OpticalSectorFault, OpticalTitleEvidence, OpticalTitleFault, OpticalTitleRead,
    OpticalTitleReason, OpticalTitleScan, OpticalTitleVerdict, OpticalUndecided,
    OpticalUnreadableFile, OpticalUploadReason,
};
pub(crate) use starts_waiting::StartsWaiting;
pub use suggestions::{
    OpticalEpisodeSuggestion, OpticalEpisodeSuggestionPage, OpticalEpisodeSuggestionSource,
    OpticalEpisodeSuggestionStatus,
};
pub use title_pieces::{OpticalTitleChapter, OpticalTitlePieces, OpticalTitleSplit};

/// The import records of read discs name this as their source system and
/// their download client type.
pub const OPTICAL_SOURCE_SYSTEM: &str = "optical";

/// What every navigation job's id starts with, followed by a UUID.
pub const NAVIGATION_JOB_PREFIX: &str = "optical-nav-";

/// How long a navigation pass may run, from the grant to its last upload.
/// The only bound on it: the link waits for the worker without one.
pub const NAVIGATION_DEADLINE: Duration = Duration::from_secs(600);

/// What a menu fetch has beside its worker's own bound: the check of the
/// drive before it and the upload of the pages after it.
const MENU_FETCH_MARGIN: Duration = Duration::from_secs(600);

/// How long a menu fetch may run, from the grant to its last upload: longer
/// than its worker takes at most, for the menu ([`MENU_BOUND`]) and then for
/// the early previews of the titles ([`PREVIEWS_BOUND`]), so the worker's own
/// bounds end it first and say why. 8,887 s + 900 s + 600 s = 10,387 s, or
/// 2 h 53 min. The only bound on it here; whatever else needs the drive ends
/// it sooner.
pub const MENU_FETCH_DEADLINE: Duration = Duration::from_secs(
    MENU_BOUND.as_secs() + PREVIEWS_BOUND.as_secs() + MENU_FETCH_MARGIN.as_secs(),
);

/// An optical import whose state changed, with what decides who may see
/// it: the library it imports into, or before that its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalImportChanged {
    pub id: String,
    pub library_id: Option<String>,
    pub created_by: String,
}

/// One lock per optical import, held briefly while its titles are queued,
/// a placement of one starts, or a cancel closes it, so a cancel never
/// interleaves with those. A placement itself runs outside the lock and is
/// counted here, so a cancel can wait for the placements it stopped to end.
/// An entry lasts while one holds or waits for it, or while it places.
#[derive(Default)]
pub(crate) struct ImportLocks {
    locks: std::sync::Mutex<
        std::collections::HashMap<String, std::sync::Weak<tokio::sync::Mutex<()>>>,
    >,
    placing: std::sync::Mutex<std::collections::HashMap<String, usize>>,
    placed: tokio::sync::Notify,
}

/// A placement of one of an optical import's titles, counted until it is
/// dropped.
pub(crate) struct OpticalPlacement<'a> {
    locks: &'a ImportLocks,
    id: String,
}

impl Drop for OpticalPlacement<'_> {
    fn drop(&mut self) {
        {
            let mut placing = self
                .locks
                .placing
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(count) = placing.get_mut(&self.id) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    placing.remove(&self.id);
                }
            }
        }
        self.locks.placed.notify_waiters();
    }
}

impl ImportLocks {
    /// Count a placement of one of `id`'s titles. Start one only under the
    /// import's lock, after reading that the import is open.
    pub(crate) fn begin_placement(&self, id: &str) -> OpticalPlacement<'_> {
        *self
            .placing
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .entry(id.to_owned())
            .or_default() += 1;
        OpticalPlacement {
            locks: self,
            id: id.to_owned(),
        }
    }

    /// Wait until no placement of `id`'s titles runs.
    pub(crate) async fn placements_ended(&self, id: &str) {
        loop {
            let notified = self.placed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            let placing = self
                .placing
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .contains_key(id);
            if !placing {
                return;
            }
            notified.await;
        }
    }

    /// Wait for the lock of the optical import `id`.
    pub(crate) async fn lock(&self, id: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let lock = {
            let mut locks = self
                .locks
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            match locks.get(id).and_then(std::sync::Weak::upgrade) {
                Some(lock) => lock,
                None => {
                    // Only imports someone holds or waits for keep an entry.
                    locks.retain(|_, lock| lock.strong_count() > 0);
                    let lock = std::sync::Arc::new(tokio::sync::Mutex::new(()));
                    locks.insert(id.to_owned(), std::sync::Arc::downgrade(&lock));
                    lock
                }
            }
        };
        lock.lock_owned().await
    }
}

/// A fresh navigation job id.
pub fn navigation_job_id() -> String {
    format!("{NAVIGATION_JOB_PREFIX}{}", uuid::Uuid::new_v4())
}

/// Whether `job_id` names a navigation job: [`NAVIGATION_JOB_PREFIX`] and a
/// UUID.
pub fn is_navigation_job(job_id: &str) -> bool {
    job_id
        .strip_prefix(NAVIGATION_JOB_PREFIX)
        .is_some_and(|rest| uuid::Uuid::try_parse(rest).is_ok())
}

#[cfg(feature = "runtime-media-analysis")]
pub use navigation::{NavigationProbe, probe_navigation_blocking};

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    #[tokio::test]
    async fn an_import_s_lock_holds_off_only_that_import() {
        let locks = super::ImportLocks::default();
        let held = locks.lock("optical-a").await;
        let other =
            tokio::time::timeout(std::time::Duration::from_secs(30), locks.lock("optical-b"))
                .await
                .expect("another import's lock is free");
        drop(other);
        let mut waiting = Box::pin(locks.lock("optical-a"));
        assert!(
            futures_util::FutureExt::now_or_never(&mut waiting).is_none(),
            "the same import waits"
        );
        drop(held);
        tokio::time::timeout(std::time::Duration::from_secs(30), waiting)
            .await
            .expect("taken once let go");
        assert_eq!(
            locks
                .locks
                .lock()
                .unwrap()
                .values()
                .filter(|lock| lock.strong_count() > 0)
                .count(),
            0,
            "no entry outlives its holders"
        );
    }

    #[test]
    fn navigation_job_ids_are_recognised_exactly() {
        assert!(super::is_navigation_job(&super::navigation_job_id()));
        assert!(!super::is_navigation_job("optical-nav-"));
        assert!(!super::is_navigation_job("optical-nav-../job"));
        assert!(!super::is_navigation_job(&uuid::Uuid::new_v4().to_string()));
    }
}
