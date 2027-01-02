//! What the operator picks in an open disc import, kept as it is picked: the
//! library title and quality profile, the disc's titles with the episodes
//! they hold, the titles taken out, and how titles are split. The dialog of
//! an open import is rebuilt from it.
//!
//! A suggestion fills in only what the operator left open. It never changes
//! a title the operator decided on, chose, left out or took out, and never
//! gives a title an episode the operator gave another one.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use chrono::Utc;
use scryer_domain::{
    LibraryPermission, MAX_OPTICAL_TITLE_EPISODES, OpticalDraft, OpticalDraftChange,
    OpticalDraftOrigin, OpticalDraftPieces, OpticalDraftTarget, OpticalDraftTitle,
    OpticalDraftTitleState, OpticalImport, OpticalImportState, OpticalReadPhase,
    OpticalSelectedTitle, User,
};
use tracing::warn;

use super::access::MAX_OPTICAL_DISC_TITLES_PAGE;
use super::title_episodes::check_episodes_of_title;
use super::{OpticalTitlePieces, refusal};
use crate::{AppError, AppResult, AppUseCase};

/// The most titles of a disc one import keeps a word on.
const MAX_DRAFT_TITLES: usize = 512;
/// The longest disc title or episode id taken.
const MAX_ID: usize = 128;

/// What one title of the disc becomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalDraftTitleEdit {
    pub disc_title_id: String,
    pub state: OpticalDraftTitleState,
    /// The episodes it holds, in order; only for a chosen title.
    pub episode_ids: Vec<String>,
    /// Whether the operator asked for it though the disc's list leaves it
    /// out; `None` keeps what is kept.
    pub asked_for: Option<bool>,
}

fn invalid(message: &str) -> AppError {
    AppError::validation_refused(refusal::OpticalReason::SelectionInvalid, message)
}

fn too_large(message: &str) -> AppError {
    AppError::validation_refused(refusal::OpticalReason::SelectionTooLarge, message)
}

fn locked(message: &str) -> AppError {
    AppError::validation_refused(refusal::OpticalReason::SelectionLocked, message)
}

fn ended() -> AppError {
    AppError::validation_refused(
        refusal::OpticalReason::ImportEnded,
        "The optical import has ended.",
    )
}

/// The shape of one edit: bounded, each title once, and episodes only on a
/// chosen title.
fn check_edits(origin: OpticalDraftOrigin, edits: &[OpticalDraftTitleEdit]) -> AppResult<()> {
    if edits.len() > MAX_DRAFT_TITLES {
        return Err(too_large("Too many titles are changed at once."));
    }
    let id_fits = |id: &str| !id.is_empty() && id.len() <= MAX_ID;
    let mut seen = HashSet::new();
    for edit in edits {
        if !id_fits(&edit.disc_title_id) || !seen.insert(edit.disc_title_id.as_str()) {
            return Err(invalid("Each title of the disc is changed once."));
        }
        if edit.episode_ids.len() > MAX_OPTICAL_TITLE_EPISODES {
            return Err(too_large("A title carries too many episodes."));
        }
        let mut episodes = HashSet::new();
        if !edit
            .episode_ids
            .iter()
            .all(|id| id_fits(id) && episodes.insert(id))
        {
            return Err(invalid("An episode is named twice for one title."));
        }
        if edit.state != OpticalDraftTitleState::Chosen && !edit.episode_ids.is_empty() {
            return Err(invalid("Only a chosen title holds episodes."));
        }
        let suggestible = match edit.state {
            OpticalDraftTitleState::Undecided | OpticalDraftTitleState::Chosen => true,
            OpticalDraftTitleState::Cleared | OpticalDraftTitleState::Removed => false,
        };
        if origin == OpticalDraftOrigin::Suggested && !suggestible {
            return Err(invalid(
                "Only the operator leaves a title out or takes it out.",
            ));
        }
    }
    Ok(())
}

