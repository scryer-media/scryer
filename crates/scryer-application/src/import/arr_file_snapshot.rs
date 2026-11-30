use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ops::Range;
use std::path::{Component, Path};
use std::sync::Arc;

use scryer_domain::{MediaFacet, Title};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use crate::{
    AppError, AppResult, AppUseCase, ArrFileEvidence, ExternalIdHint, ExternalIdProvider,
    ExternalImportMonitorSnapshotChunk, ExternalImportMonitorSnapshotEntryKind,
    ExternalImportMonitorSnapshotRepository, external_import_monitor_apply_session_id_for_library,
};

/// The last chunk makes a fully written generation eligible for file adoption.
pub const ARR_FILE_SNAPSHOT_READY_CHUNK: i32 = i32::MAX;
const CHUNK_READ_BATCH: i32 = 4;
const CACHED_CHUNKS: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrSnapshotEpisode {
    pub tvdb_id: Option<String>,
    pub season_number: i32,
    pub episode_number: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "facet", rename_all = "snake_case")]
pub enum ArrSnapshotFileOwner {
    Movie {
        tmdb_id: Option<String>,
        imdb_id: Option<String>,
    },
    Series {
        tvdb_id: String,
        episodes: Vec<ArrSnapshotEpisode>,
    },
}

impl ArrSnapshotFileOwner {
    pub(crate) fn matches(&self, title: &Title) -> bool {
        let check = |provider, source, expected: Option<&str>| {
            let expected = expected.and_then(|id| ExternalIdHint::normalized(provider, id))?;
            let stored = if provider == ExternalIdProvider::Imdb {
                title.imdb_id.as_deref()
            } else {
                None
            }
            .or_else(|| {
                title
                    .external_ids
                    .iter()
                    .find_map(|id| (id.source == source).then_some(id.value.as_str()))
            })?;
            ExternalIdHint::normalized(provider, stored).map(|stored| stored == expected)
        };
        match (self, &title.facet) {
            (Self::Movie { tmdb_id, imdb_id }, MediaFacet::Movie) => {
                let tmdb = check(ExternalIdProvider::Tmdb, "tmdb", tmdb_id.as_deref());
                let imdb = check(ExternalIdProvider::Imdb, "imdb", imdb_id.as_deref());
                (tmdb == Some(true) || imdb == Some(true))
                    && tmdb != Some(false)
                    && imdb != Some(false)
            }
            (Self::Series { tvdb_id, .. }, MediaFacet::Series | MediaFacet::Anime) => {
                check(ExternalIdProvider::Tvdb, "tvdb", Some(tvdb_id)) == Some(true)
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrSnapshotFile {
    pub run_id: String,
    pub path: String,
    pub size_bytes: Option<i64>,
    pub owner: ArrSnapshotFileOwner,
    #[serde(default)]
    pub history_enriched: bool,
    pub facts: ArrFileEvidence,
}

/// Carries file records in the existing monitoring snapshot stream.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrSnapshotLine<'a> {
    ArrFile(&'a ArrSnapshotFile),
    ArrFilesReady(&'a str),
}

#[derive(Deserialize)]
struct ArrFileLine<T> {
    arr_file: T,
}

#[derive(Deserialize)]
struct ArrReadyLine {
    arr_files_ready: String,
}

#[derive(Deserialize)]
struct ArrFileIndexFields {
    run_id: String,
    path: String,
}

fn is_arr_file_line(line: &str) -> bool {
    line.starts_with("{\"arr_file\":")
}

pub(crate) fn is_arr_snapshot_line(line: &str) -> bool {
    is_arr_file_line(line) || line.starts_with("{\"arr_files_ready\":")
}

/// Normalize a mapped native path without probing the filesystem. Reject
/// traversal and keep the original component case on case-sensitive hosts.
pub fn arr_snapshot_path_key(path: &str) -> Option<String> {
    let path = Path::new(path);
    if !path.is_absolute() || path.file_name().is_none() {
        return None;
    }
    let mut normalized = std::path::PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => return None,
            Component::CurDir => {}
            _ => normalized.push(part.as_os_str()),
        }
    }
    let value = normalized.to_str()?;
    #[cfg(windows)]
    return Some(value.replace('\\', "/").to_lowercase());
    #[cfg(not(windows))]
    Some(value.to_owned())
}

#[derive(Debug)]
struct FileOffset {
    chunk: i32,
    bytes: Range<usize>,
}

#[derive(Debug, Clone)]
pub(crate) enum ArrSnapshotFileMatch {
    Ambiguous,
    Evidence(ArrSnapshotFile),
}

impl ArrSnapshotFileMatch {
    pub(crate) fn verified(self, title: &Title, size_bytes: i64) -> Result<ArrSnapshotFile, ()> {
        match self {
            Self::Evidence(file)
                if file.size_bytes == Some(size_bytes) && file.owner.matches(title) =>
            {
                Ok(file)
            }
            _ => Err(()),
        }
    }
}

pub(crate) struct ArrFileSnapshot {
    run_id: String,
    session_id: String,
    facet: MediaFacet,
    kind: ExternalImportMonitorSnapshotEntryKind,
    offsets: HashMap<Box<str>, Option<FileOffset>>,
    cache: Mutex<VecDeque<(i32, Arc<str>)>>,
    repo: Arc<dyn ExternalImportMonitorSnapshotRepository>,
}

impl std::fmt::Debug for ArrFileSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArrFileSnapshot")
            .field("session_id", &self.session_id)
            .field("run_id", &self.run_id)
            .field("paths", &self.offsets.len())
            .finish_non_exhaustive()
    }
}

fn entry_kind(facet: &MediaFacet) -> ExternalImportMonitorSnapshotEntryKind {
    if *facet == MediaFacet::Movie {
        ExternalImportMonitorSnapshotEntryKind::Movie
    } else {
        ExternalImportMonitorSnapshotEntryKind::Series
    }
}

async fn ready_run_id(
    repo: &dyn ExternalImportMonitorSnapshotRepository,
    session_id: &str,
    facet: &MediaFacet,
) -> AppResult<Option<String>> {
    let chunk = repo
        .list_external_import_monitor_snapshot_chunks_by_index(
            session_id,
            facet.clone(),
            entry_kind(facet),
            &[ARR_FILE_SNAPSHOT_READY_CHUNK],
        )
        .await?
        .pop();
    chunk
        .map(|chunk| {
            serde_json::from_str::<ArrReadyLine>(&chunk.payload_ndjson)
                .map(|line| line.arr_files_ready)
                .map_err(|error| {
                    AppError::Repository(format!("invalid Arr scan snapshot marker: {error}"))
                })
        })
        .transpose()
}

impl ArrFileSnapshot {
    pub(crate) fn run_id(&self) -> &str {
        &self.run_id
    }

