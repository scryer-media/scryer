//! The durable queue of the native HTTP downloader.
//!
//! One JSON document per configured client, under the client's own
//! `download_dir/.scryer-http/`. It holds every job the client knows about,
//! each file's destination, the attempt it is on, and the byte offset that
//! has been durably written. A restart reads it back and resumes from there.
//!
//! The document is replaced atomically (write a sibling, flush, rename over
//! the previous document), so a crash mid-write leaves the last complete
//! document in place. A document that does not parse is reported, never
//! overwritten: the client refuses to start rather than forget its jobs.
//!
//! The document changes only when a job does: it is added, removed, changes
//! state, finishes a file or moves to another media candidate. Byte progress
//! goes to a small file per job under `progress/` instead, so a transfer's
//! checkpoints never rewrite the whole queue. A progress file carries the
//! job's progress revision; on load it replaces the document's file fields
//! only when it is newer than the revision the document recorded.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use scryer_application::disk::{
    Access, Disk, EntryKind, IfPresent, Open, Parents, PathReading, Remove, Replace, Staging,
    reason,
};
use scryer_application::{AppError, AppResult};
use scryer_plugin_sdk::{PluginHttpResource, PluginHttpVerify};
use serde::{Deserialize, Serialize};

/// The directory under `download_dir` that holds the client's own state.
pub(crate) const STATE_DIR_NAME: &str = ".scryer-http";

const STATE_FORMAT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum HttpJobState {
    Queued,
    Downloading,
    Paused,
    Completed,
    Failed,
}

impl HttpJobState {
    pub(crate) fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum HttpFileRole {
    Media,
    Subtitle,
}

/// The representation identity a partial file was written against. A resume
/// is only trusted when the server still answers for the same one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RecordedValidator {
    /// A strong entity tag. Weak tags never qualify a resume.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
}

