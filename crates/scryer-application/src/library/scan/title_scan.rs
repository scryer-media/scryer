use std::sync::Arc;

use super::scan_title_finalize::{MovieScanReads, ScannedArrAdoptions};
use super::*;
use crate::arr_file_snapshot::{
    ArrFileSnapshot, ArrSnapshotEpisode, ArrSnapshotFileMatch, ArrSnapshotFileOwner,
};
use crate::disk::{Disk, EntryKind, MissingPath, MissingPathPass, VolumeToken};
use crate::domain_events::DomainEventActor;
use crate::library::movie_scan_scope::MovieScanScope;
use crate::library_filename_parser::{
    LibraryEntryKind, LibraryFilenameExistingRecord, LibraryFilenameFallbackPolicy,
    LibraryFilenameParseInput, LibraryFilenameParseMode, LibraryFilenameParseStrategy,
    LibraryFilenameTitleIndex, parse_library_filename_with_index,
};
use crate::library_scan_unmatched::{
    ClearedLibraryScanUnmatchedItems, IgnoredLibraryScanItemArgs, LibraryScanReason,
    build_title_bound_unmatched_scan_item, persist_ignored_library_scan_item,
};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};

fn hydration_source_for_scan_mode(
    mode: LibraryScanMode,
) -> crate::catalog_workflow::HydrationSource {
    match mode {
        LibraryScanMode::Full => crate::catalog_workflow::HydrationSource::LibraryScanFull,
        LibraryScanMode::Additive | LibraryScanMode::Unknown => {
            crate::catalog_workflow::HydrationSource::LibraryScanAdditive
        }
    }
}

fn title_has_recorded_folder(title: &Title) -> bool {
    title
        .folder_path
        .as_deref()
        .is_some_and(|path| !path.trim().is_empty())
}

/// How a title scan treats the linked folders in the folder its title
/// records.
#[derive(Clone, Copy, Debug)]
pub(super) struct TitleFolderLinks<'a> {
    session_id: Option<&'a str>,
    /// A scan the operator asked for tries again a conversion refused
    /// earlier; any other leaves alone one refused for a reason that lasts
    /// while its links read as they did.
    asked: bool,
}

impl<'a> TitleFolderLinks<'a> {
    pub(super) fn background(session_id: Option<&'a str>) -> Self {
        Self {
            session_id,
            asked: false,
        }
    }

    fn for_walk(session_id: Option<&'a str>, mode: LibraryScanTitleWalkMode) -> Self {
        Self {
            session_id,
            asked: matches!(
                mode,
                LibraryScanTitleWalkMode::OneOff | LibraryScanTitleWalkMode::FolderReconciliation
            ),
        }
    }
}

/// Convert `linked`, linked folders at or in `folder`, into real folders of
/// links under the checks a library scan makes, when `folder` is the folder
/// `title` records. A refusal is recorded against the folder, as a library
/// scan records it, and the folders stay links the title is scanned
/// through; a conversion clears a refusal recorded earlier. Nothing is read
/// when there are no linked folders.
pub(super) async fn adopt_title_folder_links(
    app: &AppUseCase,
    title: &Title,
    folder: &Path,
    linked: Vec<PathBuf>,
    links: TitleFolderLinks<'_>,
) -> AppResult<bool> {
    if linked.is_empty() {
        return Ok(false);
    }
    let recorded = title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty());
    if !recorded.is_some_and(|recorded| {
        crate::stored_paths::folder_paths_match(recorded, &path_to_stored_string(folder))
    }) {
        return Ok(false);
    }
    let linked = linked
        .into_iter()
        .filter(|path| path.starts_with(folder))
        .map(|path| crate::library::linked_adoption::LinkedFolder {
            path,
            resolved: None,
        })
        .collect::<Vec<_>>();
    if linked.is_empty() {
        return Ok(false);
    }
    if !links.asked {
        let boundary =
            super::scan_refresh::LinkedFolders::from([(folder.to_path_buf(), linked.clone())]);
        if !super::scan_refresh::recorded_linked_folder_refusals(
            app,
            &title.facet,
            &title.library_id,
            &boundary,
        )
        .await
        .is_empty()
        {
            return Ok(false);
        }
    }
    let adopted = super::scan_refresh::adopt_owned(
        app,
        title,
        folder,
        &linked,
        &crate::library::linked_adoption::ResolvedRoots::default(),
    )
    .await;
    let library_path = crate::import_workflow::resolve_import_paths(app, title)
        .await?
        .media_root;
    super::scan_refresh::RefreshRefusals {
        facet: &title.facet,
        library_id: &title.library_id,
        library_path: &library_path,
        session_id: links.session_id,
    }
    .settle(app, adopted, folder, &linked)
    .await
}

/// What a title scan found at a title's folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TitleDirectory {
    Missing,
    Folder,
    /// A link to a folder.
    LinkedFolder,
}

/// Read `title_dir` without following a link, and through it only when it
/// is one: one probe for a real folder, as the single followed read this
/// replaced, and two for a linked one.
async fn read_episodic_title_directory(title_dir: &Path) -> AppResult<TitleDirectory> {
    use crate::library::discovery::{BoundaryProbe, note_boundary_probe};
    note_boundary_probe(title_dir, BoundaryProbe::Lstat);
    let own = crate::fs_safety::settled_reading(title_dir).await?;
    let (reading, linked) = if own.is(EntryKind::Symlink) {
        note_boundary_probe(title_dir, BoundaryProbe::Follow);
        (crate::fs_safety::settled_target(title_dir).await?, true)
    } else {
        (own, false)
    };
    match reading.exists() {
        Some(true) if reading.is(EntryKind::Directory) => Ok(if linked {
            TitleDirectory::LinkedFolder
        } else {
            TitleDirectory::Folder
        }),
        Some(true) => Err(AppError::validation_refused(
            crate::LibraryReason::TitleDirectoryNotDirectory,
            format!(
                "title directory is not a directory: {}",
                title_dir.display()
            ),
        )),
        Some(false) => Ok(TitleDirectory::Missing),
        None => Err(AppError::Repository(format!(
            "failed to inspect title directory {}: it could not be read",
            title_dir.display()
        ))),
    }
}

/// [`read_episodic_title_directory`], converting a title folder that is a
/// link before anything is read through it. Whether the folder is there.
async fn episodic_title_directory_present_converting(
    app: &AppUseCase,
    title: &Title,
    title_dir: &Path,
    links: TitleFolderLinks<'_>,
) -> AppResult<bool> {
    let directory = read_episodic_title_directory(title_dir).await?;
    if directory == TitleDirectory::LinkedFolder {
        adopt_title_folder_links(app, title, title_dir, vec![title_dir.to_path_buf()], links)
            .await?;
    }
    Ok(directory != TitleDirectory::Missing)
}

pub(super) async fn title_requires_scan_hydration(
    app: &AppUseCase,
    title: &Title,
    metadata_language: &str,
) -> AppResult<bool> {
    let hydratable = match crate::facet_definition(&title.facet).metadata_entity {
        crate::MetadataEntity::Movie => crate::catalog_workflow::movie_title_ref(title).is_some(),
        crate::MetadataEntity::Series => crate::catalog_workflow::series_title_ref(title).is_some(),
    };
    if !hydratable {
        return Ok(false);
    }

    if title.metadata_fetched_at.is_none()
        || title.metadata_language.as_deref() != Some(metadata_language)
    {
        return Ok(true);
    }

    let Some(handler) = app.facet_registry.get(&title.facet) else {
        return Ok(false);
    };
    if !handler.has_episodes() {
        return Ok(false);
    }

    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await?;
    Ok(episodes.is_empty())
}

/// The files in a title's folder, and the linked folders the walk listed in
/// it, which the title walk converts.
async fn discover_episodic_title_files_for_progress(
    app: &AppUseCase,
    title: &Title,
    links: TitleFolderLinks<'_>,
) -> AppResult<(Vec<LibraryFile>, Vec<PathBuf>)> {
    let title = &app.title_for_naming(title).await;
    let import_paths = crate::import_workflow::resolve_import_paths(app, title).await?;
    let title_dir = crate::effective_title_folder_path(
        &import_paths.media_root,
        title,
        &import_paths.folder_template,
        None,
    );
    // A recorded folder that is a library root holds other titles' files.
    if crate::folder_ownership::title_folder_is_invalid(app, title).await?
        || !episodic_title_directory_present_converting(app, title, &title_dir, links).await?
    {
        return Ok((Vec::new(), Vec::new()));
    }
    let scan_result = scan_episodic_title_directory_for_progress_metrics(
        app.services.library.library_scanner.clone(),
        &title_dir,
    )
    .await?;
    Ok((scan_result.files, scan_result.linked_folders))
}

/// Whether an episodic title directory exists and can be walked.
///
/// An absent directory is never recreated by a scan. Recreating it turned a
/// vanished library mount into an empty walk that retired every tracked media
/// file for the title and made every episode wanted again (#208). Whether an
/// absent directory means "deleted" is decided against the library root by
/// [`library_root_state`]. Errors other than "not found" (an unreachable
/// mount, a permission problem) abort the scan so nothing downstream treats
/// the tree as empty.
async fn episodic_title_directory_present(title_dir: &Path) -> AppResult<bool> {
    Ok(read_episodic_title_directory(title_dir).await? != TitleDirectory::Missing)
}

/// What a title's library root looks like when the title directory is absent.
///
/// Mirrors Sonarr's series scan: a root that is missing or completely empty is
/// the signature of a vanished mount, so nothing under it can be called
/// deleted. Only a populated root makes a missing title directory a real
/// deletion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LibraryRootState {
    Missing,
    Empty,
    Populated,
}

pub(crate) async fn library_root_state(root: &Path) -> AppResult<LibraryRootState> {
    let disk = Disk::process();
    let reading = crate::fs_safety::settled_target(root).await?;
    match reading.exists() {
        Some(true) if reading.is(EntryKind::Directory) => {}
        Some(_) => return Ok(LibraryRootState::Missing),
        None => {
            return Err(AppError::Repository(format!(
                "failed to inspect library root {}: it could not be read",
                root.display()
            )));
        }
    }
    let has_entry = disk.has_entries(root).await.map_err(|error| {
        match crate::fs_safety::share_failure(root, error) {
            Ok(unread) => unread.into(),
            Err(error) => AppError::Repository(format!("failed to read library root: {error}")),
        }
    })?;
    Ok(if has_entry {
        LibraryRootState::Populated
    } else {
        LibraryRootState::Empty
    })
}

/// The files of a movie title, and the linked folders the walk listed in
/// the folder the title records, which the title walk converts.
async fn discover_movie_title_files(
    app: &AppUseCase,
    title: &Title,
    links: TitleFolderLinks<'_>,
) -> AppResult<(Vec<LibraryFile>, Vec<PathBuf>)> {
    let title = &app.title_for_naming(title).await;
    let import_paths = crate::import_workflow::resolve_import_paths(app, title).await?;
    let media_root_path = PathBuf::from(&import_paths.media_root);
    let collections = app
        .services
        .catalog
        .shows
        .list_collections_for_title(&title.id)
        .await
        .unwrap_or_default();
    let mut discovered_files = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut candidate_paths = Vec::<PathBuf>::new();
    let mut seen_candidate_paths = HashSet::new();

    for collection in collections {
        let Some(ordered_path) = collection.ordered_path else {
            continue;
        };
        let ordered_path_buf = stored_path_to_path_buf(&ordered_path);
        if let Some(parent) = ordered_path_buf.parent()
            && parent != media_root_path.as_path()
            && seen_candidate_paths.insert(path_to_stored_string(parent))
        {
            candidate_paths.push(parent.to_path_buf());
        }
        if !seen_paths.insert(ordered_path.clone()) {
            continue;
        }

        let reading = crate::fs_safety::settled_target(&ordered_path_buf).await?;
        match reading.kind() {
            Some(EntryKind::File) => {}
            Some(EntryKind::Directory) => {
                if seen_candidate_paths.insert(ordered_path.clone()) {
                    candidate_paths.push(ordered_path_buf);
                }
                continue;
            }
            Some(_) => continue,
            None if reading.exists().is_some() => continue,
            None => {
                warn!(
                    reason = ?reading.unknown_reason(),
                    title_id = %title.id,
                    file_path = %ordered_path,
                    "failed to inspect tracked movie path during title scan discovery"
                );
                continue;
            }
        }

        discovered_files.push(LibraryFile {
            path: ordered_path.clone(),
            display_name: ordered_path_buf
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_string(),
            nfo_path: matching_movie_nfo_path(&ordered_path_buf),
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        });
    }

    if !discovered_files.is_empty() {
        // The tracked files answered without reading the title's folder. A
        // scan the operator asked for still converts that folder when it is
        // a link: one read of it without following, and one through it when
        // it is a link.
        if links.asked
            && let Some(folder) = title
                .folder_path
                .as_deref()
                .filter(|folder| !folder.trim().is_empty())
        {
            let folder = stored_path_to_path_buf(folder);
            // Anything else is left to the walk, as before.
            if matches!(
                read_episodic_title_directory(&folder).await,
                Ok(TitleDirectory::LinkedFolder)
            ) {
                adopt_title_folder_links(app, title, &folder, vec![folder.clone()], links).await?;
            }
        }
        return Ok((discovered_files, Vec::new()));
    }

    let default_candidate_path = title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(stored_path_to_path_buf)
        .unwrap_or_else(|| {
            crate::effective_title_folder_path(
                &import_paths.media_root,
                title,
                &import_paths.folder_template,
                None,
            )
        });
    // A recorded folder that is a library root, or holds one, holds other
    // titles' files; walking it would read all of them as this title's.
    let recorded_folder_spans_a_root =
        crate::folder_ownership::title_folder_is_invalid(app, title).await?;
    if !recorded_folder_spans_a_root
        && default_candidate_path != media_root_path
        && seen_candidate_paths.insert(path_to_stored_string(&default_candidate_path))
    {
        candidate_paths.push(default_candidate_path);
    }

    let mut linked_folders = Vec::new();
    for candidate_path in candidate_paths {
        // Read without following a link, and through it only when it is
        // one: one probe for a real folder or file, two for a link.
        crate::library::discovery::note_boundary_probe(
            &candidate_path,
            crate::library::discovery::BoundaryProbe::Lstat,
        );
        let own = crate::fs_safety::settled_reading(&candidate_path).await?;
        let reading = if own.is(EntryKind::Symlink) {
            crate::library::discovery::note_boundary_probe(
                &candidate_path,
                crate::library::discovery::BoundaryProbe::Follow,
            );
            let reading = crate::fs_safety::settled_target(&candidate_path).await?;
            // The folder the title records is converted before anything is
            // read through it.
            if reading.is(EntryKind::Directory) {
                adopt_title_folder_links(
                    app,
                    title,
                    &candidate_path,
                    vec![candidate_path.clone()],
                    links,
                )
                .await?;
            }
            reading
        } else {
            own
        };
        match reading.kind() {
            Some(EntryKind::Directory) => {
                let scan = app
                    .services
                    .library
                    .library_scanner
                    .scan_library_with_metrics(path_to_stored_string(&candidate_path).as_str())
                    .await?;
                linked_folders.extend(scan.linked_folders);
                for file in scan.files {
                    if seen_paths.insert(file.path.clone()) {
                        discovered_files.push(file);
                    }
                }
                if !discovered_files.is_empty() {
                    return Ok((discovered_files, linked_folders));
                }
            }
            Some(EntryKind::File) => {
                return Ok((
                    vec![LibraryFile {
                        path: path_to_stored_string(&candidate_path),
                        display_name: candidate_path
                            .file_stem()
                            .and_then(|value| value.to_str())
                            .unwrap_or_default()
                            .to_string(),
                        nfo_path: matching_movie_nfo_path(&candidate_path),
                        size_bytes: None,
                        source_signature_scheme: None,
                        source_signature_value: None,
                    }],
                    Vec::new(),
                ));
            }
            _ if reading.exists().is_some() => {}
            _ => warn!(
                reason = ?reading.unknown_reason(),
                title_id = %title.id,
                path = %candidate_path.display(),
                "failed to inspect movie scan candidate path"
            ),
        }
    }

    Ok((Vec::new(), linked_folders))
}

/// What one stale-records pass of a title learned about its tracked files,
/// and the volumes it still has to record.
#[derive(Default)]
struct StaleFiles {
    pass: MissingPathPass,
    /// Where each tracked file of the title is, by record id.
    paths: HashMap<String, PathBuf>,
    /// The volume each tracked file was last seen alive on, by record id.
    seen_on: HashMap<String, VolumeToken>,
    /// [`Self::seen_on`] as loaded, before this pass saw anything.
    stored: HashMap<String, VolumeToken>,
    /// Records this pass found alive, and records it found missing.
    alive: HashSet<String>,
    missing: HashSet<String>,
    /// Recorded volumes this pass checked for a new number: the number the
    /// volume carries now, or `None` when it was not renumbered.
    renumbered: HashMap<VolumeToken, Option<VolumeToken>>,
    /// Records seen alive on a volume other than the one recorded.
    seen_now: Vec<(String, String)>,
}

impl StaleFiles {
    /// The volumes recorded for `records`, by id and path: one catalog read.
    async fn load(app: &AppUseCase, records: Vec<(String, PathBuf)>) -> Self {
        let ids: Vec<String> = records.iter().map(|(id, _)| id.clone()).collect();
        let paths: HashMap<String, PathBuf> = records.into_iter().collect();
        let seen_on = if ids.is_empty() {
            HashMap::new()
        } else {
            match app
                .services
                .library
                .media_files
                .media_file_link_volumes(&ids)
                .await
            {
                Ok(volumes) => volumes
                    .into_iter()
                    .map(|(id, volume)| (id, VolumeToken::from_stored(volume)))
                    .collect(),
                Err(error) => {
                    warn!(%error, "failed to read the volumes tracked files were seen on");
                    HashMap::new()
                }
            }
        };
        Self {
            paths,
            stored: seen_on.clone(),
            seen_on,
            ..Self::default()
        }
    }

    /// Note that the record `id` was seen alive on `volume`.
    fn seen(&mut self, id: &str, volume: Option<VolumeToken>) {
        self.alive.insert(id.to_owned());
        if let Some(volume) = volume
            && self.seen_on.get(id) != Some(&volume)
        {
            self.seen_now
                .push((id.to_owned(), volume.as_str().to_owned()));
            self.seen_on.insert(id.to_owned(), volume);
        }
    }

    /// Read the volume of the record `id` at `path`, which the scan saw alive,
    /// when none is recorded yet: one followed read, once per file, unless
    /// the scan's own read of the file this pass gave the volume as `read`.
    async fn seen_alive(&mut self, id: &str, path: &Path, read: Option<VolumeToken>) {
        if self.seen_on.contains_key(id) {
            self.alive.insert(id.to_owned());
            return;
        }
        // A share follows no links, so nothing on one is judged by a volume.
        if read.is_some() || Disk::process().is_on_network_share(path) {
            self.seen(id, read);
            return;
        }
        let (reading, volume) = Disk::process().follow_with_volume(path).await;
        if reading.exists() == Some(true) {
            self.seen(id, volume);
        }
    }

    /// [`Self::record`], keeping what the pass learned for paths still to
    /// judge.
    async fn record_and_keep_judging(mut self, app: &AppUseCase) -> Self {
        let seen_now = std::mem::take(&mut self.seen_now);
        Self {
            seen_now,
            ..Self::default()
        }
        .record(app)
        .await;
        self
    }

    /// The number the volume recorded as `old` carries now, when it was
    /// renumbered: a volume mounted again can come back under another
    /// device number, and then no recorded token matches it. Asked only for
    /// a dead link that reads as out of reach, at most once per recorded
    /// volume per pass. Another tracked file of the title recorded on `old`
    /// answers: one this pass already saw alive answers with no probe;
    /// otherwise one followed read of one such file. When it is alive on
    /// another volume, every record on `old` takes the new number, written
    /// with the pass's other volumes.
    async fn renumbered_volume(&mut self, dead: &str, old: &VolumeToken) -> Option<VolumeToken> {
        if let Some(known) = self.renumbered.get(old) {
            return known.clone();
        }
        self.renumbered.insert(old.clone(), None);
        let mut siblings: Vec<String> = self
            .stored
            .iter()
            .filter(|(id, volume)| {
                *volume == old && id.as_str() != dead && !self.missing.contains(id.as_str())
            })
            .map(|(id, _)| id.clone())
            .collect();
        siblings.sort_by(|a, b| {
            (!self.alive.contains(a), a.as_str()).cmp(&(!self.alive.contains(b), b.as_str()))
        });
        let seen_now = siblings.iter().find_map(|id| {
            self.seen_on
                .get(id)
                .filter(|volume| self.alive.contains(id) && *volume != old)
                .cloned()
        });
        let new = match seen_now {
            Some(new) => new,
            None => {
                let sibling = siblings.first()?.clone();
                let path = self.paths.get(&sibling)?.clone();
                let (reading, volume) = Disk::process().follow_with_volume(&path).await;
                if reading.exists() != Some(true) {
                    self.missing.insert(sibling);
                    return None;
                }
                self.alive.insert(sibling);
                volume.filter(|volume| volume != old)?
            }
        };
        let moved: Vec<String> = self
            .stored
            .iter()
            .filter(|(id, volume)| *volume == old && self.seen_on.get(id.as_str()) != Some(&new))
            .map(|(id, _)| id.clone())
            .collect();
        for id in moved {
            self.seen_now.push((id.clone(), new.as_str().to_owned()));
            self.seen_on.insert(id, new.clone());
        }
        self.renumbered.insert(old.clone(), Some(new.clone()));
        Some(new)
    }

