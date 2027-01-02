use super::*;
use crate::disk::{Disk, EntryKind, PathReading};
use crate::reason_codes::CarriedReason;
use crate::stored_paths::path_to_stored_string;
use crate::stored_paths::stored_path_to_path_buf;
// Media here means a standalone library file, as library scans catalog it: a
// DVD companion such as VIDEO_TS.IFO is never recorded on its own, so it must
// neither count as media nor block a movie's disc-folder delete.
use scryer_domain::{
    MediaFacet, RootFolderEntry, Title, is_image_file, is_standalone_video_file as is_video_file,
    is_subtitle_file,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

const DELETE_PREVIEW_SAMPLE_PATH_LIMIT: usize = 5;
const LARGE_DELETE_MEDIA_THRESHOLD: usize = 50;
pub(crate) const DELETE_TYPED_CONFIRMATION_VALUE: &str = "DELETE";
const DELETE_TYPED_CONFIRMATION_PROMPT: &str = "Type DELETE to confirm this large delete.";
const BULK_DELETE_PREVIEW_CONCURRENCY: usize = 4;
/// The recycle reason of a file a person deleted into the recycle bin.
const FILE_DELETED_RECYCLE_REASON: &str = "file_deleted";

/// What authorized a file deletion past the large-delete guard.
///
/// A human confirms a large delete by typing the confirmation value; a
/// lifecycle policy instead presents a typed authorization naming the arming
/// record. Neither path may weaken the fingerprint check, which both share.
pub(crate) enum DeleteConfirmationAuthority<'a> {
    Human { typed_confirmation: Option<&'a str> },
    Policy(&'a PolicyDeleteAuthorization),
}

/// Provenance of a lifecycle-policy deletion: the rule, candidate, and
/// matcher revision whose arming authorized it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyDeleteAuthorization {
    pub rule_set_id: String,
    pub candidate_id: String,
    pub revision_number: i64,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct PolicyMediaFileDeletePlan {
    pub fingerprint: String,
    paths: Vec<PolicyDeletePathProof>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct PolicyDeletePathProof {
    path: PathBuf,
    proof: String,
}

/// The proof of a regular file: the disk service's opaque record of it.
const POLICY_RECORD_PROOF: &str = "record:";
/// The proof of a link, which is removed as a link: the target it names.
const POLICY_LINK_PROOF: &str = "link:";

/// What a lifecycle deletion plan holds of one path when it is made: a
/// regular file's record from the disk service, or a link's target. File
/// numbers take no part. Probes: one read of the path, links not followed;
/// for a link, one read of the link.
async fn policy_path_proof(path: &Path, kind: DeletePathKind) -> AppResult<String> {
    let cannot = |said: &str| {
        AppError::Repository(format!(
            "cannot inspect deletion target {}: {said}",
            path.display()
        ))
    };
    match kind {
        DeletePathKind::Symlink => {
            let target = Disk::process()
                .read_link(path)
                .await
                .map_err(|error| cannot(&error.words().to_string()))?;
            Ok(format!("{POLICY_LINK_PROOF}{}", target.to_string_lossy()))
        }
        DeletePathKind::File => {
            let read = Disk::process()
                .fingerprint(path)
                .await
                .map_err(|reading| cannot(reading.describe_absence()))?;
            match Disk::process().record_of_read(&read) {
                Some(record) => Ok(format!("{POLICY_RECORD_PROOF}{record}")),
                None => Err(cannot("it is not a regular file")),
            }
        }
        DeletePathKind::Directory => Err(cannot("it is a directory")),
    }
}

/// Whether a plan's proof is of the form this build writes. A plan holding
/// another form, written by an earlier build, is prepared again before it is
/// run; see [`PolicyMediaFileDeletePlan::needs_preparing_again`].
fn policy_proof_is_current(proof: &str) -> bool {
    proof.starts_with(POLICY_RECORD_PROOF) || proof.starts_with(POLICY_LINK_PROOF)
}

/// Whether `path` still holds what the plan's `proof` recorded of it: a
/// file is held to its record by the disk service, and a link to the target
/// it named. A proof of another form holds nothing. Probes: one read of the
/// path, links not followed; for a link, one read of the link.
async fn policy_path_still_holds(path: &Path, kind: DeletePathKind, proof: &str) -> bool {
    match kind {
        DeletePathKind::File => {
            let Some(record) = proof.strip_prefix(POLICY_RECORD_PROOF) else {
                return false;
            };
            Disk::process().still_fits_record(path, record).await == crate::disk::Fit::Fits
        }
        DeletePathKind::Symlink => {
            let Some(recorded) = proof.strip_prefix(POLICY_LINK_PROOF) else {
                return false;
            };
            Disk::process()
                .read_link(path)
                .await
                .is_ok_and(|target| target.to_string_lossy() == recorded)
        }
        DeletePathKind::Directory => false,
    }
}

impl PolicyMediaFileDeletePlan {
    /// Whether this plan, prepared again for a file refused as changed,
    /// keeps to `earlier`'s targets: it holds the catalog file at
    /// `file_path` and no path `earlier` did not hold. No probe.
    pub(crate) fn keeps_to_targets_of(&self, earlier: &Self, file_path: &str) -> bool {
        let Ok(file) = normalize_absolute_path(&stored_path_to_path_buf(file_path)) else {
            return false;
        };
        self.paths.iter().any(|path| path.path == file)
            && self.paths.iter().all(|path| {
                earlier
                    .paths
                    .iter()
                    .any(|earlier| earlier.path == path.path)
            })
    }

    /// Whether any path's proof is of a form an earlier build wrote. Such a
    /// plan is prepared again from the file as it is, under the same catalog
    /// proof, rather than refused on every resume. No probe.
    pub(crate) fn needs_preparing_again(&self) -> bool {
        self.paths
            .iter()
            .any(|path| !policy_proof_is_current(&path.proof))
    }

    /// Whether every whole-file hash an earlier build recorded in this plan
    /// still describes its file, before the plan is prepared again: a file
    /// whose content moved since is not prepared again, and its run stays
    /// refused. Earlier forms that hold no content say nothing here; the
    /// catalog proof the run checks still holds the file. Probes, for each
    /// hashed path only: the hash service's, one stat when a hash it holds
    /// still fits and a whole read otherwise.
    pub(crate) async fn earlier_hashes_still_hold(&self) -> bool {
        for path in &self.paths {
            let Some(recorded) = path.proof.strip_prefix(EARLIER_CONTENT_PROOF) else {
                continue;
            };
            let side = crate::disk::CheckSide::new(&path.path);
            if Disk::process().check_against(side, Some(recorded)).await != crate::disk::Check::Same
            {
                return false;
            }
        }
        true
    }
}

/// The proof an earlier build wrote of a regular file: its whole-file BLAKE3.
const EARLIER_CONTENT_PROOF: &str = "content:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletePreview {
    pub fingerprint: String,
    pub total_file_count: i32,
    pub media_count: i32,
    pub subtitle_count: i32,
    pub image_count: i32,
    pub other_count: i32,
    pub directory_count: i32,
    pub requires_typed_confirmation: bool,
    pub typed_confirmation_prompt: Option<String>,
    pub target_label: String,
    pub sample_paths: Vec<String>,
    /// Set when what this delete removes shares a film file with another
    /// title: the delete then needs a [`crate::LinkedFilmChoice`].
    pub linked_film: Option<crate::LinkedFilmPreview>,
    /// Whether the recycle bin of the file's library root is turned on. Set
    /// only by [`AppUseCase::preview_delete_single_media_file`], whose
    /// fingerprint also covers it; `None` for every other preview.
    pub recycle_bin_enabled: Option<bool>,
    /// The media files themselves, apart from what is removed with them. Set
    /// for a delete of media files; `None` for every other preview.
    pub media_files: Option<MediaFilesDeletePreview>,
}

/// The media files a delete covers. A recycle moves these and nothing else;
/// the preview's own counts and paths are what a permanent delete removes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaFilesDeletePreview {
    /// Files on disk now, which a recycle moves into the recycle bin.
    pub recycled_count: i32,
    pub recycled_sample_paths: Vec<String>,
    /// Files the catalog lists that are not on disk.
    pub missing_count: i32,
}

impl MediaFilesDeletePreview {
    fn add(&mut self, other: &Self) {
        self.recycled_count += other.recycled_count;
        self.missing_count += other.missing_count;
        let room =
            DELETE_PREVIEW_SAMPLE_PATH_LIMIT.saturating_sub(self.recycled_sample_paths.len());
        self.recycled_sample_paths
            .extend(other.recycled_sample_paths.iter().take(room).cloned());
    }
}

/// What the single-file delete does with the file on disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MediaFileDisposal {
    /// Remove the file, its `.nfo` and its recorded subtitles for good.
    #[default]
    Permanent,
    /// Move the file into its library root's recycle bin. Its `.nfo` and
    /// recorded subtitles are left in place: a recycle entry holds one file.
    Recycle,
}

/// Appended to a single-file delete preview's fingerprint to record the
/// recycle bin state it was shown with.
const RECYCLE_BIN_ON_FINGERPRINT_SUFFIX: &str = "|recycle-bin:on";
const RECYCLE_BIN_OFF_FINGERPRINT_SUFFIX: &str = "|recycle-bin:off";

fn fingerprint_with_recycle_bin_state(fingerprint: &str, enabled: bool) -> String {
    let suffix = if enabled {
        RECYCLE_BIN_ON_FINGERPRINT_SUFFIX
    } else {
        RECYCLE_BIN_OFF_FINGERPRINT_SUFFIX
    };
    format!("{fingerprint}{suffix}")
}

/// The manifest fingerprint and the recycle bin state a single-file delete
/// preview was shown with. A fingerprint that records no bin state did not
/// come from that preview and is refused as stale.
pub(crate) fn split_recycle_bin_state(fingerprint: &str) -> AppResult<(&str, bool)> {
    if let Some(manifest) = fingerprint.strip_suffix(RECYCLE_BIN_ON_FINGERPRINT_SUFFIX) {
        return Ok((manifest, true));
    }
    if let Some(manifest) = fingerprint.strip_suffix(RECYCLE_BIN_OFF_FINGERPRINT_SUFFIX) {
        return Ok((manifest, false));
    }
    Err(AppError::validation_refused(
        crate::delete_refusal::DeleteRefusal::PreviewStale,
        "delete preview is stale; refresh the delete dialog and confirm again",
    ))
}

/// Refuse a disposal the recycle bin does not allow now: a bin turned on or
/// off since the preview showed `previewed`, or a recycle while it is off.
/// A recycle never becomes a permanent delete.
pub(crate) fn ensure_disposal_allowed(
    previewed: Option<bool>,
    enabled: bool,
    disposal: MediaFileDisposal,
) -> AppResult<()> {
    if previewed.is_some_and(|previewed| previewed != enabled) {
        return Err(AppError::validation_refused(
            crate::delete_refusal::DeleteRefusal::RecycleBinChanged,
            "the recycle bin was turned on or off after the preview; nothing was removed",
        ));
    }
    if disposal == MediaFileDisposal::Recycle && !enabled {
        return Err(AppError::validation_refused(
            crate::delete_refusal::DeleteRefusal::RecycleBinDisabled,
            "the recycle bin is turned off; nothing was removed",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteTitlePreviewResult {
    pub title_id: String,
    pub preview: Option<DeletePreview>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteTitlesPreview {
    pub preview: DeletePreview,
    pub items: Vec<DeleteTitlePreviewResult>,
    /// The requested titles that share a film file with a title outside the
    /// request. When any is listed, a delete with files needs one
    /// [`crate::LinkedFilmChoice`] for all of them.
    pub linked_film_title_ids: Vec<String>,
    /// The other titles whose film file a
    /// [`crate::LinkedFilmChoice::BothNames`] delete also removes; the other
    /// titles stay. Built only when asked for; empty otherwise.
    pub linked_film_others: Vec<LinkedFilmOtherTitlePreview>,
    /// Whether a [`crate::LinkedFilmChoice::BothNames`] delete needs the
    /// typed confirmation, counting the other titles' film files too. False
    /// when the other titles were not asked for.
    pub both_names_requires_typed_confirmation: bool,
}

/// One other title whose film file a both-names bulk delete also removes.
/// The title itself stays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedFilmOtherTitlePreview {
    /// Absent when the actor cannot manage the title.
    pub title_id: Option<String>,
    /// Absent when the actor cannot manage the title.
    pub title_name: Option<String>,
    /// Whether the actor can remove the title's film file. When any listed
    /// title is not visible, only [`crate::LinkedFilmChoice::ThisNameOnly`]
    /// is offered.
    pub visible: bool,
    /// Files removing its film file takes from disk. Absent when not
    /// visible, when it holds more than one film file, or when the preview
    /// failed.
    pub file_count: Option<i32>,
    /// Bytes its film file takes. Absent when not visible or when it holds
    /// more than one film file.
    pub size_bytes: Option<i64>,
    /// The film file preview fingerprint to send back for it. Absent when
    /// not visible, when it holds more than one film file, or when the
    /// preview failed.
    pub preview_fingerprint: Option<String>,
    /// The film file a both-names delete removes from this title, named
    /// with its fingerprint when confirming. Absent when not visible or when
    /// it holds more than one film file.
    pub file_id: Option<String>,
}

/// One media file targeted by a batch episode-file delete, with the requested
/// episodes it is linked to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteEpisodeFilePreviewResult {
    pub file_id: String,
    /// The first entry of `episode_ids`, kept for existing single-episode callers.
    pub episode_id: String,
    /// Every requested episode this file is linked to, sorted and distinct. A
    /// multi-episode file (S01E04-E05) is deleted once but covers each of them.
    pub episode_ids: Vec<String>,
    pub preview: Option<DeletePreview>,
    pub error: Option<String>,
}

/// Combined preview for deleting every media file linked to a set of episodes
/// of one title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteEpisodeFilesPreview {
    pub preview: DeletePreview,
    pub items: Vec<DeleteEpisodeFilePreviewResult>,
    pub file_count: i32,
}

/// The most media files one bulk delete accepts.
pub const MAX_BULK_DELETE_MEDIA_FILES: usize = 500;

/// One media file chosen for a bulk delete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteMediaFilePreviewResult {
    pub file_id: String,
    /// The title that holds the file; `None` when the file was not found.
    pub title_id: Option<String>,
    /// The library that title is in, wherever the title is named.
    pub library_id: Option<String>,
    /// The file's own preview; `None` when the file is excluded.
    pub preview: Option<DeletePreview>,
    /// Why the delete leaves this file alone; `None` when it is part of it.
    pub exclusion: Option<MediaFileDeletionExclusion>,
}

/// Combined preview for deleting an explicit choice of media files. Its
/// counts and paths cover the files that are part of the delete; its
/// fingerprint covers every chosen file, the excluded ones with their reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteMediaFilesPreview {
    pub preview: DeletePreview,
    pub items: Vec<DeleteMediaFilePreviewResult>,
}

/// The chosen files of a bulk delete, each its row or why it is excluded, in
/// file id order, and the titles that hold them.
pub(crate) struct ChosenMediaFiles {
    pub(crate) files: Vec<(
        String,
        Result<crate::TitleMediaFile, MediaFileDeletionExclusion>,
    )>,
    pub(crate) titles: HashMap<String, Title>,
}

/// One media file resolved from the requested episode ids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EpisodeFileDeleteTarget {
    pub(crate) file_id: String,
    /// Requested episodes linked to this file, sorted and distinct; never empty.
    pub(crate) episode_ids: Vec<String>,
}

#[derive(Clone, Debug)]
enum UserDeleteContext {
    Title(TitleDeleteContext),
    MediaFile(MediaFileDeleteContext),
    Subtitle(SubtitleDeleteContext),
}

#[derive(Clone, Debug)]
struct TitleDeleteContext {
    title_id: String,
    title_name: String,
    facet: MediaFacet,
    folder_path: Option<String>,
    root_folders: Vec<RootFolderEntry>,
    other_titles: Vec<TrackedTitleFolder>,
    recorded_paths: Vec<String>,
}

#[derive(Clone, Debug)]
struct TrackedTitleFolder {
    title_id: String,
    title_name: String,
    folder_path: String,
}

#[derive(Clone, Debug)]
struct MediaFileDeleteContext {
    title_id: String,
    file_id: String,
    file_path: String,
    subtitle_paths: Vec<String>,
    root_folders: Vec<RootFolderEntry>,
    facet: MediaFacet,
}

/// Who asked for a single media file's delete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MediaFileDeleteOrigin {
    /// A person previewed and confirmed this file, alone or as part of an
    /// episode selection.
    User,
    /// A person deleting this one file on its own: the single-file delete
    /// dialog or an API caller removing one file. The media path is judged by
    /// where its entry sits, so a library link in the title's folder that
    /// names a file elsewhere (a streaming mount) can be removed as a link.
    SingleFile,
    /// A lifecycle policy chose the file with nobody confirming it.
    Automatic,
}

/// A title and its library roots, read once for a batch of its files.
#[derive(Debug)]
struct MediaFileDeleteTitle {
    title: Title,
    root_folders: Vec<RootFolderEntry>,
}

/// Run a delete check that reads the filesystem on the blocking pool.
async fn run_blocking_delete_check<T: Send + 'static>(
    check: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    tokio::task::spawn_blocking(check)
        .await
        .map_err(|error| AppError::Repository(format!("delete preview task failed: {error}")))?
}

#[derive(Clone, Debug)]
struct SubtitleDeleteContext {
    title_id: String,
    subtitle_download_id: String,
    file_path: String,
    root_folders: Vec<RootFolderEntry>,
    facet: MediaFacet,
}

#[derive(Clone, Debug)]
enum ExternalSubtitleRemovalMode {
    DeleteOnly,
    DeleteAndBlocklist { reason: Option<String> },
}

#[derive(Clone, Debug)]
struct UserDeleteManifest {
    fingerprint: String,
    target_label: String,
    entries: Vec<DeleteManifestEntry>,
    media_count: usize,
    subtitle_count: usize,
    image_count: usize,
    other_count: usize,
    directory_count: usize,
    /// See [`DeletePreview::media_files`]. Shown only: nothing is removed
    /// from it and no fingerprint covers it.
    media_files: Option<MediaFilesDeletePreview>,
}

#[derive(Clone, Debug)]
struct DeleteManifestEntry {
    path: PathBuf,
    delete_kind: DeletePathKind,
    preview_category: Option<DeletePreviewCategory>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeletePathKind {
    File,
    Directory,
    Symlink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeletePreviewCategory {
    Media,
    Subtitle,
    Image,
    Other,
}

impl DeletePathKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Directory => "directory",
            Self::Symlink => "symlink",
        }
    }
}

impl DeletePreviewCategory {
    fn as_str(self) -> &'static str {
        match self {
            Self::Media => "media",
            Self::Subtitle => "subtitle",
            Self::Image => "image",
            Self::Other => "other",
        }
    }
}

impl UserDeleteManifest {
    fn to_preview(&self) -> DeletePreview {
        DeletePreview {
            fingerprint: self.fingerprint.clone(),
            total_file_count: (self.media_count
                + self.subtitle_count
                + self.image_count
                + self.other_count) as i32,
            media_count: self.media_count as i32,
            subtitle_count: self.subtitle_count as i32,
            image_count: self.image_count as i32,
            other_count: self.other_count as i32,
            directory_count: self.directory_count as i32,
            requires_typed_confirmation: self.media_count > LARGE_DELETE_MEDIA_THRESHOLD,
            typed_confirmation_prompt: (self.media_count > LARGE_DELETE_MEDIA_THRESHOLD)
                .then(|| DELETE_TYPED_CONFIRMATION_PROMPT.to_string()),
            target_label: self.target_label.clone(),
            sample_paths: self
                .entries
                .iter()
                .take(DELETE_PREVIEW_SAMPLE_PATH_LIMIT)
                .map(|entry| entry.path.display().to_string())
                .collect(),
            linked_film: None,
            recycle_bin_enabled: None,
            media_files: self.media_files.clone(),
        }
    }
}

