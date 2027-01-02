//! One file for a film that is tracked twice: as a series movie of a show and
//! as a movie title. The pair is recorded on the series movie, and the two
//! titles share the film's bytes through a hard link, each under the name its
//! own library gives it. A link is only ever made on one volume; nothing here
//! copies the film or replaces a file either side already holds.

pub(crate) mod reasons;

use super::*;
use crate::disk::{CannotLink, Done, LinkAfter, LinkProof, Placed, Refused, Sameness, Unproven};
use crate::error_reasons::film_link as reason;
use crate::{
    FilmFileLink, FilmFileLinkState, InsertMediaFileInput, MediaFileAssociations, TitleMediaFile,
};

/// Which of the two titles of a pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FilmSide {
    Series,
    Movie,
}

impl FilmSide {
    pub(crate) fn other(self) -> Self {
        match self {
            Self::Series => Self::Movie,
            Self::Movie => Self::Series,
        }
    }
}

/// The two titles of a pair and the series movie that joins them.
pub(crate) struct FilmPair {
    pub(crate) link: scryer_domain::SeriesMovieLink,
    pub(crate) series: Title,
    pub(crate) movie: Title,
}

impl FilmPair {
    pub(crate) fn title(&self, side: FilmSide) -> &Title {
        match side {
            FilmSide::Series => &self.series,
            FilmSide::Movie => &self.movie,
        }
    }

    /// Whether `file` is the film's file on `side`: the movie title's main
    /// file, or the series title's main file for this series movie.
    pub(crate) fn is_film_file(&self, side: FilmSide, file: &TitleMediaFile) -> bool {
        is_film_file(side, &self.link.id, file)
    }
}

pub(crate) fn is_film_file(
    side: FilmSide,
    series_movie_link_id: &str,
    file: &TitleMediaFile,
) -> bool {
    // Only the main quality profile's file pairs, follows or is replaced
    // across titles; an added profile's file stays its own title's.
    if !file.role.is_primary() || !file.profile_slot.is_main() {
        return false;
    }
    match side {
        FilmSide::Series => file
            .series_movie_link_ids
            .iter()
            .any(|link_id| link_id == series_movie_link_id),
        FilmSide::Movie => file.series_movie_link_ids.is_empty(),
    }
}

/// The film's file on one side, as the catalog holds it.
pub(crate) enum SideFile {
    None,
    One(Box<TitleMediaFile>),
    Many,
}

pub(crate) async fn side_film_file(
    app: &AppUseCase,
    pair: &FilmPair,
    side: FilmSide,
) -> AppResult<SideFile> {
    let link_id = match side {
        FilmSide::Series => Some(pair.link.id.as_str()),
        FilmSide::Movie => None,
    };
    let mut files = app
        .services
        .library
        .media_files
        .list_film_files_for_title(&pair.title(side).id, link_id)
        .await?
        .into_iter()
        .filter(|file| pair.is_film_file(side, file));
    let Some(first) = files.next() else {
        return Ok(SideFile::None);
    };
    if files.next().is_some() {
        return Ok(SideFile::Many);
    }
    Ok(SideFile::One(Box::new(first)))
}

/// The series movies of `series_title_id` whose film file follows a
/// monitored movie title: the ones the wanted walk leaves out. One read, and
/// a second only when the series has a linked pair.
pub(crate) async fn following_series_movie_link_ids(
    app: &AppUseCase,
    series_title_id: &str,
) -> AppResult<HashSet<String>> {
    Ok(
        following_series_movie_link_ids_for_titles(app, &[series_title_id.to_string()])
            .await?
            .remove(series_title_id)
            .unwrap_or_default(),
    )
}

/// [`following_series_movie_link_ids`] for many series at once, keyed by
/// series title id; a series with none is left out. One read of the pairs,
/// and one of their movie titles only when any pair is linked.
pub(crate) async fn following_series_movie_link_ids_for_titles(
    app: &AppUseCase,
    series_title_ids: &[String],
) -> AppResult<HashMap<String, HashSet<String>>> {
    if series_title_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let wanted = series_title_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let records = app
        .services
        .catalog
        .shows
        .list_film_file_links_for_titles(series_title_ids)
        .await?
        .into_iter()
        .filter(|record| {
            wanted.contains(record.series_title_id.as_str())
                && record.state == FilmFileLinkState::Linked
        })
        .collect::<Vec<_>>();
    if records.is_empty() {
        return Ok(HashMap::new());
    }
    let mut movie_ids = records
        .iter()
        .map(|record| record.movie_title_id.clone())
        .collect::<Vec<_>>();
    movie_ids.sort();
    movie_ids.dedup();
    let monitored = app
        .services
        .catalog
        .titles
        .get_by_ids(&movie_ids)
        .await?
        .into_iter()
        .filter(|title| title.monitored)
        .map(|title| title.id)
        .collect::<HashSet<_>>();
    let mut following = HashMap::<String, HashSet<String>>::new();
    for record in records {
        if monitored.contains(&record.movie_title_id) {
            following
                .entry(record.series_title_id)
                .or_default()
                .insert(record.series_movie_link_id);
        }
    }
    Ok(following)
}

/// Load the series movie and both titles of a pair, without a permission
/// check.
pub(crate) async fn load_film_pair(
    app: &AppUseCase,
    series_movie_link_id: &str,
    movie_title_id: &str,
) -> AppResult<FilmPair> {
    let link = app
        .services
        .catalog
        .shows
        .get_series_movie_link_by_id(series_movie_link_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::CatalogReason::SeriesMovieLinkNotFound,
                format!("series movie {series_movie_link_id}"),
            )
        })?;
    let series = app
        .services
        .catalog
        .titles
        .get_by_id(&link.series_title_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::CatalogReason::TitleNotFound,
                format!("title {}", link.series_title_id),
            )
        })?;
    let movie = app
        .services
        .catalog
        .titles
        .get_by_id(movie_title_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::CatalogReason::TitleNotFound,
                format!("title {movie_title_id}"),
            )
        })?;
    Ok(FilmPair {
        link,
        series,
        movie,
    })
}