    /// Record the volumes this pass saw: one write for all of them.
    async fn record(self, app: &AppUseCase) {
        if self.seen_now.is_empty() {
            return;
        }
        if let Err(error) = app
            .services
            .library
            .media_files
            .record_media_file_link_volumes(&self.seen_now)
            .await
        {
            warn!(%error, "failed to record the volumes tracked files were seen on");
        }
    }

    async fn movie_path_confirmed_missing(&mut self, id: Option<&str>, path: &Path) -> bool {
        let Some(parent) = path.parent() else {
            return false;
        };
        self.confirmed_missing(id, path, parent).await
    }

    /// A tracked file counts as missing only when it is gone **and**
    /// `anchor_dir` is still a directory. When the anchor is gone too, the
    /// whole tree is unreachable (a vanished mount, a detached volume) rather
    /// than deleted, and the record must survive so a transient outage never
    /// retires real files.
    ///
    /// A tracked link that can no longer be followed, or a file below a
    /// linked folder that can no longer be followed, is missing only when the
    /// link's target is gone from a folder still there on the volume the
    /// file was last seen alive on; the link itself stays on disk either way.
    /// A file seen alive has that volume recorded.
    async fn confirmed_missing(
        &mut self,
        id: Option<&str>,
        path: &Path,
        anchor_dir: &Path,
    ) -> bool {
        let disk = Disk::process();
        let (reading, volume) = disk.follow_with_volume(path).await;
        match reading.exists() {
            Some(true) => {
                if let Some(id) = id {
                    self.seen(id, volume);
                }
                false
            }
            Some(false) => {
                if !disk.follow(anchor_dir).await.is(EntryKind::Directory) {
                    return false;
                }
                if let Some(id) = id {
                    self.missing.insert(id.to_owned());
                }
                let seen_on = id.and_then(|id| self.seen_on.get(id)).cloned();
                let judged = disk
                    .judge_missing_path(path, anchor_dir, seen_on.as_ref(), &mut self.pass)
                    .await;
                // Out of reach may only mean the volume came back under
                // another number: judge again by the number it carries now.
                let judged = match (judged, id, seen_on) {
                    (MissingPath::Unavailable, Some(id), Some(old)) => {
                        match self.renumbered_volume(id, &old).await {
                            Some(new) => {
                                disk.judge_missing_path(
                                    path,
                                    anchor_dir,
                                    Some(&new),
                                    &mut self.pass,
                                )
                                .await
                            }
                            None => judged,
                        }
                    }
                    _ => judged,
                };
                matches!(judged, MissingPath::Gone | MissingPath::TargetGone)
            }
            None => {
                warn!(
                    reason = ?reading.unknown_reason(),
                    path = %path.display(),
                    "failed to inspect tracked media path during stale cleanup"
                );
                false
            }
        }
    }
}

fn title_external_id<'a>(title: &'a Title, source: &str) -> Option<&'a str> {
    if source == "imdb"
        && let Some(imdb_id) = title.imdb_id.as_deref()
        && !imdb_id.trim().is_empty()
    {
        return Some(imdb_id.trim());
    }

    title
        .external_ids
        .iter()
        .find(|external_id| {
            external_id.source.eq_ignore_ascii_case(source) && !external_id.value.trim().is_empty()
        })
        .map(|external_id| external_id.value.trim())
}

/// Rank a scanned movie file for the primary role, exactly the way admission
/// ranks held files: **the profile's decision order, then bar**.
///
/// Scan is not exempt from invariant I1, and it is not exempt from I3 either.
/// The file the scan promotes to primary is the file every later upgrade
/// decision measures against, so it has to be the one
/// [`crate::admission::AdmissionSubject::best_incumbent`] would name. Ranking on
/// the score alone was safe only while the quality tier was worth 3200/900/300
/// *inside* it; with the tier out of the number (D11) a 720p file at +300 sorts
/// above a 2160p one at +100, and the scan would elect the 720p file as the bar
/// — after which the 2160p file on disk reads as an upgrade candidate.
///
/// [`crate::AppUseCase::incumbent_bar`] is the same derivation the grab path
/// uses, so the pair this returns is the pair the gate will see for that file,
/// and the ladder key is the one
/// [`crate::admission::AdmissionSubject::best_incumbent_record`] orders by.
/// Mandatory rejections carry no points. All numeric penalties remain in the
/// same canonical score used by import and subsequent upgrade comparisons.
fn rank_movie_media_file_for_primary(
    app: &AppUseCase,
    context: &crate::quality::canonical_context::ResolvedScoringContext,
    file: &TitleMediaFile,
) -> (crate::decision_pipeline::GateKey, i32) {
    let bar = app.incumbent_bar(
        file,
        context,
        // A movie is one member: the title's own runtime, filled in by `view`.
        crate::quality_profile::CoverageSizeBasis::default(),
    );
    (
        bar.ladder_key(&context.profile().criteria.decision_pipeline),
        bar.score,
    )
}

/// One candidate for the primary role.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RankedMovieFile {
    /// Position on the profile's decision order, ascending;
    /// [`crate::quality::canonical_context::IncumbentFacts::ladder_key`].
    ladder_key: crate::decision_pipeline::GateKey,
    /// The file's canonical bar, descending.
    score: i32,
    size_bytes: i64,
    file_path: String,
    file_id: String,
}

impl RankedMovieFile {
    /// Best-first ordering key: the profile's decision order, then bar, then
    /// the long-standing size / path / id tie-breaks that keep the election
    /// deterministic when two files are genuinely equivalent.
    fn sort_key(
        &self,
    ) -> (
        crate::decision_pipeline::GateKey,
        std::cmp::Reverse<i32>,
        std::cmp::Reverse<i64>,
        &str,
        &str,
    ) {
        (
            self.ladder_key,
            std::cmp::Reverse(self.score),
            std::cmp::Reverse(self.size_bytes),
            self.file_path.as_str(),
            self.file_id.as_str(),
        )
    }
}

async fn normalize_movie_file_roles_after_scan(
    app: &AppUseCase,
    title: &Title,
    movie_scope: &MovieScanScope,
    newly_imported_paths: &HashSet<String>,
) -> bool {
    let mut media_files = match app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
    {
        Ok(files) => files
            .into_iter()
            .filter(|file| movie_scope.file_is_in_scan_scope(&file.file_path))
            .collect::<Vec<_>>(),
        Err(error) => {
            warn!(
                error = %error,
                title_id = %title.id,
                "failed to list movie media files for scan role normalization"
            );
            return false;
        }
    };
    if media_files.is_empty() {
        return false;
    }
    media_files.sort_by(|left, right| {
        left.file_path
            .cmp(&right.file_path)
            .then_with(|| left.id.cmp(&right.id))
    });

    // Each quality profile keeps its own primary, so the election runs once
    // per profile among that profile's files. A main-only title is one group,
    // the whole folder, exactly as before.
    let mut groups: std::collections::BTreeMap<&scryer_domain::ProfileSlot, Vec<&TitleMediaFile>> =
        std::collections::BTreeMap::new();
    for file in &media_files {
        groups.entry(&file.profile_slot).or_default().push(file);
    }
    let mut title_updated = false;
    for (profile_slot, files) in groups {
        let newly_imported_file_count = files
            .iter()
            .filter(|file| newly_imported_paths.contains(&file.file_path))
            .count();
        title_updated |= normalize_movie_file_roles_in_profile(
            app,
            title,
            profile_slot,
            &files,
            newly_imported_file_count,
        )
        .await;
    }
    title_updated
}

/// The context a movie scan ranks one quality profile's files with: that
/// profile, judged under its own key, so rules read the same
/// `input.profile.main` the import that landed the files read.
pub(crate) async fn movie_role_scoring_context(
    app: &AppUseCase,
    title: &Title,
    profile_slot: &ProfileSlot,
) -> crate::quality::canonical_context::ResolvedScoringContext {
    let category = crate::post_download_gate::facet_to_category_hint(&title.facet);
    let profile_lookup = crate::catalog::release_search::QualityProfileLookup {
        title_quality_profile_id: title.options.quality_profile_id.as_deref(),
        library_id: Some(title.library_id.as_str()),
        imdb_id: title_external_id(title, "imdb"),
        tvdb_id: title_external_id(title, "tvdb"),
        category_hint: Some(category),
    };
    let profile = if profile_slot.is_main() {
        app.resolve_quality_profile(profile_lookup).await
    } else {
        app.resolve_quality_profile_for_title_in_slot(title, Some(category), profile_slot)
            .await
    };
    let profile = match profile {
        Ok(profile) => profile,
        Err(error) => {
            // Scan is a bulk pass: one title's dangling profile must not
            // leave its files unscanned, so role selection degrades to the
            // canonical built-in default instead of failing the title.
            warn!(
                error = %error,
                title_id = %title.id,
                "failed to resolve quality profile for movie scan role selection; using the built-in default"
            );
            crate::builtin_default_quality_profile()
        }
    };
    app.resolve_canonical_scoring_context(title, &profile)
        .await
        .for_profile_slot(profile_slot.clone())
}

async fn normalize_movie_file_roles_in_profile(
    app: &AppUseCase,
    title: &Title,
    profile_slot: &ProfileSlot,
    media_files: &[&TitleMediaFile],
    newly_imported_file_count: usize,
) -> bool {
    let primary_files = media_files
        .iter()
        .copied()
        .filter(|file| file.role.is_primary())
        .collect::<Vec<_>>();
    // Two primaries is a contradiction the scan has to resolve, and it must
    // resolve it on the ladder the gate uses — the profile's decision order,
    // then bar, then size — not
    // on age. Oldest-wins demoted a freshly imported Remux behind an 800p
    // WEB-DL that had been on disk a week longer, after which every gate read
    // the scope through the WEB-DL and admitted the same BluRay release
    // again on every sync.
    //
    // A movie whose files are all Additional stays that way in every scan
    // mode: an operator's Additional file is never made Primary by a scan,
    // and a folder whose new files were all recorded Additional (alternate
    // cuts) elects nobody, so the movie stays missing.
    if primary_files.is_empty() {
        return false;
    }
    let should_rank_primary =
        newly_imported_file_count == media_files.len() || primary_files.len() > 1;
    let selected_primary_id = if should_rank_primary {
        let context = movie_role_scoring_context(app, title, profile_slot).await;

        // The election runs among the files recorded Primary. When the scan
        // owns every file that is the whole folder except the alternate cuts
        // it recorded Additional on insert; otherwise it is the primaries a
        // scan found in conflict, so an operator's Additional file stays
        // Additional.
        let mut ranked = Vec::with_capacity(primary_files.len());
        for file in primary_files.iter().copied() {
            let (ladder_key, score) = rank_movie_media_file_for_primary(app, &context, file);
            ranked.push(RankedMovieFile {
                ladder_key,
                score,
                size_bytes: file.size_bytes,
                file_path: file.file_path.clone(),
                file_id: file.id.clone(),
            });
        }
        ranked.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));
        ranked
            .first()
            // `primary_files` is non-empty above, so this is unreachable; a
            // rejection beats a panic on a bulk scan pass.
            .map_or_default(|ranked| ranked.file_id.clone())
    } else {
        // Exactly one primary: `should_rank_primary` covers the empty and the
        // multiple cases above.
        primary_files[0].id.clone()
    };
    if primary_files.len() > 1 {
        let demoted = primary_files
            .iter()
            .filter(|file| file.id != selected_primary_id)
            .map(|file| file.file_path.as_str())
            .collect::<Vec<_>>();
        warn!(
            title_id = %title.id,
            primary_file_id = %selected_primary_id,
            demoted = ?demoted,
            "movie scan found more than one primary file; keeping the best-ranked one"
        );
    }

    let additional_file_ids = media_files
        .iter()
        .filter(|file| file.id != selected_primary_id)
        .map(|file| file.id.clone())
        .collect::<Vec<_>>();
    let needs_update = media_files.iter().any(|file| {
        if file.id == selected_primary_id {
            !file.role.is_primary()
        } else {
            !file.role.is_additional()
        }
    });
    if !needs_update {
        return false;
    }

    match app
        .services
        .library
        .media_files
        .set_media_file_roles_for_title(&title.id, &selected_primary_id, &additional_file_ids)
        .await
    {
        Ok(()) => true,
        Err(error) => {
            warn!(
                error = %error,
                title_id = %title.id,
                primary_file_id = %selected_primary_id,
                "failed to normalize movie media file roles after scan"
            );
            false
        }
    }
}

/// The file the scan keeps or makes Primary for `episode_id`.
///
/// Several Primaries resolve to the best of them. When the episode has no
/// Primary, only a first election may fill it: a file with title role Primary
/// that had no stored episode link before this scan
/// (`previously_linked_file_ids`). Such a file has never been through an
/// episode election: either this scan inserted it, or an earlier scan stored
/// it before it could be linked (a series movie with no linked episode yet,
/// or a failed link write). A file that already had a link and is Additional
/// for the episode is never made Primary by a scan; only the operator does
/// that.
fn select_primary_episodic_media_file(
    files: &[&crate::EpisodeScopedMediaFile],
    episode_id: &str,
    previously_linked_file_ids: &HashSet<String>,
) -> Option<String> {
    let association_primary_files = files
        .iter()
        .copied()
        .filter(|file| {
            file.primary_episode_ids
                .iter()
                .any(|primary_episode_id| primary_episode_id == episode_id)
        })
        .collect::<Vec<_>>();
    if let [file] = association_primary_files.as_slice() {
        return Some(file.media_file.id.clone());
    }

    let mut ranked = if association_primary_files.is_empty() {
        // A file that lost an earlier election keeps its title role Primary
        // and is only Additional for the episode, so the title role alone
        // never qualifies it.
        let first_election_files = files
            .iter()
            .copied()
            .filter(|file| {
                file.title_role.is_primary()
                    && !previously_linked_file_ids.contains(&file.media_file.id)
            })
            .collect::<Vec<_>>();
        if first_election_files.is_empty() {
            return None;
        }
        first_election_files
    } else {
        association_primary_files
    };
    ranked.sort_by(|left, right| {
        right
            .media_file
            .acquisition_score
            .unwrap_or(0)
            .cmp(&left.media_file.acquisition_score.unwrap_or(0))
            .then_with(|| right.media_file.size_bytes.cmp(&left.media_file.size_bytes))
            .then_with(|| left.media_file.file_path.cmp(&right.media_file.file_path))
            .then_with(|| left.media_file.id.cmp(&right.media_file.id))
    });
    Some(ranked[0].media_file.id.clone())
}

async fn normalize_episodic_file_roles_after_scan(
    app: &AppUseCase,
    title: &Title,
    episode_ids: &HashSet<String>,
    previously_linked_file_ids: &HashSet<String>,
) -> bool {
    if episode_ids.is_empty() {
        return false;
    }

    let mut episode_ids = episode_ids.iter().cloned().collect::<Vec<_>>();
    episode_ids.sort();

    let scoped_files = match app
        .services
        .library
        .media_files
        .list_live_media_files_for_episode_ids(&title.id, &episode_ids)
        .await
    {
        Ok(files) => files,
        Err(error) => {
            warn!(
                error = %error,
                title_id = %title.id,
                "failed to list episodic media files for scan role normalization"
            );
            return false;
        }
    };
    if scoped_files.is_empty() {
        return false;
    }

    let mut title_updated = false;
    for episode_id in episode_ids {
        let candidates = scoped_files
            .iter()
            .filter(|file| file.episode_ids.iter().any(|id| id == &episode_id))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            continue;
        }

        // Each quality profile keeps its own primary for the episode, so the
        // election runs once per profile among that profile's files.
        let mut groups: std::collections::BTreeMap<
            &scryer_domain::ProfileSlot,
            Vec<&crate::EpisodeScopedMediaFile>,
        > = std::collections::BTreeMap::new();
        for file in candidates {
            groups
                .entry(&file.media_file.profile_slot)
                .or_default()
                .push(file);
        }
        for candidates in groups.into_values() {
            title_updated |= normalize_episode_file_roles_in_profile(
                app,
                title,
                &episode_id,
                &candidates,
                previously_linked_file_ids,
            )
            .await;
        }
    }

    title_updated
}

async fn normalize_episode_file_roles_in_profile(
    app: &AppUseCase,
    title: &Title,
    episode_id: &str,
    candidates: &[&crate::EpisodeScopedMediaFile],
    previously_linked_file_ids: &HashSet<String>,
) -> bool {
    let Some(selected_primary_id) =
        select_primary_episodic_media_file(candidates, episode_id, previously_linked_file_ids)
    else {
        return false;
    };
    let additional_file_ids = candidates
        .iter()
        .filter(|file| file.media_file.id != selected_primary_id)
        .map(|file| file.media_file.id.clone())
        .collect::<Vec<_>>();
    let needs_update = candidates.iter().any(|file| {
        let is_primary_for_episode = file
            .primary_episode_ids
            .iter()
            .any(|primary_episode_id| primary_episode_id == episode_id);
        if file.media_file.id == selected_primary_id {
            !is_primary_for_episode
        } else {
            is_primary_for_episode
        }
    });
    if !needs_update {
        return false;
    }

    match app
        .services
        .library
        .media_files
        .set_media_file_roles_for_episode(
            &title.id,
            episode_id,
            &selected_primary_id,
            &additional_file_ids,
        )
        .await
    {
        Ok(()) => true,
        Err(error) => {
            warn!(
                error = %error,
                title_id = %title.id,
                episode_id = %episode_id,
                primary_file_id = %selected_primary_id,
                "failed to normalize episodic media file roles after scan"
            );
            false
        }
    }
}

/// A monitored item whose imported file was confirmed gone must be searchable
/// again: its coverage receipts describe searches made while it had a file,
/// so they are forgotten and the acquisition walk is woken.
async fn reopen_lost_file_coverage(
    app: &AppUseCase,
    title_id: &str,
    scope_keys: impl IntoIterator<Item = String>,
) {
    let scope_keys = scope_keys.into_iter().collect::<Vec<_>>();
    app.prune_scope_keys_coverage(&scope_keys).await;
    let reopened = scope_keys.len();
    if reopened > 0 {
        debug!(
            title_id,
            reopened, "re-opened search coverage for monitored items whose files were lost"
        );
        app.runtime.acquisition.target_cache.mark_title(title_id);
        app.runtime.acquisition.acquisition_wake.notify_one();
    }
}

/// Coverage keys for the monitored episodes a lost episodic file covered,
/// under the quality profile the file was filed under.
fn lost_episode_file_scope_keys(
    title: &Title,
    episodes: &[Episode],
    episode_ids: Option<&std::collections::BTreeSet<String>>,
    profile_slot: &scryer_domain::ProfileSlot,
) -> Vec<String> {
    let Some(episode_ids) = episode_ids.filter(|_| title.monitored) else {
        return Vec::new();
    };
    episode_ids
        .iter()
        .filter(|episode_id| {
            episodes
                .iter()
                .any(|episode| &episode.id == *episode_id && episode.monitored)
        })
        .filter_map(|episode_id| {
            crate::acquisition::convergence::convergence_scope_key(
                &SubmissionScope::Episode {
                    episode_id: episode_id.clone(),
                },
                &title.id,
            )
        })
        .map(|scope_key| profile_slot.scope_key(&scope_key))
        .collect()
}