impl AppUseCase {
    pub async fn preview_delete_title_files(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<DeletePreview> {
        self.preview_delete_title_files_with(actor, title_id, true)
            .await
    }

    /// [`Self::preview_delete_title_files`], building the other titles' own
    /// delete previews for a shared film file only when `other_previews`.
    pub async fn preview_delete_title_files_with(
        &self,
        actor: &User,
        title_id: &str,
        other_previews: bool,
    ) -> AppResult<DeletePreview> {
        let mut preview = self
            .preview_delete_title_files_unpaired(actor, title_id)
            .await?;
        preview.linked_film = self
            .linked_film_title_preview(actor, title_id, &preview, other_previews)
            .await?;
        Ok(preview)
    }

    /// [`Self::preview_delete_title_files`] without the paired-film part.
    pub async fn preview_delete_title_files_unpaired(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<DeletePreview> {
        let context = self
            .resolve_title_delete_context(title_id, MissingTitleFolder::Derive)
            .await?;
        self.require_delete_context_permission(actor, &context)
            .await?;
        let manifest = self.build_delete_manifest(context.clone()).await?;
        Ok(manifest.to_preview())
    }

    pub async fn preview_delete_titles_files(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<DeleteTitlesPreview> {
        self.preview_delete_titles_files_with(actor, title_ids, false)
            .await
    }

    /// [`Self::preview_delete_titles_files`], with the other titles whose
    /// film file a both-names delete also removes when
    /// `linked_film_others_requested`: the other titles stay, and each one's
    /// film file for the pair gets its own file delete preview. The actor's
    /// grants are read once.
    pub async fn preview_delete_titles_files_with(
        &self,
        actor: &User,
        requested_title_ids: &[String],
        linked_film_others_requested: bool,
    ) -> AppResult<DeleteTitlesPreview> {
        let (linked_film_title_ids, other_sides) =
            self.linked_film_sides_outside(requested_title_ids).await?;
        let title_ids = requested_title_ids;
        let mut items = Vec::with_capacity(title_ids.len());
        let title_infos = self
            .services
            .catalog
            .titles
            .list_delete_preview_info()
            .await?;
        let titles_by_id = title_infos
            .into_iter()
            .map(|title| (title.title_id.clone(), title))
            .collect::<HashMap<_, _>>();
        // Roots are resolved per library, not per facet: a title in a
        // non-default library lives under that library's roots, and checking
        // it against the facet default's roots refuses every such delete.
        let requested_libraries = title_ids
            .iter()
            .filter_map(|title_id| {
                let title = titles_by_id.get(title_id)?;
                Some((title.library_id.clone(), title.facet.clone().ok()?))
            })
            .collect::<HashSet<_>>();
        let mut root_folders_by_library = HashMap::new();
        for (library_id, facet) in requested_libraries {
            let root_folders = self
                .root_folders_for_library(&library_id, &facet)
                .await
                .map_err(|error| error.to_string());
            root_folders_by_library.insert(library_id, root_folders);
        }
        let tracked_title_folders = titles_by_id
            .values()
            .cloned()
            .filter_map(tracked_title_folder_from_preview_info)
            .collect::<Vec<_>>();

        let titles_by_id = Arc::new(titles_by_id);
        let root_folders_by_library = Arc::new(root_folders_by_library);
        let tracked_title_folders = Arc::new(tracked_title_folders);

        for chunk in title_ids.chunks(BULK_DELETE_PREVIEW_CONCURRENCY) {
            let mut tasks = Vec::with_capacity(chunk.len());
            for title_id in chunk {
                let app = self.clone();
                let actor = actor.clone();
                let title_id = title_id.clone();
                let titles_by_id = Arc::clone(&titles_by_id);
                let root_folders_by_library = Arc::clone(&root_folders_by_library);
                let tracked_title_folders = Arc::clone(&tracked_title_folders);
                tasks.push(tokio::spawn(async move {
                    let result = app
                        .preview_delete_title_files_with_shared_context(
                            &actor,
                            &title_id,
                            &titles_by_id,
                            &root_folders_by_library,
                            &tracked_title_folders,
                        )
                        .await;
                    DeleteTitlePreviewResult {
                        title_id,
                        preview: result.as_ref().ok().cloned(),
                        error: result.err().map(|error| error.to_string()),
                    }
                }));
            }

            for task in tasks {
                let item = task.await.map_err(|error| {
                    AppError::Repository(format!("delete preview task failed: {error}"))
                })?;
                items.push(item);
            }
        }

        let preview = aggregate_delete_title_previews(&items);
        // Removing both names removes each other title's film file for the
        // pair; the other titles stay.
        let mut linked_film_others = Vec::new();
        let mut other_file_previews = Vec::new();
        if linked_film_others_requested && !other_sides.is_empty() {
            let mut other_ids = other_sides
                .iter()
                .map(|(title_id, _)| title_id.clone())
                .collect::<Vec<_>>();
            other_ids.dedup();
            let titles = self
                .services
                .catalog
                .titles
                .get_by_ids(&other_ids)
                .await?
                .into_iter()
                .map(|title| (title.id.clone(), title))
                .collect::<HashMap<_, _>>();
            let authorization = self.authorization_for_actor(actor).await?;
            // The grants just read answer every file preview below.
            let mut checked_actor = actor.clone();
            checked_actor.authorization = authorization.clone();
            let mut roots = HashMap::new();
            for (title_id, series_movie_link_id) in &other_sides {
                // A title already gone has nothing left to remove.
                let Some(title) = titles.get(title_id) else {
                    continue;
                };
                if !crate::authorization::effective_library_permission(
                    &authorization,
                    &title.library_id,
                    scryer_domain::LibraryPermission::ManageTitles,
                ) {
                    linked_film_others.push(LinkedFilmOtherTitlePreview {
                        title_id: None,
                        title_name: None,
                        visible: false,
                        file_count: None,
                        size_bytes: None,
                        preview_fingerprint: None,
                        file_id: None,
                    });
                    continue;
                }
                let files = crate::import_workflow::film_link::other_side_film_files(
                    self,
                    title_id,
                    series_movie_link_id.as_deref(),
                )
                .await?;
                let file_id = match files.as_slice() {
                    [file] => Some(file.id.clone()),
                    _ => None,
                };
                let (file_count, size_bytes, preview_fingerprint) = match files.as_slice() {
                    // No film file on that side: nothing of it goes.
                    [] => continue,
                    [file] => {
                        let file_preview = self
                            .preview_delete_other_film_file(
                                &checked_actor,
                                &file.id,
                                title,
                                &mut roots,
                            )
                            .await
                            .ok();
                        if let Some(file_preview) = &file_preview {
                            other_file_previews.push(DeleteTitlePreviewResult {
                                title_id: title_id.clone(),
                                preview: Some(file_preview.clone()),
                                error: None,
                            });
                        }
                        (
                            file_preview
                                .as_ref()
                                .map(|preview| preview.total_file_count),
                            Some(file.size_bytes),
                            file_preview.map(|preview| preview.fingerprint),
                        )
                    }
                    // More than one film file: both names cannot be removed.
                    _ => (None, None, None),
                };
                linked_film_others.push(LinkedFilmOtherTitlePreview {
                    title_id: Some(title.id.clone()),
                    title_name: Some(title.name.clone()),
                    visible: true,
                    file_count,
                    size_bytes,
                    preview_fingerprint,
                    file_id,
                });
            }
        }
        let both_names_requires_typed_confirmation = !other_file_previews.is_empty()
            && aggregate_delete_title_previews(
                &items
                    .iter()
                    .chain(other_file_previews.iter())
                    .cloned()
                    .collect::<Vec<_>>(),
            )
            .requires_typed_confirmation;
        Ok(DeleteTitlesPreview {
            preview,
            items,
            linked_film_title_ids,
            linked_film_others,
            both_names_requires_typed_confirmation,
        })
    }

    async fn preview_delete_title_files_with_shared_context(
        &self,
        actor: &User,
        title_id: &str,
        titles_by_id: &HashMap<String, TitleDeletePreviewInfo>,
        root_folders_by_library: &HashMap<String, Result<Vec<RootFolderEntry>, String>>,
        tracked_title_folders: &[TrackedTitleFolder],
    ) -> AppResult<DeletePreview> {
        // A title whose facet cannot be read is not found either: it is only
        // listed so that its folder is protected.
        let (title, facet) = titles_by_id
            .get(title_id)
            .and_then(|title| Some((title.clone(), title.facet.clone().ok()?)))
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let root_folders = match root_folders_by_library.get(&title.library_id) {
            Some(Ok(root_folders)) => root_folders.clone(),
            Some(Err(error)) => {
                return Err(AppError::Repository(format!(
                    "failed to load library {} root folders for delete preview: {error}",
                    title.library_id
                )));
            }
            None => {
                return Err(AppError::Repository(format!(
                    "missing library {} root folders for delete preview",
                    title.library_id
                )));
            }
        };
        let other_titles = tracked_title_folders
            .iter()
            .filter(|candidate| candidate.title_id.as_str() != title.title_id.as_str())
            .cloned()
            .collect();
        let recorded_paths: Vec<String> = self
            .services
            .library
            .media_files
            .list_media_files_for_title(&title.title_id)
            .await?
            .into_iter()
            .map(|file| file.file_path)
            .collect();
        let folder_path = match normalize_optional_path_string(title.folder_path) {
            Some(folder) => Some(folder),
            None => {
                let mut catalog_title = self
                    .services
                    .catalog
                    .titles
                    .get_by_id(&title.title_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::CatalogReason::TitleNotFound,
                            format!("title {}", title.title_id),
                        )
                    })?;
                self.title_delete_folder(
                    &mut catalog_title,
                    &recorded_paths,
                    MissingTitleFolder::Derive,
                )
                .await?
            }
        };

        let manifest = self
            .build_delete_manifest(UserDeleteContext::Title(TitleDeleteContext {
                title_id: title.title_id,
                title_name: title.title_name,
                facet,
                folder_path,
                root_folders,
                other_titles,
                recorded_paths,
            }))
            .await?;
        Ok(manifest.to_preview())
    }

    pub async fn preview_delete_media_file(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<DeletePreview> {
        self.preview_delete_media_file_with(actor, file_id, true)
            .await
    }

    /// [`Self::preview_delete_media_file`], building the other file's own
    /// delete preview for a shared film file only when `other_previews`.
    pub async fn preview_delete_media_file_with(
        &self,
        actor: &User,
        file_id: &str,
        other_previews: bool,
    ) -> AppResult<DeletePreview> {
        let mut preview = self
            .preview_delete_media_file_unpaired(actor, file_id)
            .await?;
        preview.linked_film = self
            .linked_film_file_preview(actor, file_id, other_previews)
            .await?;
        Ok(preview)
    }

    /// [`Self::preview_delete_media_file`] without the paired-film part.
    pub async fn preview_delete_media_file_unpaired(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<DeletePreview> {
        self.media_file_preview_with_context(actor, file_id, MediaFileDeleteOrigin::User)
            .await
            .map(|(preview, _)| preview)
    }

    /// The preview of removing one reported media file, judged like the
    /// single-file delete: a library link in the title's folder is removed as
    /// the link, wherever the file it names is.
    pub(crate) async fn preview_delete_reported_media_file(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<DeletePreview> {
        let (mut preview, _) = self
            .media_file_preview_with_context(actor, file_id, MediaFileDeleteOrigin::SingleFile)
            .await?;
        preview.linked_film = self.linked_film_file_preview(actor, file_id, true).await?;
        Ok(preview)
    }

    /// Check a confirmation of [`Self::preview_delete_reported_media_file`]
    /// without removing anything.
    pub(crate) async fn validate_delete_reported_media_file(
        &self,
        file_id: &str,
        preview_fingerprint: &str,
    ) -> AppResult<()> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::SingleFile, None)
            .await?;
        self.validate_delete_context(
            context,
            preview_fingerprint,
            DeleteConfirmationAuthority::Human {
                typed_confirmation: None,
            },
        )
        .await
        .map(|_| ())
    }

    /// The preview the single-file delete dialog confirms with a
    /// [`MediaFileDisposal`]: [`Self::preview_delete_media_file_unpaired`],
    /// with the paired-film part when `linked_film_other_previews` is set
    /// (building the other file's own preview when it is `Some(true)`), and
    /// whether the recycle bin of the file's root is turned on. The
    /// fingerprint covers that bin state, so a confirmation made before the
    /// bin was turned on or off is refused.
    pub async fn preview_delete_single_media_file(
        &self,
        actor: &User,
        file_id: &str,
        linked_film_other_previews: Option<bool>,
    ) -> AppResult<DeletePreview> {
        let (mut preview, context) = self
            .media_file_preview_with_context(actor, file_id, MediaFileDeleteOrigin::SingleFile)
            .await?;
        if let Some(other_previews) = linked_film_other_previews {
            preview.linked_film = self
                .linked_film_file_preview(actor, file_id, other_previews)
                .await?;
        }
        let enabled = self.media_file_recycle_bin(&context).await?.0.enabled;
        preview.fingerprint = fingerprint_with_recycle_bin_state(&preview.fingerprint, enabled);
        preview.recycle_bin_enabled = Some(enabled);
        Ok(preview)
    }

    async fn media_file_preview_with_context(
        &self,
        actor: &User,
        file_id: &str,
        origin: MediaFileDeleteOrigin,
    ) -> AppResult<(DeletePreview, MediaFileDeleteContext)> {
        let context = self
            .resolve_media_file_delete_context(file_id, origin, None)
            .await?;
        self.require_delete_context_permission(actor, &context)
            .await?;
        let manifest = self.build_delete_manifest(context.clone()).await?;
        let UserDeleteContext::MediaFile(context) = context else {
            unreachable!("media file resolver returned another context");
        };
        Ok((manifest.to_preview(), context))
    }

    /// The recycle bin of the library root that holds a media file, and that
    /// root. Reads settings only; nothing on disk.
    async fn media_file_recycle_bin(
        &self,
        context: &MediaFileDeleteContext,
    ) -> AppResult<(crate::recycle_bin::RecycleBinConfig, PathBuf)> {
        self.recycle_bin_for_root_folders(
            &context.file_path,
            context.root_folders.clone(),
            context.facet.clone(),
        )
        .await
    }

    async fn recycle_bin_for_root_folders(
        &self,
        file_path: &str,
        root_folders: Vec<RootFolderEntry>,
        facet: MediaFacet,
    ) -> AppResult<(crate::recycle_bin::RecycleBinConfig, PathBuf)> {
        let path = normalize_absolute_path(&stored_path_to_path_buf(file_path))?;
        let roots = normalize_root_folders(root_folders, facet)?;
        let root = crate::fs_safety::containing_root_for_path(&path, &roots)?;
        let config = self
            .recycle_bin_config_for_media_root_path(Some(&root))
            .await;
        Ok((config, root))
    }

    /// Whether `file`'s library root has its recycle bin turned on, for a
    /// paired film file whose own preview did not record the bin state.
    pub(crate) async fn media_file_recycle_bin_enabled(
        &self,
        file: &crate::TitleMediaFile,
    ) -> AppResult<bool> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", file.title_id),
                )
            })?;
        let root_folders = self
            .root_folders_for_library(&title.library_id, &title.facet)
            .await?;
        let (config, _) = self
            .recycle_bin_for_root_folders(&file.file_path, root_folders, title.facet)
            .await?;
        Ok(config.enabled)
    }

    /// [`Self::preview_delete_media_file_unpaired`] for the film file of
    /// `title`, the other title of a linked film, whose title the caller has
    /// just read. The file, its ownership and its subtitles are read and
    /// checked as there, and the actor must manage the file's title as there.
    /// The title is not read again, and `roots` holds the library roots for
    /// every film file of one request; a library whose roots cannot be read
    /// is left to the file's own read, which reports the error. An `actor`
    /// with its grants loaded is not read again either.
    pub(crate) async fn preview_delete_other_film_file(
        &self,
        actor: &User,
        file_id: &str,
        title: &Title,
        roots: &mut HashMap<(String, MediaFacet), Option<Vec<RootFolderEntry>>>,
    ) -> AppResult<DeletePreview> {
        let key = (title.library_id.clone(), title.facet.clone());
        if !roots.contains_key(&key) {
            let read = self
                .root_folders_for_library(&title.library_id, &title.facet)
                .await
                .ok();
            roots.insert(key.clone(), read);
        }
        let shared_title =
            roots
                .get(&key)
                .cloned()
                .flatten()
                .map(|root_folders| MediaFileDeleteTitle {
                    title: title.clone(),
                    root_folders,
                });
        let context = self
            .resolve_media_file_delete_context(
                file_id,
                MediaFileDeleteOrigin::User,
                shared_title.as_ref(),
            )
            .await?;
        match &context {
            UserDeleteContext::MediaFile(file) if file.title_id == title.id => {
                self.require_library_permission(
                    actor,
                    &title.library_id,
                    scryer_domain::LibraryPermission::ManageTitles,
                )
                .await?;
            }
            _ => {
                self.require_delete_context_permission(actor, &context)
                    .await?
            }
        }
        let manifest = self.build_delete_manifest(context).await?;
        Ok(manifest.to_preview())
    }

    /// Preview deleting every media file linked to the supplied episodes of one
    /// title. The `ManageTitles` permission is checked once against the title's
    /// library. Episodes without a linked file simply contribute nothing, so a
    /// selection that matches no files yields an empty preview rather than an
    /// error.
    pub async fn preview_delete_episode_files(
        &self,
        actor: &User,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<DeleteEpisodeFilesPreview> {
        let targets = self
            .resolve_episode_file_delete_targets(actor, title_id, episode_ids)
            .await?;
        // Every target is a file of `title_id`, so its title and library
        // roots are read once for the request rather than once per file.
        let shared_title = if targets.is_empty() {
            None
        } else {
            self.load_media_file_delete_title(title_id).await
        };
        let items = self
            .preview_each(targets, move |app, target| {
                let shared_title = shared_title.clone();
                async move {
                    let result = app
                        .build_media_file_delete_preview(&target.file_id, shared_title.as_deref())
                        .await;
                    DeleteEpisodeFilePreviewResult {
                        file_id: target.file_id,
                        episode_id: target.episode_ids.first().cloned().unwrap_or_default(),
                        episode_ids: target.episode_ids,
                        preview: result.as_ref().ok().cloned(),
                        error: result.err().map(|error| error.to_string()),
                    }
                }
            })
            .await?;

        let file_count = items.len() as i32;
        let preview = aggregate_delete_episode_file_previews(&items);
        Ok(DeleteEpisodeFilesPreview {
            preview,
            items,
            file_count,
        })
    }

    /// Build one preview per target, a few at a time, in the order given.
    async fn preview_each<T, R, Build, Built>(
        &self,
        targets: Vec<T>,
        build: Build,
    ) -> AppResult<Vec<R>>
    where
        R: Send + 'static,
        Build: Fn(AppUseCase, T) -> Built,
        Built: std::future::Future<Output = R> + Send + 'static,
    {
        let mut previews = Vec::with_capacity(targets.len());
        let mut targets = targets.into_iter();
        loop {
            let tasks = targets
                .by_ref()
                .take(BULK_DELETE_PREVIEW_CONCURRENCY)
                .map(|target| tokio::spawn(build(self.clone(), target)))
                .collect::<Vec<_>>();
            if tasks.is_empty() {
                return Ok(previews);
            }
            for task in tasks {
                previews.push(task.await.map_err(|error| {
                    AppError::Repository(format!("delete preview task failed: {error}"))
                })?);
            }
        }
    }

    /// Preview deleting an explicit choice of media files, which may belong to
    /// several titles of one facet.
    ///
    /// Each file is previewed as the single-file delete previews it. A file
    /// that delete would refuse is excluded and named with the reason; so is
    /// a film file another title also names, which only the single-file
    /// delete can ask about. Refused as a whole when the caller may manage
    /// none of the files.
    pub async fn preview_delete_media_files(
        &self,
        actor: &User,
        file_ids: &[String],
    ) -> AppResult<DeleteMediaFilesPreview> {
        let chosen = self.resolve_chosen_media_files(actor, file_ids).await?;
        let mut roots = HashMap::<String, Option<Vec<RootFolderEntry>>>::new();
        let mut shared_titles = HashMap::<String, Arc<MediaFileDeleteTitle>>::new();
        for (_, file) in &chosen.files {
            let Ok(file) = file else { continue };
            let Some(title) = chosen.titles.get(&file.title_id) else {
                continue;
            };
            if shared_titles.contains_key(&title.id) {
                continue;
            }
            if !roots.contains_key(&title.library_id) {
                let read = self
                    .root_folders_for_library(&title.library_id, &title.facet)
                    .await
                    .ok();
                roots.insert(title.library_id.clone(), read);
            }
            // Roots that could not be read are left to each file's own read,
            // which reports what goes wrong.
            if let Some(root_folders) = roots.get(&title.library_id).cloned().flatten() {
                shared_titles.insert(
                    title.id.clone(),
                    Arc::new(MediaFileDeleteTitle {
                        title: title.clone(),
                        root_folders,
                    }),
                );
            }
        }
        let targets = chosen
            .files
            .into_iter()
            .map(|(file_id, file)| {
                let shared_title = file
                    .as_ref()
                    .ok()
                    .and_then(|file| shared_titles.get(&file.title_id).cloned());
                (file_id, file, shared_title)
            })
            .collect::<Vec<_>>();
        let previewed = self
            .preview_each(targets, |app, (file_id, file, shared_title)| async move {
                let (title_id, built) = match file {
                    Err(reason) => (None, Err(reason)),
                    Ok(file) => (
                        Some(file.title_id.clone()),
                        crate::library::media_file_exclusion::or_excluded(
                            &file_id,
                            app.build_chosen_media_file_preview(file, shared_title.as_deref())
                                .await,
                        ),
                    ),
                };
                (file_id, title_id, built)
            })
            .await?;

        // The bin is one setting per library root, read once for each.
        let mut bins = HashMap::<PathBuf, bool>::new();
        let mut items = Vec::with_capacity(previewed.len());
        for (file_id, title_id, built) in previewed {
            let (preview, exclusion) = match built {
                Err(reason) => (None, Some(reason)),
                Ok((mut preview, root)) => {
                    let enabled = match bins.get(&root) {
                        Some(enabled) => *enabled,
                        None => {
                            let enabled = self
                                .recycle_bin_config_for_media_root_path(Some(&root))
                                .await
                                .enabled;
                            bins.insert(root, enabled);
                            enabled
                        }
                    };
                    preview.fingerprint =
                        fingerprint_with_recycle_bin_state(&preview.fingerprint, enabled);
                    preview.recycle_bin_enabled = Some(enabled);
                    (Some(preview), None)
                }
            };
            let library_id = title_id
                .as_ref()
                .and_then(|title_id| chosen.titles.get(title_id))
                .map(|title| title.library_id.clone());
            items.push(DeleteMediaFilePreviewResult {
                file_id,
                title_id,
                library_id,
                preview,
                exclusion,
            });
        }
        Ok(DeleteMediaFilesPreview {
            preview: aggregate_delete_media_file_previews(&items),
            items,
        })
    }

    /// The rows of the chosen files, each checked for what a bulk delete may
    /// not take: a file the caller cannot see or manage, and a film file
    /// another title also names. Permissions, titles and film pairs are read
    /// once for the whole choice. Nothing on disk is read.
    pub(crate) async fn resolve_chosen_media_files(
        &self,
        actor: &User,
        file_ids: &[String],
    ) -> AppResult<ChosenMediaFiles> {
        let file_ids = file_ids
            .iter()
            .map(|file_id| file_id.trim())
            .filter(|file_id| !file_id.is_empty())
            .map(str::to_string)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if file_ids.is_empty() {
            return Err(MediaFileRequestRefusal::NoFileChosen.into_error());
        }
        if file_ids.len() > MAX_BULK_DELETE_MEDIA_FILES {
            return Err(MediaFileRequestRefusal::TooManyFilesChosen.into_error());
        }
        let mut rows = self
            .services
            .library
            .media_files
            .list_media_files_by_ids(&file_ids)
            .await?
            .into_iter()
            .map(|file| (file.id.clone(), file))
            .collect::<HashMap<_, _>>();
        let title_ids = rows
            .values()
            .map(|file| file.title_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let titles = if title_ids.is_empty() {
            HashMap::new()
        } else {
            self.services
                .catalog
                .titles
                .get_by_ids(&title_ids)
                .await?
                .into_iter()
                .map(|title| (title.id.clone(), title))
                .collect::<HashMap<_, _>>()
        };
        let permissions = self.library_permission_context(actor, None).await?;
        let may = |title: &Title, permission| permissions.allows(&title.library_id, permission);

        let mut files = Vec::with_capacity(file_ids.len());
        let mut unmanaged_library_id = None;
        let mut facet: Option<MediaFacet> = None;
        for file_id in file_ids {
            let visible = rows.remove(&file_id).and_then(|file| {
                titles
                    .get(&file.title_id)
                    .filter(|title| may(title, scryer_domain::LibraryPermission::View))
                    .map(|title| (file, title))
            });
            let Some((file, title)) = visible else {
                files.push((file_id, Err(MediaFileDeletionExclusion::NotFound)));
                continue;
            };
            if facet.get_or_insert_with(|| title.facet.clone()) != &title.facet {
                return Err(MediaFileRequestRefusal::FilesSpanFacets.into_error());
            }
            if may(title, scryer_domain::LibraryPermission::ManageTitles) {
                files.push((file_id, Ok(file)));
            } else {
                unmanaged_library_id.get_or_insert_with(|| title.library_id.clone());
                files.push((file_id, Err(MediaFileDeletionExclusion::PermissionDenied)));
            }
        }
        if let Some(library_id) = unmanaged_library_id
            && files.iter().all(|(_, file)| file.is_err())
        {
            self.require_library_permission(
                actor,
                &library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        }

        let shared = self
            .shared_film_file_ids(
                actor,
                files.iter().filter_map(|(_, file)| file.as_ref().ok()),
            )
            .await?;
        for (file_id, file) in &mut files {
            if shared.contains(file_id) {
                *file = Err(MediaFileDeletionExclusion::SharedWithAnotherTitle);
            }
        }
        Ok(ChosenMediaFiles { files, titles })
    }

    /// One chosen file's preview, built and checked as the single-file delete
    /// does, and the library root that holds the file.
    async fn build_chosen_media_file_preview(
        &self,
        file: crate::TitleMediaFile,
        shared_title: Option<&MediaFileDeleteTitle>,
    ) -> AppResult<(DeletePreview, PathBuf)> {
        let context = self
            .media_file_delete_context(file, MediaFileDeleteOrigin::SingleFile, shared_title)
            .await?;
        let context = run_blocking_delete_check(move || {
            ensure_delete_context_roots_available(&context)?;
            Ok(context)
        })
        .await?;
        let manifest = self.build_delete_manifest(context.clone()).await?;
        let UserDeleteContext::MediaFile(context) = context else {
            return Err(AppError::Repository(
                "the media file resolver returned another delete".into(),
            ));
        };
        let path = normalize_absolute_path(&stored_path_to_path_buf(&context.file_path))?;
        let roots = normalize_root_folders(context.root_folders, context.facet)?;
        let root = crate::fs_safety::containing_root_for_path(&path, &roots)?;
        Ok((manifest.to_preview(), root))
    }

    /// Resolve the media files of `title_id` that are linked to any of
    /// `episode_ids`, deduplicated by file id and ordered by file id so the
    /// aggregate fingerprint does not depend on the order episodes were
    /// selected in. Files with no episode link are ignored. The media-file
    /// listing yields one row per episode link, so a multi-episode file keeps
    /// every requested episode it covers rather than only its first row's.
    pub(crate) async fn resolve_episode_file_delete_targets(
        &self,
        actor: &User,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeFileDeleteTarget>> {
        if episode_ids
            .iter()
            .all(|episode_id| episode_id.trim().is_empty())
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::EpisodeIdRequired,
                "at least one episode id is required",
            ));
        }
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let requested = episode_ids
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        let mut targets = BTreeMap::<String, BTreeSet<String>>::new();
        for media_file in self
            .services
            .library
            .media_files
            .list_media_files_for_title(title_id)
            .await?
        {
            let Some(episode_id) = media_file.episode_id.clone() else {
                continue;
            };
            if !requested.contains(episode_id.as_str()) {
                continue;
            }
            targets.entry(media_file.id).or_default().insert(episode_id);
        }
        Ok(targets
            .into_iter()
            .map(|(file_id, episode_ids)| EpisodeFileDeleteTarget {
                file_id,
                episode_ids: episode_ids.into_iter().collect(),
            })
            .collect())
    }

    /// Build the delete preview for one media file without re-checking
    /// permissions; callers that already authorized the whole batch use this.
    async fn build_media_file_delete_preview(
        &self,
        file_id: &str,
        shared_title: Option<&MediaFileDeleteTitle>,
    ) -> AppResult<DeletePreview> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::User, shared_title)
            .await?;
        let manifest = self.build_delete_manifest(context).await?;
        Ok(manifest.to_preview())
    }

    pub async fn preview_delete_external_subtitle_file(
        &self,
        actor: &User,
        external_subtitle_id: &str,
    ) -> AppResult<DeletePreview> {
        let context = self
            .resolve_subtitle_delete_context(external_subtitle_id)
            .await?;
        self.require_delete_context_permission(actor, &context)
            .await?;
        let manifest = self.build_delete_manifest(context).await?;
        Ok(manifest.to_preview())
    }

    pub(crate) async fn execute_delete_title_files(
        &self,
        title_id: &str,
        preview_fingerprint: &str,
        typed_confirmation: Option<&str>,
        deletion_guard: &crate::title_delete::TitleDeletionGuard,
    ) -> AppResult<()> {
        // Permission and retirement preflight have passed. Stop new import
        // admissions before capturing the file set; Drop clears this on refusal.
        deletion_guard.activate();
        let context = self
            .resolve_title_delete_context(title_id, MissingTitleFolder::Derive)
            .await?;
        let manifest = self
            .validate_delete_context(
                context.clone(),
                preview_fingerprint,
                DeleteConfirmationAuthority::Human { typed_confirmation },
            )
            .await?;
        if let UserDeleteContext::Title(context) = context
            && let Some(folder) = context.folder_path
        {
            let mut title = self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {title_id}"),
                    )
                })?;
            crate::folder_ownership::claim_title_folder_for_delete(
                self,
                &mut title,
                &stored_path_to_path_buf(&folder),
            )
            .await?;
        }
        apply_delete_manifest(&manifest).await
    }

    /// Lifecycle-policy variant of [`Self::execute_delete_title_files`]:
    /// the deletion carries a typed authorization naming
    /// the rule, candidate, and revision that authorized it, in place of the
    /// typed confirmation a human would give. Everything else — the fresh
    /// manifest, the fingerprint check, root availability — is identical.
    pub(crate) async fn execute_delete_title_files_by_policy(
        &self,
        title_id: &str,
        preview_fingerprint: &str,
        authorization: &PolicyDeleteAuthorization,
        deletion_guard: &crate::title_delete::TitleDeletionGuard,
    ) -> AppResult<()> {
        deletion_guard.activate();
        let context = self
            .resolve_title_delete_context(title_id, MissingTitleFolder::Refuse)
            .await?;
        // The owned multi-disc exception is for explicit user deletion only.
        // Preserve the existing lifecycle-policy boundary.
        if let UserDeleteContext::Title(title) = &context
            && let Some(folder) = title.folder_path.as_deref()
        {
            let path = stored_path_to_path_buf(folder);
            if Disk::process().follow(&path).await.is(EntryKind::Directory) {
                let patterns =
                    crate::library_discovery::episode_folder_patterns(self, &title.facet).await?;
                crate::library_discovery::ensure_existing_title_boundary(&path, &patterns)
                    .await
                    .map_err(title_delete_boundary_error)?;
            }
        }
        let manifest = self
            .validate_delete_context(
                context,
                preview_fingerprint,
                DeleteConfirmationAuthority::Policy(authorization),
            )
            .await?;
        apply_delete_manifest(&manifest).await
    }

    /// Capture the existing per-file ownership manifest and replacement proofs
    /// before the policy changes monitoring. Persist this plan before acting.
    pub(crate) async fn prepare_policy_media_file_delete(
        &self,
        file_id: &str,
    ) -> AppResult<PolicyMediaFileDeletePlan> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::Automatic, None)
            .await?;
        let manifest = self.build_delete_manifest(context.clone()).await?;
        ensure_delete_context_roots_available(&context)?;
        let mut paths = Vec::new();
        for entry in &manifest.entries {
            if entry.delete_kind == DeletePathKind::Directory {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::ScopedPolicyDeletionCannotRemoveDirectories,
                    "scoped policy deletion cannot remove directories",
                ));
            }
            paths.push(PolicyDeletePathProof {
                path: entry.path.clone(),
                proof: policy_path_proof(&entry.path, entry.delete_kind).await?,
            });
        }
        Ok(PolicyMediaFileDeletePlan {
            fingerprint: manifest.fingerprint,
            paths,
        })
    }

    pub(crate) async fn execute_delete_media_file_by_policy(
        &self,
        file_id: &str,
        plan: &PolicyMediaFileDeletePlan,
        authorization: &PolicyDeleteAuthorization,
    ) -> AppResult<()> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::Automatic, None)
            .await?;
        let manifest = self.build_delete_manifest(context.clone()).await?;
        // A resumed attempt may have removed part of its manifest. Only a
        // strict subset of the persisted ownership manifest is still authorized;
        // newly discovered paths and replacement files require re-evaluation.
        for entry in &manifest.entries {
            let Some(expected) = plan
                .paths
                .iter()
                .find(|expected| expected.path == entry.path)
            else {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::LifecycleDeletionTargetsChanged,
                    "lifecycle deletion targets changed; re-evaluation required",
                ));
            };
            if entry.delete_kind == DeletePathKind::Directory
                || !policy_path_still_holds(&entry.path, entry.delete_kind, &expected.proof).await
            {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::LifecycleDeletionFileChanged,
                    "lifecycle deletion file changed; re-evaluation required",
                ));
            }
        }
        if manifest.entries.len() == plan.paths.len() && manifest.fingerprint != plan.fingerprint {
            return Err(AppError::validation_refused(
                crate::LibraryReason::LifecycleDeletionFingerprintChanged,
                "lifecycle deletion fingerprint changed",
            ));
        }
        // Rebuild and validate again through the shared confirmation owner.
        self.execute_delete_context(
            context,
            &manifest.fingerprint,
            DeleteConfirmationAuthority::Policy(authorization),
        )
        .await
    }

    pub(crate) async fn execute_delete_media_file(
        &self,
        file_id: &str,
        preview_fingerprint: &str,
        typed_confirmation: Option<&str>,
    ) -> AppResult<()> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::User, None)
            .await?;
        self.execute_delete_context(
            context,
            preview_fingerprint,
            DeleteConfirmationAuthority::Human { typed_confirmation },
        )
        .await
    }

    pub(crate) async fn validate_delete_media_file(
        &self,
        file_id: &str,
        preview_fingerprint: &str,
        typed_confirmation: Option<&str>,
    ) -> AppResult<()> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::User, None)
            .await?;
        self.validate_delete_context(
            context,
            preview_fingerprint,
            DeleteConfirmationAuthority::Human { typed_confirmation },
        )
        .await
        .map(|_| ())
    }

    /// Check a single-file delete confirmation without removing anything:
    /// the preview it confirms, and that the recycle bin still allows
    /// `disposal`. `previewed_recycle_bin` is the bin state the preview
    /// recorded, or `None` for a paired film file whose own preview did not
    /// record one.
    pub(crate) async fn validate_dispose_media_file(
        &self,
        file_id: &str,
        manifest_fingerprint: &str,
        typed_confirmation: Option<&str>,
        disposal: MediaFileDisposal,
        previewed_recycle_bin: Option<bool>,
    ) -> AppResult<()> {
        self.checked_media_file_disposal(
            file_id,
            manifest_fingerprint,
            typed_confirmation,
            disposal,
            previewed_recycle_bin,
        )
        .await
        .map(|_| ())
    }

    /// Remove one media file from disk the way the confirmation chose. A
    /// permanent disposal removes exactly what
    /// [`Self::execute_delete_media_file`] removes. A recycle moves only the
    /// media file into its root's recycle bin (a library link goes in as a
    /// link naming the same file) and leaves its `.nfo` and subtitles in
    /// place; it is refused while the bin is turned off.
    pub(crate) async fn execute_dispose_media_file(
        &self,
        file: &crate::TitleMediaFile,
        manifest_fingerprint: &str,
        typed_confirmation: Option<&str>,
        disposal: MediaFileDisposal,
        previewed_recycle_bin: Option<bool>,
    ) -> AppResult<()> {
        let (manifest, config, root) = self
            .checked_media_file_disposal(
                &file.id,
                manifest_fingerprint,
                typed_confirmation,
                disposal,
                previewed_recycle_bin,
            )
            .await?;
        match disposal {
            MediaFileDisposal::Permanent => apply_delete_manifest(&manifest).await,
            MediaFileDisposal::Recycle => {
                self.recycle_confirmed_media_file(&config, &root, &manifest, file)
                    .await
            }
        }
    }

    async fn checked_media_file_disposal(
        &self,
        file_id: &str,
        manifest_fingerprint: &str,
        typed_confirmation: Option<&str>,
        disposal: MediaFileDisposal,
        previewed_recycle_bin: Option<bool>,
    ) -> AppResult<(
        UserDeleteManifest,
        crate::recycle_bin::RecycleBinConfig,
        PathBuf,
    )> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::SingleFile, None)
            .await?;
        let manifest = self
            .validate_delete_context(
                context.clone(),
                manifest_fingerprint,
                DeleteConfirmationAuthority::Human { typed_confirmation },
            )
            .await?;
        let UserDeleteContext::MediaFile(context) = context else {
            unreachable!("media file resolver returned another context");
        };
        let (config, root) = self.media_file_recycle_bin(&context).await?;
        ensure_disposal_allowed(previewed_recycle_bin, config.enabled, disposal)?;
        Ok((manifest, config, root))
    }

    /// Move the confirmed media file into the recycle bin through the bin's
    /// own recycle, which takes a regular file or a library link. Only the
    /// media file is moved; the manifest's other paths stay where they are.
    /// A file already gone from disk leaves nothing to move.
    async fn recycle_confirmed_media_file(
        &self,
        config: &crate::recycle_bin::RecycleBinConfig,
        root: &Path,
        manifest: &UserDeleteManifest,
        file: &crate::TitleMediaFile,
    ) -> AppResult<()> {
        // The recycle below would delete outright with the bin off.
        if !config.enabled {
            return Err(AppError::validation_refused(
                crate::delete_refusal::DeleteRefusal::RecycleBinDisabled,
                "the recycle bin is turned off; nothing was removed",
            ));
        }
        let path = normalize_absolute_path(&stored_path_to_path_buf(&file.file_path))?;
        if !manifest.entries.iter().any(|entry| {
            entry.path == path
                && matches!(
                    entry.delete_kind,
                    DeletePathKind::File | DeletePathKind::Symlink
                )
        }) {
            return Ok(());
        }
        let mut entry = crate::recycle_bin::RecycleManifest::pending_upgrade(
            file.file_path.clone(),
            file.id.clone(),
            u64::try_from(file.size_bytes).unwrap_or(0),
            file.title_id.clone(),
            Some(path_to_stored_string(root)),
        );
        entry.reason = FILE_DELETED_RECYCLE_REASON.to_string();
        entry.media_row = Some(crate::recycle_bin::RecycledMediaRowSnapshot::from_media_file(file));
        let depth = self.resolve_verification_depth().await;
        crate::recycle_bin::recycle_file(config, &path, entry, depth)
            .await
            .map(|_| ())
    }

    /// Check, without removing anything, that one media file may leave the
    /// disk on its own with no preview: its title and folder resolve, its
    /// path sits in the title's folder (a library link judged by where it
    /// sits) and its library root is available.
    pub(crate) async fn validate_remove_media_file_only(&self, file_id: &str) -> AppResult<()> {
        self.checked_media_file_only(file_id).await.map(|_| ())
    }

    /// Remove strictly the media file: into its root's recycle bin when that
    /// bin is turned on, outright when it is off. Its `.nfo`, subtitles and
    /// every other path a full delete would take stay where they are. A
    /// library link leaves as a link; the file it names is never touched. A
    /// file already gone from disk leaves nothing to remove.
    pub(crate) async fn execute_remove_media_file_only(
        &self,
        file: &crate::TitleMediaFile,
    ) -> AppResult<()> {
        let (manifest, config, root) = self.checked_media_file_only(&file.id).await?;
        if config.enabled {
            return self
                .recycle_confirmed_media_file(&config, &root, &manifest, file)
                .await;
        }
        let path = normalize_absolute_path(&stored_path_to_path_buf(&file.file_path))?;
        let Some(entry) = manifest.entries.iter().find(|entry| {
            entry.path == path
                && matches!(
                    entry.delete_kind,
                    DeletePathKind::File | DeletePathKind::Symlink
                )
        }) else {
            return Ok(());
        };
        delete_single_path(entry).await.map_err(|error| {
            AppError::Repository(format!(
                "failed to delete {}: {error}",
                entry.path.display()
            ))
        })
    }

    async fn checked_media_file_only(
        &self,
        file_id: &str,
    ) -> AppResult<(
        UserDeleteManifest,
        crate::recycle_bin::RecycleBinConfig,
        PathBuf,
    )> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::SingleFile, None)
            .await?;
        let manifest = self.build_delete_manifest(context.clone()).await?;
        ensure_delete_context_roots_available(&context)?;
        let UserDeleteContext::MediaFile(context) = context else {
            unreachable!("media file resolver returned another context");
        };
        let (config, root) = self.media_file_recycle_bin(&context).await?;
        Ok((manifest, config, root))
    }

    /// Remove the one reported file after the operator confirmed its preview,
    /// and return its receipt: into the recycle bin, or outright when the bin
    /// is turned off and the confirmation says so. A confirmation made while
    /// the bin was the other way is refused. Nothing else is removed here.
    /// The receipt is saved before the file is touched so a retry can finish
    /// from it. A file with another name is removed only when the
    /// confirmation chose both names of a linked pair and that other name is
    /// still the download copy the preview showed.
    pub(crate) async fn remove_reviewed_media_file(
        &self,
        issue: &scryer_domain::MediaIssue,
        file: &crate::TitleMediaFile,
        confirmation: &crate::DeleteExecutionConfirmation,
        saved_receipt: Option<crate::recycle_bin::MediaIssueRemovalReceipt>,
    ) -> AppResult<crate::recycle_bin::MediaIssueRemovalReceipt> {
        use crate::recycle_bin::MediaIssueRemovalReceipt;
        let (file_fingerprint, confirmed_copy) =
            crate::media_issues::split_media_issue_recycle_fingerprint(
                &confirmation.preview_fingerprint,
            );
        let context = self
            .resolve_media_file_delete_context(&file.id, MediaFileDeleteOrigin::SingleFile, None)
            .await?;
        let manifest = self
            .validate_delete_context(
                context.clone(),
                file_fingerprint,
                DeleteConfirmationAuthority::Human {
                    typed_confirmation: confirmation.typed_confirmation.as_deref(),
                },
            )
            .await?;
        let UserDeleteContext::MediaFile(context) = context else {
            unreachable!("media file resolver returned another context");
        };
        let path = normalize_absolute_path(&stored_path_to_path_buf(&file.file_path))?;
        let changed = || {
            AppError::validation_refused(
                crate::delete_refusal::DeleteRefusal::PreviewStale,
                "the reviewed primary file changed; nothing was removed",
            )
        };
        if context.title_id != issue.title_id
            || context.file_path != file.file_path
            || !manifest.entries.iter().any(|entry| {
                entry.path == path
                    && matches!(
                        entry.delete_kind,
                        DeletePathKind::File | DeletePathKind::Symlink
                    )
            })
        {
            return Err(changed());
        }
        let roots = normalize_root_folders(context.root_folders, context.facet)?;
        let root = crate::fs_safety::containing_root_for_path(&path, &roots)?;
        let config = self
            .recycle_bin_config_for_media_root_path(Some(&root))
            .await;
        let permanent = crate::media_issues::media_issue_fingerprint_is_permanent(
            &confirmation.preview_fingerprint,
        );
        if permanent == config.enabled {
            return Err(Self::recycle_bin_changed_refusal());
        }
        crate::fs_safety::refuse_uncounted_links(&path).await?;
        let mark = crate::location::resolution::media_entry_mark(&path).await?;
        let version = crate::location::resolution::file_version_read(&path, &mark).await?;
        if !cfg!(unix) {
            // The persisted non-Unix version does not identify a file after a move.
            return Err(AppError::validation_refused(
                crate::MediaReason::RecycleUnsupportedPlatform,
                "recycling a reported file is not available on this platform",
            ));
        }
        // A second name is allowed only as the confirmed linked download copy,
        // proven again here by one volume and one file number.
        let linked_copy = if mark.has_one_name() {
            None
        } else {
            let copy = match confirmed_copy {
                Some(confirmed) if confirmed.linked => self
                    .media_issue_download_copy(issue, Some(&mark))
                    .await?
                    .filter(|copy| confirmed.still_names(copy)),
                _ => None,
            };
            match copy {
                Some(copy) => Some(copy.path),
                None => return Err(Self::hardlinked_file_refusal()),
            }
        };
        if !crate::location::resolution::version_still_holds(&version, &issue.file_version) {
            return Err(changed());
        }
        // A link is removed as the link it is, so only its folders must not
        // be links.
        let inspected = match path.parent() {
            Some(folder) if mark.kind() == Some(crate::disk::EntryKind::Symlink) => folder,
            _ => path.as_path(),
        };
        crate::location::title_folder_recovery::inspect_path(inspected, false).await?;
        if permanent {
            let receipt =
                MediaIssueRemovalReceipt::Permanent(crate::recycle_bin::MediaIssueDeleteReceipt {
                    deleted_path: issue.file_path_snapshot.clone(),
                    source_operation_id: issue.id.clone(),
                });
            match saved_receipt {
                Some(saved) if saved == receipt => {}
                Some(_) => return Err(changed()),
                None => {
                    self.store_media_issue_recycle_receipt(&issue.id, &receipt)
                        .await?;
                }
            }
            // Read last: what is unlinked is the file that was reviewed.
            if !crate::recycle_bin::source_version_matches(&path, &version).await? {
                return Err(changed());
            }
            crate::fs_safety::remove_file_safely(&path).await?;
            return Ok(receipt);
        }
        let prepared = match saved_receipt {
            Some(MediaIssueRemovalReceipt::Recycle(saved)) => saved.file,
            Some(MediaIssueRemovalReceipt::Permanent(_)) => return Err(changed()),
            None => {
                let mut receipt = crate::recycle_bin::RecycleManifest::pending_upgrade(
                    file.file_path.clone(),
                    file.id.clone(),
                    issue.content.size_bytes,
                    file.title_id.clone(),
                    Some(path_to_stored_string(&root)),
                );
                receipt.source_operation_id = Some(issue.id.clone());
                receipt.reason = "media_issue".to_string();
                receipt.media_row =
                    Some(crate::recycle_bin::RecycledMediaRowSnapshot::from_media_file(file));
                let prepared =
                    crate::recycle_bin::prepare_reviewed_recycle(&config, &path, receipt).await?;
                self.store_media_issue_recycle_receipt(
                    &issue.id,
                    &MediaIssueRemovalReceipt::Recycle(
                        crate::recycle_bin::MediaIssueRecycleReceipt {
                            file: prepared.clone(),
                            linked_copy: None,
                        },
                    ),
                )
                .await?;
                prepared
            }
        };
        crate::recycle_bin::execute_new_conflict_recycle(
            &config,
            &path,
            &prepared,
            &version,
            linked_copy.as_deref(),
        )
        .await?;
        Ok(MediaIssueRemovalReceipt::Recycle(
            crate::recycle_bin::MediaIssueRecycleReceipt {
                file: prepared,
                linked_copy: None,
            },
        ))
    }

    /// The refusal of a confirmation made before the recycle bin was turned
    /// on or off: the operator confirmed the other way of removing the file.
    pub(crate) fn recycle_bin_changed_refusal() -> AppError {
        AppError::validation_refused(
            crate::delete_refusal::DeleteRefusal::PreviewStale,
            "the recycle bin was turned on or off after the preview; nothing was removed",
        )
    }

    /// Whether a permanent delete whose receipt was saved already ran: the
    /// reported path is gone from a library root that is available. `false`
    /// when the reported file is still in place.
    pub(crate) async fn finish_media_issue_permanent_delete(
        &self,
        issue: &scryer_domain::MediaIssue,
        receipt: &crate::recycle_bin::MediaIssueDeleteReceipt,
    ) -> AppResult<bool> {
        if receipt.source_operation_id != issue.id
            || receipt.deleted_path != issue.file_path_snapshot
        {
            return Err(AppError::validation_refused(
                crate::delete_refusal::DeleteRefusal::PreviewStale,
                "the delete receipt no longer matches the reviewed file",
            ));
        }
        let path = stored_path_to_path_buf(&issue.file_path_snapshot);
        // An unmounted root also reads as a missing file.
        let (_, root) = self.media_issue_bin_config(issue).await?;
        tokio::task::spawn_blocking(move || crate::fs_safety::ensure_root_available(&root))
            .await
            .map_err(|error| AppError::Repository(error.to_string()))??;
        let reading = crate::fs_safety::settled_reading(&path).await?;
        reading
            .exists()
            .map(|exists| !exists)
            .ok_or_else(|| AppError::Repository(reading.absence().to_string()))
    }

    /// Permanently delete the download copy the operator confirmed, after
    /// the reported file itself was deleted. A copy that is gone, no longer
    /// holds the reported content, or changed since the preview is left in
    /// place, and so is every copy once the recycle bin is turned on. A
    /// linked copy must be the last name of the file the preview showed.
    pub(crate) async fn delete_media_issue_download_copy(
        &self,
        issue: &scryer_domain::MediaIssue,
        confirmed: crate::media_issues::ConfirmedDownloadCopy<'_>,
    ) -> AppResult<()> {
        let Some(copy) = self.media_issue_download_copy(issue, None).await? else {
            return Ok(());
        };
        let (mut config, _) = self.media_issue_bin_config(issue).await?;
        if config.enabled || !confirmed.is_last_name(&copy) {
            tracing::warn!(
                issue_id = %issue.id,
                path = %copy.path.display(),
                "the download copy or the recycle bin changed after the delete preview; the copy was left in place"
            );
            return Ok(());
        }
        // The copy is only ever deleted inside the download folder the
        // import recorded.
        config.source_roots = vec![copy.download_dir.clone()];
        crate::recycle_bin::ensure_source_within_roots(&config, &copy.path)?;
        // Read last: what is unlinked is the file that was just proven.
        if !crate::recycle_bin::source_version_matches(&copy.path, &copy.version).await? {
            return Err(AppError::validation_refused(
                crate::delete_refusal::DeleteRefusal::PreviewStale,
                "the download copy changed before it was deleted; it was left in place",
            ));
        }
        crate::fs_safety::remove_file_safely_if_exists(&copy.path).await
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the receipt finishes a recycle that was cut short, and its writer stays the one every stored receipt was written with. Read back decoded, never compared as text"
    )]
    async fn store_media_issue_recycle_receipt(
        &self,
        issue_id: &str,
        receipt: &crate::recycle_bin::MediaIssueRemovalReceipt,
    ) -> AppResult<()> {
        // serde_json on purpose: the receipt finishes a recycle that was cut
        // short, and its writer stays the one every stored receipt was
        // written with. Read back decoded, never compared as text.
        let json = serde_json::to_string(receipt).map_err(|error| {
            AppError::Repository(format!("could not encode the recycle receipt: {error}"))
        })?;
        self.services
            .workflow
            .blocklist_repo
            .save_media_issue_recycle_receipt(issue_id, &json)
            .await
    }

    /// Finish a recycle whose move already ran, from its receipt. Returns
    /// whether it did; `false` when the reported file is still in place.
    pub(crate) async fn finish_recovered_media_issue_recycle(
        &self,
        issue: &scryer_domain::MediaIssue,
        saved: &crate::recycle_bin::MediaIssueRecycleReceipt,
        confirmed_copy: Option<crate::media_issues::ConfirmedDownloadCopy<'_>>,
    ) -> AppResult<bool> {
        let receipt = &saved.file;
        let path = stored_path_to_path_buf(&issue.file_path_snapshot);
        let reading = crate::fs_safety::settled_reading(&path).await?;
        match reading.exists() {
            Some(true) => return Ok(false),
            Some(false) => {}
            None => return Err(AppError::Repository(reading.absence().to_string())),
        }
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&issue.title_id)
            .await?
            .filter(|title| title.library_id == issue.library_id)
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::delete_refusal::DeleteRefusal::PreviewStale,
                    "the reviewed file ownership could not be revalidated",
                )
            })?;
        let roots = normalize_root_folders(
            self.root_folders_for_library(&title.library_id, &title.facet)
                .await?,
            title.facet,
        )?;
        let root = crate::fs_safety::containing_root_for_path(&path, &roots)?;
        let config = self
            .recycle_bin_config_for_media_root_path(Some(&root))
            .await;
        // The payload may keep one other name, and only for a confirmed linked
        // pair: the download copy while it is still in place, or the entry
        // reserved for it once its move ran. Either is proven the same file
        // by the identity check.
        let linked_copy = match confirmed_copy {
            Some(confirmed) if confirmed.linked => {
                let payload = stored_path_to_path_buf(&receipt.recycled_path);
                let in_place = match Disk::process().fingerprint(&payload).await {
                    Ok(payload_mark) => self
                        .media_issue_download_copy(issue, Some(&payload_mark))
                        .await?
                        .filter(|copy| confirmed.still_names(copy))
                        .map(|copy| copy.path),
                    Err(_) => None,
                };
                in_place.or_else(|| {
                    saved
                        .linked_copy
                        .as_ref()
                        .map(|reserved| stored_path_to_path_buf(&reserved.recycled_path))
                })
            }
            _ => None,
        };
        crate::recycle_bin::recover_reviewed_recycle(
            &config,
            issue,
            receipt,
            linked_copy.as_deref(),
        )
        .await?;
        Ok(true)
    }

    /// Recycle the download copy the operator confirmed, after the reported
    /// file itself was recycled under `receipt`. A copy that is gone, no
    /// longer holds the reported content, or changed since the preview is
    /// left in place. A linked copy must still be the other name of the
    /// reported file's payload. Either copy's bin entry is reserved and saved
    /// on the receipt before it moves, so a retry finishes the same entry.
    pub(crate) async fn recycle_media_issue_download_copy(
        &self,
        issue: &scryer_domain::MediaIssue,
        confirmed: crate::media_issues::ConfirmedDownloadCopy<'_>,
        receipt: &crate::recycle_bin::MediaIssueRecycleReceipt,
    ) -> AppResult<()> {
        let payload_mark = if confirmed.linked {
            Disk::process()
                .fingerprint(&stored_path_to_path_buf(&receipt.file.recycled_path))
                .await
                .ok()
        } else {
            None
        };
        let found = self
            .media_issue_download_copy(issue, payload_mark.as_ref())
            .await?;
        let copy = match found {
            Some(copy) if confirmed.still_names(&copy) => copy,
            Some(copy) => {
                tracing::warn!(
                    issue_id = %issue.id,
                    path = %copy.path.display(),
                    "the download copy changed after the recycle preview; it was left in place"
                );
                return Ok(());
            }
            None => {
                // A copy whose reserved move already ran is committed.
                if let Some(reserved) = receipt.linked_copy.as_ref() {
                    let payload = stored_path_to_path_buf(&reserved.recycled_path);
                    if Disk::process().uncached(&payload).await.exists() == Some(true) {
                        let (config, _) = self.media_issue_bin_config(issue).await?;
                        crate::recycle_bin::finish_conflict_recycle(&config, reserved).await?;
                    }
                }
                return Ok(());
            }
        };
        let (mut config, root) = self.media_issue_bin_config(issue).await?;
        // The copy goes to the reported file's bin. The only folder that bin
        // accepts it from is the download folder the import recorded.
        config.source_roots = vec![copy.download_dir.clone()];
        // A disabled bin would delete the copy outright; the copy only ever
        // goes to the bin.
        if !config.enabled || !config.cleanup_enabled {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RecycleBinPathUnsafe,
                "the recycle bin is unavailable; the download copy was preserved",
            ));
        }
        let mut manifest = crate::recycle_bin::RecycleManifest::pending_upgrade(
            path_to_stored_string(&copy.path),
            String::new(),
            issue.content.size_bytes,
            issue.title_id.clone(),
            Some(path_to_stored_string(&root)),
        );
        // The copy never had a library row; a restore must not recreate one.
        manifest.original_file_id = None;
        manifest.source_operation_id = Some(issue.id.clone());
        manifest.reason = crate::media_issues::MEDIA_ISSUE_DOWNLOAD_COPY_RECYCLE_REASON.to_string();
        let depth = self.resolve_verification_depth().await;
        // The copy's entry is reserved and saved on the receipt before it
        // moves, and the move rechecks the confirmed version, so a copy that
        // changed since the preview stays in place and a retry finishes the
        // same entry.
        let reserved = match &receipt.linked_copy {
            Some(reserved) => reserved.clone(),
            None => {
                let reserved =
                    crate::recycle_bin::prepare_conflict_recycle(&config, &copy.path, manifest)
                        .await?;
                self.store_media_issue_recycle_receipt(
                    &issue.id,
                    &crate::recycle_bin::MediaIssueRemovalReceipt::Recycle(
                        crate::recycle_bin::MediaIssueRecycleReceipt {
                            file: receipt.file.clone(),
                            linked_copy: Some(reserved.clone()),
                        },
                    ),
                )
                .await?;
                reserved
            }
        };
        crate::recycle_bin::execute_conflict_recycle(
            &config,
            &copy.path,
            &reserved,
            &copy.version,
            depth,
        )
        .await
    }

    /// The bin of the root that holds the reported file.
    pub(crate) async fn media_issue_bin_config(
        &self,
        issue: &scryer_domain::MediaIssue,
    ) -> AppResult<(crate::recycle_bin::RecycleBinConfig, PathBuf)> {
        let library_path = stored_path_to_path_buf(&issue.file_path_snapshot);
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&issue.title_id)
            .await?
            .filter(|title| title.library_id == issue.library_id)
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::delete_refusal::DeleteRefusal::PreviewStale,
                    "the reviewed file ownership could not be revalidated",
                )
            })?;
        let roots = normalize_root_folders(
            self.root_folders_for_library(&title.library_id, &title.facet)
                .await?,
            title.facet,
        )?;
        let root = crate::fs_safety::containing_root_for_path(&library_path, &roots)?;
        let config = self
            .recycle_bin_config_for_media_root_path(Some(&root))
            .await;
        Ok((config, root))
    }

    pub async fn delete_external_subtitle(
        &self,
        actor: &User,
        external_subtitle_id: &str,
        preview_fingerprint: &str,
        typed_confirmation: Option<&str>,
    ) -> AppResult<()> {
        let context = self
            .resolve_subtitle_delete_context(external_subtitle_id)
            .await?;
        self.require_delete_context_permission(actor, &context)
            .await?;
        self.remove_external_subtitle(
            actor,
            external_subtitle_id,
            ExternalSubtitleRemovalMode::DeleteOnly,
            preview_fingerprint,
            typed_confirmation,
        )
        .await
    }

    pub async fn blocklist_external_subtitle(
        &self,
        actor: &User,
        external_subtitle_id: &str,
        reason: Option<&str>,
        preview_fingerprint: &str,
        typed_confirmation: Option<&str>,
    ) -> AppResult<()> {
        let context = self
            .resolve_subtitle_delete_context(external_subtitle_id)
            .await?;
        self.require_delete_context_permission(actor, &context)
            .await?;
        self.remove_external_subtitle(
            actor,
            external_subtitle_id,
            ExternalSubtitleRemovalMode::DeleteAndBlocklist {
                reason: reason.map(str::to_string),
            },
            preview_fingerprint,
            typed_confirmation,
        )
        .await
    }

    async fn remove_external_subtitle(
        &self,
        actor: &User,
        external_subtitle_id: &str,
        mode: ExternalSubtitleRemovalMode,
        preview_fingerprint: &str,
        typed_confirmation: Option<&str>,
    ) -> AppResult<()> {
        let subtitle = self
            .services
            .workflow
            .subtitle_downloads
            .get(external_subtitle_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ExternalSubtitleNotFound,
                    format!("external subtitle {}", external_subtitle_id),
                )
            })?;

        if matches!(mode, ExternalSubtitleRemovalMode::DeleteAndBlocklist { .. })
            && (subtitle.source_kind == scryer_domain::ExternalSubtitleSourceKind::Discovered
                || subtitle.provider.as_deref().is_none_or(str::is_empty)
                || subtitle.provider_file_id.is_none())
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::OnlyProviderBackedDownloadedSubtitlesBlocklisted,
                "only provider-backed downloaded subtitles can be blocklisted",
            ));
        }

        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&subtitle.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", subtitle.title_id),
                )
            })?;
        let root_folders = self
            .root_folders_for_library(&title.library_id, &title.facet)
            .await?;

        self.execute_delete_context(
            UserDeleteContext::Subtitle(SubtitleDeleteContext {
                title_id: subtitle.title_id.clone(),
                subtitle_download_id: subtitle.id.clone(),
                file_path: subtitle.file_path.clone(),
                root_folders,
                facet: title.facet.clone(),
            }),
            preview_fingerprint,
            DeleteConfirmationAuthority::Human { typed_confirmation },
        )
        .await?;

        let deleted = self
            .services
            .workflow
            .subtitle_downloads
            .delete(external_subtitle_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ExternalSubtitleNotFound,
                    format!("external subtitle {}", external_subtitle_id),
                )
            })?;

        if deleted.source_kind == scryer_domain::ExternalSubtitleSourceKind::Discovered {
            self.services
                .workflow
                .subtitle_downloads
                .delete_probe_cache_entry(&deleted.media_file_id, &deleted.file_path)
                .await?;
        }

        let blocklist_reason = match &mode {
            ExternalSubtitleRemovalMode::DeleteAndBlocklist { reason } => {
                self.services
                    .workflow
                    .subtitle_downloads
                    .blocklist(
                        &deleted.media_file_id,
                        deleted.provider.as_deref().unwrap_or_default(),
                        deleted.provider_file_id.as_deref().unwrap_or_default(),
                        &deleted.language,
                        reason.as_deref(),
                    )
                    .await?;
                Some(reason.clone())
            }
            ExternalSubtitleRemovalMode::DeleteOnly => None,
        };

        self.emit_subtitle_removed_event(
            actor,
            &title,
            blocklist_reason.is_some(),
            scryer_domain::SubtitleRemovedEventData {
                title: crate::domain_events::title_context_snapshot(&title),
                subtitle_path: deleted.file_path.clone(),
                language: deleted.language.clone(),
                provider: deleted.provider.clone(),
                media_file_id: deleted.media_file_id.clone(),
                episode_ids: deleted.episode_id.iter().cloned().collect(),
                reason: blocklist_reason.flatten(),
            },
        )
        .await;

        Ok(())
    }

    async fn build_delete_manifest(
        &self,
        context: UserDeleteContext,
    ) -> AppResult<UserDeleteManifest> {
        let title = if let UserDeleteContext::Title(title) = &context {
            Some(title.clone())
        } else {
            None
        };
        let manifest = tokio::task::spawn_blocking(move || build_delete_manifest_sync(context))
            .await
            .map_err(|error| {
                AppError::Repository(format!("delete preview task failed: {error}"))
            })??;
        if let Some(title) = title {
            if let Some(folder) = title.folder_path.as_deref() {
                let path = stored_path_to_path_buf(folder);
                if Disk::process().follow(&path).await.is(EntryKind::Directory) {
                    let patterns =
                        crate::library_discovery::episode_folder_patterns(self, &title.facet)
                            .await?;
                    ensure_owned_title_delete_boundary(&title, &path, &patterns, &manifest).await?;
                }
            }
            let paths = manifest
                .entries
                .iter()
                .map(|entry| crate::stored_paths::path_to_stored_string(&entry.path))
                .collect::<Vec<_>>();
            for chunk in paths.chunks(256) {
                if self
                    .services
                    .library
                    .media_files
                    .list_media_files_by_paths(chunk)
                    .await?
                    .iter()
                    .any(|(_, file)| file.title_id != title.title_id)
                {
                    return Err(AppError::validation_refused(
                        crate::title_delete::TitleDeleteReason::ForeignMedia,
                        "title folder contains media recorded for another title; files and catalog rows were preserved",
                    ));
                }
            }
        }
        Ok(manifest)
    }

    async fn execute_delete_context(
        &self,
        context: UserDeleteContext,
        preview_fingerprint: &str,
        authority: DeleteConfirmationAuthority<'_>,
    ) -> AppResult<()> {
        let manifest = self
            .validate_delete_context(context, preview_fingerprint, authority)
            .await?;
        apply_delete_manifest(&manifest).await
    }

    /// Delete one media file's paths after the caller has already validated an
    /// aggregate preview fingerprint covering this file. The root-folder
    /// availability guard still runs per file so an offline root aborts the
    /// individual delete instead of silently removing catalog rows.
    ///
    /// The only caller is the episode-file delete a person previewed and
    /// confirmed, so this is held to that preview's checks.
    pub(crate) async fn execute_delete_media_file_preapproved(
        &self,
        file_id: &str,
    ) -> AppResult<()> {
        let context = self
            .resolve_media_file_delete_context(file_id, MediaFileDeleteOrigin::User, None)
            .await?;
        let manifest = self.build_delete_manifest(context.clone()).await?;
        ensure_delete_context_roots_available(&context)?;
        apply_delete_manifest(&manifest).await
    }

    async fn validate_delete_context(
        &self,
        context: UserDeleteContext,
        preview_fingerprint: &str,
        authority: DeleteConfirmationAuthority<'_>,
    ) -> AppResult<UserDeleteManifest> {
        let manifest = self.build_delete_manifest(context.clone()).await?;
        let (stale_reason, typed_reason): (CarriedReason, CarriedReason) =
            if matches!(context, UserDeleteContext::Title(_)) {
                (
                    crate::title_delete::TitleDeleteReason::PreviewStale.into(),
                    crate::title_delete::TitleDeleteReason::TypedConfirmationRequired.into(),
                )
            } else {
                (
                    crate::delete_refusal::DeleteRefusal::PreviewStale.into(),
                    crate::delete_refusal::DeleteRefusal::TypedConfirmationRequired.into(),
                )
            };
        if manifest.fingerprint != preview_fingerprint {
            return Err(AppError::validation_refused(
                stale_reason,
                "delete preview is stale; refresh the delete dialog and confirm again",
            ));
        }

        if manifest.media_count > LARGE_DELETE_MEDIA_THRESHOLD {
            match authority {
                DeleteConfirmationAuthority::Human { typed_confirmation } => {
                    if typed_confirmation.unwrap_or_default().trim()
                        != DELETE_TYPED_CONFIRMATION_VALUE
                    {
                        return Err(AppError::validation_refused(
                            typed_reason,
                            format!(
                                "typed confirmation is required; enter {DELETE_TYPED_CONFIRMATION_VALUE}"
                            ),
                        ));
                    }
                }
                // A policy deletion never synthesizes the human
                // confirmation; the typed authorization it carries — arming
                // record, candidate, revision — stands in for it, and is logged
                // so the audit trail names what authorized a large delete.
                DeleteConfirmationAuthority::Policy(authorization) => {
                    tracing::info!(
                        rule_set_id = authorization.rule_set_id.as_str(),
                        candidate_id = authorization.candidate_id.as_str(),
                        revision_number = authorization.revision_number,
                        media_count = manifest.media_count,
                        "lifecycle policy authorized a large deletion"
                    );
                }
            }
        }

        ensure_delete_context_roots_available(&context)?;

        Ok(manifest)
    }

    async fn require_delete_context_permission(
        &self,
        actor: &User,
        context: &UserDeleteContext,
    ) -> AppResult<()> {
        // Removing an external subtitle is subtitle management, not title
        // management; Manage Titles still passes because it shadows Manage
        // Subtitles. Deleting a title or a media file stays on Manage Titles.
        let (title_id, permission) = match context {
            UserDeleteContext::Title(context) => (
                &context.title_id,
                scryer_domain::LibraryPermission::ManageTitles,
            ),
            UserDeleteContext::MediaFile(context) => (
                &context.title_id,
                scryer_domain::LibraryPermission::ManageTitles,
            ),
            UserDeleteContext::Subtitle(context) => (
                &context.title_id,
                scryer_domain::LibraryPermission::ManageSubtitles,
            ),
        };
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(actor, &title.library_id, permission)
            .await
    }

    async fn resolve_title_delete_context(
        &self,
        title_id: &str,
        missing_folder: MissingTitleFolder,
    ) -> AppResult<UserDeleteContext> {
        let mut title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", title_id),
                )
            })?;
        let root_folders = self
            .root_folders_for_library(&title.library_id, &title.facet)
            .await?;
        let recorded_paths: Vec<String> = self
            .services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await?
            .into_iter()
            .map(|file| file.file_path)
            .collect();
        let folder_path = self
            .title_delete_folder(&mut title, &recorded_paths, missing_folder)
            .await?;

        // Read fresh ownership for each execution, but never hydrate full titles.
        let other_titles = if folder_path.is_some() {
            self.services
                .catalog
                .titles
                .list_delete_preview_info()
                .await?
                .into_iter()
                .filter(|candidate| candidate.title_id != title.id)
                .filter_map(tracked_title_folder_from_preview_info)
                .collect()
        } else {
            Vec::new()
        };

        Ok(UserDeleteContext::Title(TitleDeleteContext {
            title_id: title.id,
            title_name: title.name,
            facet: title.facet,
            folder_path,
            root_folders,
            other_titles,
            recorded_paths,
        }))
    }

    /// The folder a title delete works in.
    ///
    /// A title with no recorded folder and no recorded files has nothing on
    /// disk to delete. One with files gets the single folder they all imply,
    /// held to the checks a folder claim makes; recording it is left to the
    /// delete itself, so a preview changes nothing.
    async fn title_delete_folder(
        &self,
        title: &mut Title,
        recorded_paths: &[String],
        missing_folder: MissingTitleFolder,
    ) -> AppResult<Option<String>> {
        if let Some(folder) = normalize_optional_path_string(title.folder_path.clone()) {
            return Ok(Some(folder));
        }
        if matches!(missing_folder, MissingTitleFolder::Refuse) {
            return required_title_delete_folder(None).map(Some);
        }
        if recorded_paths.is_empty() {
            return Ok(None);
        }
        let folder = implied_title_folder_for(self, title, recorded_paths).await?;
        let claim =
            crate::folder_ownership::ensure_title_folder_claimable(self, title, &folder).await;
        // A refused claim leaves the folder unknown. Anything else (storage or
        // filesystem trouble) may pass, and is reported as it is.
        claim.map_err(|error| match error {
            AppError::Validation(_) | AppError::ValidationRefused { .. } | AppError::ValidationRefusedWithCount { .. } => {
                AppError::validation_refused(TitleFolderReason::Unknown, format!(
                    "title folder ownership is missing and the folder its files are in ({}) cannot be recorded for it: {error}; correct the title's folder before deleting files",
                    folder.display()
                ))
            }
            error => error,
        })?;
        Ok(Some(path_to_stored_string(&folder)))
    }

    /// The title and library roots shared by every file of one batch request,
    /// read once for the batch. `None` when they could not be read; each file
    /// then reads them itself and reports what goes wrong as its own error.
    async fn load_media_file_delete_title(
        &self,
        title_id: &str,
    ) -> Option<Arc<MediaFileDeleteTitle>> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .ok()
            .flatten()?;
        let root_folders = self
            .root_folders_for_library(&title.library_id, &title.facet)
            .await
            .ok()?;
        Some(Arc::new(MediaFileDeleteTitle {
            title,
            root_folders,
        }))
    }

    async fn resolve_media_file_delete_context(
        &self,
        file_id: &str,
        origin: MediaFileDeleteOrigin,
        shared_title: Option<&MediaFileDeleteTitle>,
    ) -> AppResult<UserDeleteContext> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::MediaFileNotFound,
                    format!("media file {}", file_id),
                )
            })?;
        self.media_file_delete_context(media_file, origin, shared_title)
            .await
    }

    /// [`Self::resolve_media_file_delete_context`] for a file row just read.
    async fn media_file_delete_context(
        &self,
        media_file: crate::TitleMediaFile,
        origin: MediaFileDeleteOrigin,
        shared_title: Option<&MediaFileDeleteTitle>,
    ) -> AppResult<UserDeleteContext> {
        let shared_title = shared_title.filter(|shared| shared.title.id == media_file.title_id);
        let title = match shared_title {
            Some(shared) => shared.title.clone(),
            None => self
                .services
                .catalog
                .titles
                .get_by_id(&media_file.title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {}", media_file.title_id),
                    )
                })?,
        };
        crate::folder_ownership::ensure_title_folder_is_not_a_library_root(self, &title).await?;
        let owned_folder = required_title_delete_folder(title.folder_path.clone())?;
        let (owned_path, links_below_folder) = {
            let owned_folder = owned_folder.clone();
            let file_path = media_file.file_path.clone();
            run_blocking_delete_check(move || {
                let owned_path = crate::folder_ownership::resolved_folder_identity(
                    &stored_path_to_path_buf(&owned_folder),
                )?;
                // A single-file delete judges the entry by its own location:
                // its folder is resolved, its final name is not, so a link
                // naming a file outside the title's folder still belongs to
                // the title. Only that link is ever removed or moved. Every
                // other delete follows the final link as before.
                let file_path = stored_path_to_path_buf(&file_path);
                let source_path = if origin == MediaFileDeleteOrigin::SingleFile {
                    crate::folder_ownership::resolved_entry_location(&file_path)?
                } else {
                    crate::folder_ownership::resolved_folder_identity(&file_path)?
                };
                if source_path == owned_path || !source_path.starts_with(&owned_path) {
                    return Err(AppError::validation_refused(
                        crate::LibraryReason::RecordedMediaPathOutsideTitleSOwnedFolder,
                        "recorded media path is outside its title's owned folder",
                    ));
                }
                // On a share a path resolves to its own spelling, so there the
                // same components are read for links.
                let read_for_links = if origin == MediaFileDeleteOrigin::SingleFile {
                    source_path.parent().unwrap_or(&source_path)
                } else {
                    &source_path
                };
                crate::fs_safety::refuse_share_links_below_blocking(&owned_path, read_for_links)?;
                // The file resolves to where it is spelled unless a link lies
                // between the owned folder and the file. No probe.
                let spelled_below_folder = file_path
                    .strip_prefix(stored_path_to_path_buf(&owned_folder))
                    .ok()
                    .map(|relative| owned_path.join(relative));
                let links_below_folder = spelled_below_folder.as_ref() != Some(&source_path);
                Ok((owned_path, links_below_folder))
            })
            .await?
        };
        // A person deleting one of a title's files chose that file; whatever
        // other title shares or nests with this folder keeps its own files,
        // because only this file's own paths are deleted. An unattended delete
        // still stops at an overlap.
        if origin == MediaFileDeleteOrigin::Automatic {
            // TODO: remove in 0.22.4, once 0.22.3 enforces folder ownership at
            // the storage layer and no two titles can hold the same or nested
            // folders. Until then this compares the stored folders as spelled
            // and reads nothing on disk.
            for owner in self
                .services
                .catalog
                .titles
                .list_delete_preview_info()
                .await?
            {
                if owner.title_id != title.id
                    && let Some(folder) = owner.folder_path
                    && crate::folder_ownership::stored_title_folders_overlap(&owned_folder, &folder)
                {
                    return Err(AppError::validation_refused(
                        crate::LibraryReason::TitleFolderOverlapsAnotherTitle,
                        "title folder overlaps another title; refusing media deletion",
                    ));
                }
            }
        }
        let root_folders = match shared_title {
            Some(shared) => shared.root_folders.clone(),
            None => {
                self.root_folders_for_library(&title.library_id, &title.facet)
                    .await?
            }
        };
        let subtitles = self
            .services
            .workflow
            .subtitle_downloads
            .list_for_media_file(&media_file.id)
            .await?;
        // A subtitle in the `Subs` folder beside the file, or in the folder
        // inside it named after the file, goes with the file like one beside
        // it. One recorded for another media file as well stays while that
        // row remains, and anything deeper in `Subs` stays.
        let video_path = stored_path_to_path_buf(&media_file.file_path);
        let mut subtitle_paths = Vec::with_capacity(subtitles.len());
        let mut in_subs_folder = HashSet::new();
        for subtitle in subtitles {
            let path = stored_path_to_path_buf(&subtitle.file_path);
            if crate::subtitles::external::is_in_videos_subtitle_folder(&video_path, &path) {
                in_subs_folder.insert(subtitle.file_path.clone());
            } else if crate::subtitles::external::is_in_subtitle_folder(&video_path, &path) {
                continue;
            }
            subtitle_paths.push(subtitle.file_path);
        }
        if !in_subs_folder.is_empty() {
            // One read of the rows recorded at those paths, for any media
            // file of any title.
            let paths = in_subs_folder.iter().cloned().collect::<Vec<_>>();
            let shared = self
                .services
                .workflow
                .subtitle_downloads
                .list_for_file_paths(&media_file.title_id, &paths)
                .await?
                .into_iter()
                .filter(|row| row.media_file_id != media_file.id)
                .map(|row| row.file_path)
                .filter(|path| in_subs_folder.contains(path))
                .collect::<HashSet<_>>();
            subtitle_paths.retain(|path| !shared.contains(path));
            in_subs_folder.retain(|path| !shared.contains(path));
        }
        let subtitle_paths = if subtitle_paths.is_empty() {
            subtitle_paths
        } else {
            run_blocking_delete_check(move || {
                // A subtitle that is a link stays with its link and target:
                // deleting the file never reaches what such a link names.
                // Links are looked for only where one can be recorded, beside
                // a file a link lies below, and in the `Subs` folder; one read
                // per such subtitle.
                let mut kept = Vec::with_capacity(subtitle_paths.len());
                for subtitle_path in subtitle_paths {
                    let path = stored_path_to_path_buf(&subtitle_path);
                    if (links_below_folder || in_subs_folder.contains(&subtitle_path))
                        && crate::fs_safety::settled_reading_blocking(&path)?.is(EntryKind::Symlink)
                    {
                        continue;
                    }
                    let resolved = crate::folder_ownership::resolved_folder_identity(&path)?;
                    if resolved == owned_path || !resolved.starts_with(&owned_path) {
                        return Err(AppError::validation_refused(
                            crate::LibraryReason::RecordedSubtitlePathOutsideTitleSOwnedFolder,
                            "recorded subtitle path is outside its title's owned folder",
                        ));
                    }
                    crate::fs_safety::refuse_share_links_below_blocking(&owned_path, &resolved)?;
                    kept.push(subtitle_path);
                }
                Ok(kept)
            })
            .await?
        };

        Ok(UserDeleteContext::MediaFile(MediaFileDeleteContext {
            title_id: media_file.title_id,
            file_id: media_file.id,
            file_path: media_file.file_path,
            subtitle_paths,
            root_folders,
            facet: title.facet,
        }))
    }

    async fn resolve_subtitle_delete_context(
        &self,
        subtitle_download_id: &str,
    ) -> AppResult<UserDeleteContext> {
        let subtitle = self
            .services
            .workflow
            .subtitle_downloads
            .get(subtitle_download_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ExternalSubtitleNotFound,
                    format!("external subtitle {}", subtitle_download_id),
                )
            })?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&subtitle.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", subtitle.title_id),
                )
            })?;
        let root_folders = self
            .root_folders_for_library(&title.library_id, &title.facet)
            .await?;

        Ok(UserDeleteContext::Subtitle(SubtitleDeleteContext {
            title_id: subtitle.title_id,
            subtitle_download_id: subtitle.id,
            file_path: subtitle.file_path,
            root_folders,
            facet: title.facet,
        }))
    }
}

