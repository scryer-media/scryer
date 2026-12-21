//! Marking a history record failed through the Sonarr/Radarr compatibility
//! API: the release its grab recorded goes on the title's blocklist, and
//! nothing else changes. The download, its client job, its files, its
//! submission and import records stay as they are, and no search starts; a
//! client that wants a replacement asks for the search itself.

use scryer_domain::{LibraryPermission, User};

use super::{ArrCompatScope, refusal};
use crate::{AppError, AppResult, AppUseCase, NewBlocklistEntry};

/// The reason stored on a blocklist entry this API writes.
const BLOCKLIST_REASON: &str = "marked failed through the Sonarr/Radarr compatibility API";

/// A title as a history record names it, with what its scope is judged by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryTitleRef {
    pub title_id: String,
    pub library_id: String,
    pub facet: String,
}

/// The grab Scryer made for a history record's download, as stored on its
/// download submission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryGrab {
    pub title: ArrHistoryTitleRef,
    pub source_title: Option<String>,
    /// The indexer the release came from, when recorded.
    pub indexer_id: Option<String>,
    pub info_hash: Option<String>,
}

/// A grab, failed-download or import history record and the grab of its
/// download.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrHistoryGrabRecord {
    /// The title the record belongs to.
    pub title: ArrHistoryTitleRef,
    /// `None` when the download has no grab Scryer submitted to a client: the
    /// submission is gone, or the download was only observed.
    pub grab: Option<ArrHistoryGrab>,
}

impl ArrHistoryTitleRef {
    fn in_scope(&self, scope: &ArrCompatScope) -> bool {
        scope.library_ids.contains(&self.library_id)
            && scope
                .facets
                .iter()
                .any(|facet| facet.as_str() == self.facet)
    }
}

impl AppUseCase {
    /// Blocklists the release the grab behind history record `arr_id`
    /// recorded, for the grab's title, as a failed download does. An import
    /// record acts on the grab of the same download. `Ok(false)` when the id
    /// names no grab, failed-download or import record `scope` may read.
    ///
    /// The caller needs Resolve Imports and Manage Titles on the library, as
    /// marking a download failed does. A release already blocked for the
    /// title is left as it is and nothing is written.
    pub async fn arr_compat_mark_history_failed(
        &self,
        actor: &User,
        arr_id: i64,
        scope: &ArrCompatScope,
    ) -> AppResult<bool> {
        let Some((kind, scryer_id)) = self.arr_compat().history_record_id(arr_id).await? else {
            return Ok(false);
        };
        let Some(record) = self.arr_compat().history_grab(kind, &scryer_id).await? else {
            return Ok(false);
        };
        if !record.title.in_scope(scope)
            || record
                .grab
                .as_ref()
                .is_some_and(|grab| !grab.title.in_scope(scope))
        {
            return Ok(false);
        }
        let library_id = record
            .grab
            .as_ref()
            .map_or(&record.title.library_id, |grab| &grab.title.library_id);
        for permission in [
            LibraryPermission::ResolveImports,
            LibraryPermission::ManageTitles,
        ] {
            self.require_library_permission(actor, library_id, permission)
                .await?;
        }
        let Some((grab, release_name)) = record.grab.as_ref().and_then(|grab| {
            let name = grab.source_title.as_deref().map(str::trim)?;
            (!name.is_empty()).then(|| (grab, name.to_owned()))
        }) else {
            return Err(AppError::validation_refused(
                refusal::HISTORY_NO_GRAB,
                "Unable to mark download as failed, no grabbed history available",
            ));
        };
        let indexer_id = grab.indexer_id.clone().unwrap_or_default();
        let blocklist = &self.services.workflow.blocklist_repo;
        if blocklist
            .is_blocked(
                &grab.title.title_id,
                &indexer_id,
                &release_name,
                grab.info_hash.as_deref(),
            )
            .await?
        {
            return Ok(true);
        }
        blocklist
            .block(&NewBlocklistEntry {
                title_id: grab.title.title_id.clone(),
                release_name,
                indexer_id,
                info_hash: grab.info_hash.clone(),
                reason: Some(BLOCKLIST_REASON.to_owned()),
            })
            .await?;
        Ok(true)
    }
}