async fn cleanup_missing_movie_title_records(
    app: &AppUseCase,
    title: &Title,
    cleanup: &LibraryScanMovieCleanupContext,
    movie_scope: &MovieScanScope,
    reads: &MovieScanReads,
) -> bool {
    let read_volumes = &reads.volumes;
    let mut title_updated = false;
    // The quality profiles that lost a file; each reopens only its own movie.
    let mut lost_profile_slots = std::collections::BTreeSet::new();

    let media_files = match app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
    {
        Ok(media_files) => media_files,
        Err(error) => {
            warn!(
                error = %error,
                title_id = %title.id,
                "failed to list movie media files during stale cleanup"
            );
            Vec::new()
        }
    };

    let mut stale = StaleFiles::load(
        app,
        media_files
            .iter()
            .map(|file| (file.id.clone(), stored_path_to_path_buf(&file.file_path)))
            .collect(),
    )
    .await;
    // A movie's remaining Additional file is never promoted automatically;
    // the operator chooses its Primary.
    for media_file in media_files {
        if movie_scope.file_is_outside_canonical_folder(&media_file.file_path) {
            if let Err(error) = app
                .delete_media_file_record_with_dependents(&media_file.id)
                .await
            {
                warn!(
                    error = %error,
                    title_id = %title.id,
                    media_file_id = %media_file.id,
                    file_path = %media_file.file_path,
                    "failed to detach out-of-folder movie media file after title scan"
                );
            } else {
                title_updated = true;
            }
            continue;
        }

        // A file the walk read this pass is there, on the volume that read
        // gave.
        if let Some(volume) = read_volumes.get(&media_file.file_path) {
            stale.seen(&media_file.id, Some(volume.clone()));
            continue;
        }
        if reads.seen_on_share.contains(&media_file.file_path) {
            stale.seen(&media_file.id, None);
            continue;
        }
        let file_path = stored_path_to_path_buf(&media_file.file_path);
        if !stale
            .movie_path_confirmed_missing(Some(&media_file.id), file_path.as_path())
            .await
        {
            continue;
        }
        if let Err(error) = app
            .delete_media_file_record_with_dependents(&media_file.id)
            .await
        {
            warn!(
                error = %error,
                title_id = %title.id,
                media_file_id = %media_file.id,
                file_path = %media_file.file_path,
                "failed to delete stale movie media file after title scan"
            );
        } else {
            title_updated = true;
            lost_profile_slots.insert(media_file.profile_slot);
        }
    }
    let mut stale = stale.record_and_keep_judging(app).await;
    if !lost_profile_slots.is_empty() && title.monitored {
        let scope_keys = crate::acquisition::convergence::convergence_scope_key(
            &SubmissionScope::Title,
            &title.id,
        )
        .map(|scope_key| {
            lost_profile_slots
                .iter()
                .map(|profile_slot| profile_slot.scope_key(&scope_key))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
        reopen_lost_file_coverage(app, &title.id, scope_keys).await;
    }

    let collections = match app
        .services
        .catalog
        .shows
        .list_collections_for_title(&title.id)
        .await
    {
        Ok(collections) => collections,
        Err(error) => {
            warn!(
                error = %error,
                title_id = %title.id,
                "failed to list movie collections during stale cleanup"
            );
            Vec::new()
        }
    };
    let cleanup_ids = cleanup
        .stale_collection_ids
        .iter()
        .cloned()
        .collect::<HashSet<_>>();

    for collection in collections {
        let outside_canonical_folder = collection
            .ordered_path
            .as_deref()
            .is_some_and(|path| movie_scope.file_is_outside_canonical_folder(path));
        let missing_by_path = if let Some(path) = collection.ordered_path.as_deref()
            && !read_volumes.contains_key(path)
            && !reads.seen_on_share.contains(path)
        {
            stale
                .movie_path_confirmed_missing(None, Path::new(path))
                .await
        } else {
            false
        };
        if !outside_canonical_folder && !missing_by_path && !cleanup_ids.contains(&collection.id) {
            continue;
        }

        if let Err(error) = app
            .services
            .catalog
            .shows
            .delete_collection(&collection.id)
            .await
        {
            warn!(
                error = %error,
                collection_id = %collection.id,
                title_id = %title.id,
                "failed to delete stale movie collection after title scan"
            );
        } else {
            title_updated = true;
        }
    }

    title_updated
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LibraryScanFileTotalMode {
    /// One-off title scans: the walk itself publishes and latches the total.
    MarkKnownAfterThisWalk,
    /// Background refresh scans: the pool aggregates totals per accepted work and
    /// latches `file_total_known` once its input is closed and drained.
    BackgroundRefreshAggregate,
    /// Streaming full scans: the pool aggregates totals per accepted work,
    /// but the pipeline coordinator owns the `file_total_known` latch.
    FullScanAggregate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LibraryScanTitleWorkSummaryMode {
    FullScan,
    OneOff,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct LibraryScanMediaAnalysisProfile {
    pub title_group_concurrency: usize,
    pub file_analysis_concurrency_per_title: usize,
}

impl LibraryScanMediaAnalysisProfile {
    fn for_facet(facet: &MediaFacet) -> Self {
        match crate::facet_definition(facet).title_files {
            crate::TitleFiles::OnePrimary => Self {
                title_group_concurrency: crate::LIBRARY_SCAN_MOVIE_TITLE_ANALYSIS_GROUP_CONCURRENCY,
                file_analysis_concurrency_per_title:
                    crate::LIBRARY_SCAN_MOVIE_FILE_ANALYSIS_CONCURRENCY_PER_WALK,
            },
            crate::TitleFiles::OnePerEpisode => Self {
                title_group_concurrency:
                    crate::LIBRARY_SCAN_EPISODIC_TITLE_ANALYSIS_GROUP_CONCURRENCY,
                file_analysis_concurrency_per_title:
                    crate::LIBRARY_SCAN_EPISODIC_FILE_ANALYSIS_CONCURRENCY_PER_WALK,
            },
        }
    }

    fn one_off() -> Self {
        Self {
            title_group_concurrency: 1,
            file_analysis_concurrency_per_title:
                crate::LIBRARY_SCAN_EPISODIC_FILE_ANALYSIS_CONCURRENCY_PER_WALK,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct LibraryScanWorkCoverage {
    full_folder: bool,
    scoped_paths: HashSet<String>,
}

impl LibraryScanWorkCoverage {
    fn from_work(work: &LibraryScanTitleWork) -> Self {
        match &work.scope {
            LibraryScanTitleWorkScope::FullFolder => Self {
                full_folder: true,
                scoped_paths: HashSet::new(),
            },
            LibraryScanTitleWorkScope::PreEnumeratedFullFolder(files) => Self {
                full_folder: true,
                scoped_paths: files.iter().map(|file| file.path.clone()).collect(),
            },
            LibraryScanTitleWorkScope::ScopedFiles(files) => Self {
                full_folder: false,
                scoped_paths: files.iter().map(|file| file.path.clone()).collect(),
            },
        }
    }

    fn absorb(&mut self, other: Self) {
        self.full_folder |= other.full_folder;
        self.scoped_paths.extend(other.scoped_paths);
    }
}

fn analysis_ready_scoped_path_already_covered(
    ready: &std::collections::VecDeque<QueuedLibraryScanTitleAnalysisWork>,
    title_id: &str,
    path: &str,
) -> bool {
    ready
        .iter()
        .filter(|queued| queued.work.title.id == title_id)
        .filter_map(|queued| queued.work.discovered_files())
        .any(|files| files.iter().any(|file| file.path == path))
}

fn analysis_ready_full_folder_already_covered(
    ready: &std::collections::VecDeque<QueuedLibraryScanTitleAnalysisWork>,
    title_id: &str,
) -> bool {
    ready
        .iter()
        .any(|queued| queued.work.title.id == title_id && queued.coverage.full_folder)
}

struct LibraryScanTitleWalkTaskOutput {
    title_id: String,
    discovered_file_count: usize,
    coverage: LibraryScanWorkCoverage,
    absorb_walk_summary: bool,
    created_in_scan: bool,
    arr_files_conflicted: usize,
    result: AppResult<LibraryTitleWalkResult>,
}

struct QueuedLibraryScanTitleAnalysisWork {
    work: LibraryScanTitleWork,
    coverage: LibraryScanWorkCoverage,
}

pub(super) struct LibraryScanMediaWorkReservation {
    pub(super) work: LibraryScanTitleWork,
    coverage: LibraryScanWorkCoverage,
    pub(super) file_count: usize,
}

impl LibraryScanMediaWorkReservation {
    pub(super) fn file_count(&self) -> usize {
        self.file_count
    }
}

/// Media-analysis worker pool: the walk/analyze stage of the scan pipeline.
///
/// Full scans feed it matched title work whose file list already rendezvoused
/// with the candidate inventory upstream; refresh and one-off scans may
/// enqueue deferred work, in which case the walk task discovers the folder
/// inline. Per-title hydration runs inside the walk task so it stays off the
/// candidate-to-match critical path (the streaming pipeline pre-hydrates in
/// bulk, making the per-title check a no-op there).
pub(super) struct LibraryScanMediaAnalysisPool {
    app: AppUseCase,
    folder_roots: std::sync::Arc<crate::folder_ownership::ScanFolderRoots>,
    ownership_context: Option<std::sync::Arc<crate::folder_ownership::ScanOwnershipContext>>,
    actor: User,
    session_id: Option<String>,
    coordinator: Option<LibraryScanCoordinator>,
    cancel_token: Option<CancellationToken>,
    metadata_language: String,
    hydration_source: crate::catalog_workflow::HydrationSource,
    file_total_mode: LibraryScanFileTotalMode,
    summary_mode: LibraryScanTitleWorkSummaryMode,
    analysis_profile: LibraryScanMediaAnalysisProfile,
    arr_files: Option<Arc<ArrFileSnapshot>>,
    input_closed: bool,
    reserved: HashMap<String, LibraryScanWorkCoverage>,
    pending_full: HashMap<String, LibraryScanTitleWork>,
    pending_scoped: HashMap<String, LibraryScanTitleWork>,
    analysis_ready: std::collections::VecDeque<QueuedLibraryScanTitleAnalysisWork>,
    in_flight: HashMap<String, LibraryScanWorkCoverage>,
    completed: HashMap<String, LibraryScanWorkCoverage>,
    work_set: tokio::task::JoinSet<LibraryScanTitleWalkTaskOutput>,
    file_total_known_marked: bool,
    summary: LibraryScanSummary,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct LibraryScanMediaAnalysisPoolDiagnostics {
    pub input_closed: bool,
    pub reserved: usize,
    pub pending_full: usize,
    pub pending_scoped: usize,
    pub analysis_ready: usize,
    pub in_flight: usize,
    pub completed: usize,
    pub walk_tasks: usize,
    pub file_total_known_marked: bool,
}

pub(super) struct LibraryScanMediaAnalysisPolicy {
    session_id: Option<String>,
    coordinator: Option<LibraryScanCoordinator>,
    cancel_token: Option<CancellationToken>,
    hydration_source: crate::catalog_workflow::HydrationSource,
    file_total_mode: LibraryScanFileTotalMode,
    summary_mode: LibraryScanTitleWorkSummaryMode,
    analysis_profile: LibraryScanMediaAnalysisProfile,
}

impl LibraryScanMediaAnalysisPolicy {
    fn from_scan_session(
        app: &AppUseCase,
        session_id: &str,
        cancel_token: Option<CancellationToken>,
        hydration_source: crate::catalog_workflow::HydrationSource,
        file_total_mode: LibraryScanFileTotalMode,
        analysis_profile: LibraryScanMediaAnalysisProfile,
    ) -> Self {
        Self {
            session_id: Some(session_id.to_string()),
            coordinator: Some(LibraryScanCoordinator::new(
                app.clone(),
                session_id.to_string(),
            )),
            cancel_token,
            hydration_source,
            file_total_mode,
            summary_mode: LibraryScanTitleWorkSummaryMode::FullScan,
            analysis_profile,
        }
    }

    pub(super) async fn full_scan_pipeline(
        app: &AppUseCase,
        session_id: &str,
        facet: &MediaFacet,
        cancel_token: Option<CancellationToken>,
    ) -> Self {
        let session = app
            .runtime
            .library
            .library_scan_tracker
            .get_session(session_id)
            .await;
        let hydration_source = session
            .map(|session| hydration_source_for_scan_mode(session.mode))
            .unwrap_or(crate::catalog_workflow::HydrationSource::LibraryScanFull);
        Self::from_scan_session(
            app,
            session_id,
            cancel_token,
            hydration_source,
            LibraryScanFileTotalMode::FullScanAggregate,
            LibraryScanMediaAnalysisProfile::for_facet(facet),
        )
    }

    pub(super) async fn background_refresh(
        app: &AppUseCase,
        session_id: &str,
        cancel_token: Option<CancellationToken>,
    ) -> Self {
        let session = app
            .runtime
            .library
            .library_scan_tracker
            .get_session(session_id)
            .await;
        let analysis_profile = session
            .as_ref()
            .map(|session| LibraryScanMediaAnalysisProfile::for_facet(&session.facet))
            .unwrap_or_else(LibraryScanMediaAnalysisProfile::one_off);
        let hydration_source = session
            .map(|session| hydration_source_for_scan_mode(session.mode))
            .unwrap_or(crate::catalog_workflow::HydrationSource::LibraryScanFull);
        Self::from_scan_session(
            app,
            session_id,
            cancel_token,
            hydration_source,
            LibraryScanFileTotalMode::BackgroundRefreshAggregate,
            analysis_profile,
        )
    }

    fn one_off() -> Self {
        Self {
            session_id: None,
            coordinator: None,
            cancel_token: None,
            hydration_source: crate::catalog_workflow::HydrationSource::Interactive,
            file_total_mode: LibraryScanFileTotalMode::MarkKnownAfterThisWalk,
            summary_mode: LibraryScanTitleWorkSummaryMode::OneOff,
            analysis_profile: LibraryScanMediaAnalysisProfile::one_off(),
        }
    }

    pub(super) fn user_title_refresh() -> Self {
        Self::one_off()
    }

    pub(super) fn scoped_media_scan() -> Self {
        Self::one_off()
    }
}

struct LibraryScanTitleWalkOptions<'a> {
    session_id: Option<&'a str>,
    pre_scanned_files: Option<Vec<LibraryFile>>,
    mode: LibraryScanTitleWalkMode,
    cancel_token: Option<CancellationToken>,
    file_total_mode: LibraryScanFileTotalMode,
    full_folder_scan: bool,
    file_analysis_concurrency: usize,
    judge_library_layout: bool,
    arr_files: HashMap<String, ArrSnapshotFileMatch>,
    /// Linked folders the walk that listed the files found in the title's
    /// folder.
    linked_folders: Vec<PathBuf>,
}

impl LibraryScanMediaAnalysisPool {
    pub(super) async fn for_policy(
        app: &AppUseCase,
        actor: &User,
        policy: LibraryScanMediaAnalysisPolicy,
    ) -> AppResult<Self> {
        Ok(Self {
            app: app.clone(),
            folder_roots: crate::folder_ownership::ScanFolderRoots::load(app).await?,
            ownership_context: crate::folder_ownership::ScanOwnershipContext::current(),
            actor: actor.clone(),
            session_id: policy.session_id,
            coordinator: policy.coordinator,
            cancel_token: policy.cancel_token,
            metadata_language: app.metadata_language().await,
            hydration_source: policy.hydration_source,
            file_total_mode: policy.file_total_mode,
            summary_mode: policy.summary_mode,
            analysis_profile: policy.analysis_profile,
            arr_files: None,
            input_closed: false,
            reserved: HashMap::new(),
            pending_full: HashMap::new(),
            pending_scoped: HashMap::new(),
            analysis_ready: std::collections::VecDeque::new(),
            in_flight: HashMap::new(),
            completed: HashMap::new(),
            work_set: tokio::task::JoinSet::new(),
            file_total_known_marked: false,
            summary: LibraryScanSummary::default(),
        })
    }

    pub(super) fn analysis_profile(&self) -> LibraryScanMediaAnalysisProfile {
        self.analysis_profile
    }

    pub(super) fn set_arr_files(&mut self, arr_files: Option<Arc<ArrFileSnapshot>>) {
        self.arr_files = arr_files;
    }

    pub(super) fn diagnostics(&self) -> LibraryScanMediaAnalysisPoolDiagnostics {
        LibraryScanMediaAnalysisPoolDiagnostics {
            input_closed: self.input_closed,
            reserved: self.reserved.len(),
            pending_full: self.pending_full.len(),
            pending_scoped: self.pending_scoped.len(),
            analysis_ready: self.analysis_ready.len(),
            in_flight: self.in_flight.len(),
            completed: self.completed.len(),
            walk_tasks: self.work_set.len(),
            file_total_known_marked: self.file_total_known_marked,
        }
    }

    fn trim_uncovered_work(&self, work: &mut LibraryScanTitleWork) -> bool {
        let title_id = work.title.id.clone();
        if work.has_full_folder_coverage() && self.full_folder_already_covered(&title_id) {
            return false;
        }

        let has_full_folder_coverage = work.has_full_folder_coverage();
        if let Some(files) = work.discovered_files_mut() {
            files.retain(|file| !self.scoped_path_already_covered(&title_id, &file.path));
            if files.is_empty() && !has_full_folder_coverage {
                return false;
            }
        }

        true
    }

    fn enqueue_work(&mut self, mut work: LibraryScanTitleWork) -> bool {
        if self.input_closed {
            return false;
        }

        if !self.trim_uncovered_work(&mut work) {
            return false;
        }

        if work.requires_folder_enumeration() {
            merge_library_scan_title_work(&mut self.pending_full, work)
        } else {
            merge_library_scan_title_work(&mut self.pending_scoped, work)
        }
    }

    pub(super) fn reserve_work(
        &mut self,
        mut work: LibraryScanTitleWork,
    ) -> Option<LibraryScanMediaWorkReservation> {
        if self.input_closed {
            return None;
        }

        if !self.trim_uncovered_work(&mut work) {
            return None;
        }

        let title_id = work.title.id.clone();
        let coverage = LibraryScanWorkCoverage::from_work(&work);
        let file_count = work.discovered_file_count();
        self.reserved
            .entry(title_id)
            .or_default()
            .absorb(coverage.clone());
        Some(LibraryScanMediaWorkReservation {
            work,
            coverage,
            file_count,
        })
    }

    pub(super) fn commit_reserved(&mut self, reservation: LibraryScanMediaWorkReservation) {
        let LibraryScanMediaWorkReservation { work, coverage, .. } = reservation;
        self.analysis_ready
            .push_back(QueuedLibraryScanTitleAnalysisWork { work, coverage });
    }

    pub(super) async fn fail_reserved(
        &mut self,
        reservation: LibraryScanMediaWorkReservation,
        reason: &str,
    ) {
        warn!(
            title_id = %reservation.work.title.id,
            title_name = %reservation.work.title.name,
            files = reservation.file_count,
            reason = %reason,
            "library scan reserved media work failed before analysis"
        );
        if reservation.file_count > 0
            && let Some(coordinator) = self.coordinator.as_ref()
        {
            coordinator
                .mark_file_failed_and_publish(reservation.file_count)
                .await;
        }
        if let Some(snapshot) = self.arr_files.as_ref()
            && let Some(files) = reservation.work.discovered_files()
        {
            self.summary.arr_files_conflicted += snapshot.matching_path_count(files);
        }
    }

    pub(super) async fn pump(&mut self) -> AppResult<()> {
        self.reap_completed_ready().await?;
        if library_scan_cancel_requested(self.cancel_token.as_ref()) {
            return Ok(());
        }
        self.promote_pending().await;
        self.launch_analysis().await?;
        self.mark_file_total_known_if_ready().await
    }

    pub(super) fn close_input(&mut self) {
        self.input_closed = true;
    }

    pub(super) async fn finish(&mut self) -> AppResult<LibraryScanSummary> {
        self.input_closed = true;
        loop {
            self.reap_completed_ready().await?;
            if library_scan_cancel_requested(self.cancel_token.as_ref()) {
                self.drain_cancelled_walks().await?;
                break;
            }

            self.promote_pending().await;
            self.launch_analysis().await?;
            self.mark_file_total_known_if_ready().await?;

            if self.pending_full.is_empty()
                && self.pending_scoped.is_empty()
                && self.analysis_ready.is_empty()
                && self.work_set.is_empty()
            {
                break;
            }

            if !self.work_set.is_empty() {
                self.reap_next_completed_or_cancelled().await?;
            } else {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }

        Ok(self.summary.clone())
    }

    /// Stop queued work, abort unfinished walks, and absorb any walk output
    /// that completed before the abort landed. Used when the scan fails
    /// terminally (for example root discovery failure) and no success progress
    /// latch may be published.
    pub(super) async fn drain_for_failure(&mut self) -> AppResult<()> {
        self.input_closed = true;
        self.drain_cancelled_walks().await
    }

    async fn drain_cancelled_walks(&mut self) -> AppResult<()> {
        self.pending_full.clear();
        self.pending_scoped.clear();
        self.reserved.clear();
        self.analysis_ready.clear();
        self.work_set.abort_all();
        while let Some(result) = self.work_set.join_next().await {
            match result {
                Ok(output) => self.handle_walk_task_result(Ok(output)).await?,
                Err(error) if error.is_cancelled() => {}
                Err(error) => return Err(AppError::Repository(error.to_string())),
            }
        }
        self.in_flight.clear();
        Ok(())
    }

    fn scoped_path_already_covered(&self, title_id: &str, path: &str) -> bool {
        self.completed
            .get(title_id)
            .is_some_and(|coverage| coverage.scoped_paths.contains(path))
            || self
                .in_flight
                .get(title_id)
                .is_some_and(|coverage| coverage.scoped_paths.contains(path))
            || analysis_ready_scoped_path_already_covered(&self.analysis_ready, title_id, path)
            || self
                .reserved
                .get(title_id)
                .is_some_and(|coverage| coverage.scoped_paths.contains(path))
            || self
                .pending_scoped
                .get(title_id)
                .and_then(LibraryScanTitleWork::discovered_files)
                .is_some_and(|files| files.iter().any(|file| file.path == path))
    }

    fn full_folder_already_covered(&self, title_id: &str) -> bool {
        self.completed
            .get(title_id)
            .is_some_and(|coverage| coverage.full_folder)
            || self
                .in_flight
                .get(title_id)
                .is_some_and(|coverage| coverage.full_folder)
            || analysis_ready_full_folder_already_covered(&self.analysis_ready, title_id)
            || self
                .reserved
                .get(title_id)
                .is_some_and(|coverage| coverage.full_folder)
            || self
                .pending_scoped
                .get(title_id)
                .is_some_and(LibraryScanTitleWork::has_full_folder_coverage)
            || self.pending_full.contains_key(title_id)
    }

    /// Move merged pending work into the analysis queue, publishing file
    /// totals for work that already knows its file list.
    async fn promote_pending(&mut self) {
        let mut works = Vec::new();
        for (_, work) in self.pending_full.drain() {
            works.push(work);
        }
        for (_, work) in self.pending_scoped.drain() {
            works.push(work);
        }
        works.sort_by(|left, right| left.title.id.cmp(&right.title.id));

        for work in works {
            let coverage = LibraryScanWorkCoverage::from_work(&work);
            let discovered_file_count = work.discovered_file_count();
            if discovered_file_count > 0
                && !self.file_total_known_marked
                && self.file_total_mode == LibraryScanFileTotalMode::BackgroundRefreshAggregate
                && let Some(coordinator) = self.coordinator.as_ref()
            {
                coordinator
                    .add_file_total_and_publish(discovered_file_count)
                    .await;
            }
            self.analysis_ready
                .push_back(QueuedLibraryScanTitleAnalysisWork { work, coverage });
        }
    }

    fn pop_analysis_ready_work(&mut self) -> Option<QueuedLibraryScanTitleAnalysisWork> {
        let len = self.analysis_ready.len();
        for _ in 0..len {
            let queued = self.analysis_ready.pop_front()?;
            if self.in_flight.contains_key(&queued.work.title.id) {
                self.analysis_ready.push_back(queued);
            } else {
                return Some(queued);
            }
        }
        None
    }

    async fn launch_analysis(&mut self) -> AppResult<()> {
        while !library_scan_cancel_requested(self.cancel_token.as_ref()) {
            if self.in_flight.len() >= self.analysis_profile.title_group_concurrency {
                debug!(
                    analysis_ready = self.analysis_ready.len(),
                    in_flight = self.in_flight.len(),
                    walk_tasks = self.work_set.len(),
                    title_group_concurrency = self.analysis_profile.title_group_concurrency,
                    "library scan media analysis launch waiting for local profile cap"
                );
                break;
            }
            let Some(queued) = self.pop_analysis_ready_work() else {
                break;
            };
            self.spawn_walk(queued).await?;
        }
        Ok(())
    }

    async fn spawn_walk(&mut self, queued: QueuedLibraryScanTitleAnalysisWork) -> AppResult<()> {
        let QueuedLibraryScanTitleAnalysisWork { work, coverage } = queued;
        let title_id = work.title.id.clone();
        self.in_flight.insert(title_id.clone(), coverage.clone());
        let absorb_walk_summary = self.summary_mode == LibraryScanTitleWorkSummaryMode::OneOff
            || matches!(work.facet_plan, LibraryScanTitleFacetPlan::Movie(_));
        let full_folder_scan = coverage.full_folder;
        let created_in_scan = work.created_in_scan;
        debug!(
            in_flight = self.in_flight.len(),
            analysis_ready = self.analysis_ready.len(),
            walk_tasks = self.work_set.len(),
            full_folder_scan,
            scoped_files = coverage.scoped_paths.len(),
            "library scan media analysis walk launched"
        );
        let app = self.app.clone();
        let actor = self.actor.clone();
        let session_id = self.session_id.clone();
        let coordinator = self.coordinator.clone();
        let cancel_token = self.cancel_token.clone();
        let file_total_mode = self.file_total_mode;
        let metadata_language = self.metadata_language.clone();
        let hydration_source = self.hydration_source;
        let file_analysis_concurrency = self.analysis_profile.file_analysis_concurrency_per_title;
        let folder_roots = self.folder_roots.clone();
        let ownership_context = self.ownership_context.clone();
        let arr_files = self.arr_files.clone();
        self.work_set.spawn(async move {
            let walk = hydrate_enumerate_and_walk_title_work(
                &app,
                &actor,
                work,
                LibraryScanTitleWalkTaskContext {
                    session_id,
                    coordinator,
                    cancel_token,
                    file_total_mode,
                    full_folder_scan,
                    metadata_language,
                    hydration_source,
                    file_analysis_concurrency,
                    arr_files,
                },
            );
            let (discovered_file_count, arr_files_conflicted, result) =
                crate::folder_ownership::SCAN_FOLDER_ROOTS
                    .scope(
                        folder_roots,
                        crate::folder_ownership::with_scan_ownership(ownership_context, walk),
                    )
                    .await;
            LibraryScanTitleWalkTaskOutput {
                title_id,
                discovered_file_count,
                coverage,
                absorb_walk_summary,
                created_in_scan,
                arr_files_conflicted,
                result,
            }
        });
        Ok(())
    }

    async fn reap_completed_ready(&mut self) -> AppResult<()> {
        while let Some(result) = self.work_set.try_join_next() {
            debug!(
                in_flight = self.in_flight.len(),
                analysis_ready = self.analysis_ready.len(),
                walk_tasks = self.work_set.len(),
                "library scan media analysis walk completed"
            );
            self.handle_walk_task_result(result).await?;
        }
        Ok(())
    }

    async fn reap_next_completed_or_cancelled(&mut self) -> AppResult<()> {
        if self.work_set.is_empty() {
            return Ok(());
        }

        if let Some(cancel_token) = self.cancel_token.as_ref() {
            tokio::select! {
                biased;
                _ = cancel_token.cancelled() => {}
                result = self.work_set.join_next() => {
                    if let Some(result) = result {
                        self.handle_walk_task_result(result).await?;
                    }
                }
            }
            return Ok(());
        }

        if let Some(result) = self.work_set.join_next().await {
            self.handle_walk_task_result(result).await?;
        }
        Ok(())
    }

    async fn mark_file_total_known_if_ready(&mut self) -> AppResult<()> {
        if self.file_total_mode != LibraryScanFileTotalMode::BackgroundRefreshAggregate
            || self.file_total_known_marked
            || !self.input_closed
            || library_scan_cancel_requested(self.cancel_token.as_ref())
            || !self.pending_full.is_empty()
            || !self.pending_scoped.is_empty()
            || !self.analysis_ready.is_empty()
            || !self.work_set.is_empty()
        {
            return Ok(());
        }

        if let Some(coordinator) = self.coordinator.as_ref() {
            coordinator.mark_file_total_known_and_publish().await;
        }
        self.file_total_known_marked = true;
        Ok(())
    }

    async fn handle_walk_task_result(
        &mut self,
        result: Result<LibraryScanTitleWalkTaskOutput, tokio::task::JoinError>,
    ) -> AppResult<()> {
        let output = result.map_err(|error| AppError::Repository(error.to_string()))?;
        self.in_flight.remove(&output.title_id);
        match output.result {
            Ok(walk_result) => {
                self.completed
                    .entry(output.title_id)
                    .or_default()
                    .absorb(output.coverage);
                if output.absorb_walk_summary {
                    let mut summary = walk_result.summary;
                    if output.created_in_scan {
                        summary.imported = summary.imported.saturating_sub(1);
                    }
                    self.summary.absorb(&summary);
                } else {
                    self.summary.arr_files_direct += walk_result.summary.arr_files_direct;
                    self.summary.arr_files_from_history +=
                        walk_result.summary.arr_files_from_history;
                    self.summary.arr_files_conflicted += walk_result.summary.arr_files_conflicted;
                }
            }
            Err(error) => {
                if self.summary_mode == LibraryScanTitleWorkSummaryMode::OneOff {
                    return Err(error);
                }
                self.summary.arr_files_conflicted += output.arr_files_conflicted;
                warn!(
                    error = %error,
                    title_id = %output.title_id,
                    "library scan title walk failed"
                );
                if output.discovered_file_count > 0
                    && let Some(coordinator) = self.coordinator.as_ref()
                {
                    coordinator
                        .mark_file_failed(output.discovered_file_count)
                        .await;
                    coordinator.publish_progress().await;
                }
            }
        }
        Ok(())
    }
}

impl LibraryScanTitleWorkQueue for LibraryScanMediaAnalysisPool {
    fn enqueue(&mut self, work: LibraryScanTitleWork) -> bool {
        self.enqueue_work(work)
    }
}

struct LibraryScanTitleWalkTaskContext {
    session_id: Option<String>,
    coordinator: Option<LibraryScanCoordinator>,
    cancel_token: Option<CancellationToken>,
    file_total_mode: LibraryScanFileTotalMode,
    full_folder_scan: bool,
    metadata_language: String,
    hydration_source: crate::catalog_workflow::HydrationSource,
    file_analysis_concurrency: usize,
    arr_files: Option<Arc<ArrFileSnapshot>>,
}

/// One media-analysis task: per-title hydration guard, inline folder
/// discovery for deferred work, then the title walk. Returns the file count
/// known at the point of failure so failed work can be accounted against the
/// published file totals.
async fn hydrate_enumerate_and_walk_title_work(
    app: &AppUseCase,
    actor: &User,
    mut work: LibraryScanTitleWork,
    ctx: LibraryScanTitleWalkTaskContext,
) -> (usize, usize, AppResult<LibraryTitleWalkResult>) {
    let mut known_file_count = work.discovered_file_count();

    let hydration = async {
        if title_requires_scan_hydration(app, &work.title, &ctx.metadata_language).await? {
            let target = crate::catalog_workflow::HydrationTarget {
                title: work.title.clone(),
                requested_tvdb_id: None,
                requested_movie_ref: None,
                sync_wanted_after_completion: false,
                source: ctx.hydration_source,
            };
            let outcome = app
                .hydrate_titles_bulk_cancellable(vec![target], ctx.cancel_token.as_ref())
                .await?;
            if let Some((_, reason)) = outcome
                .failed_titles
                .into_iter()
                .find(|(title_id, _)| title_id == &work.title.id)
            {
                return Err(reason.into_app_error());
            }
            if let Some((_, hydrated)) = outcome
                .hydrated_titles
                .into_iter()
                .find(|(title_id, _)| title_id == &work.title.id)
            {
                work.title = hydrated;
            }
        }
        Ok(())
    }
    .await;
    if let Err(error) = hydration {
        let conflicts = ctx
            .arr_files
            .as_ref()
            .zip(work.discovered_files())
            .map_or_default(|(snapshot, files)| snapshot.matching_path_count(files));
        return (known_file_count, conflicts, Err(error));
    }

    if work.requires_folder_enumeration() {
        match enumerate_library_scan_title_work(
            app,
            work,
            ctx.session_id.as_deref(),
            ctx.cancel_token.clone(),
        )
        .await
        {
            Ok(enumerated) => {
                work = enumerated;
                known_file_count = work.discovered_file_count();
                if known_file_count > 0
                    && ctx.file_total_mode == LibraryScanFileTotalMode::BackgroundRefreshAggregate
                    && let Some(coordinator) = ctx.coordinator.as_ref()
                {
                    coordinator
                        .add_file_total_and_publish(known_file_count)
                        .await;
                }
            }
            Err(error) => return (known_file_count, 0, Err(error)),
        }
    }

    let arr_files = if let Some(snapshot) = ctx.arr_files {
        let paths = work
            .discovered_files()
            .into_iter()
            .flatten()
            .map(|file| file.path.as_str());
        snapshot.lookup(paths).await
    } else {
        HashMap::new()
    };
    let result = app
        .walk_library_title(
            actor,
            LibraryScanTitleWalkRequest {
                work,
                session_id: ctx.session_id,
                cancel_token: ctx.cancel_token,
                file_total_mode: ctx.file_total_mode,
                full_folder_scan: ctx.full_folder_scan,
                file_analysis_concurrency: ctx.file_analysis_concurrency,
                arr_files,
            },
        )
        .await;
    (known_file_count, 0, result)
}

async fn enumerate_library_scan_title_work(
    app: &AppUseCase,
    mut work: LibraryScanTitleWork,
    session_id: Option<&str>,
    cancel_token: Option<CancellationToken>,
) -> AppResult<LibraryScanTitleWork> {
    if !work.requires_folder_enumeration() {
        return Ok(work);
    }
    if library_scan_cancel_requested(cancel_token.as_ref()) {
        return Err(AppError::Canceled("library scan canceled".into()));
    }

    let links = TitleFolderLinks::for_walk(session_id, work.mode);
    let (files, linked) = match &work.facet_plan {
        LibraryScanTitleFacetPlan::Movie(_) => {
            discover_movie_title_files(app, &work.title, links).await?
        }
        LibraryScanTitleFacetPlan::Episodic => {
            discover_episodic_title_files_for_progress(app, &work.title, links).await?
        }
    };
    work.scope = LibraryScanTitleWorkScope::PreEnumeratedFullFolder(files);
    work.linked_folders.extend(linked);
    Ok(work)
}

/// The outcome of one file's analysis task.
///
/// The plan travels back out with the analysis result so that a failure can
/// be attributed to the file it belongs to. Returning a bare `Err` would end
/// the whole title walk and drop every file still queued behind it.
struct TitleScanAnalysisTaskResult {
    plan: PlannedTitleScanFile,
    analysis: AppResult<crate::media::discs::CataloguedMediaAnalysis>,
    elapsed: Duration,
}

fn launch_pending_title_scan_analysis_tasks(
    analysis_set: &mut tokio::task::JoinSet<TitleScanAnalysisTaskResult>,
    pending_analysis_plans: &mut std::collections::VecDeque<PlannedTitleScanFile>,
    app: AppUseCase,
    analysis_limit: std::sync::Arc<tokio::sync::Semaphore>,
    file_analysis_concurrency: usize,
    cancel_token: Option<&CancellationToken>,
) {
    while !library_scan_cancel_requested(cancel_token)
        && analysis_set.len() < file_analysis_concurrency
    {
        let Some(plan) = pending_analysis_plans.pop_front() else {
            break;
        };
        let app = app.clone();
        let analysis_limit = analysis_limit.clone();
        let file_path = plan.file.path.clone();
        analysis_set.spawn(async move {
            tracing::debug!(file_path = %file_path, "title scan analysis task: start");
            let analysis_started = Instant::now();
            let permit = analysis_limit
                .acquire_owned()
                .await
                .map_err(|error| AppError::Repository(error.to_string()));
            let _permit = match permit {
                Ok(permit) => permit,
                Err(error) => {
                    return TitleScanAnalysisTaskResult {
                        plan,
                        analysis: Err(error),
                        elapsed: analysis_started.elapsed(),
                    };
                }
            };
            let file_id = match &plan.record {
                PlannedTitleScanRecord::Existing { file_id, .. } => Some(file_id.as_str()),
                PlannedTitleScanRecord::New => None,
            };
            let analysis = app
                .analyze_catalogued_media_file(file_id, stored_path_to_path_buf(&file_path))
                .await;
            tracing::debug!(
                file_path = %file_path,
                failed = analysis.is_err(),
                "title scan analysis task: complete"
            );
            TitleScanAnalysisTaskResult {
                plan,
                analysis,
                elapsed: analysis_started.elapsed(),
            }
        });
    }
}

struct TitleScanAnalysisFinalizeContext<'a> {
    app: &'a AppUseCase,
    title: &'a Title,
    scan_mode: &'a LibraryScanMode,
    episode_links: &'a mut HashSet<(String, String)>,
    summary: &'a mut LibraryScanSummary,
    db_elapsed: &'a mut Duration,
    external_subtitle_cache: &'a mut crate::subtitles::ExternalSubtitleDirectoryCache,
    episode_completions: &'a mut super::ScannedEpisodeCompletions,
    pending_progress: &'a mut TitleScanProgressDelta,
    session_id: Option<&'a str>,
    title_updated_since_emit: &'a mut bool,
    cancel_token: Option<&'a CancellationToken>,
    cleared_unmatched: &'a mut ClearedLibraryScanUnmatchedItems,
}

async fn finalize_title_scan_analysis_task_result(
    ctx: TitleScanAnalysisFinalizeContext<'_>,
    result: Result<TitleScanAnalysisTaskResult, tokio::task::JoinError>,
) -> AppResult<Duration> {
    let TitleScanAnalysisTaskResult {
        plan,
        analysis,
        elapsed: analysis_duration,
    } = result.map_err(|error| AppError::Repository(error.to_string()))?;
    if library_scan_cancel_requested(ctx.cancel_token) {
        return Ok(analysis_duration);
    }

    let file_path = plan.file.path.clone();
    // One file's analysis failing is that file's problem. The file is still
    // catalogued (without analysis details) and marked scan_failed with the
    // real error, and the walk carries on with the rest of the title.
    let analysis_outcome = match analysis {
        Ok(outcome) => Some(outcome),
        Err(error) => {
            warn!(
                error = %error,
                title_id = %ctx.title.id,
                title_name = %ctx.title.name,
                file_path = %file_path,
                "media analysis failed for one file during title scan; continuing with the title"
            );
            return finalize_failed_title_scan_analysis(ctx, plan, error, analysis_duration).await;
        }
    };
    debug!(
        title_id = %ctx.title.id,
        title_name = %ctx.title.name,
        file_path = %file_path,
        "title scan stage: finalize file begin"
    );
    let outcome = finalize_title_scan_file(
        ctx.app,
        ctx.title,
        plan,
        analysis_outcome,
        ctx.scan_mode.clone(),
        ctx.episode_links,
        ctx.summary,
        ctx.db_elapsed,
        ctx.external_subtitle_cache,
        ctx.episode_completions,
    )
    .await?;
    if outcome.progress.failed == 0 {
        ctx.cleared_unmatched
            .push(&ctx.title.facet, &ctx.title.library_id, &file_path);
    }
    ctx.pending_progress.absorb(outcome.progress);
    *ctx.title_updated_since_emit |= outcome.title_updated;
    flush_title_scan_progress_batch(ctx.app, ctx.session_id, ctx.pending_progress).await;
    debug!(
        title_id = %ctx.title.id,
        title_name = %ctx.title.name,
        file_path = %file_path,
        "title scan stage: finalize file complete"
    );

    Ok(analysis_duration)
}

/// Record one file's failed analysis without ending the title walk.
///
/// The file is still catalogued, so it stays visible and importable the way
/// Sonarr keeps a file whose media info could not be read, and its record is
/// flagged `scan_failed` with the real error. The delta counts the file as
/// failed so the scan's progress reports it instead of silently losing it.
async fn finalize_failed_title_scan_analysis(
    ctx: TitleScanAnalysisFinalizeContext<'_>,
    plan: PlannedTitleScanFile,
    error: AppError,
    analysis_duration: Duration,
) -> AppResult<Duration> {
    let file_path = plan.file.path.clone();
    let guarded_insert = plan.arr_file.is_some();
    let outcome = finalize_title_scan_file(
        ctx.app,
        ctx.title,
        plan,
        None,
        ctx.scan_mode.clone(),
        ctx.episode_links,
        ctx.summary,
        ctx.db_elapsed,
        ctx.external_subtitle_cache,
        ctx.episode_completions,
    )
    .await?;

    let files = &ctx.app.services.library.media_files;
    let file_id = if guarded_insert {
        Ok(outcome.file_id)
    } else {
        files
            .get_media_file_summary_by_path(&file_path)
            .await
            .map(|file| file.map(|file| file.id))
    };
    match file_id {
        Ok(Some(file_id)) => {
            if let Err(mark_error) = ctx
                .app
                .services
                .library
                .media_files
                .mark_scan_failed(&file_id, &error.to_string())
                .await
            {
                warn!(
                    error = %mark_error,
                    title_id = %ctx.title.id,
                    file_path = %file_path,
                    "failed to mark media file as scan_failed after a failed title scan analysis"
                );
            }
        }
        Ok(None) => {}
        Err(lookup_error) => {
            warn!(
                error = %lookup_error,
                title_id = %ctx.title.id,
                file_path = %file_path,
                "failed to look up media file after a failed title scan analysis"
            );
        }
    }

    ctx.pending_progress
        .absorb(TitleScanProgressDelta::failed(1));
    *ctx.title_updated_since_emit |= outcome.title_updated;
    flush_title_scan_progress_batch(ctx.app, ctx.session_id, ctx.pending_progress).await;

    Ok(analysis_duration)
}

fn title_scan_facet_plan(title: &Title) -> LibraryScanTitleFacetPlan {
    match crate::facet_definition(&title.facet).title_files {
        crate::TitleFiles::OnePrimary => {
            LibraryScanTitleFacetPlan::Movie(LibraryScanMovieCleanupContext::default())
        }
        crate::TitleFiles::OnePerEpisode => LibraryScanTitleFacetPlan::Episodic,
    }
}

impl AppUseCase {
    async fn execute_title_scan_work_with_policy(
        &self,
        actor: &User,
        work: LibraryScanTitleWork,
        policy: LibraryScanMediaAnalysisPolicy,
    ) -> AppResult<LibraryScanSummary> {
        let mut executor = LibraryScanMediaAnalysisPool::for_policy(self, actor, policy).await?;
        executor.enqueue(work);
        executor.close_input();
        executor.finish().await
    }

    async fn execute_user_title_refresh_work(
        &self,
        actor: &User,
        mut work: LibraryScanTitleWork,
    ) -> AppResult<LibraryScanSummary> {
        self.refresh_title_metadata_for_user_scan(&mut work.title)
            .await?;
        self.execute_title_scan_work_with_policy(
            actor,
            work,
            LibraryScanMediaAnalysisPolicy::user_title_refresh(),
        )
        .await
    }

    async fn refresh_title_metadata_for_user_scan(&self, title: &mut Title) -> AppResult<()> {
        let library_ids = vec![title.library_id.clone()];
        let forced_ids = self
            .services
            .catalog
            .titles
            .list_title_ids_with_metadata_hydration_due(Some(title.facet.clone()), &library_ids)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let mut titles = vec![title.clone()];
        super::scan_metadata_refresh::refresh_titles_metadata_for_scan_policy(
            self,
            &mut titles,
            &forced_ids,
            super::scan_metadata_refresh::LibraryScanMetadataRefreshMode::UserInitiatedTitleRefresh,
        )
        .await?;
        if let Some(refreshed) = titles.pop() {
            *title = refreshed;
        }
        Ok(())
    }

    async fn execute_scoped_media_scan_work(
        &self,
        actor: &User,
        work: LibraryScanTitleWork,
    ) -> AppResult<LibraryScanSummary> {
        self.execute_title_scan_work_with_policy(
            actor,
            work,
            LibraryScanMediaAnalysisPolicy::scoped_media_scan(),
        )
        .await
    }

    /// Restore reusable technical evidence after ownership reconciliation recreated rows.
    pub(crate) async fn restore_folder_reconciliation_analysis(
        &self,
        title_ids: &[String],
        cached: &[TitleMediaFile],
    ) -> AppResult<()> {
        let cached_by_path = cached
            .iter()
            .map(|file| (file.file_path.as_str(), file))
            .collect::<HashMap<_, _>>();
        for current in self
            .services
            .library
            .media_files
            .list_media_files_for_titles(title_ids)
            .await?
        {
            let Some(previous) = cached_by_path.get(current.file_path.as_str()) else {
                continue;
            };
            if current.id == previous.id {
                continue;
            }
            let destination = stored_path_to_path_buf(&current.file_path);
            let _permit = self
                .runtime
                .imports
                .execution_coordinator
                .acquire_destination(&destination)
                .await;
            let snapshot = file_source_snapshot_from_path(&destination).await?;
            // A missing signature is not enough evidence to transfer another row's analysis.
            if previous.source_signature_scheme.is_none()
                || !title_media_file_matches_snapshot(previous, &snapshot)
            {
                continue;
            }
            let mut details = previous.analysis_details.clone();
            if current.title_id != previous.title_id
                && let Some(disc) = details.disc.as_mut()
            {
                disc.selection.episode_mappings.clear();
            }
            let analysis = crate::MediaFileAnalysis {
                details,
                video_codec: previous.video_codec,
                video_width: previous.video_width,
                video_height: previous.video_height,
                video_bitrate_kbps: previous.video_bitrate_kbps,
                video_bit_depth: previous.video_bit_depth,
                video_hdr_format: previous.video_hdr_format.clone(),
                dovi_profile: previous.dovi_profile,
                dovi_bl_compat_id: previous.dovi_bl_compat_id,
                video_frame_rate: previous.video_frame_rate.clone(),
                video_profile: previous.video_profile.clone(),
                audio_codec: previous.audio_codec.clone(),
                audio_profile: previous.audio_profile.clone(),
                audio_channels: previous.audio_channels,
                audio_bitrate_kbps: previous.audio_bitrate_kbps,
                audio_languages: previous.audio_languages.clone(),
                audio_streams: previous.audio_streams.clone(),
                subtitle_languages: previous.subtitle_languages.clone(),
                subtitle_codecs: previous.subtitle_codecs.clone(),
                subtitle_streams: previous.subtitle_streams.clone(),
                has_multiaudio: previous.has_multiaudio,
                duration_seconds: previous.duration_seconds,
                num_chapters: previous.num_chapters,
                container_format: previous.container_format.clone(),
            };
            self.services
                .library
                .media_files
                .update_media_file_analysis_if_unchanged(&current, analysis)
                .await?;
        }
        Ok(())
    }

    /// Rebuild associations from an owned folder without refreshing metadata or probing media.
    pub(crate) async fn reconcile_title_folder(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<LibraryScanSummary> {
        let started = Instant::now();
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
        self.require_library_management_permission(actor, &title.library_id)
            .await?;
        let folder = title
            .folder_path
            .as_deref()
            .filter(|folder| !folder.trim().is_empty())
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::LibraryReason::TitleNoOwnedFolder,
                    "title has no owned folder",
                )
            })?;
        // The scoped walk below attaches whatever the folder holds, so a
        // record that is a library root would hand the title every file in
        // the library.
        crate::folder_ownership::ensure_title_folder_is_not_a_library_root(self, &title).await?;
        if !episodic_title_directory_present(&stored_path_to_path_buf(folder)).await? {
            return Err(AppError::validation_refused(
                crate::LibraryReason::OwnedFolderUnavailable,
                "owned folder is unavailable",
            ));
        }
        let files = self
            .services
            .library
            .library_scanner
            .scan_library(folder)
            .await?;
        let discovery_ms = elapsed_ms_u64(started);
        let file_count = files.len();
        let work = LibraryScanTitleWork {
            facet_plan: title_scan_facet_plan(&title),
            title,
            scope: LibraryScanTitleWorkScope::ScopedFiles(files),
            mode: LibraryScanTitleWalkMode::FolderReconciliation,
            created_in_scan: false,
            judge_library_layout: true,
            linked_folders: Vec::new(),
        };
        let result = self
            .walk_library_title(
                actor,
                LibraryScanTitleWalkRequest {
                    work,
                    session_id: None,
                    cancel_token: None,
                    file_total_mode: LibraryScanFileTotalMode::MarkKnownAfterThisWalk,
                    full_folder_scan: true,
                    file_analysis_concurrency: 1,
                    arr_files: HashMap::new(),
                },
            )
            .await;
        tracing::info!(
            title_id,
            file_count,
            discovery_ms,
            elapsed_ms = elapsed_ms_u64(started),
            "folder reconciliation completed"
        );
        result.map(|result| result.summary)
    }

    pub async fn scan_title_library(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<LibraryScanSummary> {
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
        self.require_library_management_permission(actor, &title.library_id)
            .await?;
        let folder_was_missing = !title_has_recorded_folder(&title);
        self.record_missing_title_folder_for_rescan(&mut title)
            .await?;

        let work = LibraryScanTitleWork {
            facet_plan: title_scan_facet_plan(&title),
            title,
            scope: LibraryScanTitleWorkScope::FullFolder,
            mode: LibraryScanTitleWalkMode::OneOff,
            created_in_scan: false,
            judge_library_layout: true,
            linked_folders: Vec::new(),
        };

        let summary = self.execute_user_title_refresh_work(actor, work).await?;
        // Files this walk recorded can settle a folder the earlier ones could
        // not.
        if folder_was_missing
            && let Some(mut title) = self.services.catalog.titles.get_by_id(title_id).await?
            && !title_has_recorded_folder(&title)
        {
            self.record_missing_title_folder_for_rescan(&mut title)
                .await?;
        }
        Ok(summary)
    }

    /// Record the folder of a title that has none, as a library scan records
    /// the folder it matched a title to: the one folder the title's recorded
    /// files sit in, claimed with the scan's checks. Files in more than one
    /// folder, or a folder the claim refuses, leave the title as it was and
    /// the rescan goes on without it.
    async fn record_missing_title_folder_for_rescan(&self, title: &mut Title) -> AppResult<()> {
        if title_has_recorded_folder(title) {
            return Ok(());
        }
        let recorded_paths: Vec<String> = self
            .services
            .library
            .media_files
            .list_media_file_summaries_for_title(&title.id)
            .await?
            .into_iter()
            .map(|file| file.file_path)
            .collect();
        if recorded_paths.is_empty() {
            return Ok(());
        }
        let folder =
            match super::super::user_delete::implied_title_folder_for(self, title, &recorded_paths)
                .await
            {
                Ok(folder) => folder,
                Err(
                    AppError::Validation(_)
                    | AppError::ValidationRefused { .. }
                    | AppError::ValidationRefusedWithCount { .. },
                ) => return Ok(()),
                Err(error) => return Err(error),
            };
        match crate::folder_ownership::claim_title_folder_for_scan_if_missing(self, title, &folder)
            .await
        {
            Ok(()) => Ok(()),
            Err(
                error @ (AppError::Validation(_)
                | AppError::ValidationRefused { .. }
                | AppError::ValidationRefusedWithCount { .. }),
            ) => {
                tracing::info!(
                    title_id = %title.id,
                    folder_path = %folder.display(),
                    error = %error,
                    "title rescan did not record the folder its files are in"
                );
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    pub(crate) async fn scan_title_library_with_discovered_files(
        &self,
        actor: &User,
        title: Title,
        discovered_files: Vec<LibraryFile>,
    ) -> AppResult<LibraryScanSummary> {
        self.scan_title_library_with_discovered_files_judged(actor, title, discovered_files, true)
            .await
    }

    /// Links a file Scryer itself put back, such as a restored recycled file.
    /// Its name is Scryer's own, so the scan does not judge the title's
    /// Library numbering from it.
    pub(crate) async fn scan_title_library_with_restored_files(
        &self,
        actor: &User,
        title: Title,
        discovered_files: Vec<LibraryFile>,
    ) -> AppResult<LibraryScanSummary> {
        self.scan_title_library_with_discovered_files_judged(actor, title, discovered_files, false)
            .await
    }

    pub(crate) async fn scan_title_library_with_discovered_files_judged(
        &self,
        actor: &User,
        title: Title,
        discovered_files: Vec<LibraryFile>,
        judge_library_layout: bool,
    ) -> AppResult<LibraryScanSummary> {
        if let Err(error) = self
            .require_library_management_permission(actor, &title.library_id)
            .await
        {
            match error {
                AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. } => {
                    self.require_library_permission(
                        actor,
                        &title.library_id,
                        scryer_domain::LibraryPermission::ManageTitles,
                    )
                    .await?;
                }
                error => return Err(error),
            }
        }

        let work = LibraryScanTitleWork {
            facet_plan: title_scan_facet_plan(&title),
            title,
            scope: LibraryScanTitleWorkScope::ScopedFiles(discovered_files),
            mode: LibraryScanTitleWalkMode::OneOff,
            created_in_scan: false,
            judge_library_layout,
            linked_folders: Vec::new(),
        };
        self.execute_scoped_media_scan_work(actor, work).await
    }

    pub(crate) async fn walk_library_title(
        &self,
        actor: &User,
        request: LibraryScanTitleWalkRequest,
    ) -> AppResult<LibraryTitleWalkResult> {
        let LibraryScanTitleWalkRequest {
            work,
            session_id,
            cancel_token,
            file_total_mode,
            full_folder_scan,
            file_analysis_concurrency,
            arr_files,
        } = request;
        let session_id = session_id.as_deref();
        let LibraryScanTitleWork {
            title,
            facet_plan,
            scope,
            mode,
            created_in_scan: _,
            judge_library_layout,
            linked_folders,
        } = work;
        let pre_scanned_files = scope.into_discovered_files();
        match facet_plan {
            LibraryScanTitleFacetPlan::Movie(cleanup) => {
                let options = LibraryScanTitleWalkOptions {
                    session_id,
                    pre_scanned_files,
                    mode,
                    cancel_token,
                    file_total_mode,
                    full_folder_scan,
                    file_analysis_concurrency,
                    judge_library_layout,
                    arr_files,
                    linked_folders,
                };
                self.walk_movie_library_title(title, cleanup, options).await
            }
            LibraryScanTitleFacetPlan::Episodic => {
                let options = LibraryScanTitleWalkOptions {
                    session_id,
                    pre_scanned_files,
                    mode,
                    cancel_token,
                    file_total_mode,
                    full_folder_scan,
                    file_analysis_concurrency,
                    judge_library_layout,
                    arr_files,
                    linked_folders,
                };
                // Rows the walk cleared are removed together when it ends, and
                // its file progress gets a final flush, on every way out of it.
                let mut cleared_unmatched = ClearedLibraryScanUnmatchedItems::new(self, &title.id);
                let mut pending_progress = TitleScanProgressDelta::default();
                let result = self
                    .walk_episodic_library_title(
                        actor,
                        title,
                        options,
                        &mut cleared_unmatched,
                        &mut pending_progress,
                    )
                    .await;
                if result.is_err() {
                    flush_title_scan_progress_final(self, session_id, &mut pending_progress).await;
                }
                cleared_unmatched.clear().await;
                result
            }
        }
    }

    async fn walk_movie_library_title(
        &self,
        title: Title,
        cleanup: LibraryScanMovieCleanupContext,
        options: LibraryScanTitleWalkOptions<'_>,
    ) -> AppResult<LibraryTitleWalkResult> {
        let LibraryScanTitleWalkOptions {
            session_id,
            pre_scanned_files,
            mode,
            cancel_token,
            file_total_mode,
            full_folder_scan,
            file_analysis_concurrency: _,
            judge_library_layout: _,
            mut arr_files,
            mut linked_folders,
        } = options;
        let started_at = Instant::now();
        let session_coordinator =
            session_id.map(|value| LibraryScanCoordinator::new(self.clone(), value.to_string()));
        let summary = LibraryScanSummary::default();

        // A recorded folder that is a library root is not this title's to
        // walk: everything under it would be read as this title's files. A
        // scan the operator asked for says so; any other walk of the folder
        // does nothing for the title. Either way it stops here, before the
        // cleanup below could read an empty walk as files that are gone. A
        // scoped scan only touches the files it was handed and carries on.
        let walks_title_folder = pre_scanned_files.is_none() || full_folder_scan;
        if walks_title_folder
            && crate::folder_ownership::title_folder_is_invalid(self, &title).await?
        {
            if matches!(mode, LibraryScanTitleWalkMode::OneOff) {
                crate::folder_ownership::ensure_title_folder_is_not_a_library_root(self, &title)
                    .await?;
            }
            warn!(
                title_id = %title.id,
                folder_path = %title.folder_path.as_deref().unwrap_or_default(),
                "movie title scan skipped: the recorded folder is a library root, not a title folder"
            );
            if let Some(coordinator) = session_coordinator.as_ref() {
                match pre_scanned_files.as_ref() {
                    // Files counted toward the session total are settled as
                    // done so its progress still completes.
                    Some(files) if !files.is_empty() => {
                        coordinator.mark_file_completed(files.len()).await;
                    }
                    Some(_) => {}
                    None if file_total_mode == LibraryScanFileTotalMode::MarkKnownAfterThisWalk => {
                        coordinator.mark_file_total_known().await;
                    }
                    None => {}
                }
                coordinator.publish_progress().await;
            }
            return Ok(LibraryTitleWalkResult { summary });
        }

        let mut summary = summary;
        let links = TitleFolderLinks::for_walk(session_id, mode);
        let discovered_files = match pre_scanned_files {
            Some(files) => files,
            None => {
                let (files, linked) = discover_movie_title_files(self, &title, links).await?;
                linked_folders.extend(linked);
                if file_total_mode == LibraryScanFileTotalMode::MarkKnownAfterThisWalk
                    && let Some(coordinator) = session_coordinator.as_ref()
                {
                    coordinator.add_file_total(files.len()).await;
                    coordinator.mark_file_total_known().await;
                }
                files
            }
        };
        // Linked folders in the title's folder become real folders of links
        // before the files are read; the files keep their paths.
        if let Some(folder) = title
            .folder_path
            .as_deref()
            .filter(|folder| !folder.trim().is_empty())
        {
            adopt_title_folder_links(
                self,
                &title,
                &stored_path_to_path_buf(folder),
                linked_folders,
                links,
            )
            .await?;
        }
        let discovered_file_count = discovered_files.len();

        debug!(
            title_id = %title.id,
            title_name = %title.name,
            session_id = session_id.unwrap_or("none"),
            pre_scanned_file_count = discovered_file_count,
            "movie title scan stage: start"
        );

        let title_scan_root = cleanup
            .scan_folder_path
            .as_deref()
            .or(title.folder_path.as_deref())
            .unwrap_or_default();

        let mut arr_adoptions = ScannedArrAdoptions::default();
        // The files this walk catalogued, so each quality profile's election
        // can tell whether all of its files are new.
        let mut newly_imported_paths = HashSet::new();
        let mut reads = MovieScanReads::default();
        for file in &discovered_files {
            if library_scan_cancel_requested(cancel_token.as_ref()) {
                break;
            }
            let imported_before = summary.imported;
            finalize_movie_scan_file(
                self,
                &title,
                file,
                &mut summary,
                session_id,
                title_scan_root,
                cancel_token.as_ref(),
                mode,
                arr_files.remove(&file.path),
                &mut arr_adoptions,
                &mut reads,
            )
            .await?;
            if summary.imported > imported_before {
                newly_imported_paths.insert(file.path.clone());
            }
            // A session's discovery counts the movies it finds; a walk of one
            // title has only this to count its files.
            if mode == LibraryScanTitleWalkMode::OneOff && !reads.gone.contains(&file.path) {
                summary.scanned += 1;
            }
            if let Some(coordinator) = session_coordinator.as_ref() {
                coordinator.mark_file_completed(1).await;
            }
            if library_scan_cancel_requested(cancel_token.as_ref()) {
                break;
            }
        }

        if !library_scan_cancel_requested(cancel_token.as_ref()) {
            // A file with nothing at its name is judged as one the walk did
            // not find.
            let mut discovered_files = discovered_files;
            discovered_files.retain(|file| !reads.gone.contains(&file.path));
            let movie_scope = MovieScanScope::from_scan_inputs(
                cleanup.canonical_folder_path.as_deref(),
                title.folder_path.as_deref(),
                cleanup.scan_folder_path.as_deref(),
                &discovered_files,
            );
            let (_, arr_updated) = arr_adoptions.apply(self, &title, &mut summary).await;
            let cleanup_updated =
                cleanup_missing_movie_title_records(self, &title, &cleanup, &movie_scope, &reads)
                    .await;
            let roles_updated = normalize_movie_file_roles_after_scan(
                self,
                &title,
                &movie_scope,
                &newly_imported_paths,
            )
            .await;
            if cleanup_updated || roles_updated || arr_updated {
                self.emit_title_updated_activity(None, &title).await;
            }
        }

        debug!(
            title_id = %title.id,
            title_name = %title.name,
            files = discovered_file_count,
            imported = summary.imported,
            skipped = summary.skipped,
            elapsed_ms = elapsed_ms_u64(started_at),
            "movie title scan completed"
        );
        if let Some(coordinator) = session_coordinator.as_ref() {
            coordinator.publish_progress().await;
        }

        Ok(LibraryTitleWalkResult { summary })
    }

    async fn walk_episodic_library_title(
        &self,
        actor: &User,
        title: Title,
        options: LibraryScanTitleWalkOptions<'_>,
        cleared_unmatched: &mut ClearedLibraryScanUnmatchedItems,
        pending_progress: &mut TitleScanProgressDelta,
    ) -> AppResult<LibraryTitleWalkResult> {
        let LibraryScanTitleWalkOptions {
            session_id,
            pre_scanned_files,
            mode,
            cancel_token,
            file_total_mode,
            full_folder_scan,
            file_analysis_concurrency,
            judge_library_layout,
            mut arr_files,
            mut linked_folders,
        } = options;
        let started_at = Instant::now();
        let session_coordinator =
            session_id.map(|value| LibraryScanCoordinator::new(self.clone(), value.to_string()));
        let scoped_discovered_files = pre_scanned_files.is_some() && !full_folder_scan;
        let pre_scanned_file_count = pre_scanned_files.as_ref().map(Vec::len);
        let scan_mode = mode.as_file_finalize_mode();

        let handler = self.facet_registry.get(&title.facet).ok_or_else(|| {
            AppError::validation_refused(
                crate::LibraryReason::ScanUnsupported,
                "library scan is not supported for this facet",
            )
        })?;
        if !handler.has_episodes() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::TitleLibraryScanOnlySupportedEpisodicTitles,
                "title library scan is only supported for episodic titles",
            ));
        }

        let mut title = self.title_for_naming(&title).await;
        let import_paths = crate::import_workflow::resolve_import_paths(self, &title).await?;
        let media_root_path = PathBuf::from(&import_paths.media_root);
        let title_dir = crate::effective_title_folder_path(
            &import_paths.media_root,
            &title,
            &import_paths.folder_template,
            None,
        );
        let title_dir_str = path_to_stored_string(&title_dir);
        // A title with no recorded folder falls back to the configured folder
        // path, and that folder may belong to another title. The walk reads
        // and records it only once the ownership claim grants it, and only
        // when the walk would otherwise have recorded it. A refused claim
        // stops a scan the operator asked for with the claim's reason; a
        // library scan walks nothing for the title and carries on.
        if !scoped_discovered_files
            && !title_has_recorded_folder(&title)
            && (episodic_title_directory_present(&title_dir).await?
                || matches!(
                    library_root_state(&media_root_path).await?,
                    LibraryRootState::Populated
                ))
        {
            match crate::folder_ownership::claim_title_folder_for_scan_if_missing(
                self, &mut title, &title_dir,
            )
            .await
            {
                Ok(()) => {}
                Err(
                    error @ (AppError::Validation(_)
                    | AppError::ValidationRefused { .. }
                    | AppError::ValidationRefusedWithCount { .. }),
                ) => {
                    if !matches!(
                        mode,
                        LibraryScanTitleWalkMode::Full | LibraryScanTitleWalkMode::Additive
                    ) {
                        return Err(error);
                    }
                    warn!(
                        title_id = %title.id,
                        title_dir = %title_dir_str,
                        error = %error,
                        "title scan skipped: the title has no folder and the configured folder cannot be claimed for it"
                    );
                    if let Some(coordinator) = session_coordinator.as_ref() {
                        match pre_scanned_files.as_ref() {
                            Some(files) if !files.is_empty() => {
                                coordinator.mark_file_completed(files.len()).await;
                            }
                            Some(_) => {}
                            None if file_total_mode
                                == LibraryScanFileTotalMode::MarkKnownAfterThisWalk =>
                            {
                                coordinator.mark_file_total_known().await;
                            }
                            None => {}
                        }
                        coordinator.publish_progress().await;
                    }
                    return Ok(LibraryTitleWalkResult {
                        summary: LibraryScanSummary::default(),
                    });
                }
                Err(error) => return Err(error),
            }
        }
        debug!(
            title_id = %title.id,
            title_name = %title.name,
            session_id = session_id.unwrap_or("none"),
            scan_mode = %scan_mode.as_str(),
            title_dir = %title_dir_str,
            pre_scanned_file_count,
            "title scan stage: start"
        );
        let mut walk_elapsed = Duration::ZERO;
        let mut stat_elapsed = Duration::ZERO;
        let mut analyze_elapsed = Duration::ZERO;
        let mut db_elapsed = Duration::ZERO;
        let mut matching_elapsed = Duration::ZERO;

        // A scoped scan only ever touches the files it was handed, so the
        // directory itself is irrelevant there. A full-folder scan must know
        // whether the tree is reachable: when it is not, the scan neither
        // recreates it nor treats it as empty (see #208).
        // A recorded folder that is a library root is not this title's to
        // walk: everything under it would be read as this title's files. A
        // scan the operator asked for says so; a library scan walks nothing
        // for the title and carries on.
        let title_dir_is_a_library_root = !scoped_discovered_files
            && crate::folder_ownership::title_folder_is_invalid(self, &title).await?;
        if title_dir_is_a_library_root && matches!(mode, LibraryScanTitleWalkMode::OneOff) {
            crate::folder_ownership::ensure_title_folder_is_not_a_library_root(self, &title)
                .await?;
        }
        if title_dir_is_a_library_root {
            warn!(
                title_id = %title.id,
                title_dir = %title_dir_str,
                "title scan skipped: the recorded folder is a library root, not a title folder"
            );
        }
        let links = TitleFolderLinks::for_walk(session_id, mode);
        let title_dir_present = !title_dir_is_a_library_root
            && (scoped_discovered_files
                || episodic_title_directory_present_converting(self, &title, &title_dir, links)
                    .await?);
        if !title_dir_present {
            debug!(
                title_id = %title.id,
                title_name = %title.name,
                title_dir = %title_dir_str,
                "title scan stage: title directory is missing; nothing to walk"
            );
        }

        let walked_here = pre_scanned_file_count.is_none() && title_dir_present;
        let mut discovered_files = match pre_scanned_files {
            Some(files) => files,
            None if !title_dir_present => Vec::new(),
            None => {
                let scan_result = scan_episodic_title_directory_for_progress_metrics(
                    self.services.library.library_scanner.clone(),
                    &title_dir,
                )
                .await?;
                walk_elapsed =
                    walk_elapsed.saturating_add(Duration::from_millis(scan_result.walk_ms));
                stat_elapsed =
                    stat_elapsed.saturating_add(Duration::from_millis(scan_result.stat_ms));
                linked_folders.extend(scan_result.linked_folders);
                scan_result.files
            }
        };

        // A full-folder scan that ends up with zero files for a directory that
        // exists has not proved the folder is empty. A shared-folder mount
        // under concurrent readdir load returns an empty listing with no
        // error, and the inventory that fed `pre_scanned_files` can have been
        // built from exactly such a listing. Re-walk once before accepting it.
        if !scoped_discovered_files && title_dir_present && discovered_files.is_empty() {
            let scan_result = scan_episodic_title_directory_for_progress_metrics(
                self.services.library.library_scanner.clone(),
                &title_dir,
            )
            .await?;
            walk_elapsed = walk_elapsed.saturating_add(Duration::from_millis(scan_result.walk_ms));
            stat_elapsed = stat_elapsed.saturating_add(Duration::from_millis(scan_result.stat_ms));
            if !scan_result.files.is_empty() {
                warn!(
                    title_id = %title.id,
                    title_name = %title.name,
                    title_dir = %title_dir_str,
                    files = scan_result.files.len(),
                    "title inventory was empty; a re-walk of the title directory found media files"
                );
            }
            linked_folders.extend(scan_result.linked_folders);
            discovered_files = scan_result.files;
        }
        // Linked folders in the title's folder become real folders of links
        // before the files are read; the files keep their paths.
        if title_dir_present && !scoped_discovered_files {
            adopt_title_folder_links(self, &title, &title_dir, linked_folders, links).await?;
        }

        if walked_here
            && file_total_mode == LibraryScanFileTotalMode::MarkKnownAfterThisWalk
            && let Some(coordinator) = session_coordinator.as_ref()
        {
            coordinator.add_file_total(discovered_files.len()).await;
            coordinator.mark_file_total_known().await;
        }

        if !scoped_discovered_files && title_dir_present && discovered_files.is_empty() {
            warn!(
                title_id = %title.id,
                title_name = %title.name,
                title_dir = %title_dir_str,
                "title directory exists but the scan found no media files in it"
            );
        }
        let db_started = Instant::now();
        let existing_files = self
            .services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await
            .map_err(|error| {
                // Without the stored rows every file would look new: the scan
                // would re-insert them and lose what it knows about them, so
                // the title fails this scan instead.
                warn!(
                    title_id = %title.id,
                    error = %error,
                    "title scan could not read the title's stored media files"
                );
                error
            })?;
        let collections = self
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await;
        let series_movie_links = self
            .services
            .catalog
            .shows
            .list_series_movie_links_for_title(&title.id)
            .await;
        let title_episodes = self
            .services
            .catalog
            .shows
            .list_episodes_for_title(&title.id)
            .await;
        // The release numbering this title's groups use, read once per title
        // per scan. `None` for every title the catalog stores no bridge for.
        let anime_numbering_bridge = self
            .services
            .catalog
            .shows
            .get_anime_numbering_bridge(&title.id)
            .await;
        // Replacing stored links trusts the parse completely, so it needs the
        // whole catalog context. A failed read degrades to an empty context,
        // which the additive linking path tolerates but a replacement must
        // not act on: a missing bridge or collection list would move every
        // file of the title onto the wrong episode.
        let catalog_context_complete = collections.is_ok()
            && series_movie_links.is_ok()
            && title_episodes.is_ok()
            && anime_numbering_bridge.is_ok();
        if !catalog_context_complete {
            warn!(
                title_id = %title.id,
                title_name = %title.name,
                "title scan could not load the full catalog context; \
                 stored episode links will not be replaced this scan"
            );
        }
        let collections = collections.unwrap_or_default();
        let series_movie_links = series_movie_links.unwrap_or_default();
        let mut title_episodes = title_episodes.unwrap_or_default();
        let anime_numbering_bridge = anime_numbering_bridge.unwrap_or_default();
        db_elapsed = db_elapsed.saturating_add(db_started.elapsed());
        debug!(
            title_id = %title.id,
            title_name = %title.name,
            discovered_files = discovered_files.len(),
            existing_files = existing_files.len(),
            collections = collections.len(),
            series_movie_links = series_movie_links.len(),
            title_episodes = title_episodes.len(),
            "title scan stage: db state loaded"
        );
        debug!(
            title_id = %title.id,
            title_name = %title.name,
            "title scan stage: episode context loaded"
        );

        let mut existing_records_by_path: HashMap<String, TitleMediaFile> = HashMap::new();
        let mut episode_links: HashSet<(String, String)> = HashSet::new();
        // Every stored episode link per file. The title listing returns one
        // row per link, so this is the complete set without another read.
        let mut stored_episode_ids_by_file: HashMap<String, std::collections::BTreeSet<String>> =
            HashMap::new();
        let mut role_normalization_episode_ids = HashSet::new();

        for file in &existing_files {
            existing_records_by_path
                .entry(file.file_path.clone())
                .or_insert_with(|| file.clone());
            if let Some(episode_id) = file.episode_id.as_ref() {
                episode_links.insert((file.id.clone(), episode_id.clone()));
                stored_episode_ids_by_file
                    .entry(file.id.clone())
                    .or_default()
                    .insert(episode_id.clone());
            }
        }
        // Episodes the series' order has no place for; only a file keeps them.
        let outside_order_episode_ids = title_episodes
            .iter()
            .filter(|episode| episode.is_outside_episode_order())
            .map(|episode| episode.id.clone())
            .collect::<std::collections::BTreeSet<_>>();
        // The files linked to an episode before this scan.
        let previously_linked_file_ids = stored_episode_ids_by_file
            .keys()
            .cloned()
            .collect::<HashSet<_>>();
        let mut remaining_existing_paths = existing_records_by_path
            .keys()
            .cloned()
            .collect::<HashSet<_>>();

        // The directory a tracked file must be confirmed missing against
        // before its record is retired. `None` means this scan asserts nothing
        // about files it did not see: a scoped scan, or a title tree that is
        // unreachable because the library root is missing or empty.
        let stale_cleanup_anchor: Option<PathBuf> = if scoped_discovered_files {
            None
        } else if title_dir_present {
            Some(title_dir.clone())
        } else {
            match library_root_state(&media_root_path).await? {
                LibraryRootState::Populated => {
                    debug!(
                        title_id = %title.id,
                        title_name = %title.name,
                        title_dir = %title_dir_str,
                        tracked_files = remaining_existing_paths.len(),
                        "title directory is missing under a populated library root; \
                         retiring tracked files that are confirmed gone"
                    );
                    Some(media_root_path.clone())
                }
                LibraryRootState::Missing => {
                    warn!(
                        title_id = %title.id,
                        title_name = %title.name,
                        library_root = %media_root_path.display(),
                        tracked_files = remaining_existing_paths.len(),
                        "library root does not exist; keeping tracked media file records untouched"
                    );
                    None
                }
                LibraryRootState::Empty => {
                    warn!(
                        title_id = %title.id,
                        title_name = %title.name,
                        library_root = %media_root_path.display(),
                        tracked_files = remaining_existing_paths.len(),
                        "library root is empty; keeping tracked media file records untouched"
                    );
                    None
                }
            }
        };

        // Every filename parse below shares this title's catalog, so the
        // lookups derived from it are built once, on the first parse that
        // needs them.
        let title_filename_index = LibraryFilenameTitleIndex::default();
        let mut summary = LibraryScanSummary::default();
        let mut layout_summary = TitleScanLayoutSummary::default();
        let mut seen_paths = HashSet::new();
        // The volume each tracked file was read on this pass, from the scan's
        // own stat of it.
        let mut read_volumes: HashMap<String, VolumeToken> = HashMap::new();
        let analysis_limit = self.runtime.library.library_scan_analysis_limit.clone();
        let mut unchanged_file_skips = 0usize;
        let mut analyzed_files = 0usize;
        let mut external_subtitle_cache =
            crate::subtitles::ExternalSubtitleDirectoryCache::default();
        let mut episode_completions = super::ScannedEpisodeCompletions::default();
        let actor_event = DomainEventActor::from(actor);
        let mut analysis_set = tokio::task::JoinSet::new();
        let mut pending_analysis_plans = std::collections::VecDeque::new();
        let mut title_updated_since_emit = false;

        // The first scan of a title that has a community layout settles which
        // numbering its files were named in, from the names alone. Files that
        // agree adopt their numbering and link; files that could follow either
        // wait, unlinked, for a person to choose. "First" means the title has
        // no linked files: the stored setting and its mark describe files
        // that are not there, so the names decide.
        if judge_library_layout
            && existing_files.is_empty()
            && !discovered_files.is_empty()
            && catalog_context_complete
        {
            match self
                .judge_first_scan_library_layout(
                    &title,
                    &title_episodes,
                    anime_numbering_bridge.as_ref(),
                    &discovered_files,
                )
                .await
            {
                scryer_domain::LibraryLayoutEvidence::Unchanged => {}
                scryer_domain::LibraryLayoutEvidence::Adopt(numbering) => {
                    let db_started = Instant::now();
                    match self
                        .adopt_first_scan_library_numbering(actor_event.clone(), &title, numbering)
                        .await
                    {
                        Ok((adopted, episodes)) => {
                            title = adopted;
                            if let Some(episodes) = episodes {
                                title_episodes = episodes;
                            }
                        }
                        Err(error) => {
                            warn!(
                                title_id = %title.id,
                                numbering = numbering.as_str(),
                                error = %error,
                                "could not save the library numbering the title's files follow; linking them under the current one"
                            );
                        }
                    }
                    db_elapsed = db_elapsed.saturating_add(db_started.elapsed());
                }
                scryer_domain::LibraryLayoutEvidence::Ambiguous => {
                    let held = std::mem::take(&mut discovered_files);
                    for file in &held {
                        if !file.path.trim().is_empty() {
                            seen_paths.insert(file.path.clone());
                        }
                    }
                    // The held files are one pending item: one row, one choice.
                    summary.scanned += held.len();
                    summary.unmatched += 1;
                    warn!(
                        title_id = %title.id,
                        title_name = %title.name,
                        title_dir = %title_dir_str,
                        held_files = held.len(),
                        "title scan: the files could follow either library numbering; holding them until one is chosen"
                    );
                    if let Some(anchor) =
                        held.iter().min_by(|left, right| left.path.cmp(&right.path))
                    {
                        let unmatched_item = build_title_bound_unmatched_scan_item(
                            &title.facet,
                            &title.library_id,
                            &title.id,
                            session_id,
                            &title_dir_str,
                            &anchor.path,
                            &anchor.display_name,
                            &title.name,
                            title.year.map(|value| value as u32),
                            LibraryScanReason::LibraryLayoutChoiceRequired,
                            anchor.size_bytes,
                        );
                        cleared_unmatched
                            .clear_before_persist(&title.facet, &title.library_id, &anchor.path)
                            .await;
                        if let Err(error) =
                            persist_library_scan_unmatched_item(self, &unmatched_item).await
                        {
                            warn!(
                                error = %error,
                                title_id = %title.id,
                                file_path = %anchor.path,
                                "failed to persist the library numbering choice"
                            );
                        }
                    }
                    pending_progress.absorb(TitleScanProgressDelta::failed(held.len()));
                    flush_title_scan_progress_batch(self, session_id, &mut *pending_progress).await;
                }
            }
        }

        let arr_episodes = (!arr_files.is_empty()).then(|| ArrEpisodeLookup::new(&title_episodes));
        let mut arr_adoptions = ScannedArrAdoptions::default();
        'file_chunks: for file_chunk in discovered_files.chunks(TITLE_SCAN_FILE_BATCH_SIZE) {
            if library_scan_cancel_requested(cancel_token.as_ref()) {
                break;
            }

            for file in file_chunk.iter().cloned() {
                if library_scan_cancel_requested(cancel_token.as_ref()) {
                    break;
                }
                let newly_seen =
                    !file.path.trim().is_empty() && seen_paths.insert(file.path.clone());
                let tracked = remaining_existing_paths.remove(&file.path);
                summary.scanned += 1;

                let source_path = stored_path_to_path_buf(&file.path);
                let snapshot = if let Some(snapshot) = file_source_snapshot_from_library_file(&file)
                {
                    snapshot
                } else {
                    let stat_started = Instant::now();
                    match file_source_snapshot_and_volume_from_path(&source_path).await {
                        Ok((snapshot, volume)) => {
                            stat_elapsed = stat_elapsed.saturating_add(stat_started.elapsed());
                            if tracked && let Some(volume) = volume {
                                read_volumes.insert(file.path.clone(), volume);
                            }
                            snapshot
                        }
                        // Nothing at the name: a link that leads nowhere, which
                        // a listing that hides links shows as a file. It is
                        // judged with the tracked files the walk did not find.
                        Err(failed) if failed.cause == crate::disk::PathFaultCause::Missing => {
                            stat_elapsed = stat_elapsed.saturating_add(stat_started.elapsed());
                            if tracked {
                                remaining_existing_paths.insert(file.path.clone());
                            }
                            if newly_seen {
                                seen_paths.remove(&file.path);
                            }
                            summary.scanned -= 1;
                            pending_progress.absorb(TitleScanProgressDelta::completed(1));
                            flush_title_scan_progress_batch(
                                self,
                                session_id,
                                &mut *pending_progress,
                            )
                            .await;
                            continue;
                        }
                        Err(super::scan_title_files::FileSourceReadError { error, .. }) => {
                            stat_elapsed = stat_elapsed.saturating_add(stat_started.elapsed());
                            warn!(
                                error = %error,
                                title_id = %title.id,
                                file_path = %file.path,
                                "failed to read file source signature during title scan"
                            );
                            let display_name = file.display_name.trim().to_string();
                            let display_name = if display_name.is_empty() {
                                source_path
                                    .file_name()
                                    .map(|value| value.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| file.path.clone())
                            } else {
                                display_name
                            };
                            cleared_unmatched
                                .clear_before_persist(&title.facet, &title.library_id, &file.path)
                                .await;
                            if let Err(persist_error) = persist_ignored_library_scan_item(
                                self,
                                &title.facet,
                                &title.library_id,
                                IgnoredLibraryScanItemArgs {
                                    title_id: Some(&title.id),
                                    session_id,
                                    library_path: &title_dir_str,
                                    item_path: &file.path,
                                    display_name: &display_name,
                                    query: &display_name,
                                    year_hint: title.year.and_then(|year| u32::try_from(year).ok()),
                                    reason_code: LibraryScanReason::SkippedFileMetadataUnreadable
                                        .into(),
                                    error_message: Some(error.to_string()),
                                    size_bytes: file.size_bytes,
                                },
                            )
                            .await
                            {
                                warn!(
                                    path = %file.path,
                                    error = %persist_error,
                                    "failed to persist ignored library scan file"
                                );
                            }
                            summary.skipped += 1;
                            pending_progress.absorb(TitleScanProgressDelta::completed(1));
                            flush_title_scan_progress_batch(
                                self,
                                session_id,
                                &mut *pending_progress,
                            )
                            .await;
                            continue;
                        }
                    }
                };

                let existing = existing_records_by_path.get(&file.path);
                let existing_snapshot_matches = existing
                    .is_some_and(|existing| title_media_file_matches_snapshot(existing, &snapshot));

                let matching_started = Instant::now();
                let parse_input = LibraryFilenameParseInput {
                    path: &source_path,
                    kind: LibraryEntryKind::File,
                    display_name: Some(file.display_name.as_str()),
                    library_root: None,
                    title: Some(&title),
                    facet: Some(&title.facet),
                    collections: &collections,
                    series_movie_links: &series_movie_links,
                    episodes: &title_episodes,
                    existing_record: existing.map(|existing| LibraryFilenameExistingRecord {
                        episode_id: existing.episode_id.as_deref(),
                        snapshot_matches: existing_snapshot_matches,
                    }),
                    anime_numbering_bridge: anime_numbering_bridge.as_ref(),
                    mode: LibraryFilenameParseMode::TitleScan,
                    fallback_policy: if existing.is_none() {
                        LibraryFilenameFallbackPolicy::NeedReleaseMetadata
                    } else {
                        LibraryFilenameFallbackPolicy::WhenNeeded
                    },
                };
                let mut filename_parse =
                    parse_library_filename_with_index(&parse_input, Some(&title_filename_index));
                let is_disc_image = scryer_domain::is_disc_image(&source_path);
                let stored_episode_ids = existing
                    .and_then(|existing| stored_episode_ids_by_file.get(&existing.id))
                    .filter(|_| !is_disc_image);
                let mut replaced_episode_ids = None;
                if catalog_context_complete
                    && let (Some(existing), Some(stored_episode_ids)) =
                        (existing, stored_episode_ids)
                    && episode_links_may_be_reconciled(existing)
                {
                    // The stored link short-circuits the parse, so re-derive
                    // it from the filename alone. This is in-memory work
                    // against the title's shared index; no store read is added.
                    let fresh_parse = if filename_parse.strategy
                        == LibraryFilenameParseStrategy::ExistingRecord
                    {
                        parse_library_filename_with_index(
                            &LibraryFilenameParseInput {
                                existing_record: None,
                                ..parse_input.clone()
                            },
                            Some(&title_filename_index),
                        )
                    } else {
                        filename_parse.clone()
                    };
                    if let Some(fresh_episodes) = fresh_parse.confident_episode_target()
                        && fresh_numbering_is_trustworthy(
                            &title.facet,
                            anime_numbering_bridge.is_some(),
                            &fresh_parse,
                        )
                    {
                        let fresh_episode_ids = fresh_episodes
                            .iter()
                            .map(|episode| episode.id.clone())
                            .collect::<std::collections::BTreeSet<_>>();
                        if &fresh_episode_ids != stored_episode_ids {
                            replaced_episode_ids =
                                Some(stored_episode_ids.iter().cloned().collect::<Vec<_>>());
                            filename_parse = fresh_parse;
                        }
                    }
                }
                matching_elapsed = matching_elapsed.saturating_add(matching_started.elapsed());
                let matched = arr_files.remove(&file.path).filter(|_| !is_disc_image);
                let arr_match = match (existing, matched) {
                    (Some(existing), Some(matched)) => {
                        arr_adoptions.consider(
                            &title,
                            existing,
                            snapshot.size_bytes,
                            matched,
                            &mut summary,
                        );
                        None
                    }
                    (_, matched) => matched,
                };
                let (arr_file, arr_targets) = if let Some(arr_match) = arr_match {
                    let verified = arr_match
                        .verified(&title, snapshot.size_bytes)
                        .ok()
                        .and_then(|record| {
                            let ArrSnapshotFileOwner::Series { episodes, .. } = &record.owner
                            else {
                                return None;
                            };
                            let targets = arr_episodes.as_ref()?.targets(episodes)?;
                            Some((record, targets))
                        });
                    if let Some((record, targets)) = verified {
                        (Some(Ok(record)), Some(targets))
                    } else {
                        summary.arr_files_conflicted += 1;
                        (Some(Err(())), None)
                    }
                } else {
                    (None, None)
                };
                // Setting an episode order, or going back to automatic numbering,
                // renumbers the episodes and not the files, so a catalogued
                // file's name may still carry another order's number. Its stored
                // episodes stand, and a replacement above is the only thing that
                // changes them. Under automatic numbering a name may still add
                // episodes to the ones it already has, but never names a file's
                // first other episode.
                let kept_episode_ids = stored_episode_ids.filter(|stored| {
                    replaced_episode_ids.is_none()
                        && (title.options.effective_release_numbering()
                            != scryer_domain::ReleaseNumbering::Auto
                            || (filename_parse.target_series_movie_link_id().is_none()
                                && (!stored.is_disjoint(&outside_order_episode_ids)
                                    || !filename_parse
                                        .target_episodes()
                                        .iter()
                                        .any(|episode| stored.contains(&episode.id)))))
                });
                let target_episodes = if is_disc_image {
                    Vec::new()
                } else if let Some(kept_episode_ids) = kept_episode_ids {
                    title_episodes
                        .iter()
                        .filter(|episode| kept_episode_ids.contains(&episode.id))
                        .cloned()
                        .collect()
                } else {
                    arr_targets.unwrap_or_else(|| filename_parse.target_episodes())
                };
                let series_movie_link_id = if is_disc_image || matches!(arr_file, Some(Ok(_))) {
                    None
                } else {
                    filename_parse
                        .target_series_movie_link_id()
                        .map(str::to_string)
                };

                if !is_disc_image && target_episodes.is_empty() && series_movie_link_id.is_none() {
                    let reason = filename_parse.unmatched_reason().unwrap_or_else(|| {
                        if filename_parse.episode_identity.is_some() {
                            LibraryScanReason::EpisodeLookupFailed
                        } else {
                            LibraryScanReason::EpisodeIdentityMissing
                        }
                    });
                    // A file on disk that the scan cannot place is a gap in the
                    // library, not routine noise: it must be visible in the log
                    // and counted against the session, never absorbed into the
                    // completed tally.
                    warn!(
                        title_id = %title.id,
                        title_name = %title.name,
                        file_path = %file.path,
                        display_name = %file.display_name,
                        title_dir = %title_dir_str,
                        discovered_files = discovered_files.len(),
                        parsed_episode = ?filename_parse.episode_identity,
                        strategy = ?filename_parse.strategy,
                        release_fallback_used = filename_parse.release_fallback_used,
                        %reason,
                        "title scan: episode target missing"
                    );
                    let unmatched_item = build_title_bound_unmatched_scan_item(
                        &title.facet,
                        &title.library_id,
                        &title.id,
                        session_id,
                        &title_dir_str,
                        &file.path,
                        &file.display_name,
                        &title.name,
                        title.year.map(|value| value as u32),
                        reason,
                        file.size_bytes,
                    );
                    cleared_unmatched
                        .clear_before_persist(&title.facet, &title.library_id, &file.path)
                        .await;
                    if let Err(error) =
                        persist_library_scan_unmatched_item(self, &unmatched_item).await
                    {
                        warn!(
                            error = %error,
                            title_id = %title.id,
                            file_path = %file.path,
                            "failed to persist unmatched title scan item"
                        );
                    }
                    summary.unmatched += 1;
                    pending_progress.absorb(TitleScanProgressDelta::failed(1));
                    flush_title_scan_progress_batch(self, session_id, &mut *pending_progress).await;
                    continue;
                }

                summary.matched += 1;
                for episode in &target_episodes {
                    role_normalization_episode_ids.insert(episode.id.clone());
                }
                // An episode losing this file may need another file promoted.
                for episode_id in replaced_episode_ids.iter().flatten() {
                    role_normalization_episode_ids.insert(episode_id.clone());
                }
                // A file the library layout places sits in its layout season's
                // folder, so that is the folder the scan expects it in.
                let layout_targets = target_episodes.iter().collect::<Vec<_>>();
                let configured_folder_name = match scryer_domain::layout_placement(
                    title.options.effective_library_numbering(),
                    &layout_targets,
                ) {
                    Some(placement) => Some(crate::render_episode_folder_name(
                        &title,
                        placement.season_number,
                        placement.season_name,
                        &import_paths.season_folder_template,
                        &import_paths.specials_folder_template,
                    )),
                    None => crate::library::workflow::scan_title_files::infer_target_season_number(
                        &target_episodes,
                    )
                    .map(|season| {
                        crate::render_episode_folder_name(
                            &title,
                            season,
                            None,
                            &import_paths.season_folder_template,
                            &import_paths.specials_folder_template,
                        )
                    }),
                };
                let layout_observation = classify_title_scan_layout(
                    &title_dir,
                    &source_path,
                    &target_episodes,
                    configured_folder_name.as_deref(),
                );
                layout_summary.observe(layout_observation);

                let record = if let Some(existing) = existing {
                    let desired_scheme = snapshot
                        .signature
                        .as_ref()
                        .map(|value| value.scheme.clone());
                    let desired_value =
                        snapshot.signature.as_ref().map(|value| value.value.clone());
                    PlannedTitleScanRecord::Existing {
                        file_id: existing.id.clone(),
                        should_skip_analysis: existing_snapshot_matches,
                        should_refresh_source_signature: existing.size_bytes != snapshot.size_bytes
                            || existing.source_signature_scheme != desired_scheme
                            || existing.source_signature_value != desired_value
                            || existing.scan_status != crate::MediaFileScanStatus::Scanned,
                        should_invalidate_full_hashes: title_media_file_quick_proof_changed(
                            existing, &snapshot,
                        ),
                        replaced_episode_ids,
                        profile_slot: existing.profile_slot.clone(),
                        prior: (existing.size_bytes != snapshot.size_bytes)
                            .then(|| Box::new(existing.clone())),
                    }
                } else {
                    PlannedTitleScanRecord::New
                };

                let plan = PlannedTitleScanFile {
                    file,
                    parsed: filename_parse.parsed_release,
                    target_episodes,
                    series_movie_link_id,
                    snapshot,
                    record,
                    arr_file,
                    original_file_path: None,
                };

                let should_analyze = match &plan.record {
                    PlannedTitleScanRecord::Existing {
                        should_skip_analysis,
                        ..
                    } => !should_skip_analysis,
                    PlannedTitleScanRecord::New => true,
                };

                if !should_analyze || mode == LibraryScanTitleWalkMode::FolderReconciliation {
                    if should_analyze
                        && let PlannedTitleScanRecord::Existing { file_id, .. } = &plan.record
                        && let Err(error) = self
                            .services
                            .library
                            .media_files
                            .update_media_file_analysis(
                                file_id,
                                crate::MediaFileAnalysis::default(),
                            )
                            .await
                    {
                        episode_completions.complete(self, &title.id).await;
                        return Err(error);
                    }
                    unchanged_file_skips += 1;
                    let file_path = plan.file.path.clone();
                    let outcome = finalize_title_scan_file(
                        self,
                        &title,
                        plan,
                        None,
                        scan_mode.clone(),
                        &mut episode_links,
                        &mut summary,
                        &mut db_elapsed,
                        &mut external_subtitle_cache,
                        &mut episode_completions,
                    )
                    .await?;
                    if outcome.progress.failed == 0 {
                        cleared_unmatched.push(&title.facet, &title.library_id, &file_path);
                    }
                    pending_progress.absorb(outcome.progress);
                    title_updated_since_emit |= outcome.title_updated;
                    flush_title_scan_progress_batch(self, session_id, &mut *pending_progress).await;
                } else {
                    analyzed_files += 1;
                    pending_analysis_plans.push_back(plan);
                }

                launch_pending_title_scan_analysis_tasks(
                    &mut analysis_set,
                    &mut pending_analysis_plans,
                    self.clone(),
                    analysis_limit.clone(),
                    file_analysis_concurrency,
                    cancel_token.as_ref(),
                );
                while let Some(result) = analysis_set.try_join_next() {
                    let analysis_duration = finalize_title_scan_analysis_task_result(
                        TitleScanAnalysisFinalizeContext {
                            app: self,
                            title: &title,
                            scan_mode: &scan_mode,
                            episode_links: &mut episode_links,
                            summary: &mut summary,
                            db_elapsed: &mut db_elapsed,
                            external_subtitle_cache: &mut external_subtitle_cache,
                            episode_completions: &mut episode_completions,
                            pending_progress: &mut *pending_progress,
                            session_id,
                            title_updated_since_emit: &mut title_updated_since_emit,
                            cancel_token: cancel_token.as_ref(),
                            cleared_unmatched: &mut *cleared_unmatched,
                        },
                        result,
                    )
                    .await;
                    let analysis_duration = match analysis_duration {
                        Ok(duration) => duration,
                        Err(error) => {
                            episode_completions.complete(self, &title.id).await;
                            return Err(error);
                        }
                    };
                    analyze_elapsed = analyze_elapsed.saturating_add(analysis_duration);
                }
            }

            if title_updated_since_emit {
                self.emit_title_updated_activity(actor_event.clone(), &title)
                    .await;
                title_updated_since_emit = false;
            }

            if library_scan_cancel_requested(cancel_token.as_ref()) {
                break 'file_chunks;
            }
        }

        while !pending_analysis_plans.is_empty() || !analysis_set.is_empty() {
            launch_pending_title_scan_analysis_tasks(
                &mut analysis_set,
                &mut pending_analysis_plans,
                self.clone(),
                analysis_limit.clone(),
                file_analysis_concurrency,
                cancel_token.as_ref(),
            );

            if library_scan_cancel_requested(cancel_token.as_ref()) {
                pending_analysis_plans.clear();
                analysis_set.abort_all();
                break;
            }

            let Some(result) = await_cancellable(cancel_token.as_ref(), analysis_set.join_next())
                .await
                .flatten()
            else {
                pending_analysis_plans.clear();
                analysis_set.abort_all();
                break;
            };
            let analysis_duration = finalize_title_scan_analysis_task_result(
                TitleScanAnalysisFinalizeContext {
                    app: self,
                    title: &title,
                    scan_mode: &scan_mode,
                    episode_links: &mut episode_links,
                    summary: &mut summary,
                    db_elapsed: &mut db_elapsed,
                    external_subtitle_cache: &mut external_subtitle_cache,
                    episode_completions: &mut episode_completions,
                    pending_progress: &mut *pending_progress,
                    session_id,
                    title_updated_since_emit: &mut title_updated_since_emit,
                    cancel_token: cancel_token.as_ref(),
                    cleared_unmatched: &mut *cleared_unmatched,
                },
                result,
            )
            .await;
            let analysis_duration = match analysis_duration {
                Ok(duration) => duration,
                Err(error) => {
                    episode_completions.complete(self, &title.id).await;
                    return Err(error);
                }
            };
            analyze_elapsed = analyze_elapsed.saturating_add(analysis_duration);

            if title_updated_since_emit {
                self.emit_title_updated_activity(actor_event.clone(), &title)
                    .await;
                title_updated_since_emit = false;
            }
        }

        // The pass's covered episodes are completed before stale files are
        // reconciled, as they were when each file completed its own.
        episode_completions.complete(self, &title.id).await;
        flush_title_scan_progress_final(self, session_id, &mut *pending_progress).await;
        cleared_unmatched.clear().await;

        if !library_scan_cancel_requested(cancel_token.as_ref()) {
            let (elapsed, mut title_updated_after_scan) =
                arr_adoptions.apply(self, &title, &mut summary).await;
            db_elapsed = db_elapsed.saturating_add(elapsed);

            if let Some(anchor_dir) = stale_cleanup_anchor.as_deref() {
                reconcile_library_scan_unmatched_items(
                    self,
                    &title.facet,
                    &title_dir_str,
                    &seen_paths,
                )
                .await?;
                let mut lost_scope_keys = Vec::new();
                let mut stale = StaleFiles::load(
                    self,
                    existing_records_by_path
                        .values()
                        .map(|record| {
                            (
                                record.id.clone(),
                                stored_path_to_path_buf(&record.file_path),
                            )
                        })
                        .collect(),
                )
                .await;
                // A file the scan found has the volume it is on recorded once,
                // so a link to it that later leads nowhere can be judged.
                for (path, record) in &existing_records_by_path {
                    if path.starts_with(title_dir_str.as_str())
                        && !remaining_existing_paths.contains(path)
                    {
                        stale
                            .seen_alive(
                                &record.id,
                                &stored_path_to_path_buf(&record.file_path),
                                read_volumes.remove(path),
                            )
                            .await;
                    }
                }
                for stale_path in remaining_existing_paths {
                    let Some(record) = existing_records_by_path.get(&stale_path).cloned() else {
                        continue;
                    };
                    if !stale_path.starts_with(title_dir_str.as_str()) {
                        continue;
                    }
                    let record_path = stored_path_to_path_buf(&record.file_path);
                    if !stale
                        .confirmed_missing(Some(&record.id), &record_path, anchor_dir)
                        .await
                    {
                        continue;
                    }
                    let db_started = Instant::now();
                    let delete_result = self
                        .delete_media_file_record_with_dependents(&record.id)
                        .await;
                    db_elapsed = db_elapsed.saturating_add(db_started.elapsed());
                    if let Err(error) = delete_result {
                        warn!(
                            error = %error,
                            title_id = %title.id,
                            file_path = %record.file_path,
                            "failed to delete stale media file during title scan"
                        );
                    } else {
                        title_updated_after_scan = true;
                        lost_scope_keys.extend(lost_episode_file_scope_keys(
                            &title,
                            &title_episodes,
                            stored_episode_ids_by_file.get(&record.id),
                            &record.profile_slot,
                        ));
                    }
                }
                lost_scope_keys.sort_unstable();
                lost_scope_keys.dedup();
                stale.record(self).await;
                reopen_lost_file_coverage(self, &title.id, lost_scope_keys).await;

                // Only a folder the title already holds, or was granted by the
                // claim above, is recorded here.
                if title_has_recorded_folder(&title)
                    && title.folder_path.as_deref() != Some(title_dir_str.as_str())
                {
                    let db_started = Instant::now();
                    let write = crate::TitleFolderWrite::assign(&title.id, &title_dir_str)
                        .expecting(title.folder_path.clone());
                    match self
                        .services
                        .catalog
                        .titles
                        .assign_title_folders(&[write])
                        .await
                    {
                        Ok(()) => title_updated_after_scan = true,
                        // The record changed while the walk ran; the next
                        // scan respells whatever it holds then.
                        Err(error) if crate::folder_ownership::title_folder_write_lost(&error) => {
                            tracing::warn!(
                                title_id = %title.id,
                                folder_path = %title_dir_str,
                                reason = error.validation_reason().unwrap_or_default(),
                                "not respelling the title folder: its record changed during the scan"
                            );
                        }
                        Err(error) => return Err(error),
                    }
                    db_elapsed = db_elapsed.saturating_add(db_started.elapsed());
                }

                if mode != LibraryScanTitleWalkMode::FolderReconciliation
                    && crate::facet_definition(&title.facet).has_episodes
                    && let Some(use_season_folders) = layout_summary.inferred_use_season_folders()
                    && crate::import_workflow::season_folder_override(&title).is_none()
                    // A scan must not turn a layout observed under a previous
                    // policy into a title override that defeats an explicit
                    // library setting.
                    && self
                        .library_use_season_folders_override(&title.library_id)
                        .await?
                        .is_none()
                    && self.resolve_use_season_folders(&title).await? != use_season_folders
                    // The walk may have been long; a choice made on the title
                    // since it was read stands.
                    && self
                        .services
                        .catalog
                        .titles
                        .get_by_id(&title.id)
                        .await?
                        .is_some_and(|current| {
                            crate::import_workflow::season_folder_override(&current).is_none()
                        })
                {
                    let settings = scryer_domain::TitleSettingsPatch {
                        use_season_folders: Some(Some(use_season_folders)),
                        ..Default::default()
                    };
                    let db_started = Instant::now();
                    self.apply_title_metadata_update(actor, &title.id, None, None, Some(settings))
                        .await?;
                    db_elapsed = db_elapsed.saturating_add(db_started.elapsed());
                    title_updated_after_scan = true;
                }
            }

            if normalize_episodic_file_roles_after_scan(
                self,
                &title,
                &role_normalization_episode_ids,
                &previously_linked_file_ids,
            )
            .await
            {
                title_updated_after_scan = true;
            }

            if title_updated_after_scan {
                self.emit_title_updated_activity(actor_event.clone(), &title)
                    .await;
            }
        }

        debug!(
            title_id = %title.id,
            path = %title_dir.display(),
            scanned = summary.scanned,
            matched = summary.matched,
            imported = summary.imported,
            skipped = summary.skipped,
            unmatched = summary.unmatched,
            walk_ms = u64::try_from(walk_elapsed.as_millis()).unwrap_or(u64::MAX),
            stat_ms = u64::try_from(stat_elapsed.as_millis()).unwrap_or(u64::MAX),
            analyze_ms = u64::try_from(analyze_elapsed.as_millis()).unwrap_or(u64::MAX),
            matching_ms = u64::try_from(matching_elapsed.as_millis()).unwrap_or(u64::MAX),
            db_ms = u64::try_from(db_elapsed.as_millis()).unwrap_or(u64::MAX),
            analyzed_files,
            unchanged_file_skips,
            batch_size = TITLE_SCAN_FILE_BATCH_SIZE,
            worker_concurrency = file_analysis_concurrency,
            elapsed_ms = elapsed_ms_u64(started_at),
            "title library scan completed"
        );

        Ok(LibraryTitleWalkResult { summary })
    }
}

struct ArrEpisodeLookup<'a> {
    by_tvdb: HashMap<i64, Option<&'a Episode>>,
    by_number: HashMap<(i32, i32), Option<&'a Episode>>,
}

impl<'a> ArrEpisodeLookup<'a> {
    fn new(episodes: &'a [Episode]) -> Self {
        let mut by_tvdb = HashMap::new();
        let mut by_number = HashMap::new();
        for episode in episodes {
            if let Some(id) = episode.tvdb_id.as_deref().and_then(|id| id.parse().ok()) {
                by_tvdb
                    .entry(id)
                    .and_modify(|seen| *seen = None)
                    .or_insert(Some(episode));
            }
            if let (Some(season), Some(number)) = (
                episode
                    .season_number
                    .as_deref()
                    .and_then(|number| number.parse().ok()),
                episode
                    .episode_number
                    .as_deref()
                    .and_then(|number| number.parse().ok()),
            ) {
                by_number
                    .entry((season, number))
                    .and_modify(|seen| *seen = None)
                    .or_insert(Some(episode));
            }
        }
        Self { by_tvdb, by_number }
    }

    fn targets(&self, identities: &[ArrSnapshotEpisode]) -> Option<Vec<Episode>> {
        let mut targets = Vec::with_capacity(identities.len());
        let mut seen = HashSet::new();
        for identity in identities {
            let external_id = identity.tvdb_id.as_deref().and_then(|id| id.parse().ok());
            let numbered = || {
                self.by_number
                    .get(&(identity.season_number, identity.episode_number))
                    .copied()
                    .flatten()
            };
            let target = if let Some(external_id) = external_id {
                match self.by_tvdb.get(&external_id) {
                    Some(target) => *target,
                    None => numbered().filter(|episode| episode.tvdb_id.is_none()),
                }
            } else {
                numbered()
            }?;
            if seen.insert(target.id.as_str()) {
                targets.push(target.clone());
            }
        }
        (!targets.is_empty()).then_some(targets)
    }
}

/// Whether a scan may replace this tracked file's episode links with the ones
/// its filename names. Every import flow records the file's source path, and a
/// file that arrived through an import (including a manual import with a
/// hand-picked episode) may deliberately disagree with its filename, so only
/// files the scan itself discovered qualify. Files linked to a series movie
/// keep their links too.
/// Whether a fresh parse's numbering can be trusted to move stored links.
///
/// Anime releases are often named in the community's per-cour seasons while
/// the catalog follows the official order; the numbering bridge translates
/// between them. When an anime title has no bridge (SMG stopped supplying one,
/// or never did), a season other than the first may be community numbering
/// that happens to name a real official episode, so only files that name no
/// season or the first season (absolute numbering, `S01Exx`) are trusted.
fn fresh_numbering_is_trustworthy(
    facet: &MediaFacet,
    has_anime_numbering_bridge: bool,
    fresh_parse: &crate::library_filename_parser::LibraryFilenameParse,
) -> bool {
    if !crate::facet_definition(facet).has_community_numbering || has_anime_numbering_bridge {
        return true;
    }
    let Some(identity) = fresh_parse.episode_identity.as_ref() else {
        return false;
    };
    matches!(identity.season, None | Some(1))
        && identity.season_numbers.iter().all(|season| *season == 1)
}

/// Whether a scan may replace the stored episode links of a file it already
/// tracks when the filename names a different episode set.
///
/// Relinking is switched off: files bound by hand before bindings recorded an
/// `original_file_path` are indistinguishable from links the scan placed, so
/// relinking would overwrite a person's choice. Flip this once hand-made
/// bindings carry a marker the scan can see.
const SCAN_RELINK_ENABLED: bool = false;

fn episode_links_may_be_reconciled(existing: &TitleMediaFile) -> bool {
    SCAN_RELINK_ENABLED && episode_links_look_scan_placed(existing)
}

/// An import or pending bind carries its original path and a series movie
/// file carries its movie link; anything else looks like a scan placed it.
fn episode_links_look_scan_placed(existing: &TitleMediaFile) -> bool {
    existing.original_file_path.is_none() && existing.series_movie_link_ids.is_empty()
}

#[derive(Clone, Debug)]
pub(crate) struct LibraryScanTitleWalkRequest {
    pub(crate) work: LibraryScanTitleWork,
    pub(crate) session_id: Option<String>,
    pub(crate) cancel_token: Option<CancellationToken>,
    pub(crate) file_total_mode: LibraryScanFileTotalMode,
    pub(crate) full_folder_scan: bool,
    pub(crate) file_analysis_concurrency: usize,
    arr_files: HashMap<String, ArrSnapshotFileMatch>,
}

#[cfg(test)]
impl AppUseCase {
    /// Walk one movie title the way a full library scan does once it has
    /// enumerated the title's folder into `files`.
    pub(crate) async fn walk_movie_title_as_full_library_scan(
        &self,
        actor: &User,
        title: Title,
        files: Vec<LibraryFile>,
    ) -> AppResult<LibraryScanSummary> {
        let work = LibraryScanTitleWork {
            facet_plan: title_scan_facet_plan(&title),
            title,
            scope: LibraryScanTitleWorkScope::PreEnumeratedFullFolder(files),
            mode: LibraryScanTitleWalkMode::Full,
            created_in_scan: false,
            judge_library_layout: true,
            linked_folders: Vec::new(),
        };
        self.walk_library_title(
            actor,
            LibraryScanTitleWalkRequest {
                work,
                session_id: None,
                cancel_token: None,
                file_total_mode: LibraryScanFileTotalMode::FullScanAggregate,
                full_folder_scan: true,
                file_analysis_concurrency: 1,
                arr_files: HashMap::new(),
            },
        )
        .await
        .map(|result| result.summary)
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use crate::decision_pipeline::DecisionGate;
    use crate::library_filename_parser::parse_library_filename;
    use crate::quality::canonical_context::IncumbentFacts;
    use chrono::Utc;
    use scryer_domain::{Episode, ExternalId, MediaFacet, Title};
    use std::path::Path;

    #[test]
    fn only_a_movie_scan_plans_the_movie_cleanup() {
        assert_eq!(
            [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime].map(|facet| {
                let title = Title {
                    facet,
                    ..numeric_series_title()
                };
                matches!(
                    title_scan_facet_plan(&title),
                    LibraryScanTitleFacetPlan::Movie(_)
                )
            }),
            [true, false, false]
        );
    }

    #[test]
    fn only_an_anime_season_needs_a_numbering_bridge_to_be_trusted() {
        let parse = parse_library_filename(&LibraryFilenameParseInput {
            path: Path::new("/library/Lantern Harbor/Lantern Harbor - S02E01.mkv"),
            kind: LibraryEntryKind::File,
            display_name: None,
            library_root: Some(Path::new("/library")),
            title: None,
            facet: None,
            collections: &[],
            series_movie_links: &[],
            episodes: &[],
            existing_record: None,
            anime_numbering_bridge: None,
            mode: LibraryFilenameParseMode::TitleScan,
            fallback_policy: LibraryFilenameFallbackPolicy::NeedReleaseMetadata,
        });
        let facets = [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime];
        assert_eq!(
            facets
                .clone()
                .map(|facet| fresh_numbering_is_trustworthy(&facet, false, &parse)),
            [true, true, false]
        );
        assert_eq!(
            facets.map(|facet| fresh_numbering_is_trustworthy(&facet, true, &parse)),
            [true, true, true]
        );
    }

    fn numeric_series_title() -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-13".into(),
            name: "13".into(),
            facet: MediaFacet::Series,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![ExternalId::new("tvdb", "131313")],
            created_by: None,
            created_at: Utc::now(),
            year: Some(2024),
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn numeric_series_episode(season: &str, episode: &str) -> Episode {
        Episode {
            layout: None,
            id: format!("episode-{season}-{episode}"),
            title_id: "title-13".into(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(episode.into()),
            season_number: Some(season.into()),
            episode_label: Some(format!("S{season:0>2}E{episode:0>2}")),
            title: Some(format!("Day {season} 800 A.M. 900 A.M.")),
            air_date: None,
            duration_seconds: None,
            image_url: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            monitored: true,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn a_lost_file_reopens_coverage_only_under_its_own_quality_profile() {
        let title = numeric_series_title();
        let episodes = vec![numeric_series_episode("1", "1")];
        let lost = std::collections::BTreeSet::from(["episode-1-1".to_string()]);
        let added = scryer_domain::ProfileSlot::new_added();

        assert_eq!(
            lost_episode_file_scope_keys(
                &title,
                &episodes,
                Some(&lost),
                &scryer_domain::ProfileSlot::main()
            ),
            vec!["episode:episode-1-1".to_string()],
        );
        assert_eq!(
            lost_episode_file_scope_keys(&title, &episodes, Some(&lost), &added),
            vec![added.scope_key("episode:episode-1-1")],
        );
    }

    fn ready_queue_test_file(path: &str) -> LibraryFile {
        LibraryFile {
            path: path.into(),
            display_name: path.into(),
            nfo_path: None,
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        }
    }

    fn ready_queue_test_work(
        title_id: &str,
        discovered_files: Option<Vec<LibraryFile>>,
    ) -> QueuedLibraryScanTitleAnalysisWork {
        let mut title = numeric_series_title();
        title.id = title_id.into();
        let scope = match discovered_files {
            Some(files) => LibraryScanTitleWorkScope::ScopedFiles(files),
            None => LibraryScanTitleWorkScope::FullFolder,
        };
        let work = LibraryScanTitleWork {
            title,
            facet_plan: LibraryScanTitleFacetPlan::Episodic,
            scope,
            mode: LibraryScanTitleWalkMode::Full,
            created_in_scan: false,
            judge_library_layout: true,
            linked_folders: Vec::new(),
        };
        let coverage = LibraryScanWorkCoverage::from_work(&work);
        QueuedLibraryScanTitleAnalysisWork { work, coverage }
    }

    #[test]
    fn analysis_ready_full_folder_counts_as_existing_full_coverage() {
        let mut ready = std::collections::VecDeque::new();
        ready.push_back(ready_queue_test_work("title-ready", None));
        ready.push_back(ready_queue_test_work(
            "title-other",
            Some(vec![ready_queue_test_file("/library/other.mkv")]),
        ));

        assert!(analysis_ready_full_folder_already_covered(
            &ready,
            "title-ready"
        ));
        assert!(!analysis_ready_full_folder_already_covered(
            &ready,
            "title-other"
        ));
        assert!(!analysis_ready_full_folder_already_covered(
            &ready,
            "title-missing"
        ));
    }

    #[test]
    fn analysis_ready_scoped_file_counts_as_existing_scoped_coverage() {
        let mut ready = std::collections::VecDeque::new();
        ready.push_back(ready_queue_test_work(
            "title-ready",
            Some(vec![
                ready_queue_test_file("/library/show/s01e01.mkv"),
                ready_queue_test_file("/library/show/s01e02.mkv"),
            ]),
        ));

        assert!(analysis_ready_scoped_path_already_covered(
            &ready,
            "title-ready",
            "/library/show/s01e01.mkv"
        ));
        assert!(!analysis_ready_scoped_path_already_covered(
            &ready,
            "title-ready",
            "/library/show/s01e03.mkv"
        ));
        assert!(!analysis_ready_scoped_path_already_covered(
            &ready,
            "title-other",
            "/library/show/s01e01.mkv"
        ));
    }

    #[test]
    fn pre_enumerated_empty_full_folder_counts_as_full_coverage() {
        let mut title = numeric_series_title();
        title.id = "title-empty".into();
        let work = LibraryScanTitleWork {
            title,
            facet_plan: LibraryScanTitleFacetPlan::Episodic,
            scope: LibraryScanTitleWorkScope::PreEnumeratedFullFolder(Vec::new()),
            mode: LibraryScanTitleWalkMode::Full,
            created_in_scan: false,
            judge_library_layout: true,
            linked_folders: Vec::new(),
        };

        let coverage = LibraryScanWorkCoverage::from_work(&work);

        assert!(coverage.full_folder);
        assert!(coverage.scoped_paths.is_empty());
        assert_eq!(work.discovered_file_count(), 0);
    }

    #[test]
    fn scope_merge_preserves_scoped_paths_when_full_inventory_arrives() {
        let mut scope = LibraryScanTitleWorkScope::ScopedFiles(vec![ready_queue_test_file(
            "/library/show/loose.mkv",
        )]);
        scope.merge(LibraryScanTitleWorkScope::PreEnumeratedFullFolder(vec![
            ready_queue_test_file("/library/show/s01e01.mkv"),
        ]));

        assert!(scope.has_full_folder_coverage());
        let files = scope.discovered_files().expect("merged files");
        assert_eq!(files.len(), 2);
        assert!(
            files
                .iter()
                .any(|file| file.path == "/library/show/loose.mkv")
        );
        assert!(
            files
                .iter()
                .any(|file| file.path == "/library/show/s01e01.mkv")
        );
    }

    #[tokio::test]
    async fn parses_anonymized_numeric_series_season_two_filename_for_title_scan() {
        let title = numeric_series_title();
        let episodes = vec![
            numeric_series_episode("1", "1"),
            numeric_series_episode("2", "1"),
        ];
        let path = Path::new(
            "/library/13 (2024)/Season 02/13 (2024) - S02E01 - Day 2 800 A.M. 900 A.M. [WEBDL-1080p] [EAC3 5.1] [h265].mkv",
        );

        let parsed = parse_library_filename(&LibraryFilenameParseInput {
            path,
            kind: LibraryEntryKind::File,
            display_name: Some("13 (2024) - S02E01"),
            library_root: Some(Path::new("/library")),
            title: Some(&title),
            facet: Some(&title.facet),
            collections: &[],
            series_movie_links: &[],
            episodes: &episodes,
            existing_record: None,
            anime_numbering_bridge: None,
            mode: LibraryFilenameParseMode::TitleScan,
            fallback_policy: LibraryFilenameFallbackPolicy::NeedReleaseMetadata,
        });
        let episode = parsed
            .parsed_release
            .episode
            .as_ref()
            .expect("episode metadata");

        assert_eq!(parsed.parsed_release.normalized_title, "13");
        assert_eq!(episode.season, Some(2));
        assert_eq!(episode.episode_numbers, vec![1]);
    }

    fn bar(tier_index: Option<usize>, preferred_rank: u16, score: i32) -> IncumbentFacts {
        IncumbentFacts {
            score,
            tier_index,
            revision: 0,
            language: crate::AudioLanguageRank::for_test(preferred_rank, 0),
        }
    }

    fn ranked_under(
        pipeline: &crate::DecisionPipeline,
        file_id: &str,
        bar: IncumbentFacts,
    ) -> RankedMovieFile {
        RankedMovieFile {
            ladder_key: bar.ladder_key(pipeline),
            score: bar.score,
            size_bytes: 1_000,
            file_path: format!("/movies/{file_id}.mkv"),
            file_id: file_id.to_string(),
        }
    }

    /// A file at `tier_index` under the default order, every file carrying
    /// the same language standing.
    fn ranked(file_id: &str, tier_index: Option<usize>, score: i32) -> RankedMovieFile {
        ranked_under(
            &crate::DecisionPipeline::DEFAULT,
            file_id,
            bar(tier_index, 0, score),
        )
    }

    fn elect(mut candidates: Vec<RankedMovieFile>) -> String {
        candidates.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));
        candidates
            .first()
            .map(|candidate| candidate.file_id.clone())
            .expect("fixture is non-empty")
    }

    /// The scan must elect the file the admission gate would call the bar:
    /// **tier before score**. With the quality tier out of the number (D11) a
    /// 720p file can out-score a 2160p one, and electing it as primary would
    /// make the 2160p file already on disk look like an upgrade candidate.
    #[test]
    fn the_scan_elects_the_better_tier_even_when_it_scores_lower() {
        assert_eq!(
            elect(vec![
                ranked("uhd", Some(0), 100),
                ranked("hd", Some(2), 300)
            ]),
            "uhd"
        );
    }

    /// A French 2160p file and an English 720p file, English preferred.
    fn french_uhd_and_english_hd(pipeline: &crate::DecisionPipeline) -> Vec<RankedMovieFile> {
        vec![
            ranked_under(pipeline, "french-uhd", bar(Some(0), 1, 300)),
            ranked_under(pipeline, "english-hd", bar(Some(2), 0, 100)),
        ]
    }

    /// The election follows the profile's decision order: with the preferred
    /// language ahead of the tier the English 720p file is primary, under the
    /// default order the 2160p file is.
    #[test]
    fn the_scan_elects_on_the_profiles_decision_order() {
        let language_first = crate::DecisionPipeline::try_from_gates([
            DecisionGate::PreferredLanguage,
            DecisionGate::QualityTier,
        ])
        .unwrap();
        assert_eq!(
            elect(french_uhd_and_english_hd(&language_first)),
            "english-hd"
        );
        assert_eq!(
            elect(french_uhd_and_english_hd(&crate::DecisionPipeline::DEFAULT)),
            "french-uhd"
        );
    }

    /// Without a tier step the tier never decides: the language step does,
    /// and between files of one language standing the bar does.
    #[test]
    fn the_scan_never_elects_on_tier_when_the_profile_removed_it() {
        let without_tier =
            crate::DecisionPipeline::try_from_gates([DecisionGate::PreferredLanguage]).unwrap();
        assert_eq!(
            elect(vec![
                ranked_under(&without_tier, "uhd", bar(Some(0), 0, 100)),
                ranked_under(&without_tier, "hd", bar(Some(2), 0, 300)),
            ]),
            "hd"
        );
        assert_eq!(
            elect(french_uhd_and_english_hd(&without_tier)),
            "english-hd"
        );
    }

    /// The election key before it followed the decision order.
    fn tier_then_score_key(
        file: &RankedMovieFile,
        bar: &IncumbentFacts,
    ) -> (
        usize,
        std::cmp::Reverse<i32>,
        std::cmp::Reverse<i64>,
        String,
        String,
    ) {
        (
            crate::admission::tier_sort_key(bar.tier_index),
            std::cmp::Reverse(bar.score),
            std::cmp::Reverse(file.size_bytes),
            file.file_path.clone(),
            file.file_id.clone(),
        )
    }

    /// Under the default order, with every file carrying the same language
    /// standing (which every file does when no audio language preference is
    /// configured), a seeded set sorts exactly as tier-then-bar sorted it.
    #[test]
    fn the_default_order_elects_exactly_as_tier_then_bar_did() {
        for language in [
            crate::AudioLanguageRank::default(),
            crate::AudioLanguageRank::for_test(2, 1),
        ] {
            let mut seeded = Vec::new();
            for (tier, tier_index) in [Some(0), Some(1), Some(3), None].into_iter().enumerate() {
                for score in [-50, 0, 100, 300] {
                    for size_bytes in [1_000_i64, 5_000] {
                        for revision in 0..2 {
                            let facts = IncumbentFacts {
                                score,
                                tier_index,
                                revision,
                                language,
                            };
                            let mut file = ranked_under(
                                &crate::DecisionPipeline::DEFAULT,
                                &format!("t{tier}-s{score}-z{size_bytes}-r{revision}"),
                                facts,
                            );
                            file.size_bytes = size_bytes;
                            seeded.push((file, facts));
                        }
                    }
                }
            }
            let mut new_order = seeded.clone();
            new_order.sort_by(|(left, _), (right, _)| left.sort_key().cmp(&right.sort_key()));
            let mut old_order = seeded.clone();
            old_order.sort_by(|(left, left_bar), (right, right_bar)| {
                tier_then_score_key(left, left_bar).cmp(&tier_then_score_key(right, right_bar))
            });
            let ids = |order: &[(RankedMovieFile, IncumbentFacts)]| {
                order
                    .iter()
                    .map(|(file, _)| file.file_id.clone())
                    .collect::<Vec<_>>()
            };
            assert_eq!(ids(&new_order), ids(&old_order), "{language:?}");
        }
    }

    /// A quality the profile does not list sorts last, matching
    /// `admission::tier_cmp` — it is only a candidate at all because some other
    /// gate let it through.
    #[test]
    fn an_untiered_file_never_wins_the_primary_role_over_a_tiered_one() {
        assert_eq!(
            elect(vec![
                ranked("unlisted", None, 9_000),
                ranked("listed", Some(3), -50),
            ]),
            "listed"
        );
    }

    /// Within one tier the bar decides, and the size / path / id tie-breaks keep
    /// the election deterministic below that.
    #[test]
    fn within_a_tier_the_bar_then_the_tie_breaks_decide() {
        assert_eq!(
            elect(vec![
                ranked("weak", Some(1), 100),
                ranked("strong", Some(1), 400)
            ]),
            "strong"
        );

        let mut bigger = ranked("bigger", Some(1), 400);
        bigger.size_bytes = 5_000;
        assert_eq!(
            elect(vec![ranked("smaller", Some(1), 400), bigger]),
            "bigger"
        );
    }

    /// An import or a pending bind carries its original path and a series
    /// movie file carries its movie link, so only the rest look scan-placed.
    /// Relinking stays off for every file, including those.
    #[test]
    fn no_tracked_file_may_have_its_links_reconciled_while_relink_is_off() {
        let scanned = TitleMediaFile {
            id: "file-scanned".into(),
            file_path: "/library/Relay Show/Season 01/Relay Show - S01E01.mkv".into(),
            ..TitleMediaFile::default()
        };
        assert!(episode_links_look_scan_placed(&scanned));
        assert!(!episode_links_may_be_reconciled(&scanned));

        let imported = TitleMediaFile {
            original_file_path: Some("/downloads/Relay Show - S01E01.mkv".into()),
            ..scanned.clone()
        };
        assert!(!episode_links_look_scan_placed(&imported));
        assert!(!episode_links_may_be_reconciled(&imported));

        let series_movie = TitleMediaFile {
            series_movie_link_ids: vec!["link-relay".into()],
            ..scanned.clone()
        };
        assert!(!episode_links_look_scan_placed(&series_movie));
        assert!(!episode_links_may_be_reconciled(&series_movie));
    }
}