    pub(crate) fn matching_path_count(&self, files: &[crate::LibraryFile]) -> usize {
        files
            .iter()
            .filter(|file| {
                arr_snapshot_path_key(&file.path)
                    .is_some_and(|path| self.offsets.contains_key(path.as_str()))
            })
            .count()
    }

    pub(crate) async fn lookup<'a>(
        &self,
        paths: impl IntoIterator<Item = &'a str>,
    ) -> HashMap<String, ArrSnapshotFileMatch> {
        let mut matched = HashMap::new();
        let mut offsets = BTreeMap::<i32, Vec<(&str, &FileOffset)>>::new();
        for path in paths {
            let Some(key) = arr_snapshot_path_key(path) else {
                continue;
            };
            match self.offsets.get(key.as_str()) {
                Some(Some(offset)) => offsets
                    .entry(offset.chunk)
                    .or_default()
                    .push((path, offset)),
                Some(None) => {
                    matched.insert(path.to_owned(), ArrSnapshotFileMatch::Ambiguous);
                }
                None => {}
            }
        }
        let indices = offsets.keys().copied().collect::<Vec<_>>();
        for batch in indices.chunks(CHUNK_READ_BATCH as usize) {
            let chunks = self.chunks(batch).await;
            for &index in batch {
                let chunk = chunks
                    .iter()
                    .find_map(|(cached, chunk)| (*cached == index).then_some(chunk));
                let mut conflicts = 0;
                for &(path, offset) in &offsets[&index] {
                    let file = chunk
                        .and_then(|chunk| chunk.get(offset.bytes.clone()))
                        .and_then(|line| {
                            serde_json::from_str::<ArrFileLine<ArrSnapshotFile>>(line).ok()
                        })
                        .map(|line| line.arr_file)
                        .filter(|file| {
                            file.run_id == self.run_id
                                && arr_snapshot_path_key(path).as_deref()
                                    == Some(file.path.as_str())
                        })
                        .map_or_else(
                            || {
                                conflicts += 1;
                                ArrSnapshotFileMatch::Ambiguous
                            },
                            ArrSnapshotFileMatch::Evidence,
                        );
                    matched.insert(path.to_owned(), file);
                }
                if conflicts > 0 {
                    tracing::warn!(session_id = %self.session_id, chunk_index = index, conflicts,
                        "skipping unavailable staged Arr file records");
                }
            }
        }
        matched
    }