fn tracked_title_folder_from_preview_info(
    title: TitleDeletePreviewInfo,
) -> Option<TrackedTitleFolder> {
    let folder_path = normalize_optional_path_string(title.folder_path)?;
    Some(TrackedTitleFolder {
        title_id: title.title_id,
        title_name: title.title_name,
        folder_path,
    })
}

fn normalize_optional_path_string(path: Option<String>) -> Option<String> {
    path.map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Delete refuses a recorded folder that holds other titles or a mixed
/// layout; the message says how to resolve it instead of naming a selection.
fn title_delete_boundary_error(error: AppError) -> AppError {
    match error {
        AppError::Validation(_)
        | AppError::ValidationRefused { .. }
        | AppError::ValidationRefusedWithCount { .. } => AppError::validation_refused(
            crate::title_delete::TitleDeleteReason::MixedLayout,
            "title folder also holds other titles or a mixed layout; change this title's folder to the one that directly holds its media, then delete again",
        ),
        error => error,
    }
}

crate::reason_codes! {
    /// Why a title delete cannot name the title's folder.
    pub(crate) enum TitleFolderReason {
        /// Which folder is the title's cannot be told. Removing the title from
        /// the catalog without its files still works.
        Unknown => "title_folder_unknown",
    }
}

/// What a title delete does when the title has no recorded folder.
#[derive(Clone, Copy)]
enum MissingTitleFolder {
    /// Refuse, as a lifecycle-policy delete always does.
    Refuse,
    /// Use the folder the title's recorded files imply, without recording it.
    Derive,
}

/// The one title folder every recorded file of `title` sits in. Nothing here
/// checks the folder may be claimed; recording it goes through the claim.
pub(super) async fn implied_title_folder_for(
    app: &AppUseCase,
    title: &Title,
    recorded_paths: &[String],
) -> AppResult<PathBuf> {
    let patterns = crate::library_discovery::episode_folder_patterns(app, &title.facet).await?;
    implied_title_folder(&title.facet, recorded_paths, &patterns)
}

/// The one title folder every recorded file sits in: the file's own folder,
/// above a season folder of an episodic title or a disc structure folder of a
/// movie. Files that imply different folders leave the title's folder unknown.
fn implied_title_folder(
    facet: &MediaFacet,
    recorded_paths: &[String],
    episode_folders: &[regex::Regex],
) -> AppResult<PathBuf> {
    let mut implied: Option<PathBuf> = None;
    for raw_path in recorded_paths {
        let path = normalize_absolute_path(&stored_path_to_path_buf(raw_path))?;
        let mut folder = path.parent().map(Path::to_path_buf).ok_or_else(|| {
            AppError::validation_refused(
                crate::LibraryReason::RecordedMediaPathNoFolder,
                "recorded media path has no folder",
            )
        })?;
        if !crate::facet_definition(facet).has_episodes {
            if let Some(disc_root) = folder.ancestors().find(|ancestor| {
                ancestor
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.eq_ignore_ascii_case("BDMV") || name.eq_ignore_ascii_case("VIDEO_TS")
                    })
            }) {
                folder = disc_root.parent().map(Path::to_path_buf).unwrap_or(folder);
            }
        } else if folder
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                episode_folders.iter().any(|pattern| pattern.is_match(name))
                    || crate::library::workflow::scan_title_files::recognize_season_folder_name(
                        name,
                    )
                    .is_some()
            })
            && let Some(parent) = folder.parent()
        {
            folder = parent.to_path_buf();
        }
        match &implied {
            None => implied = Some(folder),
            Some(existing) if *existing == folder => {}
            Some(existing) => {
                return Err(AppError::validation_refused(
                    TitleFolderReason::Unknown,
                    format!(
                        "title folder ownership is missing and its recorded files are in more than one folder ({} and {}); correct the title's folder before deleting files",
                        existing.display(),
                        folder.display()
                    ),
                ));
            }
        }
    }
    implied.ok_or_else(|| {
        AppError::validation_refused(
            crate::LibraryReason::TitleNoRecordedMedia,
            "title has no recorded media",
        )
    })
}