/// Whether a suggestion may decide on `title`.
fn open_to_suggestions(title: &OpticalDraftTitle) -> bool {
    match title.state {
        OpticalDraftTitleState::Undecided => true,
        OpticalDraftTitleState::Chosen => title.origin == OpticalDraftOrigin::Suggested,
        OpticalDraftTitleState::Cleared | OpticalDraftTitleState::Removed => false,
    }
}

/// The titles of `kept` that `edits` change, each as it is afterwards, and
/// how many titles there are then.
fn edited(
    kept: &[OpticalDraftTitle],
    origin: OpticalDraftOrigin,
    edits: &[OpticalDraftTitleEdit],
) -> (Vec<OpticalDraftTitle>, usize) {
    let before: BTreeMap<&str, &OpticalDraftTitle> = kept
        .iter()
        .map(|title| (title.disc_title_id.as_str(), title))
        .collect();
    let mut titles: BTreeMap<&str, OpticalDraftTitle> = before
        .iter()
        .map(|(id, title)| (*id, (*title).clone()))
        .collect();
    match origin {
        OpticalDraftOrigin::Operator => {
            for edit in edits {
                let asked_for = edit.asked_for.unwrap_or_else(|| {
                    before
                        .get(edit.disc_title_id.as_str())
                        .is_some_and(|title| title.asked_for)
                });
                titles.insert(&edit.disc_title_id, applied(edit, origin, asked_for));
            }
            // An episode the operator gave to a title leaves the title a
            // suggestion gave it to.
            let given: HashSet<&str> = edits
                .iter()
                .flat_map(|edit| edit.episode_ids.iter().map(String::as_str))
                .collect();
            for title in titles.values_mut() {
                if title.origin == OpticalDraftOrigin::Suggested
                    && title
                        .episode_ids
                        .iter()
                        .any(|id| given.contains(id.as_str()))
                {
                    title.episode_ids.retain(|id| !given.contains(id.as_str()));
                    if title.episode_ids.is_empty() {
                        title.state = OpticalDraftTitleState::Undecided;
                    }
                }
            }
        }
        OpticalDraftOrigin::Suggested => {
            let taken: Vec<&OpticalDraftTitleEdit> = edits
                .iter()
                .filter(|edit| {
                    before
                        .get(edit.disc_title_id.as_str())
                        .is_none_or(|title| open_to_suggestions(title))
                })
                .collect();
            // The titles suggested anew let go of what they held first, so
            // two of them can trade episodes.
            for edit in &taken {
                if let Some(title) = titles.get_mut(edit.disc_title_id.as_str()) {
                    title.state = OpticalDraftTitleState::Undecided;
                    title.episode_ids.clear();
                }
            }
            let mut held: HashSet<String> = titles
                .values()
                .flat_map(|title| title.episode_ids.iter().cloned())
                .collect();
            for edit in taken {
                if edit.episode_ids.iter().any(|id| held.contains(id)) {
                    continue;
                }
                held.extend(edit.episode_ids.iter().cloned());
                let asked_for = before
                    .get(edit.disc_title_id.as_str())
                    .is_some_and(|title| title.asked_for);
                titles.insert(&edit.disc_title_id, applied(edit, origin, asked_for));
            }
        }
    }
    let count = titles.len();
    let changed = titles
        .into_values()
        .filter(|title| match before.get(title.disc_title_id.as_str()) {
            Some(before) => *before != title,
            // Nothing is kept of a title nothing was said of.
            None => title.state != OpticalDraftTitleState::Undecided || title.asked_for,
        })
        .collect();
    (changed, count)
}

fn applied(
    edit: &OpticalDraftTitleEdit,
    origin: OpticalDraftOrigin,
    asked_for: bool,
) -> OpticalDraftTitle {
    OpticalDraftTitle {
        disc_title_id: edit.disc_title_id.clone(),
        state: edit.state,
        origin,
        asked_for,
        episode_ids: edit.episode_ids.clone(),
    }
}