/// The pairs of `records`, in their order, as [`load_film_pair`] reads each:
/// the series movies of the records' series and the titles of both sides are
/// read once for all of them. A pair those reads do not answer, or every pair
/// when one of them fails, is loaded on its own, so it fails exactly as
/// [`load_film_pair`] does.
pub(crate) async fn load_film_pairs(
    app: &AppUseCase,
    records: &[&FilmFileLink],
) -> Vec<AppResult<FilmPair>> {
    let series_ids = records
        .iter()
        .map(|record| record.series_title_id.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let links = app
        .services
        .catalog
        .shows
        .list_series_movie_links_for_titles(&series_ids)
        .await
        .map(|links| {
            links
                .into_iter()
                .map(|link| (link.id.clone(), link))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    let title_ids = links
        .values()
        .map(|link| link.series_title_id.clone())
        .chain(records.iter().map(|record| record.movie_title_id.clone()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let titles = app
        .services
        .catalog
        .titles
        .get_by_ids(&title_ids)
        .await
        .map(|titles| {
            titles
                .into_iter()
                .map(|title| (title.id.clone(), title))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    let mut pairs = Vec::with_capacity(records.len());
    for record in records {
        let read = links.get(&record.series_movie_link_id).and_then(|link| {
            Some(FilmPair {
                series: titles.get(&link.series_title_id)?.clone(),
                movie: titles.get(&record.movie_title_id)?.clone(),
                link: link.clone(),
            })
        });
        pairs.push(match read {
            Some(pair) => Ok(pair),
            None => load_film_pair(app, &record.series_movie_link_id, &record.movie_title_id).await,
        });
    }
    pairs
}

/// Whether the title is itself a film, rather than one that holds films.
fn is_movie_title(title: &Title) -> bool {
    crate::facet_definition(&title.facet).metadata_entity == crate::MetadataEntity::Movie
}

/// Whether the movie title names the film the series movie names.
fn is_same_film(pair: &FilmPair) -> bool {
    is_movie_title(&pair.movie)
        && crate::facet_definition(&pair.series.facet).has_episodes
        && pair
            .link
            .movie
            .tmdb_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .is_some_and(|id| {
                crate::catalog::workflow::movie_tmdb_id(&pair.movie).as_deref() == Some(id)
            })
}

/// Make a hard link at `destination` to `source`, proven to be the file read
/// at `source`. Nothing is copied: a link that cannot be made is refused with
/// a reason.
///
/// Costs one read of the source, which the proof needs, and the disk
/// service's own read of the new name. Where that read gives the new name
/// other file numbers, its content is held to the source's at `depth`, the
/// operator's setting: one open and two handle stats of each name, read
/// whole at full depth.
pub(crate) async fn place_film_link(
    source: &Path,
    destination: &Path,
    depth: crate::VerificationDepth,
) -> AppResult<()> {
    let seen = Disk::process()
        .fingerprint(source)
        .await
        .map_err(|reading| {
            AppError::validation_refused(
                crate::FilmLinkReason::PlacementFailed,
                format!("cannot read {}: {}", source.display(), reading.absence()),
            )
        })?;
    if seen.same_regular_file(&seen) != Sameness::Same {
        return Err(AppError::validation_refused(
            crate::FilmLinkReason::PlacementFailed,
            format!("{} cannot be proven as one file", source.display()),
        ));
    }
    let placed = Disk::process()
        .place_proven(
            source,
            destination,
            crate::disk::placement::proven_link(),
            seen,
            LinkProof::Name,
            crate::location::verify::disk_depth(depth),
        )
        .await;
    let refusal = match placed {
        Ok(Placed {
            done: Done::HardLinked,
            ..
        }) => return Ok(()),
        Ok(_) => {
            return Err(AppError::validation_refused(
                crate::FilmLinkReason::PlacementFailed,
                format!(
                    "the link to {} was not made as a hard link",
                    destination.display()
                ),
            ));
        }
        Err(refusal) => refusal,
    };
    if let Some(Unproven {
        after: LinkAfter::NotRemoved,
        ..
    }) = refusal.unproven
    {
        return Err(AppError::validation_refused_with_facts(
            crate::LocationReason::UnprovenLinkNotRemoved,
            format!(
                "the link made at {} could not be proven and could not be removed",
                destination.display()
            ),
            vec![crate::RefusalFact::new(
                crate::error_reasons::location::LEFT_BEHIND_PATH_FACT,
                path_to_stored_string(destination),
            )],
        ));
    }
    let code = match refusal.refused {
        Refused::CannotLink(CannotLink::DifferentVolume) => crate::FilmLinkReason::CrossVolume,
        Refused::CannotLink(CannotLink::NotSupported) => crate::FilmLinkReason::NotSupported,
        Refused::CannotLink(CannotLink::Unverifiable) => crate::FilmLinkReason::Unverifiable,
        Refused::DestinationExists => crate::FilmLinkReason::DestinationOccupied,
        _ => crate::FilmLinkReason::PlacementFailed,
    };
    Err(AppError::validation_refused(
        code,
        format!(
            "cannot link {} to {}: {refusal}",
            destination.display(),
            source.display()
        ),
    ))
}

/// Where the film's file goes in `target`'s folder under `file_name`: the
/// movie folder, or the series' specials folder the way a series movie
/// import places it. Returns the title folder and the file's path.
async fn film_destination(
    app: &AppUseCase,
    target: &Title,
    side: FilmSide,
    file_name: &str,
) -> AppResult<(PathBuf, PathBuf)> {
    let ImportPathSettings {
        media_root,
        folder_template,
        season_folder_template,
        specials_folder_template,
        ..
    } = resolve_import_paths(app, target).await?;
    match side {
        FilmSide::Movie => {
            let folder =
                effective_title_folder_path(&media_root, target, &folder_template, target.year);
            ensure_import_title_folder_available(app, target, &folder).await?;
            let destination = folder.join(file_name);
            Ok((folder, destination))
        }
        FilmSide::Series => {
            let folder = effective_title_folder_path(&media_root, target, &folder_template, None);
            ensure_import_title_folder_available(app, target, &folder).await?;
            let use_season_folders = app.resolve_use_season_folders(target).await?;
            let destination = episodic_import_parent_path(
                target,
                use_season_folders,
                &folder,
                &season_folder_template,
                &specials_folder_template,
                0,
                None,
            )
            .join(file_name);
            Ok((folder, destination))
        }
    }
}

/// The catalog row of a linked name: the facts of the file it shares bytes
/// with, under the other title.
pub(crate) fn linked_row_input(
    source: &TitleMediaFile,
    title_id: &str,
    path: &Path,
) -> InsertMediaFileInput {
    InsertMediaFileInput {
        title_id: title_id.to_string(),
        file_path: path_to_stored_string(path),
        size_bytes: source.size_bytes,
        announced_size_bytes: source.announced_size_bytes,
        role: source.role,
        // The other title's main quality profile: its added ones are its own.
        profile_slot: crate::ProfileSlot::main(),
        // One file under two names: the same length and modification time.
        source_signature_scheme: source.source_signature_scheme.clone(),
        source_signature_value: source.source_signature_value.clone(),
        quality_label: source.quality_label.clone(),
        scene_name: source.scene_name.clone(),
        release_group: source.release_group.clone(),
        source_type: source.source_type.clone(),
        resolution: source.resolution.clone(),
        video_codec_parsed: source.video_codec_parsed,
        audio_codec_parsed: source.audio_codec_parsed.clone(),
        audio_channels_parsed: source.audio_channels_parsed.clone(),
        acquisition_score: source.acquisition_score,
        scoring_log: source.scoring_log.clone(),
        indexer_source: source.indexer_source.clone(),
        grabbed_release_title: source.grabbed_release_title.clone(),
        grabbed_at: source.grabbed_at.clone(),
        edition: source.edition.clone(),
        original_file_path: source.original_file_path.clone(),
        release_hash: source.release_hash.clone(),
        release_listing_json: source.release_listing_json.clone(),
        arr_file_evidence: source.arr_file_evidence.clone(),
        // The same bytes are judged by the same source: an encode's link is
        // judged by the file the encode was made from.
        produced_from: crate::MediaFileSource::shared_with_link(source, chrono::Utc::now()),
    }
}

/// The episode and series movie a file of the series side belongs to.
async fn series_side_associations(
    app: &AppUseCase,
    pair: &FilmPair,
) -> AppResult<(MediaFileAssociations, Option<String>)> {
    let linked_episode_id = resolve_series_movie_linked_episode(app, &pair.series, &pair.link)
        .await?
        .map(|episode| episode.id);
    Ok((
        MediaFileAssociations {
            episode_ids: linked_episode_id.iter().cloned().collect(),
            series_movie_link_ids: vec![pair.link.id.clone()],
        },
        linked_episode_id,
    ))
}

/// Link `source` (the film's file on `source_side`) into the other title of
/// the pair, catalog it there, and name it by that title's library when its
/// renamer is on. Returns the new file's id.
///
/// The link is placed and proven before anything is written. A row that
/// cannot be written leaves the link where it is and answers with
/// [`crate::FilmLinkReason::RecordFailed`].
pub(crate) async fn link_into_other_side(
    app: &AppUseCase,
    actor: &User,
    pair: &FilmPair,
    source: &TitleMediaFile,
    source_side: FilmSide,
) -> AppResult<String> {
    let target_side = source_side.other();
    let _title_guard = admit_follow_into(app, pair.title(target_side)).await?;
    let target = app.title_for_naming(pair.title(target_side)).await;
    let source_path = stored_path_to_path_buf(&source.file_path);
    let file_name = source_path
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::FilmLinkReason::PlacementFailed,
                format!("{} has no file name", source.file_path),
            )
        })?;
    let (folder, destination) = film_destination(app, &target, target_side, &file_name).await?;
    // Resolved before anything is placed, so a failure here leaves no link.
    let (associations, linked_episode_id) = match target_side {
        FilmSide::Series => series_side_associations(app, pair).await?,
        FilmSide::Movie => (MediaFileAssociations::default(), None),
    };
    persist_title_folder_path_if_missing(app, &target, &folder).await?;
    if let Some(parent) = destination.parent() {
        Disk::process()
            .create_dir(parent, crate::disk::Parents::Create)
            .await
            .map_err(|error| {
                AppError::validation_refused(
                    crate::FilmLinkReason::PlacementFailed,
                    format!("cannot create {}: {error}", parent.display()),
                )
            })?;
    }
    let _permit = try_follow_destination(app, &destination).await?;
    let depth = app.resolve_verification_depth().await;
    place_film_link(&source_path, &destination, depth).await?;

    let input = linked_row_input(source, &target.id, &destination);
    let claimed = app
        .services
        .library
        .media_files
        .claim_import_destination(&input, &associations, None)
        .await
        .map_err(|error| {
            AppError::validation_refused_with_facts(
                crate::FilmLinkReason::RecordFailed,
                format!(
                    "the link at {} was made but could not be recorded: {error}",
                    destination.display()
                ),
                vec![crate::RefusalFact::new(
                    crate::error_reasons::location::LEFT_BEHIND_PATH_FACT,
                    path_to_stored_string(&destination),
                )],
            )
        })?;
    let file_id = claimed.media_file_id;

    match target_side {
        FilmSide::Series => {
            if let Some(episode_id) = linked_episode_id.as_deref() {
                match app
                    .services
                    .library
                    .media_files
                    .set_media_file_roles_for_episode(&target.id, episode_id, &file_id, &[])
                    .await
                {
                    // The series title's episode now has its primary file;
                    // the film link event names the other title.
                    Ok(()) => {
                        app.request_episode_masters_for_titles(std::slice::from_ref(&target.id))
                    }
                    Err(error) => {
                        tracing::warn!(error = %error, file_id = %file_id, "failed to promote the linked series movie file");
                    }
                }
            }
            mark_wanted_completed_for_series_movie_link(app, &target.id, &pair.link.id, true).await;
        }
        FilmSide::Movie => mark_wanted_completed(app, &target.id, None, true).await,
    }

    if app.resolve_rename_enabled(&target.facet).await? {
        match app
            .rename_reassigned_episode_file_without_follow(actor, &target, &file_id)
            .await
        {
            Ok(crate::library::rename::ReassignedFileRename::Placed { .. }) => {}
            Ok(other) => {
                tracing::warn!(file_id = %file_id, outcome = ?other, "the linked film file kept the name it was linked under");
            }
            Err(error) => {
                tracing::warn!(error = %error, file_id = %file_id, "the linked film file kept the name it was linked under");
            }
        }
    }
    Ok(file_id)
}

pub(crate) fn linked_record(pair: &FilmPair) -> FilmFileLink {
    FilmFileLink {
        series_movie_link_id: pair.link.id.clone(),
        series_title_id: pair.series.id.clone(),
        movie_title_id: pair.movie.id.clone(),
        state: FilmFileLinkState::Linked,
        reason: None,
        linked_at: Some(Utc::now().to_rfc3339()),
    }
}

/// Record the pair as broken for `code`. The files stay as they are.
pub(crate) async fn mark_film_link_broken(
    app: &AppUseCase,
    record: &FilmFileLink,
    code: impl Into<crate::reason_codes::CarriedReason>,
) {
    let code = code.into();
    let broken = FilmFileLink {
        state: FilmFileLinkState::Broken,
        reason: Some(code.code().to_string()),
        ..record.clone()
    };
    if let Err(error) = app.services.catalog.shows.set_film_file_link(&broken).await {
        tracing::warn!(error = %error, series_movie_link_id = %record.series_movie_link_id, "could not record the broken film link");
        return;
    }
    if record.state == FilmFileLinkState::Linked || record.reason.as_deref() != Some(code.code()) {
        record_film_link_change(
            app,
            crate::domain_events::DomainEventActor::system(),
            std::slice::from_ref(record),
            FilmLinkChange::Broken(code),
        )
        .await;
    }
}

/// The reason code an error stands for when a pair stops following or a link
/// is refused: the refusal's own code, or the code for the kind of failure.
pub fn film_link_failure_code(error: &AppError) -> crate::reason_codes::CarriedReason {
    if let Some(code) = crate::reason_codes::CarriedReason::of_validation(error) {
        return code;
    }
    match error {
        AppError::Validation(_) => crate::FilmLinkReason::PlacementFailed.into(),
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. } => {
            crate::FilmLinkReason::PermissionDenied.into()
        }
        AppError::NotFound(_) | AppError::NotFoundReason { .. } => {
            crate::FilmLinkReason::NotFound.into()
        }
        AppError::LocationOperationBusy(_) => crate::FilmLinkReason::OtherTitleBusy.into(),
        _ => crate::FilmLinkReason::UnexpectedFailure.into(),
    }
}

/// Admit a follow into `other`: the same check an import into that title
/// passes, taken without waiting. A title being deleted, moved or otherwise
/// held refuses with [`crate::FilmLinkReason::OtherTitleBusy`], so the follow is skipped
/// and the pair marked broken instead of waiting on a guard the caller may
/// itself be holding in the opposite direction.
pub(crate) async fn admit_follow_into(
    app: &AppUseCase,
    other: &Title,
) -> AppResult<tokio::sync::OwnedRwLockReadGuard<()>> {
    app.acquire_location_title_mutation(
        &crate::location::ownership_guard::FILM_FILE_FOLLOW_ENTRY,
        &other.id,
    )
    .await
    .map_err(|error| {
        let busy = matches!(error, AppError::LocationOperationBusy(_))
            || crate::title_delete::TitleDeleteReason::of_validation(&error)
                == Some(crate::title_delete::TitleDeleteReason::InProgress);
        if busy {
            AppError::validation_refused_with_facts(
                crate::FilmLinkReason::OtherTitleBusy,
                format!("{} is busy, so the film file did not follow", other.name),
                vec![crate::RefusalFact::new(
                    reason::OTHER_TITLE_ID_FACT,
                    other.id.clone(),
                )],
            )
        } else {
            error
        }
    })
}

/// The destination permit for a follow's placement, taken without waiting.
pub(crate) async fn try_follow_destination(
    app: &AppUseCase,
    destination: &Path,
) -> AppResult<tokio::sync::OwnedMutexGuard<()>> {
    app.runtime
        .imports
        .execution_coordinator
        .try_acquire_destination(destination)
        .await
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::FilmLinkReason::OtherTitleBusy,
                format!(
                    "another import is placing {}, so the film file did not follow",
                    destination.display()
                ),
            )
        })
}