fn required_title_delete_folder(folder_path: Option<String>) -> AppResult<String> {
    normalize_optional_path_string(folder_path).ok_or_else(|| {
        AppError::validation_refused(
            TitleFolderReason::Unknown,
            "title folder ownership is missing; rescan the title to record its folder before deleting files",
        )
    })
}

async fn ensure_owned_title_delete_boundary(
    title: &TitleDeleteContext,
    path: &Path,
    patterns: &[regex::Regex],
    manifest: &UserDeleteManifest,
) -> AppResult<()> {
    let boundary_error =
        match crate::library_discovery::ensure_existing_title_boundary(path, patterns).await {
            Ok(()) => return Ok(()),
            Err(
                error @ (AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }),
            ) if crate::facet_definition(&title.facet).metadata_entity
                == crate::MetadataEntity::Movie =>
            {
                title_delete_boundary_error(error)
            }
            Err(error) => return Err(title_delete_boundary_error(error)),
        };
    // Discovery cannot distinguish a movie's disc folders from nested titles.
    // Only catalog ownership of every media file can establish this exception.
    let recorded = title
        .recorded_paths
        .iter()
        .map(|path| normalize_absolute_path(&stored_path_to_path_buf(path)))
        .collect::<AppResult<HashSet<_>>>()?;
    if manifest.media_count == 0
        || manifest
            .entries
            .iter()
            .any(|entry| is_video_file(&entry.path) && !recorded.contains(&entry.path))
    {
        return Err(boundary_error);
    }
    Ok(())
}