/// The titles of `kept` that change once `named` are the ones imported: a
/// title chosen with the same episodes keeps who chose it, any other of
/// `named` is the operator's, and a title chosen besides them is undecided.
fn matched_to(
    kept: &[OpticalDraftTitle],
    named: &[OpticalSelectedTitle],
) -> Vec<OpticalDraftTitle> {
    let before: BTreeMap<&str, &OpticalDraftTitle> = kept
        .iter()
        .map(|title| (title.disc_title_id.as_str(), title))
        .collect();
    let names: HashSet<&str> = named
        .iter()
        .map(|title| title.disc_title_id.as_str())
        .collect();
    let chosen = named.iter().filter_map(|title| {
        let kept = before.get(title.disc_title_id.as_str());
        let same = kept.is_some_and(|kept| {
            kept.state == OpticalDraftTitleState::Chosen && kept.episode_ids == title.episode_ids
        });
        (!same).then(|| OpticalDraftTitle {
            disc_title_id: title.disc_title_id.clone(),
            state: OpticalDraftTitleState::Chosen,
            origin: OpticalDraftOrigin::Operator,
            asked_for: kept.is_some_and(|kept| kept.asked_for),
            episode_ids: title.episode_ids.clone(),
        })
    });
    let left = kept
        .iter()
        .filter(|title| {
            title.state == OpticalDraftTitleState::Chosen
                && !names.contains(title.disc_title_id.as_str())
        })
        .map(undecided);
    chosen.chain(left).collect()
}

fn undecided(title: &OpticalDraftTitle) -> OpticalDraftTitle {
    OpticalDraftTitle {
        state: OpticalDraftTitleState::Undecided,
        origin: OpticalDraftOrigin::Operator,
        episode_ids: Vec::new(),
        ..title.clone()
    }
}

/// The titles of `named` that were not taken out of the import.
fn without_removed(
    draft: &OpticalDraft,
    mut named: Vec<OpticalSelectedTitle>,
) -> AppResult<Vec<OpticalSelectedTitle>> {
    if named.is_empty() {
        return Ok(named);
    }
    let removed: HashSet<&str> = draft
        .titles
        .iter()
        .filter(|title| title.state == OpticalDraftTitleState::Removed)
        .map(|title| title.disc_title_id.as_str())
        .collect();
    named.retain(|title| !removed.contains(title.disc_title_id.as_str()));
    if named.is_empty() {
        return Err(invalid("Every title named was taken out of the import."));
    }
    Ok(named)
}

/// The chosen titles of `draft`, as a start or a confirmation names them.
pub(super) fn chosen_titles(draft: &OpticalDraft) -> Vec<OpticalSelectedTitle> {
    draft
        .titles
        .iter()
        .filter(|title| title.state == OpticalDraftTitleState::Chosen)
        .map(|title| OpticalSelectedTitle {
            disc_title_id: title.disc_title_id.clone(),
            episode_ids: title.episode_ids.clone(),
        })
        .collect()
}

/// `pieces` as they are kept, in title order.
fn kept_pieces(pieces: Vec<OpticalTitlePieces>) -> AppResult<Vec<OpticalDraftPieces>> {
    let parts: usize = pieces
        .iter()
        .map(|title| title.first_chapters.len().max(1))
        .sum();
    if parts > MAX_OPTICAL_DISC_TITLES_PAGE {
        return Err(too_large(
            "The disc's titles are split into too many parts.",
        ));
    }
    let mut kept = BTreeMap::new();
    for title in pieces {
        let mut first_chapters = title.first_chapters;
        first_chapters.sort_unstable();
        let numbered = first_chapters.first().is_none_or(|first| *first > 0)
            && first_chapters.windows(2).all(|pair| pair[0] != pair[1]);
        if title.title_id.is_empty() || title.title_id.len() > MAX_ID || !numbered {
            return Err(invalid("A title's parts each start at a chapter of it."));
        }
        let split = OpticalDraftPieces {
            disc_title_id: title.title_id.clone(),
            first_chapters,
            last_chapter: title.last_chapter,
        };
        if kept.insert(title.title_id, split).is_some() {
            return Err(invalid("Each title of the disc is split once."));
        }
    }
    Ok(kept.into_values().collect())
}