/// Whether `file` could be the film's file on `title`'s side of a pair,
/// judged from the title and the file alone: a movie title's primary file, or
/// a primary file the title holds for one of its series movies.
fn could_be_paired_film_file(title: &Title, file: &TitleMediaFile) -> bool {
    file.role.is_primary() && (is_movie_title(title) || !file.series_movie_link_ids.is_empty())
}

/// The recorded pair a file belongs to, when the file is the film's file on
/// its title's side of a pair that still follows.
pub(crate) async fn linked_pair_for_file(
    app: &AppUseCase,
    title: &Title,
    file: &TitleMediaFile,
) -> AppResult<Option<(FilmFileLink, FilmSide)>> {
    // Neither side below can match otherwise, so the links are not read.
    if !could_be_paired_film_file(title, file) {
        return Ok(None);
    }
    let records = app
        .services
        .catalog
        .shows
        .list_film_file_links_for_titles(std::slice::from_ref(&title.id))
        .await?;
    Ok(records.into_iter().find_map(|record| {
        if record.state != FilmFileLinkState::Linked {
            return None;
        }
        if record.series_title_id == title.id
            && is_film_file(FilmSide::Series, &record.series_movie_link_id, file)
        {
            return Some((record, FilmSide::Series));
        }
        if record.movie_title_id == title.id
            && is_movie_title(title)
            && is_film_file(FilmSide::Movie, &record.series_movie_link_id, file)
        {
            return Some((record, FilmSide::Movie));
        }
        None
    }))
}

/// Whether two names hold one file, told in the order of evidence: numbers
/// that say one file answer true; otherwise their content at `depth`, where
/// content that differs proves two files and answers false. None when the
/// answer is unknown: a name could not be read or changed while it was
/// checked, or the content matched where the numbers cannot say whether the
/// two are one file. A name that is gone answers false.
///
/// Probes: one read of each name; where the numbers do not say, one open
/// and two handle stats of each, read whole at full depth and sampled
/// otherwise.
pub(crate) async fn names_share_file(
    first: &str,
    second: &str,
    depth: crate::disk::Depth,
) -> Option<bool> {
    let disk = Disk::process();
    let read = |reading: Result<crate::disk::Mark, crate::disk::PathReading>| match reading {
        Ok(mark) => Some(Some(mark)),
        Err(crate::disk::PathReading::Missing { .. }) => Some(None),
        Err(_) => None,
    };
    let (first, second) = (
        stored_path_to_path_buf(first),
        stored_path_to_path_buf(second),
    );
    let first_read = read(disk.fingerprint(&first).await)?;
    let second_read = read(disk.fingerprint(&second).await)?;
    let (Some(first_read), Some(second_read)) = (first_read, second_read) else {
        return Some(false);
    };
    if first_read.kind() != Some(crate::disk::EntryKind::File)
        || second_read.kind() != Some(crate::disk::EntryKind::File)
    {
        return Some(false);
    }
    match disk
        .tell_pair(first, &first_read, second, &second_read, depth)
        .await
    {
        crate::disk::Pair::OneFile => Some(true),
        crate::disk::Pair::Differs => Some(false),
        crate::disk::Pair::Matched | crate::disk::Pair::Unsettled(_) => None,
    }
}

/// The size basis `side`'s profile measures the film's file by.
fn side_size_basis(pair: &FilmPair, side: FilmSide) -> crate::quality_profile::CoverageSizeBasis {
    match side {
        FilmSide::Movie => crate::quality_profile::CoverageSizeBasis::default(),
        FilmSide::Series => {
            crate::quality_profile::CoverageSizeBasis::single(pair.link.movie.runtime_minutes)
        }
    }
}

/// Whether `side`'s title, holding no file for the film, takes `candidate`:
/// its own profile allows the file's quality.
async fn side_admits_file(
    app: &AppUseCase,
    pair: &FilmPair,
    side: FilmSide,
    candidate: &TitleMediaFile,
) -> AppResult<bool> {
    let title = pair.title(side);
    let profile = app.resolve_quality_profile_for_title(title).await?;
    let context = app.resolve_canonical_scoring_context(title, &profile).await;
    Ok(app.profile_allows_file(candidate, &context, side_size_basis(pair, side)))
}

/// Whether `side`'s title takes `candidate` in place of `current` under its
/// own profile: the profile allows upgrades and the candidate sits at least
/// as high on its ladder, ties accepted the way an import accepts them.
async fn side_takes_file(
    app: &AppUseCase,
    pair: &FilmPair,
    side: FilmSide,
    current: &TitleMediaFile,
    candidate: &TitleMediaFile,
) -> AppResult<bool> {
    let title = pair.title(side);
    let profile = app.resolve_quality_profile_for_title(title).await?;
    if !profile.criteria.allow_upgrades {
        return Ok(false);
    }
    let context = app.resolve_canonical_scoring_context(title, &profile).await;
    let basis = side_size_basis(pair, side);
    if !app.profile_allows_file(candidate, &context, basis) {
        return Ok(false);
    }
    let pipeline = &context.profile().criteria.decision_pipeline;
    let rank = |file: &TitleMediaFile| {
        let bar = app.incumbent_bar(file, &context, basis);
        (bar.ladder_key(pipeline), std::cmp::Reverse(bar.score))
    };
    Ok(rank(candidate) <= rank(current))
}

/// What was proven, before a transcode replaced a film file, about the
/// paired title's one film file: that it was the pair's hard link of the
/// file being replaced, that it held another file, or that the disk could
/// not say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PairedLinkProof {
    /// The paired title's file `file_id` at `file_path` was one file with
    /// the replaced original.
    Shared {
        file_id: String,
        file_path: String,
        size_bytes: i64,
    },
    NotShared,
    Unknown,
}