fn build_delete_manifest_sync(context: UserDeleteContext) -> AppResult<UserDeleteManifest> {
    match context {
        UserDeleteContext::Title(context) => build_title_delete_manifest(context),
        UserDeleteContext::MediaFile(context) => build_media_file_delete_manifest(context),
        UserDeleteContext::Subtitle(context) => build_subtitle_delete_manifest(context),
    }
}

fn build_title_delete_manifest(context: TitleDeleteContext) -> AppResult<UserDeleteManifest> {
    let TitleDeleteContext {
        title_id,
        title_name,
        facet,
        folder_path,
        root_folders,
        other_titles,
        recorded_paths,
    } = context;

    let Some(raw_folder_path) = folder_path else {
        return Ok(finalize_manifest(
            "title",
            &title_id,
            title_name,
            Vec::new(),
        ));
    };

    let normalized_folder = normalize_absolute_path(&stored_path_to_path_buf(&raw_folder_path))?;
    let normalized_roots = normalize_root_folders(root_folders, facet)?;

    if normalized_roots.contains(&normalized_folder) {
        return Err(AppError::validation_refused(
            crate::title_delete::TitleDeleteReason::FolderIsRoot,
            format!(
                "refusing to delete title folder {} because it matches a configured root folder",
                normalized_folder.display()
            ),
        ));
    }

    if !path_is_under_any_root(&normalized_folder, &normalized_roots) {
        return Err(AppError::validation_refused(
            crate::title_delete::TitleDeleteReason::FolderOutsideRoots,
            format!(
                "refusing to delete title folder {} because it is outside the configured root folders",
                normalized_folder.display()
            ),
        ));
    }

    let roots = normalized_roots
        .iter()
        .map(path_to_stored_string)
        .collect::<Vec<_>>();
    // Failure to prepare a prefilter must fall through to the original exact check.
    let mut overlap =
        crate::folder_ownership::FolderOverlapKeys::from_roots(&raw_folder_path, &roots).ok();
    let mut exact = match &overlap {
        Some(keys) => keys.exact_comparison(&raw_folder_path),
        None => crate::folder_ownership::OverlapLeft::new(&raw_folder_path),
    };
    for tracked in other_titles {
        let needs_exact = overlap
            .as_mut()
            .map(|keys| keys.needs_exact_comparison(&tracked.folder_path))
            .unwrap_or(true);
        if needs_exact && exact.overlaps(&tracked.folder_path)? {
            return Err(AppError::validation_refused(
                crate::title_delete::TitleDeleteReason::FolderOverlapsTitle,
                format!(
                    "refusing to delete title folder {raw_folder_path} because it overlaps another title's recorded folder {} ({})",
                    tracked.title_name, tracked.folder_path
                ),
            ));
        }
    }

    let disk = Disk::process();
    // A share that is not connected, or gives no answer, has not lost the folder.
    let reading = crate::fs_safety::settled_reading_blocking(&normalized_folder)?;
    match reading.kind() {
        Some(EntryKind::Directory) => {}
        Some(EntryKind::Symlink) => {
            return Err(AppError::validation_refused(
                crate::title_delete::TitleDeleteReason::FolderIsSymlink,
                format!(
                    "refusing to delete title folder {} because it is a symlink",
                    normalized_folder.display()
                ),
            ));
        }
        Some(_) => {
            return Err(AppError::validation_refused(
                crate::title_delete::TitleDeleteReason::FolderNotDirectory,
                format!(
                    "refusing to delete title folder {} because it is not a directory",
                    normalized_folder.display()
                ),
            ));
        }
        None if reading.exists() == Some(false) => {
            return Ok(finalize_manifest(
                "title",
                &title_id,
                title_name,
                Vec::new(),
            ));
        }
        None => {
            return Err(AppError::Repository(format!(
                "failed to inspect title folder {}: it could not be read",
                normalized_folder.display()
            )));
        }
    }

    let resolved_folder = crate::folder_ownership::resolved_folder_identity(&normalized_folder)?;
    // A root that cannot be read, such as one on a drive that is unplugged,
    // is compared as spelled and does not refuse the delete. The folder being
    // deleted resolved just above and must still lie strictly inside a root.
    let resolved_roots = normalized_roots
        .iter()
        .map(|root| {
            crate::folder_ownership::resolved_folder_identity(root).unwrap_or_else(|_| root.clone())
        })
        .collect::<Vec<_>>();
    if !path_is_under_any_root(&resolved_folder, &resolved_roots)
        || resolved_roots.contains(&resolved_folder)
    {
        return Err(AppError::validation_refused(
            if resolved_roots.contains(&resolved_folder) {
                crate::title_delete::TitleDeleteReason::FolderIsRoot
            } else {
                crate::title_delete::TitleDeleteReason::FolderOutsideRoots
            },
            "resolved title folder is not strictly within its library root",
        ));
    }
    // A share resolves a path to its own spelling, so there the components a
    // resolved path would answer for are read for links instead.
    if let Some(root) =
        crate::fs_safety::most_specific_containing_root(&normalized_folder, &normalized_roots)
        && let Some(parent) = normalized_folder.parent()
    {
        crate::fs_safety::refuse_share_links_below_blocking(&root, parent)?;
    }
    let mut has_recorded_media = false;
    for path in &recorded_paths {
        let path = stored_path_to_path_buf(path);
        if disk.follow_blocking(&path).is(EntryKind::File)
            && path.starts_with(&normalized_folder)
            && (disk.canonicalize_blocking(&path))
                .is_ok_and(|path| path.starts_with(&resolved_folder))
        {
            let holder = path.parent().unwrap_or(&path);
            crate::fs_safety::refuse_share_links_below_blocking(&normalized_folder, holder)?;
            has_recorded_media = true;
            break;
        }
    }
    if !has_recorded_media {
        return Err(AppError::validation_refused(
            crate::title_delete::TitleDeleteReason::NoVerifiedMedia,
            "title folder has no verified recorded media, so nothing was deleted; rescan the title folder to record its files, then delete again",
        ));
    }

    let entries = collect_directory_manifest_entries(&normalized_folder)?;
    Ok(finalize_manifest("title", &title_id, title_name, entries))
}