impl RecordedValidator {
    /// The value for `If-Range`: the strong entity tag, else the date.
    pub(crate) fn if_range_value(&self) -> Option<&str> {
        self.etag.as_deref().or(self.last_modified.as_deref())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct HttpJobFile {
    pub role: HttpFileRole,
    pub resource: PluginHttpResource,
    /// The finished file. Bytes are written to an attempt-specific `.part`
    /// sibling and renamed here only once complete and verified.
    pub final_path: PathBuf,
    /// The actual partial name, independent of a probed final extension.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partial_path: Option<PathBuf>,
    /// Durable identity recorded before publishing the verified bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publication: Option<PublicationCheckpoint>,
    /// 1-based. A resume that cannot be trusted moves to the next attempt,
    /// which writes a fresh `.part` file; earlier partials are left in place.
    pub attempt: u32,
    /// Bytes of the current attempt that were flushed to disk before this
    /// document recorded them.
    pub bytes_done: u64,
    /// The representation length, when the server stated it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validator: Option<RecordedValidator>,
    pub complete: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// `403 Forbidden` answers this resource has given. Recorded so the
    /// retry bound holds across pauses and restarts.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub forbidden_answers: u32,
    /// Why an optional file was given up on. A skipped file is not tried
    /// again and does not hold the job back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_reason: Option<String>,
    /// The owner's opaque key for a file whose URL a link source resolves
    /// each time the file starts, resumes or is refused. Such a file's
    /// `resource.url` stays empty: the resolved URL is held in memory for
    /// the one transfer that uses it and is never recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_key: Option<String>,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PublicationCheckpoint {
    pub attempt: u32,
    pub partial_path: PathBuf,
    pub final_path: PathBuf,
    pub size: u64,
    pub sha256: Vec<u8>,
}

fn is_zero_u64(value: &u64) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// A media resource that was given up on, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RefusedVariant {
    /// The server kept answering `403 Forbidden`.
    pub forbidden: bool,
    pub error: String,
}

impl HttpJobFile {
    /// `<final>.part` for the first attempt, `<final>.<n>.part` after it.
    pub(crate) fn part_path(&self) -> PathBuf {
        self.partial_path
            .clone()
            .unwrap_or_else(|| part_path_for(&self.final_path, self.attempt))
    }
}

pub(crate) fn part_path_for(final_path: &Path, attempt: u32) -> PathBuf {
    let file_name = final_path
        .file_name()
        .map_or_default(|name| name.to_string_lossy().into_owned());
    let part_name = if attempt <= 1 {
        format!("{file_name}.part")
    } else {
        format!("{file_name}.{attempt}.part")
    };
    final_path.with_file_name(part_name)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct HttpJob {
    /// The client item id this client minted for the job.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_id: Option<String>,
    pub title_id: String,
    pub title_name: String,
    pub facet: String,
    pub release_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub output_basename: String,
    pub output_dir: PathBuf,
    pub files: Vec<HttpJobFile>,
    pub state: HttpJobState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_size_bytes: Option<i64>,
    /// The running time the indexer stated, checked against the finished
    /// media file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_duration_seconds: Option<u64>,
    /// How the finished media file is checked.
    #[serde(default)]
    pub verify: PluginHttpVerify,
    pub queued_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<Utc>>,
    /// The other complete media resources of the release, best first, tried
    /// in order when the active one is refused. Bounded at planning time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media_fallbacks: Vec<PluginHttpResource>,
    /// Which media candidate is active: 0 for the first choice, `n` for
    /// `media_fallbacks[n - 1]`.
    #[serde(default)]
    pub candidate_index: u32,
    /// `403 Forbidden` answers across every media candidate of the job.
    #[serde(default)]
    pub forbidden_requests: u32,
    /// The media candidates given up on so far, in the order they were tried.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused_variants: Vec<RefusedVariant>,
    /// The indexer declared the release geo-restricted.
    #[serde(default, skip_serializing_if = "is_false")]
    pub geo_restricted: bool,
    /// The selection required subtitle sidecars, so a subtitle that cannot be
    /// fetched fails the job instead of being skipped.
    #[serde(default, skip_serializing_if = "is_false")]
    pub subtitle_required: bool,
    /// Bumped on every recorded change to the job's files. The progress file
    /// written with a higher revision than the document's is the newer record
    /// of those files.
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub progress_revision: u64,
}

impl HttpJob {
    pub(crate) fn media_file(&self) -> Option<&HttpJobFile> {
        self.files
            .iter()
            .find(|file| file.role == HttpFileRole::Media)
    }

    /// Whether the finished job is reported as its folder, the way a torrent
    /// client reports a completed multi-file download, rather than as its one
    /// media file. Jobs whose files come from a link source, and jobs with
    /// more than one media file, are folders.
    pub(crate) fn reports_folder(&self) -> bool {
        self.files.iter().any(|file| file.link_key.is_some())
            || self
                .files
                .iter()
                .filter(|file| file.role == HttpFileRole::Media)
                .nth(1)
                .is_some()
    }

    /// Bytes written so far, counting finished files at their full length.
    pub(crate) fn durable_bytes(&self) -> u64 {
        self.files
            .iter()
            .map(|file| {
                if file.complete {
                    file.total_bytes.unwrap_or(file.bytes_done)
                } else {
                    file.bytes_done
                }
            })
            .sum()
    }

    /// The whole job's size when every file's length is known.
    pub(crate) fn known_total_bytes(&self) -> Option<u64> {
        // A skipped file is never delivered, so it is not part of the size.
        let mut delivered = self
            .files
            .iter()
            .filter(|file| file.skipped_error.is_none());
        delivered.try_fold(0u64, |sum, file| {
            let size = file.total_bytes.or_else(|| {
                file.resource
                    .size_bytes
                    .and_then(|size| u64::try_from(size).ok())
            })?;
            Some(sum.saturating_add(size))
        })
    }

    /// Why the job failed once no media candidate is left to try.
    pub(crate) fn exhausted_message(&self) -> String {
        let variants = self.refused_variants.len();
        let Some(last) = self.refused_variants.last() else {
            return "no media resource could be downloaded".to_string();
        };
        if self
            .refused_variants
            .iter()
            .all(|variant| variant.forbidden)
        {
            let mut message = format!(
                "geo-blocked: every variant answered 403 Forbidden ({}, {})",
                counted(variants, "variant"),
                counted(self.forbidden_requests as usize, "request")
            );
            if self.geo_restricted {
                message.push_str("; the release is declared geo-restricted");
            }
            return message;
        }
        if variants == 1 {
            return last.error.clone();
        }
        format!(
            "no variant could be downloaded ({}); the last one failed with: {}",
            counted(variants, "variant"),
            last.error
        )
    }
}

fn counted(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct HttpQueueDocument {
    pub version: u32,
    pub jobs: Vec<HttpJob>,
}

/// The document as written: borrowed, so a save never copies the jobs.
#[derive(Serialize)]
struct HttpQueueDocumentRef<'a> {
    version: u32,
    jobs: &'a [HttpJob],
}

/// One job's byte progress, written at the transfer's checkpoint cadence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct HttpJobProgress {
    /// The job's progress revision when this was written.
    pub revision: u64,
    /// One entry per job file, in the job's file order.
    pub files: Vec<HttpFileProgress>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct HttpFileProgress {
    pub attempt: u32,
    pub bytes_done: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validator: Option<RecordedValidator>,
}

impl HttpJobProgress {
    pub(crate) fn of(job: &HttpJob) -> Self {
        Self {
            revision: job.progress_revision,
            files: job
                .files
                .iter()
                .map(|file| HttpFileProgress {
                    attempt: file.attempt,
                    bytes_done: file.bytes_done,
                    total_bytes: file.total_bytes,
                    validator: file.validator.clone(),
                })
                .collect(),
        }
    }

    /// Apply this progress to `job` when it is newer than what the document
    /// recorded and still describes the same files. Only the byte-progress
    /// fields change; whether a file is complete stays the document's word.
    pub(crate) fn apply_if_newer(&self, job: &mut HttpJob) -> bool {
        if self.revision <= job.progress_revision || self.files.len() != job.files.len() {
            return false;
        }
        for (file, progress) in job.files.iter_mut().zip(&self.files) {
            if file.complete {
                continue;
            }
            file.attempt = progress.attempt;
            file.bytes_done = progress.bytes_done;
            file.total_bytes = progress.total_bytes;
            file.validator = progress.validator.clone();
        }
        job.progress_revision = self.revision;
        true
    }
}

/// Reads and atomically replaces one client's queue document.
#[derive(Clone, Debug)]
pub(crate) struct HttpStateStore {
    path: PathBuf,
    progress_dir: PathBuf,
}

/// The directory under the state directory that holds per-job progress.
const PROGRESS_DIR_NAME: &str = "progress";

/// The extension the queue and progress documents were staged under before
/// staging moved to the disk owner's own sibling names.
const LEGACY_STAGING_EXTENSION: &str = "json.next";

impl HttpStateStore {
    pub(crate) fn for_client(download_dir: &Path, client_id: &str) -> Self {
        let state_dir = download_dir.join(STATE_DIR_NAME);
        Self {
            path: state_dir.join(format!("queue-{}.json", safe_file_stem(client_id))),
            progress_dir: state_dir.join(PROGRESS_DIR_NAME),
        }
    }

    /// Where a job's byte progress is kept.
    pub(crate) fn progress_path(&self, job_id: &str) -> PathBuf {
        self.progress_dir
            .join(format!("{}.json", safe_file_stem(job_id)))
    }

    #[cfg(test)]
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// The stored document, or an empty one when none was ever written.
    pub(crate) async fn load(&self) -> AppResult<HttpQueueDocument> {
        let read = Disk::process().read(&self.path).await.if_present();
        let bytes = match read {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                return Ok(HttpQueueDocument {
                    version: STATE_FORMAT_VERSION,
                    jobs: Vec::new(),
                });
            }
            Err(error) => {
                return Err(AppError::Repository(format!(
                    "the HTTP downloader could not read its queue at {}: {}",
                    self.path.display(),
                    error.words()
                )));
            }
        };
        let document: HttpQueueDocument = scryer_codec::json::from_slice(&bytes).map_err(|error| {
            AppError::Repository(format!(
                "the HTTP downloader's queue at {} is unreadable ({error}); it was left untouched",
                self.path.display()
            ))
        })?;
        if document.version > STATE_FORMAT_VERSION {
            return Err(AppError::Repository(format!(
                "the HTTP downloader's queue at {} was written by a newer version (format {})",
                self.path.display(),
                document.version
            )));
        }
        Ok(document)
    }

    /// Create the state directory and write the document when none exists,
    /// proving the directory is writable without touching anything else.
    pub(crate) async fn initialize(&self) -> AppResult<()> {
        let parent = self.state_dir()?;
        let disk = Disk::process();
        disk.create_dir(parent, Parents::Create)
            .await
            .map_err(|error| {
                AppError::validation_refused(
                    crate::error_reasons::ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE,
                    format!(
                        "the download directory is not writable ({}): {}",
                        parent.display(),
                        error.words()
                    ),
                )
            })?;
        match disk.follow(&self.path).await {
            PathReading::Known { .. } => {
                // Opening for write without truncation proves the document
                // can be replaced later and changes nothing.
                disk.open(&self.path, Open::write_existing())
                    .await
                    .map(|_| ())
                    .map_err(|error| {
                        AppError::validation_refused(
                            crate::error_reasons::ACQUISITION_HTTP_QUEUE_NOT_WRITABLE,
                            format!(
                                "the HTTP downloader's queue at {} is not writable: {}",
                                self.path.display(),
                                error.words()
                            ),
                        )
                    })
            }
            PathReading::Missing { .. } => {
                self.save(&HttpQueueDocument {
                    version: STATE_FORMAT_VERSION,
                    jobs: Vec::new(),
                })
                .await
            }
            PathReading::Unreachable { .. } | PathReading::NotObserved => {
                Err(AppError::validation_refused(
                    crate::error_reasons::ACQUISITION_HTTP_QUEUE_UNREADABLE,
                    format!(
                        "the HTTP downloader's queue at {} cannot be inspected: it could not be read",
                        self.path.display()
                    ),
                ))
            }
        }
    }

    pub(crate) async fn save(&self, document: &HttpQueueDocument) -> AppResult<()> {
        let parent = self.state_dir()?;
        let bytes = scryer_codec::json::to_vec(&HttpQueueDocumentRef {
            version: STATE_FORMAT_VERSION,
            jobs: &document.jobs,
        })
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let disk = Disk::process();
        let write = async {
            let (replace, access) = (Replace::Allowed, Access::Default);
            disk.write_staged(&self.path, bytes, replace, access, Staging::Fixed, true)
                .await?;
            // The rename lives in the directory; without this a crash right
            // after it could bring the previous document back. Windows has
            // no directory sync, so there it is not required.
            let synced = disk.sync_dir(parent).await?;
            if cfg!(unix) {
                synced.required()?;
            }
            Ok::<(), std::io::Error>(())
        };
        write.await.map_err(|error| {
            AppError::Repository(format!(
                "the HTTP downloader could not record its queue at {}: {error}",
                self.path.display()
            ))
        })
    }

    /// Replace one job's progress file. The file is synced but its directory
    /// is not: losing the newest progress to a crash only means resuming from
    /// an earlier offset the partial file still holds.
    pub(crate) async fn save_progress(
        &self,
        job_id: &str,
        progress: &HttpJobProgress,
    ) -> AppResult<()> {
        let path = self.progress_path(job_id);
        let bytes = scryer_codec::json::to_vec(progress)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let (replace, access) = (Replace::Allowed, Access::Default);
        Disk::process()
            .write_staged(&path, bytes, replace, access, Staging::Fixed, true)
            .await
            .map(|_| ())
            .map_err(|error| {
                AppError::Repository(format!(
                    "the HTTP downloader could not record progress at {}: {}",
                    path.display(),
                    error.words()
                ))
            })
    }

    /// A job's progress file, when one was written and can be read. An
    /// unreadable one is ignored: the document's own offsets still hold.
    pub(crate) async fn load_progress(&self, job_id: &str) -> Option<HttpJobProgress> {
        let path = self.progress_path(job_id);
        let bytes = match Disk::process().read(&path).await.if_present() {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return None,
            Err(error) => {
                tracing::warn!(path = %path.display(), error = %error, "HTTP downloader could not read a progress file");
                return None;
            }
        };
        match scryer_codec::json::from_slice(&bytes) {
            Ok(progress) => Some(progress),
            Err(error) => {
                tracing::warn!(path = %path.display(), error = %error, "HTTP downloader ignored an unreadable progress file");
                None
            }
        }
    }

    /// Remove one job's progress file once the job has left the queue: the
    /// regular file at that job's own name in the progress directory and
    /// nothing else. A missing file is fine; a failure is logged.
    pub(crate) async fn remove_progress(&self, job_id: &str) {
        let disk = Disk::process();
        let path = self.progress_path(job_id);
        if !disk.uncached(&path).await.is(EntryKind::File) {
            return;
        }
        if let Err(error) = disk.remove(&path, Remove::File).await
            && error.reason() != reason::DISK_PATH_MISSING
        {
            tracing::warn!(path = %path.display(), error = %error, "HTTP downloader could not remove a removed download's progress file");
        }
    }

    /// Drop jobs a successor now holds from a queue no engine runs any more:
    /// their entries and their progress files. The document itself goes
    /// once no job is left in it. Regular files only, by their own names; a
    /// failure is logged and leaves the rest as it was.
    pub(crate) async fn forget_jobs(&self, document: &HttpQueueDocument, ids: &HashSet<String>) {
        let kept: Vec<HttpJob> = document
            .jobs
            .iter()
            .filter(|job| !ids.contains(&job.id))
            .cloned()
            .collect();
        if kept.is_empty() || kept.len() < document.jobs.len() {
            let written = if kept.is_empty() {
                remove_regular_file(&self.path).await
            } else {
                self.save(&HttpQueueDocument {
                    version: document.version,
                    jobs: kept.clone(),
                })
                .await
                .map_err(|error| {
                    tracing::warn!(path = %self.path.display(), error = %error, "HTTP downloader could not record a queue without its moved jobs");
                })
            };
            if written.is_err() {
                return;
            }
        }
        let kept_stems: HashSet<String> = kept.iter().map(|job| safe_file_stem(&job.id)).collect();
        for id in ids {
            if !kept_stems.contains(&safe_file_stem(id)) {
                self.remove_progress(id).await;
            }
        }
        remove_empty_dir(&self.progress_dir).await;
    }

    /// Remove the staging files earlier versions left beside this client's
    /// queue and beside the progress documents: regular files only, as a
    /// reading that does not follow links shows them. A failure is logged.
    pub(crate) async fn remove_legacy_staging(&self) {
        let disk = Disk::process();
        let queue = self.path.with_extension(LEGACY_STAGING_EXTENSION);
        let mut leftovers = Vec::new();
        if disk.uncached(&queue).await.is(EntryKind::File) {
            leftovers.push(queue);
        }
        match disk.list(&self.progress_dir).await {
            Ok(entries) => leftovers.extend(
                entries
                    .into_iter()
                    .filter(|entry| entry.reading.is(EntryKind::File))
                    .map(|entry| entry.path)
                    .filter(|path| self.is_legacy_progress_staging(path)),
            ),
            Err(error) if error.reason() == reason::DISK_PATH_MISSING => {}
            Err(error) => {
                tracing::warn!(error = %error, "HTTP downloader could not list its progress files");
            }
        }
        for leftover in leftovers {
            if let Err(error) = disk.remove(&leftover, Remove::File).await {
                tracing::warn!(error = %error, "HTTP downloader could not remove an old staging file");
            }
        }
    }

    /// Whether `path` is the name an earlier version staged some job's
    /// progress document under.
    fn is_legacy_progress_staging(&self, path: &Path) -> bool {
        let suffix = format!(".{LEGACY_STAGING_EXTENSION}");
        path.file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(&suffix))
            .is_some_and(|stem| {
                safe_file_stem(stem) == stem
                    && self
                        .progress_path(stem)
                        .with_extension(LEGACY_STAGING_EXTENSION)
                        == path
            })
    }