impl PairedLinkProof {
    /// Whether this proves `current`, the paired title's file now, to be
    /// the hard link of the file the transcode replaced.
    fn proves(&self, current: &TitleMediaFile) -> bool {
        matches!(self, Self::Shared { file_id, file_path, size_bytes }
            if *file_id == current.id
                && *file_path == current.file_path
                && *size_bytes == current.size_bytes)
    }
}

/// Before a transcode replaces `file` in `title`: whether the paired
/// title's one film file is the same file, through the pair's hard link.
/// `None` when `file` is not a linked film file or the paired title holds
/// no single film file, so there is nothing for a follow to replace.
///
/// Probes: none unless the file is in a linked pair whose other side holds
/// one film file; then one read of each name, as [`names_share_file`].
pub(crate) async fn prove_paired_link(
    app: &AppUseCase,
    title: &Title,
    file: &TitleMediaFile,
) -> Option<PairedLinkProof> {
    let (record, side) = linked_pair_for_file(app, title, file).await.ok()??;
    let pair = load_film_pair(app, &record.series_movie_link_id, &record.movie_title_id)
        .await
        .ok()?;
    let SideFile::One(current) = side_film_file(app, &pair, side.other()).await.ok()? else {
        return None;
    };
    if current.id == file.id {
        return None;
    }
    let depth = crate::location::verify::disk_depth(app.resolve_verification_depth().await);
    Some(
        match names_share_file(&file.file_path, &current.file_path, depth).await {
            Some(true) => PairedLinkProof::Shared {
                file_id: current.id.clone(),
                file_path: current.file_path.clone(),
                size_bytes: current.size_bytes,
            },
            Some(false) => PairedLinkProof::NotShared,
            None => PairedLinkProof::Unknown,
        },
    )
}

/// The kind of encode `file` is, when Scryer placed it as a transcode.
fn transcode_kind(file: &TitleMediaFile) -> Option<crate::MediaFileSourceKind> {
    file.source
        .as_deref()
        .map(|source| source.kind)
        .filter(|kind| {
            matches!(
                kind,
                crate::MediaFileSourceKind::Transcode | crate::MediaFileSourceKind::KeptTranscode
            )
        })
}

/// Why a transcode that replaced its original does not replace `current`,
/// the paired title's file: only a file proven to be the pair's hard link of
/// that original is replaced.
fn unproven_transcode_follow(
    proof: Option<&PairedLinkProof>,
    current: &TitleMediaFile,
) -> Option<AppError> {
    match proof {
        Some(proof) if proof.proves(current) => None,
        Some(PairedLinkProof::Shared { .. } | PairedLinkProof::NotShared) => {
            Some(AppError::validation_refused(
                crate::FilmLinkReason::NotShared,
                "the paired title's file is not the file the transcode replaced",
            ))
        }
        Some(PairedLinkProof::Unknown) | None => Some(AppError::validation_refused(
            crate::FilmLinkReason::SharingUnknown,
            "whether the paired title's file is the file the transcode replaced could not be read",
        )),
    }
}

/// Whether follows into `title` are skipped because its facet is turned off.
async fn facet_frozen(app: &AppUseCase, title: &Title) -> bool {
    app.disabled_facets()
        .await
        .is_ok_and(|disabled| disabled.contains(&title.facet))
}

/// Give the paired title the film file `file_id` just placed in `title`: a
/// hard link when the paired title holds no file, or, when it holds one its
/// own profile would give up for this one, a hard link that replaces it
/// through the upgrade finalization. Whatever stops that leaves the paired
/// title as it was and marks the pair broken. A failure never fails the
/// import or upgrade that called this.
pub(crate) async fn follow_film_file_into_paired_title(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title: &Title,
    file_id: &str,
) {
    let file = match app
        .services
        .library
        .media_files
        .get_media_file_by_id(file_id)
        .await
    {
        Ok(Some(file)) => file,
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(error = %error, title_id = %title.id, file_id = %file_id, "the paired title of the same film kept its file");
            return;
        }
    };
    follow_placed_film_file_into_paired_title(app, actor, import_id, title, &file).await;
}

/// [`follow_film_file_into_paired_title`] for a caller that already holds
/// the placed file's row as it stands after the placement.
pub(crate) async fn follow_placed_film_file_into_paired_title(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title: &Title,
    file: &TitleMediaFile,
) {
    follow_placed_film_file_with_proof(app, actor, import_id, title, file, None).await;
}

/// [`follow_placed_film_file_into_paired_title`] for a transcode that
/// replaced its original, with what was proven about the paired title's
/// file before the original went.
pub(crate) async fn follow_placed_film_file_with_proof(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title: &Title,
    file: &TitleMediaFile,
    proof: Option<&PairedLinkProof>,
) {
    if let Err(error) = follow_inner(app, actor, import_id, title, file, proof).await {
        tracing::warn!(error = %error, title_id = %title.id, file_id = %file.id, "the paired title of the same film kept its file");
    }
}

async fn follow_inner(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title: &Title,
    file: &TitleMediaFile,
    proof: Option<&PairedLinkProof>,
) -> AppResult<()> {
    // An encode kept beside its original replaces nothing on either side.
    let transcode = transcode_kind(file);
    if transcode == Some(crate::MediaFileSourceKind::KeptTranscode) {
        return Ok(());
    }
    let Some((record, side)) = linked_pair_for_file(app, title, file).await? else {
        return Ok(());
    };
    let pair = load_film_pair(app, &record.series_movie_link_id, &record.movie_title_id).await?;
    if !pair.link.metadata_active {
        return Ok(());
    }
    // A title matched to another film since the pair was made no longer
    // names the film the series movie names: the pair stops following, so
    // the other film's file is never carried across.
    if !is_same_film(&pair) {
        mark_film_link_broken(app, &record, crate::FilmLinkReason::NotSameFilm).await;
        return Ok(());
    }
    let other_side = side.other();
    if facet_frozen(app, pair.title(other_side)).await {
        mark_film_link_broken(app, &record, crate::FilmLinkReason::FacetDisabled).await;
        return Ok(());
    }
    let current = side_film_file(app, &pair, other_side).await?;
    let incumbent = match &current {
        SideFile::One(current) if current.id == file.id => return Ok(()),
        SideFile::One(current) => Some(current.as_ref()),
        _ => None,
    };
    let bad_files = crate::post_download_gate::TitleBadFiles::for_title(&pair.title(other_side).id);
    if let Some(code) = bad_files
        .follow_refusal(
            app,
            incumbent,
            &crate::stored_paths::stored_path_to_path_buf(&file.file_path),
        )
        .await
    {
        mark_film_link_broken(app, &record, code).await;
        return Err(AppError::validation_refused(
            code,
            "the paired title's bad files keep the film file from following",
        ));
    }
    // A transcode replaces the paired title's file only when that file was
    // proven to be the pair's hard link of the original it replaced.
    if transcode.is_some()
        && let SideFile::One(current) = &current
        && let Some(refusal) = unproven_transcode_follow(proof, current)
    {
        mark_film_link_broken(app, &record, film_link_failure_code(&refusal)).await;
        return Err(refusal);
    }
    let outcome = match current {
        SideFile::None => {
            if side_admits_file(app, &pair, other_side, file).await? {
                link_into_other_side(app, actor, &pair, file, side)
                    .await
                    .map(Some)
            } else {
                Err(AppError::validation_refused(
                    crate::FilmLinkReason::OtherSideDeclined,
                    "the paired title's profile does not allow the file's quality",
                ))
            }
        }
        SideFile::Many => Err(AppError::validation_refused(
            crate::FilmLinkReason::AmbiguousFiles,
            "the paired title holds more than one file for the film",
        )),
        SideFile::One(current) if current.id == file.id => Ok(None),
        SideFile::One(current) => {
            if side_takes_file(app, &pair, other_side, &current, file).await? {
                let other = app.title_for_naming(pair.title(other_side)).await;
                crate::upgrade::replace_paired_film_file(
                    app, actor, import_id, &other, &current, file,
                )
                .await
                .map(Some)
            } else {
                Err(AppError::validation_refused(
                    crate::FilmLinkReason::OtherSideDeclined,
                    "the paired title's profile keeps its own file",
                ))
            }
        }
    };
    match outcome {
        Ok(Some(_)) => {
            app.services
                .catalog
                .shows
                .set_film_file_link(&linked_record(&pair))
                .await
        }
        Ok(None) => Ok(()),
        Err(error) => {
            mark_film_link_broken(app, &record, film_link_failure_code(&error)).await;
            Err(error)
        }
    }
}

/// Refuses placing `file`, held by `side`, into the other title when that
/// title's bad files refuse it, the same check a follow makes. Nothing is
/// retired, so only the file's content is judged.
async fn refuse_bad_film_file_for_other_side(
    app: &AppUseCase,
    pair: &FilmPair,
    file: &TitleMediaFile,
    side: FilmSide,
) -> AppResult<()> {
    let bad_files =
        crate::post_download_gate::TitleBadFiles::for_title(&pair.title(side.other()).id);
    match bad_files
        .follow_refusal(
            app,
            None,
            &crate::stored_paths::stored_path_to_path_buf(&file.file_path),
        )
        .await
    {
        Some(code) => Err(AppError::validation_refused(
            code,
            "the paired title's bad files keep the film file from being linked into it",
        )),
        None => Ok(()),
    }
}