fn build_media_file_delete_manifest(
    context: MediaFileDeleteContext,
) -> AppResult<UserDeleteManifest> {
    let mut paths = BTreeSet::new();
    let file_path = normalize_absolute_path(&stored_path_to_path_buf(&context.file_path))?;
    let nfo_path = file_path.with_extension("nfo");
    paths.insert(file_path.clone());
    paths.insert(nfo_path);

    for raw_path in context.subtitle_paths {
        let subtitle_path = normalize_absolute_path(&stored_path_to_path_buf(&raw_path))?;
        paths.insert(subtitle_path);
    }

    ensure_leaf_paths_within_roots(&paths, context.root_folders, context.facet, "media file")?;

    let entries = collect_leaf_manifest_entries(paths)?;
    // The entries are what was found on disk, so the file is missing when it
    // is not one of them.
    let media_files = if entries.iter().any(|entry| entry.path == file_path) {
        MediaFilesDeletePreview {
            recycled_count: 1,
            recycled_sample_paths: vec![file_path.display().to_string()],
            missing_count: 0,
        }
    } else {
        MediaFilesDeletePreview {
            missing_count: 1,
            ..Default::default()
        }
    };
    let mut manifest =
        finalize_manifest("media_file", &context.file_id, context.file_path, entries);
    manifest.media_files = Some(media_files);
    Ok(manifest)
}

fn build_subtitle_delete_manifest(context: SubtitleDeleteContext) -> AppResult<UserDeleteManifest> {
    let mut paths = BTreeSet::new();
    let subtitle_path = normalize_absolute_path(&stored_path_to_path_buf(&context.file_path))?;
    paths.insert(subtitle_path);

    ensure_leaf_paths_within_roots(&paths, context.root_folders, context.facet, "subtitle")?;

    let entries = collect_leaf_manifest_entries(paths)?;
    Ok(finalize_manifest(
        "subtitle",
        &context.subtitle_download_id,
        context.file_path,
        entries,
    ))
}

fn ensure_delete_context_roots_available(context: &UserDeleteContext) -> AppResult<()> {
    match context {
        UserDeleteContext::Title(context) => {
            let Some(folder_path) = context.folder_path.as_deref() else {
                return Ok(());
            };
            let roots =
                normalize_root_folders(context.root_folders.clone(), context.facet.clone())?;
            let path = normalize_absolute_path(&stored_path_to_path_buf(folder_path))?;
            crate::fs_safety::resolve_available_root_for_path(&path, &roots).map_err(|error| {
                match error {
                    // Title deletion has its own code for a folder outside the roots.
                    AppError::ValidationRefused {
                        message, reason, ..
                    } if crate::delete_refusal::DeleteRefusal::parse(reason)
                        == Some(crate::delete_refusal::DeleteRefusal::PathOutsideRoots) =>
                    {
                        AppError::validation_refused(
                            crate::title_delete::TitleDeleteReason::FolderOutsideRoots,
                            message,
                        )
                    }
                    error => crate::delete_refusal::classify_validation(
                        error,
                        crate::title_delete::TitleDeleteReason::RootUnavailable,
                    ),
                }
            })?;
            Ok(())
        }
        UserDeleteContext::MediaFile(context) => {
            let roots =
                normalize_root_folders(context.root_folders.clone(), context.facet.clone())?;
            let mut raw_paths = Vec::with_capacity(context.subtitle_paths.len() + 1);
            raw_paths.push(context.file_path.as_str());
            raw_paths.extend(context.subtitle_paths.iter().map(String::as_str));
            for raw_path in raw_paths {
                let path = normalize_absolute_path(&stored_path_to_path_buf(raw_path))?;
                crate::fs_safety::resolve_available_root_for_path(&path, &roots).map_err(
                    |error| {
                        crate::delete_refusal::classify_validation(
                            error,
                            crate::delete_refusal::DeleteRefusal::RootUnavailable,
                        )
                    },
                )?;
            }
            Ok(())
        }
        UserDeleteContext::Subtitle(context) => {
            let roots =
                normalize_root_folders(context.root_folders.clone(), context.facet.clone())?;
            let path = normalize_absolute_path(&stored_path_to_path_buf(&context.file_path))?;
            crate::fs_safety::resolve_available_root_for_path(&path, &roots).map_err(|error| {
                crate::delete_refusal::classify_validation(
                    error,
                    crate::delete_refusal::DeleteRefusal::RootUnavailable,
                )
            })?;
            Ok(())
        }
    }
}

/// Ensure every path lies inside one of the configured library root folders.
/// The title-folder delete flow applies additional folder-specific checks before
/// this guard. Fails closed when no roots resolve.
#[cfg(test)]
fn ensure_paths_within_roots(
    paths: &BTreeSet<PathBuf>,
    root_folders: Vec<RootFolderEntry>,
    facet: MediaFacet,
    label: &str,
) -> AppResult<()> {
    let normalized_roots = normalize_root_folders(root_folders, facet)?;
    for path in paths {
        if !path_is_under_any_root(path, &normalized_roots) {
            return Err(AppError::Validation(format!(
                "refusing to delete {label} {} because it is outside the configured root folders",
                path.display()
            )));
        }
    }
    Ok(())
}

/// Ensure every leaf delete target has a parent directory under a configured root.
/// This rejects root-equal media/subtitle paths even if the root path itself is a
/// regular file or symlink.
fn ensure_leaf_paths_within_roots(
    paths: &BTreeSet<PathBuf>,
    root_folders: Vec<RootFolderEntry>,
    facet: MediaFacet,
    label: &str,
) -> AppResult<()> {
    let normalized_roots = normalize_root_folders(root_folders, facet)?;
    for path in paths {
        let Some(parent) = path.parent() else {
            return Err(AppError::validation_refused(
                crate::LibraryReason::DeleteTargetParentRequired,
                format!(
                    "refusing to delete {label} {} because it has no parent directory",
                    path.display()
                ),
            ));
        };
        if path.file_name().is_none() || !path_is_under_any_root(parent, &normalized_roots) {
            return Err(AppError::validation_refused(
                crate::LibraryReason::DeleteTargetOutsideRoots,
                format!(
                    "refusing to delete {label} {} because it is outside the configured root folders",
                    path.display()
                ),
            ));
        }
    }
    Ok(())
}

fn path_is_under_root(path: &Path, root: &Path) -> bool {
    crate::recycle_bin::path_is_under_configured_root(path, root)
}

fn path_is_under_any_root(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path_is_under_root(path, root))
}

pub(crate) fn normalize_root_folders(
    root_folders: Vec<RootFolderEntry>,
    facet: MediaFacet,
) -> AppResult<Vec<PathBuf>> {
    let mut normalized = Vec::with_capacity(root_folders.len());
    for entry in root_folders {
        normalized.push(
            normalize_absolute_path(&stored_path_to_path_buf(&entry.path)).map_err(|error| {
                AppError::validation_refused(
                    crate::LibraryReason::ConfiguredRootFolderInvalid,
                    format!(
                        "configured {} root folder {} is invalid: {error}",
                        facet.as_str(),
                        entry.path
                    ),
                )
            })?,
        );
    }
    if normalized.is_empty() {
        return Err(AppError::validation_refused(
            crate::LibraryReason::NoRootFoldersUnavailable,
            format!(
                "no configured {} root folders are available for safe deletion",
                facet.as_str()
            ),
        ));
    }
    Ok(normalized)
}

fn normalize_absolute_path(path: &Path) -> AppResult<PathBuf> {
    if !path.is_absolute() {
        return Err(AppError::validation_refused(
            crate::LibraryReason::PathInvalid,
            format!("path must be absolute: {}", path.display()),
        ));
    }

    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(AppError::validation_refused(
                        crate::LibraryReason::PathCannotEscapeRoot,
                        format!("path cannot escape its root: {}", path.display()),
                    ));
                }
            }
            Component::Normal(segment) => normalized.push(segment),
        }
    }

    Ok(normalized)
}

fn collect_directory_manifest_entries(root: &Path) -> AppResult<Vec<DeleteManifestEntry>> {
    let mut file_entries = Vec::new();
    let mut directory_entries = Vec::new();
    walk_directory_entries(root, &mut file_entries, &mut directory_entries)?;

    file_entries.sort_by(|left, right| left.path.cmp(&right.path));
    directory_entries.sort_by(|left, right| {
        directory_depth(&right.path)
            .cmp(&directory_depth(&left.path))
            .then_with(|| left.path.cmp(&right.path))
    });
    file_entries.extend(directory_entries);
    Ok(file_entries)
}

fn walk_directory_entries(
    directory: &Path,
    file_entries: &mut Vec<DeleteManifestEntry>,
    directory_entries: &mut Vec<DeleteManifestEntry>,
) -> AppResult<()> {
    let disk = Disk::process();
    let failed = |error| match crate::fs_safety::share_failure(directory, error) {
        Ok(unread) => unread.into(),
        Err(error) => AppError::Repository(error.to_string()),
    };
    // On a local disk names only: each child is probed once below. A share's
    // listing already says what each child is.
    let listing_answers = disk.is_on_network_share(directory);
    let mut children = Vec::new();
    for child in disk.entries_blocking(directory, |_| true).map_err(failed)? {
        let listed = if listing_answers {
            Some(child.kind().map_err(failed)?)
        } else {
            None
        };
        children.push((child.into_path(), listed));
    }
    children.sort_by(|(left, _), (right, _)| left.cmp(right));

    for (path, listed) in children {
        let kind = match listed {
            Some(kind) => kind,
            None => known_kind(&path, disk.uncached_blocking(&path))?,
        };
        match kind {
            EntryKind::Symlink => {
                file_entries.push(DeleteManifestEntry {
                    path,
                    delete_kind: DeletePathKind::Symlink,
                    preview_category: Some(DeletePreviewCategory::Other),
                });
                continue;
            }
            EntryKind::Directory => {
                walk_directory_entries(&path, file_entries, directory_entries)?;
                continue;
            }
            EntryKind::File | EntryKind::Other => {}
        }

        file_entries.push(DeleteManifestEntry {
            path: path.clone(),
            delete_kind: DeletePathKind::File,
            preview_category: Some(classify_path_for_preview(&path)),
        });
    }

    directory_entries.push(DeleteManifestEntry {
        path: directory.to_path_buf(),
        delete_kind: DeletePathKind::Directory,
        preview_category: None,
    });

    Ok(())
}

fn collect_leaf_manifest_entries(paths: BTreeSet<PathBuf>) -> AppResult<Vec<DeleteManifestEntry>> {
    let mut entries = Vec::new();
    for path in paths {
        let reading = crate::fs_safety::settled_reading_blocking(&path)?;
        if reading.exists() == Some(false) {
            continue;
        }
        let kind = known_kind(&path, reading)?;
        if kind == EntryKind::Directory {
            return Err(AppError::validation_refused(
                crate::LibraryReason::DeleteTargetNotFile,
                format!(
                    "refusing to delete directory path {} from a single-file delete flow",
                    path.display()
                ),
            ));
        }
        entries.push(DeleteManifestEntry {
            path: path.clone(),
            delete_kind: if kind == EntryKind::Symlink {
                DeletePathKind::Symlink
            } else {
                DeletePathKind::File
            },
            preview_category: Some(if kind == EntryKind::Symlink {
                DeletePreviewCategory::Other
            } else {
                classify_path_for_preview(&path)
            }),
        });
    }
    Ok(entries)
}

/// The kind `reading` shows at `path`; an error when it shows none.
fn known_kind(path: &Path, reading: PathReading) -> AppResult<EntryKind> {
    reading.kind().ok_or_else(|| {
        AppError::Repository(format!(
            "failed to inspect filesystem entry {}: {}",
            path.display(),
            reading.absence()
        ))
    })
}

fn classify_path_for_preview(path: &Path) -> DeletePreviewCategory {
    if is_video_file(path) {
        DeletePreviewCategory::Media
    } else if is_subtitle_file(path) {
        DeletePreviewCategory::Subtitle
    } else if is_image_file(path) {
        DeletePreviewCategory::Image
    } else {
        DeletePreviewCategory::Other
    }
}

fn directory_depth(path: &Path) -> usize {
    path.components().count()
}

fn finalize_manifest(
    intent_kind: &str,
    target_id: &str,
    target_label: String,
    entries: Vec<DeleteManifestEntry>,
) -> UserDeleteManifest {
    let mut media_count = 0usize;
    let mut subtitle_count = 0usize;
    let mut image_count = 0usize;
    let mut other_count = 0usize;
    let mut directory_count = 0usize;

    for entry in &entries {
        match entry.preview_category {
            Some(DeletePreviewCategory::Media) => media_count += 1,
            Some(DeletePreviewCategory::Subtitle) => subtitle_count += 1,
            Some(DeletePreviewCategory::Image) => image_count += 1,
            Some(DeletePreviewCategory::Other) => other_count += 1,
            None => directory_count += 1,
        }
    }

    let fingerprint = build_delete_manifest_fingerprint(intent_kind, target_id, &entries);
    UserDeleteManifest {
        fingerprint,
        target_label,
        entries,
        media_count,
        subtitle_count,
        image_count,
        other_count,
        directory_count,
        media_files: None,
    }
}

pub(crate) fn aggregate_delete_title_previews(items: &[DeleteTitlePreviewResult]) -> DeletePreview {
    let mut total_file_count = 0i32;
    let mut media_count = 0i32;
    let mut subtitle_count = 0i32;
    let mut image_count = 0i32;
    let mut other_count = 0i32;
    let mut directory_count = 0i32;
    let mut requires_typed_confirmation = false;
    let mut sample_paths = Vec::new();
    let mut fingerprint_parts = vec!["intent:bulk_title_delete".to_string()];

    for item in items {
        fingerprint_parts.push(format!("title:{}", item.title_id));
        let Some(preview) = item.preview.as_ref() else {
            fingerprint_parts.push("preview:failed".to_string());
            continue;
        };
        fingerprint_parts.push(format!("preview:{}", preview.fingerprint));
        total_file_count += preview.total_file_count;
        media_count += preview.media_count;
        subtitle_count += preview.subtitle_count;
        image_count += preview.image_count;
        other_count += preview.other_count;
        directory_count += preview.directory_count;
        requires_typed_confirmation |= preview.requires_typed_confirmation;
        for path in &preview.sample_paths {
            if sample_paths.len() >= DELETE_PREVIEW_SAMPLE_PATH_LIMIT {
                break;
            }
            sample_paths.push(path.clone());
        }
    }

    if media_count as usize > LARGE_DELETE_MEDIA_THRESHOLD {
        requires_typed_confirmation = true;
    }

    DeletePreview {
        fingerprint: crate::helpers::blake3_identity_hex(
            crate::helpers::HashDomain::DeletePreview,
            fingerprint_parts.join("\n"),
        ),
        total_file_count,
        media_count,
        subtitle_count,
        image_count,
        other_count,
        directory_count,
        requires_typed_confirmation,
        typed_confirmation_prompt: requires_typed_confirmation
            .then(|| DELETE_TYPED_CONFIRMATION_PROMPT.to_string()),
        target_label: format!("{} selected titles", items.len()),
        sample_paths,
        linked_film: None,
        recycle_bin_enabled: None,
        media_files: None,
    }
}

/// What one file of a batch adds to its aggregate preview.
#[derive(Clone, Copy)]
enum AggregatedFile<'a> {
    Previewed(&'a DeletePreview),
    /// Its preview failed; the run records the file as failed.
    Failed,
    /// The batch leaves the file alone.
    Excluded(MediaFileDeletionExclusion),
}

/// Aggregate the per-file previews of a batch episode-file delete into one
/// preview.
fn aggregate_delete_episode_file_previews(
    items: &[DeleteEpisodeFilePreviewResult],
) -> DeletePreview {
    aggregate_file_previews(
        "bulk_episode_file_delete",
        format!("{} selected episode files", items.len()),
        items.iter().map(|item| {
            let part = match item.preview.as_ref() {
                Some(preview) => AggregatedFile::Previewed(preview),
                None => AggregatedFile::Failed,
            };
            (item.file_id.as_str(), part)
        }),
    )
}