    fn state_dir(&self) -> AppResult<&Path> {
        self.path.parent().ok_or_else(|| {
            AppError::Repository("the HTTP downloader state path has no parent".into())
        })
    }
}

/// A file-name stem that cannot leave its directory.
pub(crate) fn safe_file_stem(raw: &str) -> String {
    let safe: String = raw
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .take(96)
        .collect();
    if safe.is_empty() {
        "default".to_string()
    } else {
        safe
    }
}

/// Remove the regular file at `path`, as a reading that does not follow
/// links shows it. Anything else there, or nothing, is left alone. A
/// failure is logged.
pub(crate) async fn remove_regular_file(path: &Path) -> Result<(), ()> {
    let disk = Disk::process();
    if !disk.uncached(path).await.is(EntryKind::File) {
        return Ok(());
    }
    match disk.remove(path, Remove::File).await {
        Ok(_) => Ok(()),
        Err(error) if error.reason() == reason::DISK_PATH_MISSING => Ok(()),
        Err(error) => {
            tracing::warn!(path = %path.display(), error = %error, "could not remove a file Scryer made");
            Err(())
        }
    }
}

/// Remove the directory at `path` when it is a directory, not a link, and
/// holds nothing. A failure is logged.
pub(crate) async fn remove_empty_dir(path: &Path) {
    let disk = Disk::process();
    if !disk.uncached(path).await.is(EntryKind::Directory) {
        return;
    }
    match disk.list(path).await {
        Ok(entries) if entries.is_empty() => {}
        Ok(_) => return,
        Err(error) if error.reason() == reason::DISK_PATH_MISSING => return,
        Err(error) => {
            tracing::warn!(path = %path.display(), error = %error, "could not list a folder Scryer made");
            return;
        }
    }
    if let Err(error) = disk.remove(path, Remove::EmptyDir).await
        && error.reason() != reason::DISK_PATH_MISSING
    {
        tracing::warn!(path = %path.display(), error = %error, "could not remove an empty folder Scryer made");
    }
}