impl AppUseCase {
    /// Pair a series movie with the movie title of the same film so the two
    /// share one file through a hard link.
    ///
    /// When exactly one side holds the film, a hard link to it is made in the
    /// other title's folder and named by that title's library. When neither
    /// does, the pair is recorded and the first import links into the other
    /// side. When both hold names of one file, the pair is recorded as it is.
    /// When both hold different files, nothing is replaced and the request is
    /// refused with [`crate::FilmLinkReason::BothSidesHaveFiles`]. A link is never
    /// replaced by a copy:
    /// titles on different volumes are refused with [`crate::FilmLinkReason::CrossVolume`].
    pub async fn link_same_film_files(
        &self,
        actor: &User,
        series_movie_link_id: &str,
        movie_title_id: &str,
    ) -> AppResult<FilmFileLink> {
        let pair = load_film_pair(self, series_movie_link_id, movie_title_id).await?;
        for title in [&pair.series, &pair.movie] {
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
            self.ensure_facet_enabled(&title.facet, "Sharing a film file")
                .await?;
        }
        if !pair.link.metadata_active || !is_same_film(&pair) {
            return Err(AppError::validation_refused(
                crate::FilmLinkReason::NotSameFilm,
                format!(
                    "{} is not the film the series movie {} names",
                    pair.movie.name, pair.link.movie.title
                ),
            ));
        }
        let records = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(&[pair.series.id.clone(), pair.movie.id.clone()])
            .await?;
        if let Some(existing) = records.iter().find(|record| {
            record.series_movie_link_id == pair.link.id && record.movie_title_id == pair.movie.id
        }) && existing.state == FilmFileLinkState::Linked
        {
            return Ok(existing.clone());
        }
        if records.iter().any(|record| {
            (record.movie_title_id == pair.movie.id)
                != (record.series_movie_link_id == pair.link.id)
        }) {
            return Err(AppError::validation_refused(
                crate::FilmLinkReason::AlreadyPaired,
                "the movie or the series movie is already paired with another title",
            ));
        }

        let series_file = side_film_file(self, &pair, FilmSide::Series).await?;
        let movie_file = side_film_file(self, &pair, FilmSide::Movie).await?;
        match (series_file, movie_file) {
            (SideFile::Many, _) | (_, SideFile::Many) => {
                return Err(AppError::validation_refused(
                    crate::FilmLinkReason::AmbiguousFiles,
                    "a side holds more than one file for the film",
                ));
            }
            // Both names already hold one file (a pair recorded again after it
            // was stopped or broken): record it without touching either name.
            (SideFile::One(series), SideFile::One(movie)) => {
                let depth =
                    crate::location::verify::disk_depth(self.resolve_verification_depth().await);
                match names_share_file(&series.file_path, &movie.file_path, depth).await {
                    Some(true) => {}
                    Some(false) => {
                        return Err(AppError::validation_refused(
                            crate::FilmLinkReason::BothSidesHaveFiles,
                            "both titles already hold their own file for the film",
                        ));
                    }
                    None => {
                        return Err(AppError::validation_refused(
                            crate::FilmLinkReason::SharingUnknown,
                            "whether the two titles' files are one file could not be read",
                        ));
                    }
                }
            }
            (SideFile::One(file), SideFile::None) => {
                refuse_bad_film_file_for_other_side(self, &pair, &file, FilmSide::Series).await?;
                link_into_other_side(self, actor, &pair, &file, FilmSide::Series).await?;
            }
            (SideFile::None, SideFile::One(file)) => {
                refuse_bad_film_file_for_other_side(self, &pair, &file, FilmSide::Movie).await?;
                link_into_other_side(self, actor, &pair, &file, FilmSide::Movie).await?;
            }
            (SideFile::None, SideFile::None) => {}
        }
        let record = linked_record(&pair);
        self.services
            .catalog
            .shows
            .set_film_file_link(&record)
            .await?;
        record_film_link_change(
            self,
            crate::domain_events::DomainEventActor::from(actor),
            std::slice::from_ref(&record),
            FilmLinkChange::Linked,
        )
        .await;
        Ok(record)
    }
}

/// What a delete of a film's file shared with another title does with the
/// other title's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkedFilmChoice {
    /// Remove this title's name only. The other title keeps its name, and the
    /// bytes stay on disk under it.
    ThisNameOnly,
    /// Remove the other title's name as well: the other title for a title
    /// delete, the other title's film file for a file delete.
    BothNames,
}

/// The other side of a pair a delete with [`LinkedFilmChoice::BothNames`]
/// also removes, with the preview fingerprint the user confirmed for it: a
/// title id for a title delete, a media file id for a file delete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedFilmOther {
    pub id: String,
    pub preview_fingerprint: String,
}

/// The choice a delete with files carries when what it removes shares a film
/// file with another title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedFilmDelete {
    pub choice: LinkedFilmChoice,
    pub others: Vec<LinkedFilmOther>,
}

impl LinkedFilmDelete {
    fn confirmed_fingerprint(&self, id: &str) -> Option<String> {
        self.others
            .iter()
            .find(|other| other.id == id)
            .map(|other| other.preview_fingerprint.trim().to_string())
            .filter(|fingerprint| !fingerprint.is_empty())
    }
}

/// The other titles' film files a both-names title delete also removes, with
/// their current delete previews. The other titles stay.
#[derive(Clone, Debug, Default)]
pub(crate) struct LinkedFilmFollowers {
    pub(crate) items: Vec<LinkedFilmOtherFile>,
    pub(crate) previews: Vec<crate::library::user_delete::DeleteTitlePreviewResult>,
}

/// One other title's film file a both-names title delete removes after the
/// requested titles are gone, with the preview fingerprint confirmed for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkedFilmOtherFile {
    pub(crate) title_id: String,
    pub(crate) library_id: String,
    pub(crate) file_id: String,
    pub(crate) preview_fingerprint: String,
}

/// The other side of each pair the titles being deleted hold whose other
/// title stays: that title and, for a series, the series movie its film file
/// belongs to. Sorted and without repeats.
pub(crate) fn film_sides_outside(
    records: &[FilmFileLink],
    deleting: &HashSet<&str>,
) -> Vec<(String, Option<String>)> {
    let mut sides = std::collections::BTreeSet::new();
    for record in records {
        let series = deleting.contains(record.series_title_id.as_str());
        let movie = deleting.contains(record.movie_title_id.as_str());
        if series && !movie {
            sides.insert((record.movie_title_id.clone(), None));
        } else if movie && !series {
            sides.insert((
                record.series_title_id.clone(),
                Some(record.series_movie_link_id.clone()),
            ));
        }
    }
    sides.into_iter().collect()
}

/// The film files one side of a pair holds: the movie title's main file, or
/// the series title's main file for the series movie. One narrow read.
pub(crate) async fn other_side_film_files(
    app: &AppUseCase,
    title_id: &str,
    series_movie_link_id: Option<&str>,
) -> AppResult<Vec<TitleMediaFile>> {
    let side = match series_movie_link_id {
        Some(_) => FilmSide::Series,
        None => FilmSide::Movie,
    };
    let link_id = series_movie_link_id.unwrap_or_default();
    Ok(app
        .services
        .library
        .media_files
        .list_film_files_for_title(title_id, series_movie_link_id)
        .await?
        .into_iter()
        .filter(|file| is_film_file(side, link_id, file))
        .collect())
}

fn other_title_fact(title_id: &str) -> Vec<crate::RefusalFact> {
    vec![crate::RefusalFact::new(
        reason::OTHER_TITLE_ID_FACT,
        title_id.to_string(),
    )]
}

fn delete_choice_required() -> AppError {
    AppError::validation_refused(
        crate::FilmLinkReason::DeleteChoiceRequired,
        "the film's file is shared with another title; choose whether to remove this name only or both names",
    )
}

/// The refusal for the second removal of a both-names delete. The first
/// removal stays done; the other title and its file are kept.
pub(crate) fn second_delete_failed(other_title_id: &str, error: AppError) -> AppError {
    AppError::validation_refused_with_facts(
        crate::FilmLinkReason::SecondDeleteFailed,
        format!("the other title's name was kept: {error}"),
        other_title_fact(other_title_id),
    )
}