/// Aggregate the previews of a bulk delete of chosen files. The recycle bin
/// counts as on only when it is on for every file that is part of the delete.
fn aggregate_delete_media_file_previews(items: &[DeleteMediaFilePreviewResult]) -> DeletePreview {
    let included = items
        .iter()
        .filter_map(|item| item.preview.as_ref())
        .collect::<Vec<_>>();
    let mut aggregate = aggregate_file_previews(
        "bulk_media_file_delete",
        format!("{} selected media files", included.len()),
        items.iter().map(|item| {
            let part = match (item.preview.as_ref(), item.exclusion) {
                (_, Some(reason)) => AggregatedFile::Excluded(reason),
                (Some(preview), None) => AggregatedFile::Previewed(preview),
                (None, None) => AggregatedFile::Failed,
            };
            (item.file_id.as_str(), part)
        }),
    );
    aggregate.recycle_bin_enabled = (!included.is_empty()).then(|| {
        included
            .iter()
            .all(|preview| preview.recycle_bin_enabled == Some(true))
    });
    aggregate
}

/// The fingerprint parts are sorted by file id so the result depends only on
/// the set of files, never on the order they were selected in.
fn aggregate_file_previews<'a>(
    intent: &str,
    target_label: String,
    files: impl Iterator<Item = (&'a str, AggregatedFile<'a>)>,
) -> DeletePreview {
    let mut total_file_count = 0i32;
    let mut media_count = 0i32;
    let mut subtitle_count = 0i32;
    let mut image_count = 0i32;
    let mut other_count = 0i32;
    let mut directory_count = 0i32;
    let mut requires_typed_confirmation = false;
    let mut media_files = MediaFilesDeletePreview::default();
    let mut sample_paths = Vec::new();

    let mut ordered = files.collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.0.cmp(right.0));
    let mut fingerprint_parts = Vec::with_capacity(ordered.len() + 1);
    fingerprint_parts.push(format!("intent:{intent}"));

    for (file_id, part) in ordered {
        match part {
            AggregatedFile::Previewed(preview) => {
                fingerprint_parts.push(format!("file:{file_id}\npreview:{}", preview.fingerprint));
                total_file_count += preview.total_file_count;
                media_count += preview.media_count;
                subtitle_count += preview.subtitle_count;
                image_count += preview.image_count;
                other_count += preview.other_count;
                if let Some(files) = preview.media_files.as_ref() {
                    media_files.add(files);
                }
                directory_count += preview.directory_count;
                requires_typed_confirmation |= preview.requires_typed_confirmation;
                for path in &preview.sample_paths {
                    if sample_paths.len() >= DELETE_PREVIEW_SAMPLE_PATH_LIMIT {
                        break;
                    }
                    sample_paths.push(path.clone());
                }
            }
            AggregatedFile::Failed => {
                fingerprint_parts.push(format!("file:{file_id}\npreview:failed"));
            }
            AggregatedFile::Excluded(reason) => {
                fingerprint_parts.push(format!("file:{file_id}\nexcluded:{}", reason.as_str()));
            }
        }
    }

    if media_count as usize > LARGE_DELETE_MEDIA_THRESHOLD {
        requires_typed_confirmation = true;
    }

    DeletePreview {
        fingerprint: crate::helpers::blake3_identity_hex(
            crate::helpers::HashDomain::DeletePreview,
            fingerprint_parts.join("\n"),
        ),
        total_file_count,
        media_count,
        subtitle_count,
        image_count,
        other_count,
        directory_count,
        requires_typed_confirmation,
        typed_confirmation_prompt: requires_typed_confirmation
            .then(|| DELETE_TYPED_CONFIRMATION_PROMPT.to_string()),
        target_label,
        sample_paths,
        linked_film: None,
        recycle_bin_enabled: None,
        media_files: Some(media_files),
    }
}

fn build_delete_manifest_fingerprint(
    intent_kind: &str,
    target_id: &str,
    entries: &[DeleteManifestEntry],
) -> String {
    let mut payload = vec![
        format!("intent:{intent_kind}"),
        format!("target:{target_id}"),
    ];
    payload.extend(entries.iter().map(|entry| {
        let category = entry
            .preview_category
            .map(DeletePreviewCategory::as_str)
            .unwrap_or("directory");
        format!(
            "{}:{category}:{}",
            entry.delete_kind.as_str(),
            entry.path.display()
        )
    }));
    crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::DeletePreview,
        payload.join("\n"),
    )
}

/// Check a client-supplied confirmation against an aggregate delete preview:
/// the fingerprint must still match the recomputed preview, and a preview that
/// crossed the large-delete threshold must carry the typed confirmation. Uses
/// the same messages as the single-target `validate_delete_context` path.
pub(crate) fn ensure_aggregate_delete_confirmation(
    preview: &DeletePreview,
    preview_fingerprint: &str,
    typed_confirmation: Option<&str>,
) -> AppResult<()> {
    if preview.fingerprint != preview_fingerprint {
        return Err(AppError::validation_refused(
            crate::delete_refusal::DeleteRefusal::PreviewStale,
            "delete preview is stale; refresh the delete dialog and confirm again",
        ));
    }

    if preview.requires_typed_confirmation
        && typed_confirmation.unwrap_or_default().trim() != DELETE_TYPED_CONFIRMATION_VALUE
    {
        return Err(AppError::validation_refused(
            crate::delete_refusal::DeleteRefusal::TypedConfirmationRequired,
            format!("typed confirmation is required; enter {DELETE_TYPED_CONFIRMATION_VALUE}"),
        ));
    }

    Ok(())
}

async fn apply_delete_manifest(manifest: &UserDeleteManifest) -> AppResult<()> {
    for entry in &manifest.entries {
        delete_single_path(entry).await.map_err(|error| {
            AppError::Repository(format!(
                "failed to delete {}: {error}",
                entry.path.display()
            ))
        })?;
    }

    Ok(())
}