/// Whether the library title and quality profile of `row` can be picked: not
/// once a start waits or its read is under way or done.
fn takes_target(row: &OpticalImport) -> bool {
    row.start_waiting.is_none()
        && match row.read_phase {
            OpticalReadPhase::None
            | OpticalReadPhase::Navigating
            | OpticalReadPhase::Failed
            | OpticalReadPhase::Paused => true,
            OpticalReadPhase::NavigationFailed
            | OpticalReadPhase::Queued
            | OpticalReadPhase::Reading
            | OpticalReadPhase::HeldForDisc
            | OpticalReadPhase::WaitingForWorker
            | OpticalReadPhase::Ready => false,
        }
}

impl AppUseCase {
    /// What was picked in each of the imports `ids`, which the caller was
    /// given already, by import id. One read for all of them. A library title
    /// is left out of its draft unless the caller may view its library or
    /// resolve imports in it, which is what picking the title takes.
    pub async fn optical_import_drafts(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<Vec<(String, OpticalDraft)>> {
        let drafts = self.services.workflow.imports.optical_drafts(ids).await?;
        if drafts.iter().all(|(_, draft)| draft.title_id.is_none()) {
            return Ok(drafts);
        }
        let libraries = self.library_permission_context(actor, None).await?;
        let seen: HashSet<String> = [LibraryPermission::View, LibraryPermission::ResolveImports]
            .into_iter()
            .flat_map(|permission| libraries.library_ids(permission))
            .collect();
        Ok(drafts
            .into_iter()
            .map(|(id, draft)| {
                let shown = draft
                    .title_library_id
                    .as_ref()
                    .is_some_and(|library| seen.contains(library));
                if shown {
                    (id, draft)
                } else {
                    (id, draft.without_library_title())
                }
            })
            .collect())
    }

    /// What was picked in the import `id`; nothing for one never picked in.
    pub(super) async fn optical_draft(&self, id: &str) -> AppResult<OpticalDraft> {
        Ok(self
            .services
            .workflow
            .imports
            .optical_drafts(&[id.to_owned()])
            .await?
            .pop()
            .map(|(_, draft)| draft)
            .unwrap_or_default())
    }

    /// The open import `id` as the caller may change it: seen by the caller,
    /// and importing into a library where it may resolve imports once it
    /// has one.
    async fn optical_import_to_edit(&self, actor: &User, id: &str) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        if row.state == OpticalImportState::Open {
            Ok(row)
        } else {
            Err(ended())
        }
    }