impl AppUseCase {
    /// Before a title delete with files removes anything: the other titles'
    /// film files of the pairs these titles hold that the delete also
    /// removes. The other titles stay. None unless the choice is
    /// [`LinkedFilmChoice::BothNames`]; a pair whose two titles are both being
    /// deleted adds nothing, and neither does another title holding no film
    /// file for the pair.
    ///
    /// Refuses without a choice when any title is paired, and refuses
    /// [`LinkedFilmChoice::BothNames`] unless the actor manages every other
    /// title, the other title holds one film file for the pair, and its
    /// current delete preview was confirmed: a stale fingerprint refuses the
    /// whole request with `TITLE_DELETE_PREVIEW_STALE` before anything is
    /// removed. One read of the pairs, one of the other titles and one of the
    /// actor's grants, the roots once per library, then per pair one narrow
    /// read of the other film file and its preview.
    pub(crate) async fn linked_film_titles_to_delete(
        &self,
        actor: &User,
        title_ids: &[String],
        linked: Option<&LinkedFilmDelete>,
    ) -> AppResult<LinkedFilmFollowers> {
        let records = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(title_ids)
            .await?;
        let deleting = title_ids.iter().map(String::as_str).collect::<HashSet<_>>();
        let sides = film_sides_outside(&records, &deleting);
        if sides.is_empty() {
            return Ok(LinkedFilmFollowers::default());
        }
        let linked = linked.ok_or_else(delete_choice_required)?;
        if linked.choice == LinkedFilmChoice::ThisNameOnly {
            return Ok(LinkedFilmFollowers::default());
        }
        let mut other_ids = sides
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
        let mut allowed_libraries = HashSet::new();
        for title in titles.values() {
            if !allowed_libraries.insert(title.library_id.clone()) {
                continue;
            }
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await
            .map_err(|_| {
                AppError::validation_refused_with_facts(
                    crate::FilmLinkReason::DeleteOtherPermissionDenied,
                    "removing both names needs permission to manage the other title",
                    other_title_fact(&title.id),
                )
            })?;
        }
        // The grants read once answer every file preview below.
        let mut checked_actor = actor.clone();
        if !checked_actor.authorization.loaded
            && let Ok(authorization) = self.load_user_authorization(actor).await
        {
            checked_actor.authorization = authorization;
        }
        let mut roots = HashMap::new();
        let mut items = Vec::with_capacity(sides.len());
        let mut previews = Vec::with_capacity(sides.len());
        for (id, series_movie_link_id) in sides {
            // A title already gone has no name left to remove.
            let Some(title) = titles.get(&id) else {
                continue;
            };
            let files =
                other_side_film_files(self, &title.id, series_movie_link_id.as_deref()).await?;
            let file = match files.as_slice() {
                // The other title holds no file for the film: nothing of it
                // goes.
                [] => continue,
                [file] => file,
                _ => {
                    return Err(AppError::validation_refused_with_facts(
                        crate::FilmLinkReason::AmbiguousFiles,
                        "the other title holds more than one file for the film",
                        other_title_fact(&id),
                    ));
                }
            };
            let fingerprint = linked
                .confirmed_fingerprint(&file.id)
                .or_else(|| linked.confirmed_fingerprint(&id))
                .ok_or_else(|| {
                    AppError::validation_refused_with_facts(
                        crate::title_delete::TitleDeleteReason::ConfirmationRequired,
                        "the other title's film file preview must be confirmed before removing both names",
                        other_title_fact(&id),
                    )
                })?;
            let current = self
                .preview_delete_other_film_file(&checked_actor, &file.id, title, &mut roots)
                .await
                .ok();
            if current.as_ref().map(|preview| preview.fingerprint.as_str())
                != Some(fingerprint.as_str())
            {
                return Err(AppError::validation_refused_with_facts(
                    crate::title_delete::TitleDeleteReason::PreviewStale,
                    "the other title's film file preview changed; preview the delete again",
                    other_title_fact(&id),
                ));
            }
            previews.push(crate::library::user_delete::DeleteTitlePreviewResult {
                title_id: id.clone(),
                preview: current,
                error: None,
            });
            items.push(LinkedFilmOtherFile {
                title_id: id,
                library_id: title.library_id.clone(),
                file_id: file.id.clone(),
                preview_fingerprint: fingerprint,
            });
        }
        Ok(LinkedFilmFollowers { items, previews })
    }

    /// The ids among `files` of the film files another title also names: those
    /// a delete needs a [`LinkedFilmChoice`] for. The pairs of every file's
    /// title are read together; only a file that is in one is looked at
    /// further.
    pub(crate) async fn shared_film_file_ids<'a>(
        &self,
        actor: &User,
        files: impl Iterator<Item = &'a TitleMediaFile>,
    ) -> AppResult<std::collections::HashSet<String>> {
        let mut shared = std::collections::HashSet::new();
        let candidates = files
            .filter(|file| file.role.is_primary() && file.profile_slot.is_main())
            .collect::<Vec<_>>();
        let title_ids = candidates
            .iter()
            .map(|file| file.title_id.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if title_ids.is_empty() {
            return Ok(shared);
        }
        let mut series_links = std::collections::HashSet::new();
        let mut movie_titles = std::collections::HashSet::new();
        for record in self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(&title_ids)
            .await?
        {
            series_links.insert((record.series_title_id, record.series_movie_link_id));
            movie_titles.insert(record.movie_title_id);
        }
        for file in candidates {
            let paired = if file.series_movie_link_ids.is_empty() {
                movie_titles.contains(&file.title_id)
            } else {
                file.series_movie_link_ids
                    .iter()
                    .any(|link_id| series_links.contains(&(file.title_id.clone(), link_id.clone())))
            };
            if !paired {
                continue;
            }
            match self
                .linked_film_file_to_delete(actor, file, None, None)
                .await
            {
                Ok(_) => {}
                Err(error)
                    if error
                        .validation_reason()
                        .and_then(crate::FilmLinkReason::parse)
                        == Some(crate::FilmLinkReason::DeleteChoiceRequired) =>
                {
                    shared.insert(file.id.clone());
                }
                Err(error) => return Err(error),
            }
        }
        Ok(shared)
    }

    /// Before a file delete from disk removes anything: the other side's film
    /// file a [`LinkedFilmChoice::BothNames`] delete also removes, with the
    /// confirmation for it and the pair. None when the file is not a film
    /// file of a pair, when the other side holds no file, or for
    /// [`LinkedFilmChoice::ThisNameOnly`].
    pub(crate) async fn linked_film_file_to_delete(
        &self,
        actor: &User,
        media_file: &TitleMediaFile,
        linked: Option<&LinkedFilmDelete>,
        typed_confirmation: Option<String>,
    ) -> AppResult<
        Option<(
            TitleMediaFile,
            crate::DeleteExecutionConfirmation,
            FilmFileLink,
        )>,
    > {
        // Only a film file can hold a pair: a series movie's file or a file
        // with no episode. An episode file costs no read here.
        if !media_file.role.is_primary()
            || (media_file.series_movie_link_ids.is_empty() && media_file.episode_id.is_some())
        {
            return Ok(None);
        }
        let records = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(std::slice::from_ref(&media_file.title_id))
            .await?;
        let Some((record, side)) = records.into_iter().find_map(|record| {
            if record.series_title_id == media_file.title_id
                && is_film_file(FilmSide::Series, &record.series_movie_link_id, media_file)
            {
                Some((record, FilmSide::Series))
            } else if record.movie_title_id == media_file.title_id
                && is_film_file(FilmSide::Movie, &record.series_movie_link_id, media_file)
            {
                Some((record, FilmSide::Movie))
            } else {
                None
            }
        }) else {
            return Ok(None);
        };
        let pair =
            load_film_pair(self, &record.series_movie_link_id, &record.movie_title_id).await?;
        let other = match side_film_file(self, &pair, side.other()).await? {
            SideFile::None => return Ok(None),
            SideFile::One(other) => Some(*other),
            SideFile::Many => None,
        };
        let linked = linked.ok_or_else(delete_choice_required)?;
        if linked.choice == LinkedFilmChoice::ThisNameOnly {
            return Ok(None);
        }
        let other_title = pair.title(side.other());
        let Some(other) = other else {
            return Err(AppError::validation_refused_with_facts(
                crate::FilmLinkReason::AmbiguousFiles,
                "the other title holds more than one file for the film",
                other_title_fact(&other_title.id),
            ));
        };
        self.require_library_permission(
            actor,
            &other_title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await
        .map_err(|_| {
            AppError::validation_refused_with_facts(
                crate::FilmLinkReason::DeleteOtherPermissionDenied,
                "removing both names needs permission to manage the other title",
                other_title_fact(&other_title.id),
            )
        })?;
        let preview_fingerprint = linked.confirmed_fingerprint(&other.id).ok_or_else(|| {
            AppError::validation_refused_with_facts(
                crate::title_delete::TitleDeleteReason::ConfirmationRequired,
                "the other file's delete preview must be confirmed before removing both names",
                other_title_fact(&other_title.id),
            )
        })?;
        // Checked before anything is removed: a stale preview of the other
        // file refuses the whole delete.
        let current = self
            .preview_delete_media_file_unpaired(actor, &other.id)
            .await
            .ok()
            .map(|preview| preview.fingerprint);
        if current.as_deref() != Some(preview_fingerprint.as_str()) {
            return Err(AppError::validation_refused_with_facts(
                crate::delete_refusal::DeleteRefusal::PreviewStale,
                "the other file's delete preview changed; preview the delete again",
                other_title_fact(&other_title.id),
            ));
        }
        Ok(Some((
            other,
            crate::DeleteExecutionConfirmation {
                preview_fingerprint,
                typed_confirmation,
            },
            record,
        )))
    }

    /// Forget the pairs a removed film file or deleted title held. Each title
    /// keeps whatever file it still has. One read, and a write only when a
    /// pair is found.
    pub(crate) async fn clear_film_links_for_removed(
        &self,
        title_ids: &[String],
        removed_file: Option<&TitleMediaFile>,
    ) {
        if title_ids.is_empty() {
            return;
        }
        let records = match self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(title_ids)
            .await
        {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the film links of removed titles or files");
                return;
            }
        };
        let doomed_records = records
            .into_iter()
            .filter(|record| match removed_file {
                None => true,
                Some(file) => {
                    (record.series_title_id == file.title_id
                        && is_film_file(FilmSide::Series, &record.series_movie_link_id, file))
                        || (record.movie_title_id == file.title_id
                            && is_film_file(FilmSide::Movie, &record.series_movie_link_id, file))
                }
            })
            .collect::<Vec<_>>();
        if doomed_records.is_empty() {
            return;
        }
        let doomed = doomed_records
            .iter()
            .map(|record| record.series_movie_link_id.clone())
            .collect::<Vec<_>>();
        if let Err(error) = self
            .services
            .catalog
            .shows
            .clear_film_file_links(&doomed, &[])
            .await
        {
            tracing::warn!(error = %error, "could not clear the film links of removed titles or files");
            return;
        }
        record_film_link_change(
            self,
            crate::domain_events::DomainEventActor::system(),
            &doomed_records,
            FilmLinkChange::Cleared,
        )
        .await;
    }
}