async fn delete_single_path(entry: &DeleteManifestEntry) -> AppResult<()> {
    match entry.delete_kind {
        DeletePathKind::File => crate::fs_safety::remove_file_safely(&entry.path).await,
        DeletePathKind::Directory => crate::fs_safety::remove_dir_safely(&entry.path).await,
        DeletePathKind::Symlink => match crate::fs_safety::remove_file_safely(&entry.path).await {
            Ok(()) => Ok(()),
            Err(remove_file_error) => crate::fs_safety::remove_dir_safely(&entry.path)
                .await
                .map_err(|remove_dir_error| {
                    AppError::Repository(format!("{remove_file_error}; {remove_dir_error}"))
                }),
        },
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use crate::disk::test_support::{CallRefusal, LostAnswer, ShareCall, TestShare};

    /// A planned file is held to the record its plan took of it, whatever
    /// number the volume gives it later: a file of the recorded length and
    /// time still holds. Different bytes, a plan an earlier build wrote, and
    /// a missing file are all refused.
    #[tokio::test]
    async fn a_policy_proof_holds_a_file_to_its_record_and_not_its_number() {
        let temp = tempfile::tempdir().expect("tempdir");
        let path = temp.path().join("Synthetic Movie.mkv");
        std::fs::write(&path, b"planned synthetic bytes").expect("write file");
        let proof = policy_path_proof(&path, DeletePathKind::File)
            .await
            .expect("proof");
        assert!(proof.starts_with(POLICY_RECORD_PROOF), "{proof}");
        assert!(policy_proof_is_current(&proof));

        let modified = std::fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .expect("fixture time");
        let twin = temp.path().join("twin.mkv");
        std::fs::write(&twin, b"planned synthetic bytes").expect("write twin");
        std::fs::File::options()
            .write(true)
            .open(&twin)
            .and_then(|file| file.set_modified(modified))
            .expect("keep the recorded time");
        std::fs::rename(&twin, &path).expect("renumber file");
        assert!(policy_path_still_holds(&path, DeletePathKind::File, &proof).await);

        std::fs::write(&path, b"replaced bytes").expect("replace file");
        assert!(!policy_path_still_holds(&path, DeletePathKind::File, &proof).await);

        // Forms earlier builds stored: length, time, link flag and numbers,
        // and a whole-file hash. Neither holds; each marks its plan to be
        // prepared again.
        for stored in [
            "23:Ok(SystemTime { tv_sec: 1, tv_nsec: 0 }):false:16777220:4242",
            "content:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
        ] {
            let earlier: PolicyDeletePathProof = serde_json::from_value(serde_json::json!({
                "path": path,
                "proof": stored,
            }))
            .expect("an earlier plan loads");
            assert!(!policy_path_still_holds(&path, DeletePathKind::File, &earlier.proof).await);
            let plan = PolicyMediaFileDeletePlan {
                fingerprint: "synthetic".into(),
                paths: vec![earlier],
            };
            assert!(plan.needs_preparing_again(), "{stored}");
        }

        std::fs::remove_file(&path).expect("remove file");
        assert!(!policy_path_still_holds(&path, DeletePathKind::File, &proof).await);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_policy_proof_holds_a_link_to_its_target() {
        let temp = tempfile::tempdir().expect("tempdir");
        let link = temp.path().join("Synthetic Movie.mkv");
        std::os::unix::fs::symlink("/synthetic/target-a.mkv", &link).expect("link");
        let proof = policy_path_proof(&link, DeletePathKind::Symlink)
            .await
            .expect("proof");
        assert!(policy_path_still_holds(&link, DeletePathKind::Symlink, &proof).await);
        assert!(!policy_path_still_holds(&link, DeletePathKind::File, &proof).await);

        std::fs::remove_file(&link).expect("remove link");
        std::os::unix::fs::symlink("/synthetic/target-b.mkv", &link).expect("relink");
        assert!(!policy_path_still_holds(&link, DeletePathKind::Symlink, &proof).await);
    }

    #[test]
    fn recycle_bin_state_round_trips_through_the_fingerprint() {
        for enabled in [true, false] {
            let fingerprint = fingerprint_with_recycle_bin_state("abc123", enabled);
            assert_eq!(
                split_recycle_bin_state(&fingerprint).unwrap(),
                ("abc123", enabled)
            );
        }
        let error = split_recycle_bin_state("abc123").unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code())
        );
    }

    #[test]
    fn disposal_is_refused_when_the_bin_changed_or_is_off_for_a_recycle() {
        use MediaFileDisposal::{Permanent, Recycle};
        for disposal in [Permanent, Recycle] {
            for (previewed, enabled) in [(true, false), (false, true)] {
                assert_eq!(
                    ensure_disposal_allowed(Some(previewed), enabled, disposal)
                        .unwrap_err()
                        .validation_reason(),
                    Some(crate::delete_refusal::DeleteRefusal::RecycleBinChanged.code())
                );
            }
        }
        for previewed in [Some(false), None] {
            assert_eq!(
                ensure_disposal_allowed(previewed, false, Recycle)
                    .unwrap_err()
                    .validation_reason(),
                Some(crate::delete_refusal::DeleteRefusal::RecycleBinDisabled.code())
            );
        }
        ensure_disposal_allowed(Some(false), false, Permanent).unwrap();
        ensure_disposal_allowed(Some(true), true, Permanent).unwrap();
        ensure_disposal_allowed(Some(true), true, Recycle).unwrap();
        ensure_disposal_allowed(None, true, Recycle).unwrap();
        assert_eq!(MediaFileDisposal::default(), Permanent);
    }

    fn test_root_entry(path: &Path) -> RootFolderEntry {
        RootFolderEntry {
            path: path_to_stored_string(path),
            is_default: true,
        }
    }

    fn multi_disc_context(root: &Path) -> TitleDeleteContext {
        let folder = root.join("Movie");
        let mut recorded_paths = Vec::new();
        for disc in ["Disc 1", "Disc 2"] {
            let media = folder.join(disc).join("movie.mkv");
            std::fs::create_dir_all(media.parent().unwrap()).unwrap();
            std::fs::write(&media, b"owned media").unwrap();
            recorded_paths.push(path_to_stored_string(&media));
        }
        TitleDeleteContext {
            title_id: "movie".into(),
            title_name: "Movie".into(),
            facet: MediaFacet::Movie,
            folder_path: Some(path_to_stored_string(&folder)),
            root_folders: vec![test_root_entry(root)],
            other_titles: vec![],
            recorded_paths,
        }
    }

    #[tokio::test]
    async fn owned_multi_disc_delete_removes_only_selected_title() {
        let root = tempfile::tempdir().unwrap();
        let context = multi_disc_context(root.path());
        let sibling = root.path().join("Other/movie.mkv");
        std::fs::create_dir_all(sibling.parent().unwrap()).unwrap();
        std::fs::write(&sibling, b"unrelated").unwrap();
        let folder = root.path().join("Movie");
        let manifest = build_title_delete_manifest(context.clone()).unwrap();
        ensure_owned_title_delete_boundary(&context, &folder, &[], &manifest)
            .await
            .unwrap();
        assert_eq!(manifest.to_preview().media_count, 2);
        apply_delete_manifest(&manifest).await.unwrap();
        assert!(!folder.exists());
        assert_eq!(std::fs::read(sibling).unwrap(), b"unrelated");
    }

    fn share_title_context(share: &TestShare) -> TitleDeleteContext {
        for (below, bytes) in [
            ("library/Movie/Disc 1/movie.mkv", b"owned media".as_slice()),
            ("library/Movie/Disc 2/movie.mkv", b"owned media"),
            ("library/Movie/movie.nfo", b"details"),
            ("library/Other/movie.mkv", b"unrelated"),
            ("elsewhere/movie.mkv", b"unrelated"),
        ] {
            share.put_file(below, bytes);
        }
        let recorded = |disc: &str| {
            path_to_stored_string(share.path(&format!("library/Movie/{disc}/movie.mkv")))
        };
        TitleDeleteContext {
            title_id: "movie".into(),
            title_name: "Movie".into(),
            facet: MediaFacet::Movie,
            folder_path: Some(path_to_stored_string(share.path("library/Movie"))),
            root_folders: vec![test_root_entry(&share.path("library"))],
            other_titles: vec![],
            recorded_paths: vec![recorded("Disc 1"), recorded("Disc 2")],
        }
    }

    fn assert_share_title_neighbours(share: &TestShare) {
        for below in ["library/Other/movie.mkv", "elsewhere/movie.mkv"] {
            assert_eq!(
                share.file_bytes(below).as_deref(),
                Some(b"unrelated".as_slice()),
                "{below}"
            );
        }
    }

    async fn delete_share_title(context: TitleDeleteContext) -> AppResult<()> {
        let manifest =
            run_blocking_delete_check(move || build_title_delete_manifest(context)).await?;
        apply_delete_manifest(&manifest).await
    }

    #[tokio::test]
    async fn a_title_folder_on_a_share_is_deleted_and_nothing_beside_it() {
        let share = TestShare::mount();
        let context = share_title_context(&share);
        share.reset_calls();
        let planned = context.clone();
        let manifest = run_blocking_delete_check(move || build_title_delete_manifest(planned))
            .await
            .unwrap();
        // One listing per folder answers for every file in it.
        assert_eq!(share.calls(ShareCall::List), 3);
        // However many files there are: the folder five times and its root four
        // (the overlap keys and the containment check resolve both, and the
        // folder is inspected once), the recorded file twice, and the disc
        // folder it is in once.
        assert_eq!(share.calls(ShareCall::Stat), 12);
        assert_eq!(manifest.entries.len() - manifest.directory_count, 3);
        assert_eq!(manifest.media_count, 2);

        share.reset_calls();
        apply_delete_manifest(&manifest).await.unwrap();
        assert_eq!(share.calls(ShareCall::RemoveFile), 3);
        assert_eq!(share.calls(ShareCall::RemoveFolder), 3);
        assert_eq!(share.total_calls(), 6);
        assert_eq!(share.names("library/Movie"), None);
        assert_share_title_neighbours(&share);
    }

    #[tokio::test]
    async fn a_share_without_an_answer_has_not_lost_a_title_folder() {
        for (refusal, code) in [
            (
                CallRefusal::AccessDenied,
                crate::FsSafetyReason::NetworkShareAccessDenied.code(),
            ),
            (
                CallRefusal::TimedOut,
                crate::FsSafetyReason::NetworkShareUnreachable.code(),
            ),
        ] {
            for call in [ShareCall::Stat, ShareCall::List] {
                let share = TestShare::mount();
                let context = share_title_context(&share);
                share.reset_calls();
                share.refuse(call, Some(refusal));
                let error = delete_share_title(context).await.unwrap_err();
                share.refuse(call, None);
                assert_eq!(error.reason(), Some(code), "{call:?}");
                assert_eq!(share.calls(ShareCall::RemoveFile), 0);
                assert_eq!(share.calls(ShareCall::RemoveFolder), 0);
                assert!(share.file_bytes("library/Movie/movie.nfo").is_some());
            }
        }

        let share = TestShare::mount();
        let mut context = share_title_context(&share);
        let absent = Path::new("/smb/fixture-absent.invalid/media");
        context.folder_path = Some(path_to_stored_string(absent.join("Movie")));
        context.root_folders = vec![test_root_entry(absent)];
        let error = delete_share_title(context).await.unwrap_err();
        assert_eq!(
            error.reason(),
            Some(crate::FsSafetyReason::NetworkShareNotConnected.code())
        );
    }

    #[tokio::test]
    async fn a_title_folder_already_gone_from_a_share_deletes_nothing() {
        let share = TestShare::mount();
        let mut context = share_title_context(&share);
        context.folder_path = Some(path_to_stored_string(share.path("library/Gone")));
        share.reset_calls();
        delete_share_title(context).await.unwrap();
        // The overlap keys ask for the folder once and its root four times,
        // the inspection for the folder once more; nothing is changed.
        assert_eq!(share.calls(ShareCall::Stat), 6);
        assert_eq!(share.total_calls(), 6);
        assert_share_title_neighbours(&share);
        assert!(share.file_bytes("library/Movie/movie.nfo").is_some());
    }

    #[tokio::test]
    async fn a_title_folder_on_a_share_without_its_recorded_media_is_kept() {
        let share = TestShare::mount();
        let mut context = share_title_context(&share);
        context.recorded_paths = vec![path_to_stored_string(share.path("elsewhere/movie.mkv"))];
        let error = delete_share_title(context).await.unwrap_err();
        assert_eq!(
            error.reason(),
            Some(crate::title_delete::TitleDeleteReason::NoVerifiedMedia.code())
        );
        assert!(share.file_bytes("library/Movie/movie.nfo").is_some());
        assert_share_title_neighbours(&share);
    }

    /// Whichever call loses the connection, only the title's own files go,
    /// and success is said only when all of them did.
    #[tokio::test]
    async fn a_title_delete_touches_nothing_else_whichever_answer_a_share_loses() {
        let share = TestShare::mount();
        let context = share_title_context(&share);
        share.reset_calls();
        delete_share_title(context).await.unwrap();
        let calls = u32::try_from(share.total_calls()).unwrap();
        for nth in 1..=calls {
            for when in [LostAnswer::BeforeItRan, LostAnswer::AfterItRan] {
                let share = TestShare::mount();
                let context = share_title_context(&share);
                share.lose_connection_at(nth, when);
                let deleted = delete_share_title(context).await;
                if deleted.is_ok() {
                    assert_eq!(share.names("library/Movie"), None, "{when:?} {nth}");
                }
                assert_share_title_neighbours(&share);
            }
        }
    }

    /// A single-file delete on a share: the file goes, and a share that does
    /// not answer for one of its paths deletes nothing.
    #[tokio::test]
    async fn a_media_file_on_a_share_is_deleted_alone() {
        let share = TestShare::mount();
        share_title_context(&share);
        let context = MediaFileDeleteContext {
            title_id: "movie".into(),
            file_id: "file".into(),
            file_path: path_to_stored_string(share.path("library/Movie/Disc 1/movie.mkv")),
            subtitle_paths: vec![],
            root_folders: vec![test_root_entry(&share.path("library"))],
            facet: MediaFacet::Movie,
        };
        share.refuse(ShareCall::Stat, Some(CallRefusal::TimedOut));
        let planned = context.clone();
        let error = run_blocking_delete_check(move || build_media_file_delete_manifest(planned))
            .await
            .unwrap_err();
        share.refuse(ShareCall::Stat, None);
        assert_eq!(
            error.reason(),
            Some(crate::FsSafetyReason::NetworkShareUnreachable.code())
        );

        let manifest = run_blocking_delete_check(move || build_media_file_delete_manifest(context))
            .await
            .unwrap();
        apply_delete_manifest(&manifest).await.unwrap();
        assert_eq!(share.file_bytes("library/Movie/Disc 1/movie.mkv"), None);
        for kept in ["library/Movie/Disc 2/movie.mkv", "library/Movie/movie.nfo"] {
            assert!(share.file_bytes(kept).is_some(), "{kept}");
        }
        assert_share_title_neighbours(&share);
    }

    /// Only a movie's own files may sit in folders that read as nested
    /// titles; the same layout under a series or anime title is refused.
    #[tokio::test]
    async fn only_a_movie_delete_accepts_owned_nested_media_folders() {
        let mut accepted = Vec::new();
        for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
            let root = tempfile::tempdir().unwrap();
            let mut context = TitleDeleteContext {
                facet,
                ..multi_disc_context(root.path())
            };
            let folder = root.path().join("Movie");
            // A folder that reads as another title, unlike the disc folders.
            let nested = folder.join("Other Title/movie.mkv");
            std::fs::create_dir_all(nested.parent().unwrap()).unwrap();
            std::fs::write(&nested, b"owned media").unwrap();
            context.recorded_paths.push(path_to_stored_string(&nested));
            let manifest = build_title_delete_manifest(context.clone()).unwrap();
            accepted.push(
                ensure_owned_title_delete_boundary(&context, &folder, &[], &manifest)
                    .await
                    .is_ok(),
            );
            for path in context.recorded_paths {
                assert_eq!(std::fs::read(path).unwrap(), b"owned media");
            }
        }
        assert_eq!(accepted, [true, false, false]);
    }

    #[test]
    fn a_title_folder_is_implied_above_a_movie_disc_or_an_episodic_season() {
        let implied = |path: &str| {
            [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime].map(|facet| {
                path_to_stored_string(
                    implied_title_folder(&facet, &[path.to_string()], &[]).unwrap(),
                )
            })
        };
        assert_eq!(
            implied("/media/Lantern/BDMV/STREAM/00001.m2ts"),
            [
                "/media/Lantern",
                "/media/Lantern/BDMV/STREAM",
                "/media/Lantern/BDMV/STREAM"
            ]
        );
        assert_eq!(
            implied("/media/Lantern/Season 1/Lantern.mkv"),
            [
                "/media/Lantern/Season 1",
                "/media/Lantern",
                "/media/Lantern"
            ]
        );
    }

    #[tokio::test]
    async fn owned_series_delete_accepts_conventional_season_folder() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Show");
        let media = folder.join("Series 1/Show.S01E01.mkv");
        std::fs::create_dir_all(media.parent().unwrap()).unwrap();
        std::fs::write(&media, b"owned media").unwrap();
        let context = TitleDeleteContext {
            title_id: "show".into(),
            title_name: "Show".into(),
            facet: MediaFacet::Series,
            folder_path: Some(path_to_stored_string(&folder)),
            root_folders: vec![test_root_entry(root.path())],
            other_titles: vec![],
            recorded_paths: vec![path_to_stored_string(&media)],
        };
        let patterns =
            [
                crate::library::rename::episode_folder_discovery_pattern("Arc {season:00}")
                    .unwrap(),
            ];
        let manifest = build_title_delete_manifest(context.clone()).unwrap();
        ensure_owned_title_delete_boundary(&context, &folder, &patterns, &manifest)
            .await
            .unwrap();
        assert_eq!(manifest.to_preview().media_count, 1);
        assert_eq!(std::fs::read(media).unwrap(), b"owned media");
    }

    #[tokio::test]
    async fn owned_multi_disc_delete_rejects_unrecorded_nested_media() {
        let root = tempfile::tempdir().unwrap();
        let context = multi_disc_context(root.path());
        let folder = root.path().join("Movie");
        // `Other` is an extras folder; use a folder that reads as another title.
        let unowned = folder.join("Other Title/movie.mkv");
        std::fs::create_dir_all(unowned.parent().unwrap()).unwrap();
        std::fs::write(&unowned, b"unowned").unwrap();
        let manifest = build_title_delete_manifest(context.clone()).unwrap();
        let error = ensure_owned_title_delete_boundary(&context, &folder, &[], &manifest)
            .await
            .expect_err("nested title must be refused");
        assert!(
            error.to_string().contains("directly holds its media"),
            "{error}"
        );
        assert_eq!(std::fs::read(unowned).unwrap(), b"unowned");
        for path in context.recorded_paths {
            assert!(stored_path_to_path_buf(&path).exists());
        }
    }

    #[test]
    fn owned_multi_disc_delete_rejects_overlapping_title_and_root() {
        let root = tempfile::tempdir().unwrap();
        let mut context = multi_disc_context(root.path());
        context.other_titles.push(TrackedTitleFolder {
            title_id: "other".into(),
            title_name: "Other".into(),
            folder_path: path_to_stored_string(root.path().join("Movie/Disc 1")),
        });
        assert!(build_title_delete_manifest(context.clone()).is_err());
        context.other_titles.clear();
        context.root_folders = vec![test_root_entry(&root.path().join("Movie"))];
        assert!(build_title_delete_manifest(context.clone()).is_err());
        for path in context.recorded_paths {
            assert!(stored_path_to_path_buf(&path).exists());
        }
    }

    /// Another root of the library and another title's folder under it cannot
    /// be read. The delete goes ahead, and takes only the selected title.
    #[cfg(unix)]
    #[tokio::test]
    async fn owned_delete_is_not_refused_by_an_unreadable_root_or_other_title() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("library");
        std::fs::create_dir(&root).unwrap();
        // A link that cannot be followed: nothing at or below it can be read.
        let dead = temp.path().join("dead");
        std::os::unix::fs::symlink(&dead, &dead).unwrap();
        let mut context = multi_disc_context(&root);
        context.root_folders.push(RootFolderEntry {
            path: path_to_stored_string(&dead),
            is_default: false,
        });
        context.other_titles.push(TrackedTitleFolder {
            title_id: "other".into(),
            title_name: "Other".into(),
            folder_path: path_to_stored_string(dead.join("Other")),
        });
        let sibling = root.join("Other/movie.mkv");
        std::fs::create_dir_all(sibling.parent().unwrap()).unwrap();
        std::fs::write(&sibling, b"unrelated").unwrap();
        let folder = root.join("Movie");
        let manifest = build_title_delete_manifest(context.clone()).unwrap();
        ensure_owned_title_delete_boundary(&context, &folder, &[], &manifest)
            .await
            .unwrap();
        assert_eq!(manifest.to_preview().media_count, 2);
        apply_delete_manifest(&manifest).await.unwrap();
        assert!(!folder.exists());
        assert_eq!(std::fs::read(sibling).unwrap(), b"unrelated");
        assert!(std::fs::symlink_metadata(&dead).is_ok());

        // A title recorded inside the folder still refuses the delete, even
        // where its own folder cannot be read.
        let mut context = multi_disc_context(&root);
        let inner = folder.join("Disc 1/Dead");
        std::os::unix::fs::symlink(&inner, &inner).unwrap();
        context.other_titles.push(TrackedTitleFolder {
            title_id: "other".into(),
            title_name: "Other".into(),
            folder_path: path_to_stored_string(inner.join("Other")),
        });
        let error = build_title_delete_manifest(context.clone()).unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(crate::title_delete::TitleDeleteReason::FolderOverlapsTitle.code())
        );
        for path in context.recorded_paths {
            assert!(stored_path_to_path_buf(&path).exists());
        }
    }

    #[cfg(unix)]
    #[test]
    fn owned_multi_disc_delete_rejects_linked_title_folder() {
        let root = tempfile::tempdir().unwrap();
        let mut context = multi_disc_context(root.path());
        let linked = root.path().join("Linked");
        std::os::unix::fs::symlink(root.path().join("Movie"), &linked).unwrap();
        context.folder_path = Some(path_to_stored_string(&linked));
        assert!(build_title_delete_manifest(context.clone()).is_err());
        for path in context.recorded_paths {
            assert!(stored_path_to_path_buf(&path).exists());
        }
    }

    #[test]
    fn disc_companions_and_probe_only_suffixes_are_not_delete_media() {
        for path in ["/m/Movie/VIDEO_TS/VIDEO_TS.IFO", "/m/Movie/clip.mts"] {
            assert!(matches!(
                classify_path_for_preview(Path::new(path)),
                DeletePreviewCategory::Other
            ));
        }
        assert!(matches!(
            classify_path_for_preview(Path::new("/m/Movie/VIDEO_TS/VTS_01_1.VOB")),
            DeletePreviewCategory::Media
        ));
    }

    #[test]
    fn deletion_requires_stored_ownership_without_inferring_a_bucket() {
        assert!(required_title_delete_folder(None).is_err());
        assert!(required_title_delete_folder(Some("  ".into())).is_err());
        assert_eq!(
            required_title_delete_folder(Some("/data/movies/E/Example".into())).unwrap(),
            "/data/movies/E/Example"
        );
    }

    #[test]
    fn ensure_paths_within_roots_accepts_paths_under_a_root() {
        let root_folders = vec![RootFolderEntry {
            path: "/data/anime".to_string(),
            is_default: true,
        }];
        let mut paths = BTreeSet::new();
        paths.insert(PathBuf::from(
            "/data/anime/Emberfall/Season 01/Emberfall - S01E01.mkv",
        ));
        paths.insert(PathBuf::from(
            "/data/anime/Emberfall/Season 01/Emberfall - S01E01.srt",
        ));

        ensure_paths_within_roots(&paths, root_folders, MediaFacet::Anime, "media file")
            .expect("paths inside the configured root must be accepted");
    }

    #[test]
    fn ensure_paths_within_roots_rejects_path_outside_roots() {
        let root_folders = vec![RootFolderEntry {
            path: "/data/anime".to_string(),
            is_default: true,
        }];
        let mut paths = BTreeSet::new();
        paths.insert(PathBuf::from("/etc/passwd"));

        let result =
            ensure_paths_within_roots(&paths, root_folders, MediaFacet::Anime, "media file");
        assert!(
            matches!(
                result,
                Err(AppError::Validation(_)
                    | AppError::ValidationRefused { .. }
                    | AppError::ValidationRefusedWithCount { .. })
            ),
            "a path outside all configured roots must be refused"
        );
    }

    #[test]
    fn ensure_paths_within_roots_rejects_sibling_prefix_path() {
        // `/data/anime-secret` must NOT be considered inside `/data/anime`.
        let root_folders = vec![RootFolderEntry {
            path: "/data/anime".to_string(),
            is_default: true,
        }];
        let mut paths = BTreeSet::new();
        paths.insert(PathBuf::from("/data/anime-secret/Show/file.mkv"));

        let result =
            ensure_paths_within_roots(&paths, root_folders, MediaFacet::Anime, "media file");
        assert!(
            matches!(
                result,
                Err(AppError::Validation(_)
                    | AppError::ValidationRefused { .. }
                    | AppError::ValidationRefusedWithCount { .. })
            ),
            "component-wise containment must reject sibling-prefix paths"
        );
    }

    #[test]
    fn ensure_paths_within_roots_fails_closed_with_no_roots() {
        let mut paths = BTreeSet::new();
        paths.insert(PathBuf::from("/data/anime/Show/file.mkv"));

        let result = ensure_paths_within_roots(&paths, Vec::new(), MediaFacet::Anime, "media file");
        assert!(
            result.is_err(),
            "no configured roots must fail closed rather than allowing deletion"
        );
    }

    #[test]
    fn ensure_leaf_paths_within_roots_accepts_file_parent_under_root() {
        let root_folders = vec![RootFolderEntry {
            path: "/data/anime".to_string(),
            is_default: true,
        }];
        let mut paths = BTreeSet::new();
        paths.insert(PathBuf::from("/data/anime/Show/file.mkv"));
        paths.insert(PathBuf::from("/data/anime/Show/file.srt"));

        ensure_leaf_paths_within_roots(&paths, root_folders, MediaFacet::Anime, "media file")
            .expect("leaf files under a configured root must be accepted");
    }

    #[test]
    fn ensure_leaf_paths_within_roots_rejects_root_path() {
        let root_folders = vec![RootFolderEntry {
            path: "/data/anime".to_string(),
            is_default: true,
        }];
        let mut paths = BTreeSet::new();
        paths.insert(PathBuf::from("/data/anime"));

        let result =
            ensure_leaf_paths_within_roots(&paths, root_folders, MediaFacet::Anime, "media file");
        assert!(
            result.is_err(),
            "leaf delete containment must reject a path equal to the configured root"
        );
    }

    #[test]
    fn ensure_leaf_paths_within_roots_rejects_sibling_prefix_path() {
        let root_folders = vec![RootFolderEntry {
            path: "/data/anime".to_string(),
            is_default: true,
        }];
        let mut paths = BTreeSet::new();
        paths.insert(PathBuf::from("/data/anime-secret/file.mkv"));

        let result =
            ensure_leaf_paths_within_roots(&paths, root_folders, MediaFacet::Anime, "subtitle");
        assert!(
            result.is_err(),
            "leaf delete containment must reject sibling-prefix paths"
        );
    }

    #[test]
    fn media_file_manifest_includes_nfo_and_tracked_subtitles_but_not_plexmatch() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let title_dir = tempdir.path().join("Show");
        std::fs::create_dir(&title_dir).expect("create title dir");
        let media_path = title_dir.join("Episode.mkv");
        let nfo_path = title_dir.join("Episode.nfo");
        let subtitle_path = title_dir.join("Episode.en.srt");
        let plexmatch_path = title_dir.join(".plexmatch");
        std::fs::write(&media_path, b"media").expect("write media");
        std::fs::write(&nfo_path, b"metadata").expect("write nfo");
        std::fs::write(&subtitle_path, b"subtitle").expect("write subtitle");
        std::fs::write(&plexmatch_path, b"title metadata").expect("write plexmatch");

        let manifest = build_media_file_delete_manifest(MediaFileDeleteContext {
            title_id: "title-1".to_string(),
            file_id: "file-1".to_string(),
            file_path: path_to_stored_string(&media_path),
            subtitle_paths: vec![path_to_stored_string(&subtitle_path)],
            root_folders: vec![test_root_entry(tempdir.path())],
            facet: MediaFacet::Anime,
        })
        .expect("build manifest");

        let paths: BTreeSet<_> = manifest.entries.iter().map(|entry| &entry.path).collect();
        assert!(paths.contains(&media_path));
        assert!(paths.contains(&nfo_path));
        assert!(paths.contains(&subtitle_path));
        assert!(!paths.contains(&plexmatch_path));

        // A permanent delete removes all three; a recycle moves the media file.
        let preview = manifest.to_preview();
        assert_eq!(preview.total_file_count, 3);
        assert_eq!(
            preview.media_files,
            Some(MediaFilesDeletePreview {
                recycled_count: 1,
                recycled_sample_paths: vec![media_path.display().to_string()],
                missing_count: 0,
            })
        );
    }

    #[test]
    fn a_media_file_missing_on_disk_is_counted_and_recycles_nothing() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let title_dir = tempdir.path().join("Show");
        std::fs::create_dir(&title_dir).expect("create title dir");
        std::fs::write(title_dir.join("Episode.nfo"), b"metadata").expect("write nfo");

        let preview = build_media_file_delete_manifest(MediaFileDeleteContext {
            title_id: "title-1".to_string(),
            file_id: "file-1".to_string(),
            file_path: path_to_stored_string(title_dir.join("Episode.mkv")),
            subtitle_paths: Vec::new(),
            root_folders: vec![test_root_entry(tempdir.path())],
            facet: MediaFacet::Anime,
        })
        .expect("build manifest")
        .to_preview();

        assert_eq!(preview.total_file_count, 1);
        assert_eq!(
            preview.media_files,
            Some(MediaFilesDeletePreview {
                missing_count: 1,
                ..Default::default()
            })
        );
    }

    #[test]
    fn title_folder_manifest_includes_plexmatch_from_directory_walk() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let title_dir = tempdir.path().join("Show");
        std::fs::create_dir(&title_dir).expect("create title dir");
        let media_path = title_dir.join("Episode.mkv");
        let plexmatch_path = title_dir.join(".plexmatch");
        std::fs::write(&media_path, b"media").expect("write media");
        std::fs::write(&plexmatch_path, b"title metadata").expect("write plexmatch");

        let manifest = build_title_delete_manifest(TitleDeleteContext {
            title_id: "title-1".to_string(),
            title_name: "Show".to_string(),
            facet: MediaFacet::Anime,
            folder_path: Some(path_to_stored_string(&title_dir)),
            root_folders: vec![test_root_entry(tempdir.path())],
            other_titles: Vec::new(),
            recorded_paths: vec![path_to_stored_string(&media_path)],
        })
        .expect("build title manifest");

        assert!(
            manifest
                .entries
                .iter()
                .any(|entry| entry.path == plexmatch_path),
            "title folder delete should include .plexmatch via the directory walk"
        );
    }

    #[test]
    fn delete_context_root_availability_requires_non_empty_root_for_disk_delete() {
        let tempdir = tempfile::tempdir().expect("create temp dir");
        let missing_media_path = tempdir.path().join("Missing.mkv");
        let context = UserDeleteContext::MediaFile(MediaFileDeleteContext {
            title_id: "title-1".to_string(),
            file_id: "file-1".to_string(),
            file_path: path_to_stored_string(&missing_media_path),
            subtitle_paths: Vec::new(),
            root_folders: vec![test_root_entry(tempdir.path())],
            facet: MediaFacet::Anime,
        });

        let empty_result = ensure_delete_context_roots_available(&context);
        assert!(
            empty_result.unwrap_err().validation_reason()
                == Some(crate::delete_refusal::DeleteRefusal::RootUnavailable.code()),
            "empty roots should not prove that a disk-delete target's root is mounted"
        );

        std::fs::write(tempdir.path().join(".mount-check"), b"mounted")
            .expect("write mount marker");
        ensure_delete_context_roots_available(&context)
            .expect("missing target is allowed once the containing root is available");
    }

    fn episode_file_preview_item(
        file_id: &str,
        episode_id: &str,
        fingerprint: &str,
        media_count: i32,
    ) -> DeleteEpisodeFilePreviewResult {
        DeleteEpisodeFilePreviewResult {
            file_id: file_id.to_string(),
            episode_id: episode_id.to_string(),
            episode_ids: vec![episode_id.to_string()],
            preview: Some(DeletePreview {
                fingerprint: fingerprint.to_string(),
                total_file_count: media_count,
                media_count,
                subtitle_count: 0,
                image_count: 0,
                other_count: 0,
                directory_count: 0,
                requires_typed_confirmation: false,
                typed_confirmation_prompt: None,
                target_label: file_id.to_string(),
                sample_paths: vec![format!("/data/series/{file_id}.mkv")],
                linked_film: None,
                recycle_bin_enabled: None,
                media_files: Some(MediaFilesDeletePreview {
                    recycled_count: media_count,
                    recycled_sample_paths: vec![format!("/data/series/{file_id}.mkv")],
                    missing_count: 1,
                }),
            }),
            error: None,
        }
    }

    #[test]
    fn aggregate_episode_file_preview_fingerprint_is_order_independent() {
        let first = episode_file_preview_item("file-a", "episode-1", "fp-a", 1);
        let second = episode_file_preview_item("file-b", "episode-2", "fp-b", 2);

        let forward = aggregate_delete_episode_file_previews(&[first.clone(), second.clone()]);
        let reversed = aggregate_delete_episode_file_previews(&[second, first]);

        assert_eq!(forward.fingerprint, reversed.fingerprint);
        assert_eq!(forward.media_count, 3);
        assert_eq!(forward.total_file_count, 3);
        assert_eq!(
            forward.media_files,
            Some(MediaFilesDeletePreview {
                recycled_count: 3,
                recycled_sample_paths: vec![
                    "/data/series/file-a.mkv".to_string(),
                    "/data/series/file-b.mkv".to_string(),
                ],
                missing_count: 2,
            })
        );
    }

    #[test]
    fn aggregate_episode_file_preview_fingerprint_changes_with_the_file_set() {
        let first = episode_file_preview_item("file-a", "episode-1", "fp-a", 1);
        let second = episode_file_preview_item("file-b", "episode-2", "fp-b", 2);
        let mut retargeted = second.clone();
        retargeted.preview.as_mut().expect("preview").fingerprint = "fp-b-changed".to_string();

        let baseline = aggregate_delete_episode_file_previews(&[first.clone(), second.clone()]);

        assert_ne!(
            baseline.fingerprint,
            aggregate_delete_episode_file_previews(std::slice::from_ref(&first)).fingerprint,
            "dropping a file must change the aggregate fingerprint"
        );
        assert_ne!(
            baseline.fingerprint,
            aggregate_delete_episode_file_previews(&[first, retargeted]).fingerprint,
            "a changed per-file fingerprint must change the aggregate fingerprint"
        );
    }

    #[test]
    fn aggregate_episode_file_preview_requires_typed_confirmation_over_the_threshold() {
        let items = vec![
            episode_file_preview_item(
                "file-a",
                "episode-1",
                "fp-a",
                LARGE_DELETE_MEDIA_THRESHOLD as i32,
            ),
            episode_file_preview_item("file-b", "episode-2", "fp-b", 1),
        ];

        let preview = aggregate_delete_episode_file_previews(&items);

        assert!(preview.requires_typed_confirmation);
        assert_eq!(
            preview.typed_confirmation_prompt.as_deref(),
            Some(DELETE_TYPED_CONFIRMATION_PROMPT)
        );
    }

    #[test]
    fn aggregate_episode_file_preview_is_empty_when_nothing_matches() {
        let preview = aggregate_delete_episode_file_previews(&[]);

        assert_eq!(preview.total_file_count, 0);
        assert_eq!(preview.media_count, 0);
        assert!(!preview.requires_typed_confirmation);
        assert_eq!(preview.target_label, "0 selected episode files");
    }

    #[test]
    fn ensure_aggregate_delete_confirmation_enforces_fingerprint_and_typed_text() {
        let mut preview = aggregate_delete_episode_file_previews(&[episode_file_preview_item(
            "file-a",
            "episode-1",
            "fp-a",
            1,
        )]);

        ensure_aggregate_delete_confirmation(&preview, &preview.fingerprint.clone(), None)
            .expect("matching fingerprint is accepted");
        assert_eq!(
            ensure_aggregate_delete_confirmation(&preview, "stale", None)
                .unwrap_err()
                .validation_reason(),
            Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code())
        );

        preview.requires_typed_confirmation = true;
        let fingerprint = preview.fingerprint.clone();
        assert_eq!(
            ensure_aggregate_delete_confirmation(&preview, &fingerprint, None)
                .unwrap_err()
                .validation_reason(),
            Some(crate::delete_refusal::DeleteRefusal::TypedConfirmationRequired.code())
        );
        ensure_aggregate_delete_confirmation(
            &preview,
            &fingerprint,
            Some(DELETE_TYPED_CONFIRMATION_VALUE),
        )
        .expect("typed confirmation is accepted");
    }
}