    /// Every episode `titles` hold is one of the library title `title_id`'s;
    /// with no library title picked they can hold none.
    async fn check_draft_episodes(
        &self,
        title_id: Option<&str>,
        titles: &[OpticalDraftTitle],
    ) -> AppResult<()> {
        let ids: Vec<String> = titles
            .iter()
            .flat_map(|title| title.episode_ids.iter().cloned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if ids.is_empty() {
            return Ok(());
        }
        let episodes = match title_id {
            Some(_) => {
                self.services
                    .catalog
                    .shows
                    .get_episodes_by_ids(&ids)
                    .await?
            }
            None => Vec::new(),
        };
        check_episodes_of_title(title_id.unwrap_or_default(), ids.iter(), &episodes).map(|_| ())
    }

    /// Write `change` and announce it, unless it changes nothing.
    async fn save_optical_draft(&self, id: &str, change: &OpticalDraftChange) -> AppResult<()> {
        if *change == OpticalDraftChange::default() {
            return Ok(());
        }
        if !self
            .services
            .workflow
            .imports
            .save_optical_draft(id, change, Utc::now())
            .await?
        {
            return Err(ended());
        }
        self.announce_optical_import(id).await;
        Ok(())
    }

    /// Pick the library title the open import `id` goes into, or none, and
    /// its quality profile, `None` for the title's own. Another title than
    /// before lets go of the titles chosen or left out and the answer about
    /// files the episodes have: they were for the earlier one. Refuses with
    /// `OPTICAL_SELECTION_LOCKED` once a start waits or the disc's read is
    /// under way or done, with `OPTICAL_PROFILE_NOT_FOUND` for a profile that
    /// does not exist, and with `OPTICAL_IMPORT_ENDED` once the import ended.
    pub async fn set_optical_import_target(
        &self,
        actor: &User,
        id: &str,
        title_id: Option<&str>,
        quality_profile_id: Option<&str>,
    ) -> AppResult<OpticalImport> {
        self.optical_import_to_edit(actor, id).await?;
        if let Some(title_id) = title_id {
            self.require_library_of(actor, title_id).await?;
        }
        if let Some(profile_id) = quality_profile_id {
            self.optical_transcode_profile(profile_id).await?;
        }
        let edit = self.runtime.imports.optical_import_locks.lock(id).await;
        let row = self.optical_import_to_edit(actor, id).await?;
        if !takes_target(&row) {
            return Err(locked(
                "The disc's read was started; its library title stays as it is.",
            ));
        }
        let draft = self.optical_draft(id).await?;
        let mut change = OpticalDraftChange::default();
        let another = draft.title_id.as_deref() != title_id;
        if another || draft.quality_profile_id.as_deref() != quality_profile_id {
            change.target = Some(OpticalDraftTarget {
                title_id: title_id.map(str::to_owned),
                quality_profile_id: quality_profile_id.map(str::to_owned),
            });
        }
        // The first title picked takes nothing back.
        if another && draft.title_id.is_some() {
            change.titles = draft
                .titles
                .iter()
                .filter(|title| match title.state {
                    OpticalDraftTitleState::Chosen | OpticalDraftTitleState::Cleared => true,
                    OpticalDraftTitleState::Undecided | OpticalDraftTitleState::Removed => false,
                })
                .map(undecided)
                .collect();
            change.forget_existing_files = row.answers.existing_files.is_some();
        }
        self.save_optical_draft(id, &change).await?;
        drop(edit);
        self.optical_import(actor, id).await
    }

    /// Change what was picked for titles of the open import `id`, all of
    /// `edits` at once, as `origin` decided. What the operator picks
    /// replaces what is there. What is suggested fills in only titles the
    /// operator has not decided on, with episodes no other title holds, and
    /// nothing once a start waits for its scan; what it does not fill in is
    /// left as it is. Taking a title out lets go of its episodes and leaves
    /// it out of every read; `Undecided` puts it back.
    ///
    /// Refuses with `OPTICAL_SELECTION_INVALID` or
    /// `OPTICAL_SELECTION_TOO_LARGE` for edits of the wrong shape, with
    /// `OPTICAL_EPISODE_NOT_IN_TITLE` for an episode that is not one of the
    /// library title's, with `OPTICAL_SELECTION_LOCKED` for taking out a
    /// title the import was confirmed with, and with `OPTICAL_IMPORT_ENDED`
    /// once it ended. Whether the titles are the disc's is checked by the
    /// start and the confirmation, which read the disc's navigation.
    pub async fn edit_optical_import_titles(
        &self,
        actor: &User,
        id: &str,
        origin: OpticalDraftOrigin,
        edits: &[OpticalDraftTitleEdit],
    ) -> AppResult<OpticalImport> {
        check_edits(origin, edits)?;
        self.optical_import_to_edit(actor, id).await?;
        let edit = self.runtime.imports.optical_import_locks.lock(id).await;
        let row = self.optical_import_to_edit(actor, id).await?;
        let suggested = origin == OpticalDraftOrigin::Suggested;
        if edits.is_empty() || (suggested && row.start_waiting.is_some()) {
            return Ok(row);
        }
        let draft = self.optical_draft(id).await?;
        let (titles, count) = edited(&draft.titles, origin, edits);
        if count > MAX_DRAFT_TITLES {
            return Err(too_large("The import keeps too many titles of the disc."));
        }
        // The library title an import was started for is the one it goes into.
        let library_title = row.title_id.as_deref().or(draft.title_id.as_deref());
        self.check_draft_episodes(library_title, &titles).await?;
        let removed: HashSet<&str> = titles
            .iter()
            .filter(|title| title.state == OpticalDraftTitleState::Removed)
            .map(|title| title.disc_title_id.as_str())
            .collect();
        if !removed.is_empty()
            && let Some(import_id) = row.import_id.as_deref()
        {
            let confirmed = self
                .services
                .workflow
                .imports
                .disc_import_titles(import_id)
                .await?;
            if confirmed
                .iter()
                .any(|title| removed.contains(title.disc_title_id.as_str()))
            {
                return Err(locked(
                    "The import was confirmed with that title; confirm it without the title first.",
                ));
            }
        }
        if titles.is_empty() {
            return Ok(row);
        }
        let change = OpticalDraftChange {
            titles,
            ..OpticalDraftChange::default()
        };
        self.save_optical_draft(id, &change).await?;
        drop(edit);
        self.optical_import(actor, id).await
    }

    /// Keep how the operator has the titles of the open import `id` split,
    /// `pieces` in place of every split kept. Refuses with
    /// `OPTICAL_SELECTION_INVALID` or `OPTICAL_SELECTION_TOO_LARGE` for
    /// splits of the wrong shape, and with `OPTICAL_IMPORT_ENDED` once it
    /// ended.
    pub async fn set_optical_import_pieces(
        &self,
        actor: &User,
        id: &str,
        pieces: Vec<OpticalTitlePieces>,
    ) -> AppResult<OpticalImport> {
        let pieces = kept_pieces(pieces)?;
        self.optical_import_to_edit(actor, id).await?;
        let edit = self.runtime.imports.optical_import_locks.lock(id).await;
        let row = self.optical_import_to_edit(actor, id).await?;
        if self.optical_draft(id).await?.pieces == pieces {
            return Ok(row);
        }
        let change = OpticalDraftChange {
            pieces: Some(pieces),
            ..OpticalDraftChange::default()
        };
        self.save_optical_draft(id, &change).await?;
        drop(edit);
        self.optical_import(actor, id).await
    }

    /// The titles a start or a confirmation of `row` for the library title
    /// `title_id` is of: those it names, without the ones taken out of the
    /// import, or when it names none and the import was never started, those
    /// picked in it for that title. Refuses with `OPTICAL_SELECTION_INVALID`
    /// when every title named was taken out.
    pub(super) async fn optical_titles_named(
        &self,
        row: &OpticalImport,
        title_id: &str,
        named: Vec<OpticalSelectedTitle>,
    ) -> AppResult<Vec<OpticalSelectedTitle>> {
        let draft = self.optical_draft(&row.id).await?;
        if !named.is_empty() {
            return without_removed(&draft, named);
        }
        let picked = row.import_id.is_none() && draft.title_id.as_deref() == Some(title_id);
        Ok(if picked {
            chosen_titles(&draft)
        } else {
            Vec::new()
        })
    }

    /// The change that makes `titles`, and `target` unless it stays, what is
    /// picked in the import `id`. Under the import's lock.
    pub(super) async fn optical_draft_as_started(
        &self,
        id: &str,
        target: Option<OpticalDraftTarget>,
        titles: &[OpticalSelectedTitle],
    ) -> AppResult<OpticalDraftChange> {
        let draft = self.optical_draft(id).await?;
        Ok(OpticalDraftChange {
            target: target.filter(|target| {
                draft.title_id != target.title_id
                    || draft.quality_profile_id != target.quality_profile_id
            }),
            titles: matched_to(&draft.titles, titles),
            ..OpticalDraftChange::default()
        })
    }

    /// Have what is picked in the import `id` say what it was started or
    /// confirmed with. The start or confirmation stands without it.
    pub(super) async fn settle_optical_draft(
        &self,
        id: &str,
        target: Option<OpticalDraftTarget>,
        titles: &[OpticalSelectedTitle],
    ) {
        let _edit = self.runtime.imports.optical_import_locks.lock(id).await;
        let settled = match self.optical_draft_as_started(id, target, titles).await {
            Ok(change) => self.save_optical_draft(id, &change).await,
            Err(error) => Err(error),
        };
        if let Err(error) = settled {
            warn!(optical_import_id = id, error = %error, "could not keep what an optical import was started with as its picks");
        }
    }
}

#[cfg(all(test, unit_test_group = "8"))]
#[path = "draft_tests.rs"]
mod tests;