    async fn chunks(&self, indices: &[i32]) -> Vec<(i32, Arc<str>)> {
        let mut result = Vec::with_capacity(indices.len());
        let mut missed = Vec::new();
        {
            let mut cache = self.cache.lock().await;
            for &index in indices {
                if let Some(position) = cache.iter().position(|(cached, _)| *cached == index) {
                    let (index, chunk) = cache.remove(position).expect("cached chunk position");
                    result.push((index, Arc::clone(&chunk)));
                    cache.push_back((index, chunk));
                } else {
                    missed.push(index);
                }
            }
        }
        if !missed.is_empty() {
            let chunks = match self
                .repo
                .list_external_import_monitor_snapshot_chunks_by_index(
                    &self.session_id,
                    self.facet.clone(),
                    self.kind.clone(),
                    &missed,
                )
                .await
            {
                Ok(chunks) => chunks,
                Err(error) => {
                    tracing::warn!(session_id = %self.session_id, %error, "could not read staged Arr file records");
                    return result;
                }
            };
            let mut cache = self.cache.lock().await;
            for chunk in chunks {
                let content: Arc<str> = Arc::from(chunk.payload_ndjson);
                result.push((chunk.chunk_index, Arc::clone(&content)));
                if let Some(position) = cache
                    .iter()
                    .position(|(index, _)| *index == chunk.chunk_index)
                {
                    cache.remove(position);
                }
                cache.push_back((chunk.chunk_index, content));
                if cache.len() > CACHED_CHUNKS {
                    cache.pop_front();
                }
            }
        }
        result
    }
}

fn index_chunk(
    indexed: &mut Vec<(Box<str>, FileOffset)>,
    run_id: &str,
    chunk: ExternalImportMonitorSnapshotChunk,
) {
    let mut start = 0;
    let mut malformed = 0;
    for line in chunk.payload_ndjson.split_inclusive('\n') {
        let end = start + line.len();
        if is_arr_file_line(line) {
            match serde_json::from_str::<ArrFileLine<ArrFileIndexFields>>(line) {
                Ok(line) if line.arr_file.run_id == run_id => {
                    indexed.push((
                        line.arr_file.path.into_boxed_str(),
                        FileOffset {
                            chunk: chunk.chunk_index,
                            bytes: start..end,
                        },
                    ));
                }
                Ok(_) => {}
                Err(_) => malformed += 1,
            }
        }
        start = end;
    }
    if malformed > 0 {
        tracing::warn!(
            session_id = %chunk.session_id, chunk_index = chunk.chunk_index, malformed,
            "could not identify malformed Arr snapshot file records"
        );
    }
}