/// What a delete preview says about a film file shared with other titles:
/// who the other titles are, and exactly what each choice removes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedFilmPreview {
    pub others: Vec<LinkedFilmOtherPreview>,
    pub this_name_only: LinkedFilmRemoval,
    pub both_names: LinkedFilmRemoval,
}

/// One other title of a pair, as a delete preview shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedFilmOtherPreview {
    /// Absent when the actor cannot manage the other title.
    pub title_id: Option<String>,
    /// Absent when the actor cannot manage the other title.
    pub title_name: Option<String>,
    /// Whether the actor can remove the other title's name. When false only
    /// [`LinkedFilmChoice::ThisNameOnly`] is offered.
    pub visible: bool,
    /// The other title's film file, for a file delete. Absent when the actor
    /// cannot manage the other title.
    pub file_id: Option<String>,
    /// Whether the two names hold one file right now. Absent when the actor
    /// cannot manage the other title, or when it could not be read.
    pub bytes_shared: Option<bool>,
    /// The preview fingerprint to confirm for the other side: the other
    /// title's delete preview for a title delete, the other file's for a file
    /// delete. Absent when the other side cannot be removed, or when the
    /// preview was asked for without the other side's preview.
    pub preview_fingerprint: Option<String>,
}

/// The titles and paths a choice removes. A file delete keeps its titles, so
/// its `title_ids` are empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedFilmRemoval {
    pub title_ids: Vec<String>,
    pub paths: Vec<String>,
}

impl AppUseCase {
    /// The paired-film part of a title delete preview, or None when the title
    /// shares no film file. One read of the pairs, then per pair the pair's
    /// rows, both film files and two fingerprints for a title the actor
    /// manages. The other title's own delete preview, which the both-names
    /// choice needs, is built only when `other_previews` asks for it.
    /// Nothing is written.
    pub(crate) async fn linked_film_title_preview(
        &self,
        actor: &User,
        title_id: &str,
        this: &crate::DeletePreview,
        other_previews: bool,
    ) -> AppResult<Option<LinkedFilmPreview>> {
        let records = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(&[title_id.to_string()])
            .await?;
        if records.is_empty() {
            return Ok(None);
        }
        let mut preview = LinkedFilmPreview {
            others: Vec::with_capacity(records.len()),
            this_name_only: LinkedFilmRemoval {
                title_ids: vec![title_id.to_string()],
                paths: this.sample_paths.clone(),
            },
            both_names: LinkedFilmRemoval {
                title_ids: vec![title_id.to_string()],
                paths: this.sample_paths.clone(),
            },
        };
        let mut seen = HashSet::new();
        let depth = crate::location::verify::disk_depth(self.resolve_verification_depth().await);
        for record in records {
            let side = if record.series_title_id == title_id {
                FilmSide::Series
            } else {
                FilmSide::Movie
            };
            let pair =
                load_film_pair(self, &record.series_movie_link_id, &record.movie_title_id).await?;
            let other = pair.title(side.other());
            if !seen.insert(other.id.clone()) {
                continue;
            }
            let visible = self
                .has_library_permission(
                    actor,
                    &other.library_id,
                    scryer_domain::LibraryPermission::ManageTitles,
                )
                .await?;
            if !visible {
                preview.others.push(LinkedFilmOtherPreview::hidden());
                continue;
            }
            let this_file = side_film_file(self, &pair, side).await?;
            let other_file = match side_film_file(self, &pair, side.other()).await? {
                SideFile::One(file) => Some(file),
                SideFile::None | SideFile::Many => None,
            };
            let bytes_shared = match (&this_file, &other_file) {
                (SideFile::One(this), Some(other)) => {
                    names_share_file(&this.file_path, &other.file_path, depth).await
                }
                _ => Some(false),
            };
            // Removing both names removes the other title's film file; the
            // other title stays.
            let other_preview = match (&other_file, other_previews) {
                (Some(file), true) => self
                    .preview_delete_media_file_unpaired(actor, &file.id)
                    .await
                    .ok(),
                _ => None,
            };
            if let Some(other_preview) = &other_preview {
                preview
                    .both_names
                    .paths
                    .extend(other_preview.sample_paths.iter().cloned());
            }
            preview.others.push(LinkedFilmOtherPreview {
                title_id: Some(other.id.clone()),
                title_name: Some(other.name.clone()),
                visible,
                file_id: other_file.as_ref().map(|file| file.id.clone()),
                bytes_shared,
                preview_fingerprint: other_preview.map(|other| other.fingerprint),
            });
        }
        Ok(Some(preview))
    }

    /// The paired-film part of a file delete preview, or None when the file
    /// is not a film file of a pair or the other title holds no film file.
    /// The other file's own delete preview is built only when
    /// `other_previews` asks for it. Nothing is written.
    pub(crate) async fn linked_film_file_preview(
        &self,
        actor: &User,
        file_id: &str,
        other_previews: bool,
    ) -> AppResult<Option<LinkedFilmPreview>> {
        let Some(media_file) = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
        else {
            return Ok(None);
        };
        if !media_file.role.is_primary()
            || (media_file.series_movie_link_ids.is_empty() && media_file.episode_id.is_some())
        {
            return Ok(None);
        }
        let records = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(std::slice::from_ref(&media_file.title_id))
            .await?;
        let Some((record, side)) = records.into_iter().find_map(|record| {
            if record.series_title_id == media_file.title_id
                && is_film_file(FilmSide::Series, &record.series_movie_link_id, &media_file)
            {
                Some((record, FilmSide::Series))
            } else if record.movie_title_id == media_file.title_id
                && is_film_file(FilmSide::Movie, &record.series_movie_link_id, &media_file)
            {
                Some((record, FilmSide::Movie))
            } else {
                None
            }
        }) else {
            return Ok(None);
        };
        let pair =
            load_film_pair(self, &record.series_movie_link_id, &record.movie_title_id).await?;
        let other_file = match side_film_file(self, &pair, side.other()).await? {
            SideFile::None => return Ok(None),
            SideFile::One(file) => Some(file),
            SideFile::Many => None,
        };
        let other = pair.title(side.other());
        let visible = self
            .has_library_permission(
                actor,
                &other.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        let this_paths = vec![media_file.file_path.clone()];
        let mut both_paths = this_paths.clone();
        let other_preview = if visible {
            let bytes_shared = match &other_file {
                Some(file) => {
                    let depth = crate::location::verify::disk_depth(
                        self.resolve_verification_depth().await,
                    );
                    names_share_file(&media_file.file_path, &file.file_path, depth).await
                }
                None => Some(false),
            };
            let other_preview = match (&other_file, other_previews) {
                (Some(file), true) => self
                    .preview_delete_media_file_unpaired(actor, &file.id)
                    .await
                    .ok(),
                _ => None,
            };
            if other_preview.is_some()
                && let Some(file) = &other_file
            {
                both_paths.push(file.file_path.clone());
            }
            LinkedFilmOtherPreview {
                title_id: Some(other.id.clone()),
                title_name: Some(other.name.clone()),
                visible,
                file_id: other_file.as_ref().map(|file| file.id.clone()),
                bytes_shared,
                preview_fingerprint: other_preview.map(|preview| preview.fingerprint),
            }
        } else {
            LinkedFilmOtherPreview::hidden()
        };
        Ok(Some(LinkedFilmPreview {
            others: vec![other_preview],
            this_name_only: LinkedFilmRemoval {
                title_ids: Vec::new(),
                paths: this_paths,
            },
            both_names: LinkedFilmRemoval {
                title_ids: Vec::new(),
                paths: both_paths,
            },
        }))
    }
}

impl LinkedFilmOtherPreview {
    /// A title the actor cannot manage: nothing about it is shown, and only
    /// [`LinkedFilmChoice::ThisNameOnly`] is offered.
    fn hidden() -> Self {
        Self {
            title_id: None,
            title_name: None,
            visible: false,
            file_id: None,
            bytes_shared: None,
            preview_fingerprint: None,
        }
    }
}

impl AppUseCase {
    /// The titles among `title_ids` that share a film file with a title not
    /// in `title_ids`, and the other side of each such pair (see
    /// [`film_sides_outside`]). One read.
    pub(crate) async fn linked_film_sides_outside(
        &self,
        title_ids: &[String],
    ) -> AppResult<(Vec<String>, Vec<(String, Option<String>)>)> {
        if title_ids.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let records = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(title_ids)
            .await?;
        let requested = title_ids.iter().map(String::as_str).collect::<HashSet<_>>();
        let mut linked = std::collections::BTreeSet::new();
        for record in &records {
            let series = requested.contains(record.series_title_id.as_str());
            let movie = requested.contains(record.movie_title_id.as_str());
            if series && !movie {
                linked.insert(record.series_title_id.clone());
            } else if movie && !series {
                linked.insert(record.movie_title_id.clone());
            }
        }
        let others = film_sides_outside(&records, &requested);
        Ok((linked.into_iter().collect(), others))
    }
}

impl AppUseCase {
    /// Mark the linked pairs of titles a move copied to another volume as
    /// broken with `FILM_LINK_MOVED_ACROSS_VOLUMES`. One read, and a write
    /// only for a pair still recorded as linked. No file is read.
    pub(crate) async fn break_film_links_moved_across_volumes(&self, title_ids: &[String]) {
        let mut title_ids = title_ids.to_vec();
        title_ids.sort();
        title_ids.dedup();
        let records = match self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(&title_ids)
            .await
        {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the film links of moved titles");
                return;
            }
        };
        for record in records {
            if record.state != crate::FilmFileLinkState::Linked {
                continue;
            }
            mark_film_link_broken(self, &record, crate::FilmLinkReason::MovedAcrossVolumes).await;
        }
    }
}