/// Remove the partial files of a job that will not be resumed here: the
/// recorded `.part` name of each unfinished file, as a regular file, and
/// then each folder from that file up to the job folder that is left
/// empty. Only paths inside the job folder, itself strictly inside `root`,
/// are touched, and nothing below a link. Finished files stay.
pub(crate) async fn remove_job_partials(job: &HttpJob, root: &Path) {
    let output_dir = job.output_dir.as_path();
    if output_dir == root || !output_dir.starts_with(root) {
        return;
    }
    let disk = Disk::process();
    for file in job.files.iter().filter(|file| !file.complete) {
        let part = file.part_path();
        let Ok(relative) = part.strip_prefix(output_dir) else {
            continue;
        };
        if relative
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
        {
            continue;
        }
        // Every folder from the job folder down to the file is a real
        // folder, not a link to somewhere else.
        let mut folders = vec![output_dir.to_path_buf()];
        let mut at = output_dir.to_path_buf();
        if let Some(parent) = relative.parent() {
            for component in parent.components() {
                at = at.join(component);
                folders.push(at.clone());
            }
        }
        let mut real = true;
        for folder in &folders {
            if !disk.uncached(folder).await.is(EntryKind::Directory) {
                real = false;
                break;
            }
        }
        if !real || remove_regular_file(&part).await.is_err() {
            continue;
        }
        for folder in folders.iter().rev() {
            remove_empty_dir(folder).await;
        }
    }
}