impl AppUseCase {
    pub(crate) async fn pending_arr_file_snapshot_run(
        &self,
        library_id: &str,
        facet: &MediaFacet,
    ) -> AppResult<Option<String>> {
        ready_run_id(
            self.services
                .workflow
                .external_import_monitor_snapshots
                .as_ref(),
            &external_import_monitor_apply_session_id_for_library(library_id),
            facet,
        )
        .await
    }

    // Callers have checked the ready marker while holding the apply guard.
    pub(crate) async fn arr_file_snapshot_has_unfinished_chunks(
        &self,
        library_id: &str,
        facet: &MediaFacet,
    ) -> AppResult<bool> {
        let first = self
            .services
            .workflow
            .external_import_monitor_snapshots
            .list_external_import_monitor_snapshot_chunks_by_index(
                &external_import_monitor_apply_session_id_for_library(library_id),
                facet.clone(),
                entry_kind(facet),
                &[0],
            )
            .await?;
        Ok(first
            .iter()
            .any(|chunk| is_arr_file_line(&chunk.payload_ndjson)))
    }

    pub(crate) async fn load_pending_arr_file_snapshot(
        &self,
        library_id: &str,
        facet: &MediaFacet,
        cancel: Option<&CancellationToken>,
    ) -> AppResult<Option<Arc<ArrFileSnapshot>>> {
        let _guard = if let Some(cancel) = cancel {
            tokio::select! {
                biased;
                () = cancel.cancelled() => return Ok(None),
                guard = self.acquire_external_import_apply_guard() => guard,
            }
        } else {
            self.acquire_external_import_apply_guard().await
        };
        let session_id = external_import_monitor_apply_session_id_for_library(library_id);
        let repo = &self.services.workflow.external_import_monitor_snapshots;
        let kind = entry_kind(facet);
        let Some(run_id) = self
            .pending_arr_file_snapshot_run(library_id, facet)
            .await?
        else {
            if self
                .arr_file_snapshot_has_unfinished_chunks(library_id, facet)
                .await?
            {
                tracing::warn!(
                    library_id,
                    facet = facet.as_str(),
                    "ignoring unfinished Arr import snapshot"
                );
            }
            return Ok(None);
        };
        let mut offsets = HashMap::new();
        let mut after = None;
        loop {
            if cancel.is_some_and(CancellationToken::is_cancelled) {
                return Ok(None);
            }
            let chunks = match repo
                .list_external_import_monitor_snapshot_chunk_batch(
                    &session_id,
                    facet.clone(),
                    kind.clone(),
                    after,
                    CHUNK_READ_BATCH,
                )
                .await
            {
                Ok(chunks) => chunks,
                Err(error) => {
                    tracing::warn!(library_id, facet = facet.as_str(), %error,
                        "could not finish reading the Arr file snapshot index");
                    break;
                }
            };
            let complete = chunks.len() < CHUNK_READ_BATCH as usize;
            after = chunks.last().map(|chunk| chunk.chunk_index);
            let indexed = match tokio::task::spawn_blocking({
                let run_id = run_id.clone();
                move || {
                    let mut indexed = Vec::new();
                    for chunk in chunks {
                        index_chunk(&mut indexed, &run_id, chunk);
                    }
                    indexed
                }
            })
            .await
            {
                Ok(indexed) => indexed,
                Err(error) => {
                    tracing::warn!(library_id, facet = facet.as_str(), %error,
                        "could not finish building the Arr file snapshot index");
                    break;
                }
            };
            for (path, offset) in indexed {
                offsets
                    .entry(path)
                    .and_modify(|entry| *entry = None)
                    .or_insert(Some(offset));
            }
            if complete {
                break;
            }
        }
        Ok(Some(Arc::new(ArrFileSnapshot {
            run_id,
            session_id,
            facet: facet.clone(),
            kind,
            offsets,
            cache: Mutex::new(VecDeque::new()),
            repo: Arc::clone(repo),
        })))
    }
}