/// A series movie a movie title about to be added could share its film file
/// with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilmLinkAddCandidate {
    pub series_movie_link_id: String,
    pub series_title_id: String,
    pub series_title_name: String,
    /// The show's facet.
    pub series_facet: MediaFacet,
    /// Whether the series and the movie's destination root sit on one
    /// volume, where a hard link can be made. Unknown reads as false.
    pub shares_volume: bool,
}

impl AppUseCase {
    /// The series movies, in libraries the actor manages, that name the film
    /// with `tmdb_id` and are not paired yet: what a movie add can offer to
    /// share a file with. Two reads, then one volume check per candidate
    /// (two or three stats).
    ///
    /// `destination_root` must be a root of `library_id`, a movie library the
    /// actor manages; otherwise no volume is checked and nothing is offered.
    pub async fn film_link_add_candidates(
        &self,
        actor: &User,
        tmdb_id: &str,
        library_id: &str,
        destination_root: &str,
    ) -> AppResult<Vec<FilmLinkAddCandidate>> {
        let tmdb_id = tmdb_id.trim();
        if tmdb_id.is_empty() || destination_root.trim().is_empty() {
            return Ok(Vec::new());
        }
        self.require_library_permission(
            actor,
            library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let roots = self
            .root_folders_for_library(library_id, &MediaFacet::Movie)
            .await?;
        if !roots.iter().any(|root| root.path == destination_root) {
            return Ok(Vec::new());
        }
        // A facet turned off for the instance is offered nowhere.
        let disabled = self.disabled_facets().await?;
        if disabled.contains(&MediaFacet::Movie) {
            return Ok(Vec::new());
        }
        let matches = self
            .services
            .catalog
            .shows
            .list_series_movie_links_by_movie_tmdb_ids(&[tmdb_id.to_string()])
            .await?;
        if matches.is_empty() {
            return Ok(Vec::new());
        }
        let mut series_ids = matches
            .iter()
            .map(|candidate| candidate.series_title_id.clone())
            .collect::<Vec<_>>();
        series_ids.sort();
        series_ids.dedup();
        let paired = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(&series_ids)
            .await?
            .into_iter()
            .map(|record| record.series_movie_link_id)
            .collect::<HashSet<_>>();
        let series = self
            .services
            .catalog
            .titles
            .get_by_ids(&series_ids)
            .await?
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect::<HashMap<_, _>>();
        let disk = Disk::process();
        let destination = stored_path_to_path_buf(destination_root);
        let mut managed = HashMap::new();
        let mut candidates = Vec::new();
        for candidate in matches {
            if paired.contains(&candidate.series_movie_link_id) {
                continue;
            }
            let Some(title) = series.get(&candidate.series_title_id) else {
                continue;
            };
            if disabled.contains(&title.facet) {
                continue;
            }
            let allowed = match managed.get(&title.library_id) {
                Some(allowed) => *allowed,
                None => {
                    let allowed = self
                        .has_library_permission(
                            actor,
                            &title.library_id,
                            scryer_domain::LibraryPermission::ManageTitles,
                        )
                        .await?;
                    managed.insert(title.library_id.clone(), allowed);
                    allowed
                }
            };
            if !allowed {
                continue;
            }
            let shares_volume = match title.folder_path.as_deref() {
                Some(folder) => {
                    disk.shares_volume(&stored_path_to_path_buf(folder), &destination)
                        .await
                }
                None => false,
            };
            candidates.push(FilmLinkAddCandidate {
                series_movie_link_id: candidate.series_movie_link_id,
                series_title_id: title.id.clone(),
                series_title_name: title.name.clone(),
                series_facet: title.facet.clone(),
                shares_volume,
            });
        }
        Ok(candidates)
    }
}

/// A change to a pair the two titles' history records.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FilmLinkChange {
    Linked,
    Broken(crate::reason_codes::CarriedReason),
    Cleared,
}

/// Record `change` on both titles of `record`: one batched append, after one
/// read of the two titles. A title already gone gets no event.
pub(crate) async fn record_film_link_change(
    app: &AppUseCase,
    actor: crate::domain_events::DomainEventActor,
    records: &[FilmFileLink],
    change: FilmLinkChange,
) {
    if records.is_empty() {
        return;
    }
    let mut ids = records
        .iter()
        .flat_map(|record| {
            [
                record.series_title_id.clone(),
                record.movie_title_id.clone(),
            ]
        })
        .collect::<Vec<_>>();
    ids.sort();
    ids.dedup();
    let titles = match app.services.catalog.titles.get_by_ids(&ids).await {
        Ok(titles) => titles
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect::<HashMap<_, _>>(),
        Err(error) => {
            tracing::warn!(error = %error, "could not read the titles of a changed film link");
            return;
        }
    };
    let mut events = Vec::new();
    for record in records {
        for (this_id, other_id) in [
            (&record.series_title_id, &record.movie_title_id),
            (&record.movie_title_id, &record.series_title_id),
        ] {
            let Some(this) = titles.get(this_id) else {
                continue;
            };
            let data = scryer_domain::FilmFileLinkEventData {
                title: crate::domain_events::title_context_snapshot(this),
                series_movie_link_id: record.series_movie_link_id.clone(),
                other_title_id: other_id.clone(),
                other_title_name: titles
                    .get(other_id)
                    .map(|other| other.name.clone())
                    .unwrap_or_default(),
                reason: match change {
                    FilmLinkChange::Broken(code) => Some(code.code().to_string()),
                    _ => None,
                },
            };
            let payload = match change {
                FilmLinkChange::Linked => DomainEventPayload::FilmFileLinked(data),
                FilmLinkChange::Broken(_) => DomainEventPayload::FilmFileLinkBroken(data),
                FilmLinkChange::Cleared => DomainEventPayload::FilmFileLinkCleared(data),
            };
            events.push(crate::domain_events::new_title_domain_event(
                actor.clone(),
                this,
                payload,
            ));
        }
    }
    if let Err(error) = app.append_domain_events(events).await {
        tracing::warn!(error = %error, "could not record a film link change in history");
    }
}

impl AppUseCase {
    /// Stop pairing a series movie with its movie title. Both names and the
    /// bytes stay as they are; later imports no longer follow into the other
    /// title.
    pub async fn unlink_same_film_files(
        &self,
        actor: &User,
        series_movie_link_id: &str,
    ) -> AppResult<()> {
        let link = self
            .services
            .catalog
            .shows
            .get_series_movie_link_by_id(series_movie_link_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::SeriesMovieLinkNotFound,
                    format!("series movie {series_movie_link_id}"),
                )
            })?;
        let Some(record) = self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(std::slice::from_ref(&link.series_title_id))
            .await?
            .into_iter()
            .find(|record| record.series_movie_link_id == link.id)
        else {
            return Ok(());
        };
        let titles = self
            .services
            .catalog
            .titles
            .get_by_ids(&[
                record.series_title_id.clone(),
                record.movie_title_id.clone(),
            ])
            .await?;
        for title in &titles {
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        }
        self.services
            .catalog
            .shows
            .clear_film_file_links(std::slice::from_ref(&record.series_movie_link_id), &[])
            .await?;
        record_film_link_change(
            self,
            crate::domain_events::DomainEventActor::from(actor),
            std::slice::from_ref(&record),
            FilmLinkChange::Cleared,
        )
        .await;
        Ok(())
    }
}

impl AppUseCase {
    /// The recorded pairs of `title_ids`, with no permission check: callers
    /// pass titles the actor already reads. One read.
    pub async fn film_file_links_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<FilmFileLink>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }
        self.services
            .catalog
            .shows
            .list_film_file_links_for_titles(title_ids)
            .await
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;

    #[test]
    fn only_the_main_quality_profiles_primary_is_the_film_file() {
        let movie_side = TitleMediaFile::default();
        let series_side = TitleMediaFile {
            series_movie_link_ids: vec!["link-1".to_string()],
            ..Default::default()
        };
        assert!(is_film_file(FilmSide::Movie, "link-1", &movie_side));
        assert!(is_film_file(FilmSide::Series, "link-1", &series_side));

        let added = scryer_domain::ProfileSlot::new_added();
        for (side, file) in [
            (FilmSide::Movie, movie_side),
            (FilmSide::Series, series_side),
        ] {
            let added_file = TitleMediaFile {
                profile_slot: added.clone(),
                ..file
            };
            assert!(
                !is_film_file(side, "link-1", &added_file),
                "an added quality profile's file never pairs across titles"
            );
        }
    }
}
