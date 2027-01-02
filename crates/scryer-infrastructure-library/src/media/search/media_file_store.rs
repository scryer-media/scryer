use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, ClaimedMediaFile, CollectionEpisodeProgressSummary,
    CollectionMediaSizeSummary, CutoffUnmetQualitySummary, EpisodeFileReassignOutcome,
    EpisodeFileReassignRequest, EpisodeFileReassignment, EpisodeLinkReplacement,
    EpisodeMediaAvailability, EpisodeMediaAvailabilityState, EpisodeMediaSizeSummary,
    EpisodeScopedMediaFile, FileEpisodeLinkRecord, InsertMediaFileInput, MediaFileAnalysis,
    MediaFileAssociations, MediaFileCatalogDisposition, MediaFileHashCandidate,
    MediaFileProfileMove, MediaFileProfileMoveOutcome, MediaFileProfileMoveRequest,
    MediaFileProfileRestore, MediaFileRepository, MediaFileRole, MissingEpisodeCandidate,
    MissingScopeCandidates, MissingSeriesMovieLinkCandidate, MissingTitleCandidate,
    TitleEpisodeProgressSummary, TitleMediaFile, TitleMediaSizeSummary, TitleMovieMediaSummary,
    TitleQualitySummary, derive_primary_quality_label,
};
use scryer_domain::{EpisodeType, Id, ProfileSlot};
use serde::Deserialize;
use serde::de::DeserializeOwned;
// `JsonValue` is read only when a stored analysis fails the typed read: each
// field then falls back to its default on its own, as released versions did.
use serde_json::Value as JsonValue;
use std::borrow::Cow;
use std::collections::HashMap;

use crate::media::episode_air::episode_aired_by_sql;
use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{
    SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore, repo_err,
};
use crate::storage::sql::json::canonical_json_text;

const RECYCLE_BIN_PATH_SEGMENT: &str = "/.scryer-recycle/";
// Same-path upgrades stage the verified replacement beside the final file
// under `UPGRADE_REPLACEMENT_PREFIX` (or, from older releases, the legacy
// prefix) and only rename it onto the final path once the old file is safely
// aside. The staged row exists in `media_files` for the whole copy, so every
// live query has to treat it the same way it treats a recycled file: not part
// of the library yet.
use scryer_application::{
    LEGACY_UPGRADE_REPLACEMENT_PREFIX, MediaFileScanStatus, UPGRADE_REPLACEMENT_PREFIX,
};

#[derive(Clone)]
pub struct MediaFileStore {
    datastore: StoreDatastore,
}

#[derive(Clone, Copy)]
enum SqlDialect {
    Sqlite,
    Postgres,
}

impl MediaFileStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

/// One stored hash column as an upsert leaves it: kept while the row's size
/// and signature are unchanged, cleared when either changes, since a hash
/// describes the file the row described before.
macro_rules! hash_column_kept_while_unchanged {
    ($column:literal) => {
        concat!(
            "\n        ",
            $column,
            " = CASE WHEN media_files.size_bytes = excluded.size_bytes",
            " AND COALESCE(media_files.source_signature_scheme, '') = COALESCE(excluded.source_signature_scheme, '')",
            " AND COALESCE(media_files.source_signature_value, '') = COALESCE(excluded.source_signature_value, '')",
            " THEN media_files.",
            $column,
            " ELSE NULL END"
        )
    };
}

macro_rules! insert_media_file_values {
    () => {
        "INSERT INTO media_files
     (id, title_id, file_path, size_bytes, announced_size_bytes, role, profile_slot, quality_id, scan_status, created_at,
      source_signature_scheme, source_signature_value,
      scene_name, release_group, source_type, resolution,
      video_codec_parsed, audio_codec_parsed, audio_channels_parsed,
      acquisition_score, scoring_log,
      indexer_source, grabbed_release_title, grabbed_at,
      edition, original_file_path, release_hash, release_listing_json, arr_file_evidence)
     VALUES ({}, {}, {}, {}, {}, {}, {}, {}, 'imported', {},
             {}, {},
             {}, {}, {}, {},
             {}, {}, {},
             {}, {},
             {}, {}, {},
             {}, {}, {}, {}, {})"
    };
}

const INSERT_MEDIA_FILE_IF_MISSING_SQL: &str = concat!(
    insert_media_file_values!(),
    " ON CONFLICT(file_path) DO NOTHING RETURNING id",
);

const INSERT_MEDIA_FILE_SQL: &str = concat!(
    insert_media_file_values!(),
    " ON CONFLICT(file_path) DO UPDATE SET
        title_id = excluded.title_id,
        size_bytes = excluded.size_bytes,
        announced_size_bytes = excluded.announced_size_bytes,
        role = excluded.role,
        quality_id = excluded.quality_id,
        scan_status = excluded.scan_status,
        source_signature_scheme = excluded.source_signature_scheme,
        source_signature_value = excluded.source_signature_value,
        scene_name = excluded.scene_name,
        release_group = excluded.release_group,
        source_type = excluded.source_type,
        resolution = excluded.resolution,
        video_codec_parsed = excluded.video_codec_parsed,
        audio_codec_parsed = excluded.audio_codec_parsed,
        audio_channels_parsed = excluded.audio_channels_parsed,
        acquisition_score = excluded.acquisition_score,
        scoring_log = excluded.scoring_log,
        indexer_source = excluded.indexer_source,
        grabbed_release_title = excluded.grabbed_release_title,
        grabbed_at = excluded.grabbed_at,
        edition = excluded.edition,
        original_file_path = COALESCE(excluded.original_file_path, media_files.original_file_path),
        release_hash = excluded.release_hash,
        release_listing_json = excluded.release_listing_json,
        arr_file_evidence = excluded.arr_file_evidence,",
    hash_column_kept_while_unchanged!("full_blake3"),
    ",",
    hash_column_kept_while_unchanged!("move_crc"),
    ",",
    hash_column_kept_while_unchanged!("move_crc_algorithm"),
    ",",
    hash_column_kept_while_unchanged!("hash_computed_at"),
    ",",
    hash_column_kept_while_unchanged!("full_hash_mark"),
);

/// Clear one row's stored hash unless the size and signature it is about to
/// be given equal the ones it holds. A signature that appears where there was
/// none is a change.
const CLEAR_HASH_UNLESS_UNCHANGED_SQL: &str = "UPDATE media_files SET
        full_blake3 = NULL, move_crc = NULL, move_crc_algorithm = NULL,
        hash_computed_at = NULL, full_hash_mark = NULL
     WHERE id = {} AND full_blake3 IS NOT NULL
       AND NOT (size_bytes = {}
            AND COALESCE(source_signature_scheme, '') = COALESCE({}, '')
            AND COALESCE(source_signature_value, '') = COALESCE({}, ''))";

async fn clear_hash_unless_unchanged_tx(
    tx: &mut SqlTx<'_>,
    file_id: &str,
    size_bytes: i64,
    source_signature_scheme: Option<String>,
    source_signature_value: Option<String>,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        CLEAR_HASH_UNLESS_UNCHANGED_SQL,
        &[
            SqlArg::Text(file_id.to_string()),
            SqlArg::I64(size_bytes),
            SqlArg::OptText(source_signature_scheme),
            SqlArg::OptText(source_signature_value),
        ],
    )
    .await?;
    Ok(())
}

const WRITE_CONTENT_HASHES_SQL: &str = "UPDATE media_files SET
        full_blake3 = {},
        move_crc = {},
        move_crc_algorithm = {},
        hash_computed_at = {},
        full_hash_mark = {}
     WHERE id = {}";

fn content_hash_args(
    file_id: &str,
    hashes: &scryer_application::location::model::PersistedContentHashes,
) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(hashes.full_blake3.clone()),
        // Stored as text: a u64 does not fit either engine's signed 64-bit
        // integer column without wrapping.
        SqlArg::OptText(hashes.move_crc.map(|crc| crc.to_string())),
        SqlArg::OptText(
            hashes
                .crc_algorithm
                .map(|algorithm| algorithm.as_str().to_string()),
        ),
        SqlArg::OptTimestamp(hashes.hash_computed_at),
        SqlArg::OptText(hashes.mark.clone()),
        SqlArg::Text(file_id.to_string()),
    ]
}

fn media_file_insert_args(
    datastore: &StoreDatastore,
    input: &InsertMediaFileInput,
    id: &str,
) -> AppResult<Vec<SqlArg>> {
    Ok(vec![
        SqlArg::Text(id.to_string()),
        SqlArg::Text(input.title_id.clone()),
        SqlArg::Text(input.file_path.clone()),
        SqlArg::I64(input.size_bytes),
        SqlArg::OptI64(input.announced_size_bytes),
        SqlArg::Text(input.role.as_str().to_string()),
        SqlArg::Text(input.profile_slot.as_str().to_string()),
        SqlArg::OptText(input.quality_label.clone()),
        SqlArg::Timestamp(Utc::now()),
        SqlArg::OptText(input.source_signature_scheme.clone()),
        SqlArg::OptText(input.source_signature_value.clone()),
        SqlArg::OptText(input.scene_name.clone()),
        SqlArg::OptText(input.release_group.clone()),
        SqlArg::OptText(input.source_type.clone()),
        SqlArg::OptText(input.resolution.clone()),
        SqlArg::OptText(input.video_codec_parsed.as_ref().map(ToString::to_string)),
        SqlArg::OptText(input.audio_codec_parsed.clone()),
        SqlArg::OptText(input.audio_channels_parsed.clone()),
        SqlArg::OptI32(input.acquisition_score),
        SqlArg::OptText(input.scoring_log.clone()),
        SqlArg::OptText(input.indexer_source.clone()),
        SqlArg::OptText(input.grabbed_release_title.clone()),
        datastore.opt_timestamp_text_arg(input.grabbed_at.as_deref())?,
        SqlArg::OptText(input.edition.clone()),
        SqlArg::OptText(input.original_file_path.clone()),
        SqlArg::OptText(input.release_hash.clone()),
        SqlArg::OptText(input.release_listing_json.clone()),
        SqlArg::OptText(
            input
                .arr_file_evidence
                .as_deref()
                .map(canonical_json_text)
                .transpose()?,
        ),
    ])
}

/// Write what a claimed row was made from, from `source_args` as
/// `media_file_source_insert_args` built them, under the row's id. A row
/// that already has a source keeps it.
async fn record_claimed_source_tx(
    tx: &mut SqlTx<'_>,
    source_args: Option<&[SqlArg]>,
    media_file_id: &str,
) -> AppResult<()> {
    let Some(source_args) = source_args else {
        return Ok(());
    };
    // The row's id is bound first, and last for the check that the row
    // exists.
    let mut source_args = source_args.to_vec();
    source_args[0] = SqlArg::Text(media_file_id.to_string());
    if let Some(last) = source_args.last_mut() {
        *last = SqlArg::Text(media_file_id.to_string());
    }
    SqlRuntime::execute(SqlExec::Tx(tx), INSERT_MEDIA_FILE_SOURCE_SQL, &source_args).await?;
    Ok(())
}

/// Insert or update the file row at `file_path`, returning its id and the
/// quality profile the row is stored under.
async fn insert_media_file_tx(
    tx: &mut SqlTx<'_>,
    file_path: &str,
    args: &[SqlArg],
) -> AppResult<(String, String)> {
    SqlRuntime::execute(SqlExec::Tx(tx), INSERT_MEDIA_FILE_SQL, args).await?;
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id, profile_slot FROM media_files WHERE file_path = {} LIMIT 1",
        &[SqlArg::Text(file_path.to_string())],
    )
    .await?
    .ok_or_else(|| {
        AppError::Repository(format!("inserted media file {file_path} was not found"))
    })?;
    Ok((row.text("id")?, row.text("profile_slot")?))
}

/// Link `file_id` to the associations it lacks. `profile_slot` is the file
/// row's stored quality profile when the caller read it in this transaction;
/// without it each link reads it from the row.
async fn reconcile_media_file_associations_tx(
    tx: &mut SqlTx<'_>,
    file_id: &str,
    profile_slot: Option<&str>,
    associations: &MediaFileAssociations,
) -> AppResult<()> {
    for episode_id in &associations.episode_ids {
        match profile_slot {
            Some(profile_slot) => {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    INSERT_FILE_EPISODE_LINK_WITH_PROFILE_SLOT_IF_MISSING_SQL,
                    &insert_file_episode_link_with_profile_slot_args(
                        file_id,
                        episode_id,
                        profile_slot,
                    ),
                )
                .await?;
            }
            None => {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    INSERT_FILE_EPISODE_LINK_IF_MISSING_SQL,
                    &insert_file_episode_link_if_missing_args(file_id, episode_id),
                )
                .await?;
            }
        }
    }
    for series_movie_link_id in &associations.series_movie_link_ids {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO file_series_movie_link_map (file_id, series_movie_link_id)
             VALUES ({}, {})
             ON CONFLICT(file_id, series_movie_link_id) DO NOTHING",
            &[
                SqlArg::Text(file_id.to_string()),
                SqlArg::Text(series_movie_link_id.clone()),
            ],
        )
        .await?;
    }
    Ok(())
}

/// Make `episode_ids` the complete episode link set of `file_id`, but only
/// while the file still looks the way the caller read it: no import source
/// path, no series movie link, and exactly `expected_episode_ids` (sorted and
/// deduplicated) as its links. Surviving links are neither deleted nor
/// re-inserted, so their role and filler flag stay as they are; only this
/// file's rows are touched.
async fn replace_file_episode_links_tx(
    tx: &mut SqlTx<'_>,
    dialect: SqlDialect,
    file_id: &str,
    expected_episode_ids: &[String],
    episode_ids: &[String],
) -> AppResult<EpisodeLinkReplacement> {
    let file_query = format!(
        "SELECT original_file_path, profile_slot FROM media_files WHERE id = {{}}{}",
        if matches!(dialect, SqlDialect::Postgres) {
            " FOR UPDATE"
        } else {
            ""
        }
    );
    let Some(file_row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &file_query,
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    else {
        return Ok(EpisodeLinkReplacement::Skipped);
    };
    if file_row.opt_text("original_file_path")?.is_some() {
        return Ok(EpisodeLinkReplacement::Skipped);
    }
    let profile_slot = file_row.text("profile_slot")?;
    let series_movie_link = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT series_movie_link_id FROM file_series_movie_link_map WHERE file_id = {} LIMIT 1",
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?;
    if series_movie_link.is_some() {
        return Ok(EpisodeLinkReplacement::Skipped);
    }
    let mut current_episode_ids = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT episode_id FROM file_episode_map WHERE file_id = {} ORDER BY episode_id",
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    .into_iter()
    .map(|row| row.text("episode_id"))
    .collect::<AppResult<Vec<_>>>()?;
    // The expected ids arrive sorted by Rust's byte order; database collation
    // must not decide whether the two sets compare equal.
    current_episode_ids.sort();
    current_episode_ids.dedup();
    if current_episode_ids != expected_episode_ids {
        return Ok(EpisodeLinkReplacement::Skipped);
    }

    let mut delete_args = vec![SqlArg::Text(file_id.to_string())];
    let delete_sql = if episode_ids.is_empty() {
        "DELETE FROM file_episode_map WHERE file_id = {}".to_string()
    } else {
        delete_args.extend(episode_ids.iter().cloned().map(SqlArg::Text));
        format!(
            "DELETE FROM file_episode_map WHERE file_id = {{}} AND episode_id NOT IN ({})",
            placeholders(episode_ids.len())
        )
    };
    SqlRuntime::execute(SqlExec::Tx(tx), &delete_sql, &delete_args).await?;
    for episode_id in episode_ids {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            INSERT_FILE_EPISODE_LINK_WITH_PROFILE_SLOT_IF_MISSING_SQL,
            &insert_file_episode_link_with_profile_slot_args(file_id, episode_id, &profile_slot),
        )
        .await?;
    }
    Ok(EpisodeLinkReplacement::Replaced)
}

const FILE_EPISODE_LINK_COLUMNS: &str = "file_id, episode_id, role, profile_slot, is_filler";

/// The quality profile of the file whose id is bound in its placeholder. Role
/// writes compare against it so they never reach another quality profile's
/// files; a missing file yields NULL, which matches nothing.
const PRIMARY_FILE_PROFILE_SLOT_SQL: &str = "(SELECT profile_slot FROM media_files WHERE id = {})";

/// Link a file to an episode unless the link exists. The link takes the
/// file's quality profile, so one primary per episode and quality profile
/// holds without the caller naming it.
const INSERT_FILE_EPISODE_LINK_IF_MISSING_SQL: &str =
    "INSERT INTO file_episode_map (file_id, episode_id, profile_slot)
     VALUES ({}, {}, COALESCE((SELECT profile_slot FROM media_files WHERE id = {}), ''))
     ON CONFLICT(file_id, episode_id) DO NOTHING";

fn insert_file_episode_link_if_missing_args(file_id: &str, episode_id: &str) -> [SqlArg; 3] {
    [
        SqlArg::Text(file_id.to_string()),
        SqlArg::Text(episode_id.to_string()),
        SqlArg::Text(file_id.to_string()),
    ]
}

/// [`INSERT_FILE_EPISODE_LINK_IF_MISSING_SQL`] for a caller that read the
/// file row's quality profile in the same transaction and binds it.
const INSERT_FILE_EPISODE_LINK_WITH_PROFILE_SLOT_IF_MISSING_SQL: &str =
    "INSERT INTO file_episode_map (file_id, episode_id, profile_slot)
     VALUES ({}, {}, {})
     ON CONFLICT(file_id, episode_id) DO NOTHING";

fn insert_file_episode_link_with_profile_slot_args(
    file_id: &str,
    episode_id: &str,
    profile_slot: &str,
) -> [SqlArg; 3] {
    [
        SqlArg::Text(file_id.to_string()),
        SqlArg::Text(episode_id.to_string()),
        SqlArg::Text(profile_slot.to_string()),
    ]
}

fn row_to_file_episode_link(row: &SqlRow) -> AppResult<FileEpisodeLinkRecord> {
    Ok(FileEpisodeLinkRecord {
        file_id: row.text("file_id")?,
        episode_id: row.text("episode_id")?,
        role: MediaFileRole::from_label(&row.text("role")?),
        profile_slot: ProfileSlot::from_stored(row.text("profile_slot")?),
        is_filler: row.opt_bool("is_filler")?.unwrap_or(false),
    })
}

async fn set_file_episode_link_role_tx(
    tx: &mut SqlTx<'_>,
    link: &FileEpisodeLinkRecord,
    role: MediaFileRole,
) -> AppResult<u64> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE file_episode_map SET role = {} WHERE file_id = {} AND episode_id = {}",
        &[
            SqlArg::Text(role.as_str().to_string()),
            SqlArg::Text(link.file_id.clone()),
            SqlArg::Text(link.episode_id.clone()),
        ],
    )
    .await
}

async fn insert_file_episode_link_tx(
    tx: &mut SqlTx<'_>,
    link: &FileEpisodeLinkRecord,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO file_episode_map (file_id, episode_id, role, profile_slot, is_filler)
         VALUES ({}, {}, {}, {}, {})",
        &[
            SqlArg::Text(link.file_id.clone()),
            SqlArg::Text(link.episode_id.clone()),
            SqlArg::Text(link.role.as_str().to_string()),
            SqlArg::Text(link.profile_slot.as_str().to_string()),
            SqlArg::Bool(link.is_filler),
        ],
    )
    .await?;
    Ok(())
}

/// The store half of an operator reassignment. See
/// [`MediaFileRepository::reassign_file_episode_links`]. Every refusal returns
/// before the first write, so a refused request leaves the rows untouched.
async fn reassign_file_episode_links_tx(
    tx: &mut SqlTx<'_>,
    dialect: SqlDialect,
    request: &EpisodeFileReassignRequest,
) -> AppResult<EpisodeFileReassignOutcome> {
    let lock = if matches!(dialect, SqlDialect::Postgres) {
        " FOR UPDATE"
    } else {
        ""
    };
    let file_id = request.file_id.as_str();
    let Some(file_row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!("SELECT title_id, profile_slot FROM media_files WHERE id = {{}}{lock}"),
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    else {
        return Ok(EpisodeFileReassignOutcome::FileNotFound);
    };
    if file_row.text("title_id")? != request.title_id {
        return Ok(EpisodeFileReassignOutcome::FileNotFound);
    }
    // Roles are settled within the file's own quality profile: a file kept
    // for another quality profile neither contests nor fills these episodes.
    let profile_slot = ProfileSlot::from_stored(file_row.text("profile_slot")?);
    if SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT series_movie_link_id FROM file_series_movie_link_map WHERE file_id = {} LIMIT 1",
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    .is_some()
    {
        return Ok(EpisodeFileReassignOutcome::SeriesMovieFile);
    }

    let mut episode_args = vec![SqlArg::Text(request.title_id.clone())];
    episode_args.extend(request.episode_ids.iter().cloned().map(SqlArg::Text));
    let episode_filler = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT id, is_filler FROM episodes WHERE title_id = {{}} AND id IN ({})",
            placeholders(request.episode_ids.len())
        ),
        &episode_args,
    )
    .await?
    .iter()
    .map(|row| Ok((row.text("id")?, row.opt_bool("is_filler")?.unwrap_or(false))))
    .collect::<AppResult<HashMap<String, bool>>>()?;
    if let Some(episode_id) = request
        .episode_ids
        .iter()
        .find(|episode_id| !episode_filler.contains_key(*episode_id))
    {
        return Ok(EpisodeFileReassignOutcome::EpisodeOutsideTitle {
            episode_id: episode_id.clone(),
        });
    }

    let previous_links = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT {FILE_EPISODE_LINK_COLUMNS} FROM file_episode_map
              WHERE file_id = {{}} ORDER BY episode_id{lock}"
        ),
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    .iter()
    .map(row_to_file_episode_link)
    .collect::<AppResult<Vec<_>>>()?;

    let mut contested_args = vec![
        SqlArg::Text(file_id.to_string()),
        SqlArg::Text(profile_slot.as_str().to_string()),
    ];
    contested_args.extend(request.episode_ids.iter().cloned().map(SqlArg::Text));
    let contested = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT {FILE_EPISODE_LINK_COLUMNS} FROM file_episode_map
              WHERE file_id <> {{}} AND profile_slot = {{}} AND role = 'primary'
                AND episode_id IN ({})
              ORDER BY episode_id, file_id{lock}",
            placeholders(request.episode_ids.len())
        ),
        &contested_args,
    )
    .await?
    .iter()
    .map(row_to_file_episode_link)
    .collect::<AppResult<Vec<_>>>()?;
    if !request.replace
        && let Some(conflict) = contested.first()
    {
        return Ok(EpisodeFileReassignOutcome::PrimaryConflict {
            episode_id: conflict.episode_id.clone(),
            file_id: conflict.file_id.clone(),
        });
    }

    // Demote before the file takes the primary role: one primary per episode
    // is a unique index, not a convention.
    for link in &contested {
        set_file_episode_link_role_tx(tx, link, MediaFileRole::Additional).await?;
    }
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM file_episode_map WHERE file_id = {}",
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?;
    for episode_id in &request.episode_ids {
        let is_filler = previous_links
            .iter()
            .find(|link| &link.episode_id == episode_id)
            .map(|link| link.is_filler)
            .unwrap_or_else(|| episode_filler.get(episode_id).copied().unwrap_or(false));
        insert_file_episode_link_tx(
            tx,
            &FileEpisodeLinkRecord {
                file_id: file_id.to_string(),
                episode_id: episode_id.clone(),
                role: MediaFileRole::Primary,
                profile_slot: profile_slot.clone(),
                is_filler,
            },
        )
        .await?;
    }

    // An episode the file leaves keeps its other files in the role they have.
    // An additional file there stays additional: only the operator promotes one.

    Ok(EpisodeFileReassignOutcome::Reassigned(
        EpisodeFileReassignment {
            file_id: file_id.to_string(),
            previous_links,
            episode_ids: request.episode_ids.clone(),
            demoted_links: contested,
        },
    ))
}

/// Undo [`reassign_file_episode_links_tx`]. Roles go back in the order the
/// one-primary-per-episode index needs: the file's new links leave first, then
/// the demoted files take their role back, and only then do the file's old
/// links return.
async fn restore_file_episode_links_tx(
    tx: &mut SqlTx<'_>,
    reassignment: &EpisodeFileReassignment,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM file_episode_map WHERE file_id = {}",
        &[SqlArg::Text(reassignment.file_id.clone())],
    )
    .await?;
    for link in &reassignment.demoted_links {
        set_file_episode_link_role_tx(tx, link, MediaFileRole::Primary).await?;
    }
    for link in &reassignment.previous_links {
        insert_file_episode_link_tx(tx, link).await?;
    }
    Ok(())
}

/// Whether another film file of the title is primary under `profile_slot`
/// for the same movie, or for the same series movies when `series_movie` is
/// set. Episode files never count.
async fn film_primary_held_by_other_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    file_id: &str,
    profile_slot: &ProfileSlot,
    series_movie: bool,
) -> AppResult<bool> {
    let same_film = if series_movie {
        "EXISTS (SELECT 1
                   FROM file_series_movie_link_map other_link
                   JOIN file_series_movie_link_map own_link
                     ON own_link.series_movie_link_id = other_link.series_movie_link_id
                  WHERE other_link.file_id = other.id
                    AND own_link.file_id = {})"
    } else {
        "NOT EXISTS (SELECT 1 FROM file_series_movie_link_map other_link
                      WHERE other_link.file_id = other.id)"
    };
    let mut args = vec![
        SqlArg::Text(title_id.to_string()),
        SqlArg::Text(file_id.to_string()),
        SqlArg::Text(profile_slot.as_str().to_string()),
    ];
    if series_movie {
        args.push(SqlArg::Text(file_id.to_string()));
    }
    Ok(SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!(
            "SELECT other.id FROM media_files other
              WHERE other.title_id = {{}}
                AND other.id <> {{}}
                AND other.profile_slot = {{}}
                AND other.role = 'primary'
                AND NOT EXISTS (SELECT 1 FROM file_episode_map map
                                 WHERE map.file_id = other.id)
                AND {same_film}
              LIMIT 1"
        ),
        &args,
    )
    .await?
    .is_some())
}

/// The store half of a move to another quality profile. See
/// [`MediaFileRepository::move_media_file_profile_slot`]. Only the moved
/// file's own rows are written.
async fn move_media_file_profile_slot_tx(
    tx: &mut SqlTx<'_>,
    dialect: SqlDialect,
    request: &MediaFileProfileMoveRequest,
) -> AppResult<MediaFileProfileMoveOutcome> {
    let lock = if matches!(dialect, SqlDialect::Postgres) {
        " FOR UPDATE"
    } else {
        ""
    };
    let file_id = request.file_id.as_str();
    let to_profile_slot = request.to_profile_slot.as_str();
    let Some(file_row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!("SELECT title_id, profile_slot, role FROM media_files WHERE id = {{}}{lock}"),
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    else {
        return Ok(MediaFileProfileMoveOutcome::Stale);
    };
    if file_row.text("title_id")? != request.title_id
        || ProfileSlot::from_stored(file_row.text("profile_slot")?) != request.from_profile_slot
    {
        return Ok(MediaFileProfileMoveOutcome::Stale);
    }
    let previous_role = MediaFileRole::from_label(&file_row.opt_text("role")?.unwrap_or_default());
    let previous_links = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT {FILE_EPISODE_LINK_COLUMNS} FROM file_episode_map
              WHERE file_id = {{}} ORDER BY episode_id{lock}"
        ),
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    .iter()
    .map(row_to_file_episode_link)
    .collect::<AppResult<Vec<_>>>()?;
    let series_movie_link_ids = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT series_movie_link_id
           FROM file_series_movie_link_map
          WHERE file_id = {}
          ORDER BY series_movie_link_id",
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    .into_iter()
    .map(|row| row.text("series_movie_link_id"))
    .collect::<AppResult<Vec<_>>>()?;

    // A file that serves episodes keeps its own role: its episode links carry
    // the role that counts. A film file is primary only where the new quality
    // profile has no primary film file for the same movie or series movies.
    let role = if !previous_links.is_empty() {
        previous_role
    } else if film_primary_held_by_other_tx(
        tx,
        &request.title_id,
        file_id,
        &request.to_profile_slot,
        !series_movie_link_ids.is_empty(),
    )
    .await?
    {
        MediaFileRole::Additional
    } else {
        MediaFileRole::Primary
    };

    let updated = SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE media_files SET profile_slot = {}, role = {}
          WHERE id = {} AND title_id = {} AND profile_slot = {}",
        &[
            SqlArg::Text(to_profile_slot.to_string()),
            SqlArg::Text(role.as_str().to_string()),
            SqlArg::Text(file_id.to_string()),
            SqlArg::Text(request.title_id.clone()),
            SqlArg::Text(request.from_profile_slot.as_str().to_string()),
        ],
    )
    .await?;
    if updated != 1 {
        return Ok(MediaFileProfileMoveOutcome::Stale);
    }
    // Each link is primary only where the new quality profile has no primary
    // file for that episode; the file's own links are on distinct episodes,
    // so they never contest each other.
    if !previous_links.is_empty() {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "UPDATE file_episode_map
                SET profile_slot = {},
                    role = CASE WHEN EXISTS (
                        SELECT 1 FROM file_episode_map other
                         WHERE other.episode_id = file_episode_map.episode_id
                           AND other.profile_slot = {}
                           AND other.role = 'primary'
                           AND other.file_id <> {}
                    ) THEN 'additional' ELSE 'primary' END
              WHERE file_id = {}",
            &[
                SqlArg::Text(to_profile_slot.to_string()),
                SqlArg::Text(to_profile_slot.to_string()),
                SqlArg::Text(file_id.to_string()),
                SqlArg::Text(file_id.to_string()),
            ],
        )
        .await?;
    }
    let links = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT {FILE_EPISODE_LINK_COLUMNS} FROM file_episode_map
              WHERE file_id = {{}} ORDER BY episode_id"
        ),
        &[SqlArg::Text(file_id.to_string())],
    )
    .await?
    .iter()
    .map(row_to_file_episode_link)
    .collect::<AppResult<Vec<_>>>()?;

    Ok(MediaFileProfileMoveOutcome::Moved(MediaFileProfileMove {
        file_id: file_id.to_string(),
        from_profile_slot: request.from_profile_slot.clone(),
        to_profile_slot: request.to_profile_slot.clone(),
        previous_role,
        role,
        previous_links,
        links,
        series_movie_link_ids,
    }))
}

/// Undo [`move_media_file_profile_slot_tx`]. The file's links return to the
/// quality profile they left, each with the role it had there, except where
/// that profile gained a primary file for the same scope meanwhile: there the
/// file comes back additional. No other file's role changes.
async fn restore_media_file_profile_slot_tx(
    tx: &mut SqlTx<'_>,
    moved: &MediaFileProfileMove,
) -> AppResult<MediaFileProfileRestore> {
    let from_profile_slot = moved.from_profile_slot.as_str().to_string();
    let not_kept_there = || {
        AppError::Repository(format!(
            "media file {} is no longer kept under the quality profile it was moved to",
            moved.file_id
        ))
    };
    let Some(file_row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT title_id FROM media_files WHERE id = {} AND profile_slot = {}",
        &[
            SqlArg::Text(moved.file_id.clone()),
            SqlArg::Text(moved.to_profile_slot.as_str().to_string()),
        ],
    )
    .await?
    else {
        return Err(not_kept_there());
    };
    let title_id = file_row.text("title_id")?;

    let mut returned_as_additional = false;
    let role = if moved.previous_links.is_empty()
        && moved.previous_role.is_primary()
        && film_primary_held_by_other_tx(
            tx,
            &title_id,
            &moved.file_id,
            &moved.from_profile_slot,
            !moved.series_movie_link_ids.is_empty(),
        )
        .await?
    {
        returned_as_additional = true;
        MediaFileRole::Additional
    } else {
        moved.previous_role
    };
    let restored = SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE media_files SET profile_slot = {}, role = {}
          WHERE id = {} AND profile_slot = {}",
        &[
            SqlArg::Text(from_profile_slot.clone()),
            SqlArg::Text(role.as_str().to_string()),
            SqlArg::Text(moved.file_id.clone()),
            SqlArg::Text(moved.to_profile_slot.as_str().to_string()),
        ],
    )
    .await?;
    if restored != 1 {
        return Err(not_kept_there());
    }

    // An episode the file was primary for that the profile has since given
    // another primary file takes the file back as additional.
    let was_primary_for = moved
        .previous_links
        .iter()
        .filter(|link| link.role.is_primary())
        .map(|link| link.episode_id.clone())
        .collect::<Vec<_>>();
    let mut taken = std::collections::HashSet::new();
    if !was_primary_for.is_empty() {
        let mut args = vec![
            SqlArg::Text(from_profile_slot.clone()),
            SqlArg::Text(moved.file_id.clone()),
        ];
        args.extend(was_primary_for.iter().cloned().map(SqlArg::Text));
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT episode_id FROM file_episode_map
                  WHERE profile_slot = {{}} AND role = 'primary' AND file_id <> {{}}
                    AND episode_id IN ({})",
                placeholders(was_primary_for.len())
            ),
            &args,
        )
        .await?
        {
            taken.insert(row.text("episode_id")?);
        }
    }
    returned_as_additional |= !taken.is_empty();

    for role in [MediaFileRole::Additional, MediaFileRole::Primary] {
        let episode_ids = moved
            .previous_links
            .iter()
            .filter(|link| {
                let restored_role = if taken.contains(&link.episode_id) {
                    MediaFileRole::Additional
                } else {
                    link.role
                };
                restored_role == role
            })
            .map(|link| link.episode_id.clone())
            .collect::<Vec<_>>();
        if episode_ids.is_empty() {
            continue;
        }
        let mut args = vec![
            SqlArg::Text(from_profile_slot.clone()),
            SqlArg::Text(role.as_str().to_string()),
            SqlArg::Text(moved.file_id.clone()),
        ];
        args.extend(episode_ids.iter().cloned().map(SqlArg::Text));
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "UPDATE file_episode_map SET profile_slot = {{}}, role = {{}}
                  WHERE file_id = {{}} AND episode_id IN ({})",
                placeholders(episode_ids.len())
            ),
            &args,
        )
        .await?;
    }
    Ok(MediaFileProfileRestore {
        returned_as_additional,
    })
}

struct StoredMediaFileOwnership {
    media_file_id: String,
    title_id: String,
    profile_slot: ProfileSlot,
    original_file_path: Option<String>,
    episode_ids: Vec<String>,
    series_movie_link_ids: Vec<String>,
}

async fn load_media_file_ownership_tx(
    tx: &mut SqlTx<'_>,
    file_path: &str,
) -> AppResult<Option<StoredMediaFileOwnership>> {
    let (where_clause, args) = media_file_path_predicate(file_path);
    let Some(row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!(
            "SELECT mf.id, mf.title_id, mf.profile_slot, mf.original_file_path
               FROM media_files mf
              WHERE {where_clause}
              LIMIT 1"
        ),
        &args,
    )
    .await?
    else {
        return Ok(None);
    };
    let media_file_id = row.text("id")?;
    let title_id = row.text("title_id")?;
    let profile_slot = ProfileSlot::from_stored(row.text("profile_slot")?);
    let original_file_path = row.opt_text("original_file_path")?;
    let episode_ids = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT episode_id FROM file_episode_map WHERE file_id = {} ORDER BY episode_id",
        &[SqlArg::Text(media_file_id.clone())],
    )
    .await?
    .into_iter()
    .map(|row| row.text("episode_id"))
    .collect::<AppResult<Vec<_>>>()?;
    let series_movie_link_ids = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT series_movie_link_id
           FROM file_series_movie_link_map
          WHERE file_id = {}
          ORDER BY series_movie_link_id",
        &[SqlArg::Text(media_file_id.clone())],
    )
    .await?
    .into_iter()
    .map(|row| row.text("series_movie_link_id"))
    .collect::<AppResult<Vec<_>>>()?;
    Ok(Some(StoredMediaFileOwnership {
        media_file_id,
        title_id,
        profile_slot,
        original_file_path,
        episode_ids,
        series_movie_link_ids,
    }))
}

fn import_destination_ownership_matches(
    input: &InsertMediaFileInput,
    expected: &MediaFileAssociations,
    actual: &StoredMediaFileOwnership,
) -> bool {
    fn associations_are_compatible(
        expected: &[String],
        actual: &[String],
        missing_is_recoverable: bool,
    ) -> bool {
        if expected.is_empty() {
            actual.is_empty()
        } else {
            (missing_is_recoverable || !actual.is_empty())
                && actual.iter().all(|id| expected.contains(id))
        }
    }

    let has_any_association =
        !actual.episode_ids.is_empty() || !actual.series_movie_link_ids.is_empty();
    let source_matches = actual
        .original_file_path
        .as_deref()
        .zip(input.original_file_path.as_deref())
        .is_some_and(|(actual, expected)| {
            media_file_path_match_key(actual) == media_file_path_match_key(expected)
        });
    let missing_is_recoverable = has_any_association || source_matches;
    // A file kept for one quality profile is never reclaimed for another.
    actual.title_id == input.title_id
        && actual.profile_slot == input.profile_slot
        && missing_is_recoverable
        && associations_are_compatible(
            &expected.episode_ids,
            &actual.episode_ids,
            missing_is_recoverable,
        )
        && associations_are_compatible(
            &expected.series_movie_link_ids,
            &actual.series_movie_link_ids,
            missing_is_recoverable,
        )
}

/// One `IN (...)` statement per reader, exactly as a single call issues it;
/// the repository methods split only a list too long for one statement.
impl MediaFileStore {
    fn title_id_statements<'a>(&self, title_ids: &'a [String]) -> (Cow<'a, [String]>, usize) {
        id_list_statements(
            title_ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            EPISODE_AVAILABILITY_ID_CHUNK,
        )
    }

    async fn list_media_files_for_titles_statement<F: MediaFileRead>(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<F>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let dialect = dialect_for_datastore(&self.datastore);
        let placeholders = placeholders(title_ids.len());
        let sql = format!(
            "SELECT {}
             FROM media_files mf {}
             LEFT JOIN file_episode_map fem ON fem.file_id = mf.id
             WHERE mf.title_id IN ({placeholders})
               AND {}
             ORDER BY mf.title_id, mf.created_at DESC",
            F::select_columns(dialect, "fem.episode_id", "COALESCE(fem.role, mf.role)"),
            F::source_join(),
            live_media_file_predicate(dialect, "mf")
        );
        let args = title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        fetch_media_files(self.datastore.read_exec(), &sql, &args).await
    }

    /// The rows of [`Self::list_media_files_for_titles_statement`], with only
    /// the columns the subtitle facts read.
    async fn list_media_file_subtitle_facts_statement(
        &self,
        key: SubtitleFactsKey,
        ids: &[String],
    ) -> AppResult<Vec<scryer_application::MediaFileSubtitleFacts>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let dialect = dialect_for_datastore(&self.datastore);
        let sql = format!(
            "SELECT mf.id, mf.title_id, fem.episode_id AS episode_id, mf.file_path,
                    e.season_number AS season_number, e.episode_number AS episode_number,
                    mf.size_bytes, mf.scan_status, mf.container_format, mf.arr_file_evidence,
                    (SELECT mfa.analysis FROM media_file_analyses mfa WHERE mfa.media_file_id = mf.id)
                        AS analysis
             FROM media_files mf
             LEFT JOIN file_episode_map fem ON fem.file_id = mf.id
             LEFT JOIN episodes e ON e.id = fem.episode_id
             WHERE {} IN ({})
               AND {}
             ORDER BY mf.title_id, mf.created_at DESC",
            match key {
                SubtitleFactsKey::Title => "mf.title_id",
                SubtitleFactsKey::File => "mf.id",
            },
            placeholders(ids.len()),
            live_media_file_predicate(dialect, "mf")
        );
        let args = ids.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let mut decoder = SubtitleFactsRowDecoder::default();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| decoder.subtitle_facts(row))
            .collect()
    }

    async fn list_series_movie_link_ids_with_files_for_titles_statement(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }
        let dialect = dialect_for_datastore(&self.datastore);
        let placeholders = placeholders(title_ids.len());
        let sql = format!(
            "SELECT DISTINCT fsmlm.series_movie_link_id
             FROM media_files mf
             INNER JOIN file_series_movie_link_map fsmlm ON fsmlm.file_id = mf.id
             WHERE mf.title_id IN ({placeholders})
               AND {}",
            live_media_file_predicate(dialect, "mf")
        );
        let args = title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        rows.iter()
            .map(|row| row.text("series_movie_link_id"))
            .collect()
    }

    async fn list_title_media_size_summaries_statement(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMediaSizeSummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let dialect = dialect_for_datastore(&self.datastore);
        let placeholders = placeholders(title_ids.len());
        let total_size_expression = total_size_bytes_sum_expression(dialect, "matched.size_bytes");
        let sql = format!(
            "SELECT matched.title_id,
                    {total_size_expression} AS total_size_bytes
               FROM (
                    SELECT DISTINCT mf.id,
                           mf.title_id,
                           CASE
                               WHEN mf.size_bytes > 0 THEN mf.size_bytes
                               ELSE 0
                           END AS size_bytes
                      FROM media_files mf
                 LEFT JOIN file_episode_map fem
                        ON fem.file_id = mf.id
                 LEFT JOIN collections c
                        ON c.title_id = mf.title_id
                       AND c.ordered_path = mf.file_path
                 LEFT JOIN file_series_movie_link_map fsmlm
                        ON fsmlm.file_id = mf.id
                     WHERE mf.title_id IN ({placeholders})
                       AND {}
                       AND (
                           fem.file_id IS NOT NULL
                           OR c.id IS NOT NULL
                           OR fsmlm.file_id IS NOT NULL
                       )
               ) matched
              GROUP BY matched.title_id",
            live_media_file_predicate(dialect, "mf")
        );
        let args = title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(TitleMediaSizeSummary {
                    title_id: row.text("title_id")?,
                    total_size_bytes: row.i64("total_size_bytes")?,
                })
            })
            .collect()
    }

    async fn list_collection_media_size_summaries_statement(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<CollectionMediaSizeSummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let dialect = dialect_for_datastore(&self.datastore);
        let placeholders = placeholders(title_ids.len());
        let total_size_expression = total_size_bytes_sum_expression(dialect, "matched.size_bytes");
        let sql = format!(
            "SELECT matched.title_id,
                    matched.collection_id,
                    {total_size_expression} AS total_size_bytes
               FROM (
                    SELECT DISTINCT c.title_id,
                           c.id AS collection_id,
                           mf.id AS media_file_id,
                           CASE
                               WHEN mf.size_bytes > 0 THEN mf.size_bytes
                               ELSE 0
                           END AS size_bytes
                      FROM collections c
                      JOIN media_files mf
                        ON mf.title_id = c.title_id
                       AND (
                            mf.file_path = c.ordered_path
                            OR EXISTS (
                                SELECT 1
                                  FROM episodes e
                                  JOIN file_episode_map fem ON fem.episode_id = e.id
                                 WHERE e.collection_id = c.id
                                   AND e.title_id = c.title_id
                                   AND fem.file_id = mf.id
                            )
                       )
                     WHERE c.title_id IN ({placeholders})
                       AND {}
               ) matched
              GROUP BY matched.title_id, matched.collection_id",
            live_media_file_predicate(dialect, "mf")
        );
        let args = title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(CollectionMediaSizeSummary {
                    title_id: row.text("title_id")?,
                    collection_id: row.text("collection_id")?,
                    total_size_bytes: row.i64("total_size_bytes")?,
                })
            })
            .collect()
    }

    async fn list_episode_media_size_summaries_statement(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<EpisodeMediaSizeSummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let dialect = dialect_for_datastore(&self.datastore);
        let placeholders = placeholders(title_ids.len());
        let total_size_expression = total_size_bytes_sum_expression(dialect, "matched.size_bytes");
        let sql = format!(
            "SELECT matched.title_id,
                    matched.episode_id,
                    {total_size_expression} AS total_size_bytes
               FROM (
                    SELECT DISTINCT e.title_id,
                           e.id AS episode_id,
                           mf.id AS media_file_id,
                           CASE
                               WHEN mf.size_bytes > 0 THEN mf.size_bytes
                               ELSE 0
                           END AS size_bytes
                      FROM episodes e
                      JOIN file_episode_map fem
                        ON fem.episode_id = e.id
                      JOIN media_files mf
                        ON mf.id = fem.file_id
                       AND mf.title_id = e.title_id
                     WHERE e.title_id IN ({placeholders})
                       AND {}
               ) matched
              GROUP BY matched.title_id, matched.episode_id",
            live_media_file_predicate(dialect, "mf")
        );
        let args = title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(EpisodeMediaSizeSummary {
                    title_id: row.text("title_id")?,
                    episode_id: row.text("episode_id")?,
                    total_size_bytes: row.i64("total_size_bytes")?,
                })
            })
            .collect()
    }

    async fn list_title_quality_summaries_statement(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleQualitySummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let sql = title_quality_summaries_sql(
            dialect_for_datastore(&self.datastore),
            DISPLAYED_QUALITY,
            title_ids.len(),
        );
        let args = title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(TitleQualitySummary {
                    title_id: row.text("title_id")?,
                    quality_tier: row.text("quality_tier")?,
                })
            })
            .collect()
    }

    async fn list_title_movie_media_summaries_statement(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMovieMediaSummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let sql = title_movie_media_summaries_sql(
            dialect_for_datastore(&self.datastore),
            DISPLAYED_QUALITY,
            title_ids.len(),
        );
        let args = title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(TitleMovieMediaSummary {
                    title_id: row.text("title_id")?,
                    resolution: row.opt_text("resolution")?,
                    hdr_format: row
                        .opt_text("hdr_format")?
                        .filter(|value| !value.trim().is_empty()),
                    audio_codec: row.opt_text("audio_codec")?,
                })
            })
            .collect()
    }

    async fn list_title_episode_progress_summaries_statement(
        &self,
        title_ids: &[String],
        aired_through: &str,
    ) -> AppResult<Vec<TitleEpisodeProgressSummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders = placeholders(title_ids.len());
        let episode_rows = episode_progress_rows_sql(
            dialect_for_datastore(&self.datastore),
            "e.title_id",
            "LEFT JOIN collections c ON c.id = e.collection_id",
            "c.collection_type <> 'specials' AND c.collection_index <> '0' AND ",
            &format!("e.title_id IN ({placeholders})"),
        );
        let sql = format!(
            "SELECT episode.owner_id AS title_id,
                    {EPISODE_PROGRESS_COUNTS}
               FROM ({episode_rows}) episode
              GROUP BY episode.owner_id"
        );
        let mut args = vec![SqlArg::Text(aired_through.to_string())];
        args.extend(title_ids.iter().cloned().map(SqlArg::Text));
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(TitleEpisodeProgressSummary {
                    title_id: row.text("title_id")?,
                    owned_episodes: row.i64("owned_episodes")?,
                    monitored_episodes: row.i64("monitored_episodes")?,
                    total_episodes: row.i64("total_episodes")?,
                    episodes_on_disk: row.i64("episodes_on_disk")?,
                    episodes_expected: row.i64("episodes_expected")?,
                    episode_records_total: row.i64("episode_records_total")?,
                })
            })
            .collect()
    }

    /// Title-id chunks for a statement that binds the aired-through day ahead
    /// of the ids.
    fn episode_progress_title_id_statements<'a>(
        &self,
        title_ids: &'a [String],
    ) -> (Cow<'a, [String]>, usize) {
        id_list_statements(
            title_ids,
            1,
            1,
            max_binds(&self.datastore.read_exec()),
            EPISODE_AVAILABILITY_ID_CHUNK,
        )
    }
}

/// The episode progress counts over [`episode_progress_rows_sql`] rows.
///
/// `episodes_on_disk`, `episodes_expected`, `episodes_aired` and
/// `episode_records_total` read every episode: an episode is expected once it
/// is monitored and has aired, or as soon as it has a file. `episodes_aired`
/// asks the same without the monitoring. `owned_episodes`, `monitored_episodes` and
/// `total_episodes` read only the `countable` episodes.
const EPISODE_PROGRESS_COUNTS: &str = "COUNT(*) AS episode_records_total,
                    COALESCE(SUM(episode.has_file), 0) AS episodes_on_disk,
                    COALESCE(SUM(CASE WHEN episode.has_file = 1
                                        OR (episode.monitored = 1 AND episode.aired = 1)
                                      THEN 1 ELSE 0 END), 0) AS episodes_expected,
                    COALESCE(SUM(CASE WHEN episode.has_file = 1 OR episode.aired = 1
                                      THEN 1 ELSE 0 END), 0) AS episodes_aired,
                    COALESCE(SUM(episode.countable), 0) AS total_episodes,
                    COALESCE(SUM(episode.countable * episode.monitored), 0) AS monitored_episodes,
                    COALESCE(SUM(episode.countable * episode.has_file), 0) AS owned_episodes";

/// One row per episode the `scope` keeps, with the flags the progress counts
/// add up. `owner_id` is `owner`, the column the caller groups on.
///
/// The aired-through day is the statement's first bind. An episode is aired
/// when it has a full air date whose day is on or before it; a year or a
/// month alone has not aired. A file counts when it is a live
/// primary file not awaiting review; it is asked as EXISTS, so an episode with
/// several files is still one row. `countable` leaves out unnamed, TBA and
/// undated placeholder episodes, and whatever `countable_prefix` adds.
fn episode_progress_rows_sql(
    dialect: SqlDialect,
    owner: &str,
    join: &str,
    countable_prefix: &str,
    scope: &str,
) -> String {
    let review_required = MediaFileScanStatus::ReviewRequired.code();
    format!(
        "SELECT {owner} AS owner_id,
                CASE WHEN {monitored} THEN 1 ELSE 0 END AS monitored,
                CASE WHEN {aired} THEN 1 ELSE 0 END AS aired,
                CASE WHEN EXISTS (
                     SELECT 1
                       FROM file_episode_map fem
                       JOIN media_files mf ON mf.id = fem.file_id
                      WHERE fem.episode_id = e.id
                        AND fem.role = 'primary'
                        AND mf.scan_status <> '{review_required}'
                        AND {live_file}
                ) THEN 1 ELSE 0 END AS has_file,
                CASE WHEN {countable_prefix}trim(COALESCE(e.title, '')) <> ''
                      AND upper(trim(e.title)) NOT IN ('TBA', 'TBD')
                      AND trim(COALESCE(e.air_date, '')) <> ''
                     THEN 1 ELSE 0 END AS countable
           FROM episodes e
           {join}
          WHERE {scope}",
        monitored = bool_column_is_true(dialect, "e.monitored"),
        aired = episode_aired_by_sql("e", "{}"),
        live_file = live_media_file_predicate(dialect, "mf"),
    )
}

/// The episodes a search may be made for: those of a type this version knows
/// that have a place in the order their series follows.
fn searchable_episode_sql(alias: &str) -> String {
    format!(
        "{alias}.episode_type IN ('{}') AND NOT ({alias}.season_number IS NULL \
         AND {alias}.episode_number IS NULL AND {alias}.tvdb_id IS NOT NULL)",
        EpisodeType::STORED_NAMES.join("', '")
    )
}

/// The media file reads, generic over what each row decodes to: the full
/// file or its summary. Each trait read names one.
impl MediaFileStore {
    async fn read_media_files_for_title<F: MediaFileRead>(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<F>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let sql = format!(
            "SELECT {}
             FROM media_files mf {}
             LEFT JOIN file_episode_map fem ON fem.file_id = mf.id
             WHERE mf.title_id = {{}}
               AND {}
             ORDER BY mf.created_at DESC",
            F::select_columns(dialect, "fem.episode_id", "COALESCE(fem.role, mf.role)"),
            F::source_join(),
            live_media_file_predicate(dialect, "mf")
        );
        fetch_media_files(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(title_id.to_string())],
        )
        .await
    }

    async fn read_film_files_for_title<F: MediaFileRead>(
        &self,
        title_id: &str,
        series_movie_link_id: Option<&str>,
    ) -> AppResult<Vec<F>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let mut args = vec![SqlArg::Text(title_id.to_string())];
        let link_predicate = match series_movie_link_id {
            Some(link_id) => {
                args.push(SqlArg::Text(link_id.to_string()));
                "EXISTS (SELECT 1 FROM file_series_movie_link_map fsmlm
                          WHERE fsmlm.file_id = mf.id AND fsmlm.series_movie_link_id = {})"
            }
            None => {
                "NOT EXISTS (SELECT 1 FROM file_series_movie_link_map fsmlm
                              WHERE fsmlm.file_id = mf.id)"
            }
        };
        let sql = format!(
            "SELECT {}
             FROM media_files mf {}
             LEFT JOIN file_episode_map fem ON fem.file_id = mf.id
             WHERE mf.title_id = {{}}
               AND {link_predicate}
               AND {}
             ORDER BY mf.created_at DESC",
            F::select_columns(dialect, "fem.episode_id", "COALESCE(fem.role, mf.role)"),
            F::source_join(),
            live_media_file_predicate(dialect, "mf")
        );
        fetch_media_files(self.datastore.read_exec(), &sql, &args).await
    }

    async fn read_media_files_for_titles<F: MediaFileRead>(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<F>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut files = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            files.extend(
                self.list_media_files_for_titles_statement::<F>(chunk)
                    .await?,
            );
        }
        Ok(files)
    }

    async fn read_live_media_files_for_episode_ids<F: MediaFileRead>(
        &self,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeScopedMediaFile<F>>> {
        if episode_ids.is_empty() {
            return Ok(Vec::new());
        }

        let episode_ids = episode_ids
            .iter()
            .collect::<std::collections::BTreeSet<_>>();
        let dialect = dialect_for_datastore(&self.datastore);
        let placeholders = placeholders(episode_ids.len());
        let sql = format!(
            "SELECT {},
                    mf.role AS title_role,
                    {} AS episode_ids_json,
                    {} AS primary_episode_ids_json
             FROM media_files mf {}
             INNER JOIN (
                 SELECT file_id, MAX(CASE WHEN role = 'primary' THEN 1 ELSE 0 END) AS has_primary
                 FROM file_episode_map
                 WHERE episode_id IN ({placeholders})
                 GROUP BY file_id
             ) fem_target ON fem_target.file_id = mf.id
             LEFT JOIN file_episode_map fem_all ON fem_all.file_id = mf.id
             WHERE mf.title_id = {{}}
               AND {}
             GROUP BY mf.id{}
             ORDER BY mf.created_at DESC",
            F::select_columns(
                dialect,
                "NULL",
                "CASE WHEN MAX(fem_target.has_primary) = 1
                      THEN 'primary' ELSE 'additional' END"
            ),
            episode_ids_aggregate(dialect),
            primary_episode_ids_aggregate(dialect),
            F::source_join(),
            live_media_file_predicate(dialect, "mf"),
            F::source_group_by()
        );
        let mut args = episode_ids
            .into_iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        args.push(SqlArg::Text(title_id.to_string()));
        let mut decoder = F::Decoder::default();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| row_to_episode_scoped_media_file(&mut decoder, row))
            .collect()
    }

    async fn read_live_media_files_for_titles_episode_ids<F: MediaFileRead + Clone>(
        &self,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<Vec<(String, Vec<EpisodeScopedMediaFile<F>>)>> {
        // Requested episodes per title; one title's list may span statements.
        let mut wanted: Vec<(String, std::collections::BTreeSet<String>)> = Vec::new();
        let mut index: HashMap<&str, usize> = HashMap::new();
        for (title_id, episode_ids) in requests {
            let slot = *index.entry(title_id.as_str()).or_insert_with(|| {
                wanted.push((title_id.clone(), std::collections::BTreeSet::new()));
                wanted.len() - 1
            });
            wanted[slot].1.extend(episode_ids.iter().cloned());
        }

        // One statement when every title and episode fits its binds. A longer
        // list, which one statement would refuse, is read in statements of at
        // most EPISODE_AVAILABILITY_ID_CHUNK binds, titles and episodes together.
        let total_binds = wanted
            .iter()
            .map(|(_, episode_ids)| episode_ids.len() + 1)
            .sum::<usize>();
        let limit = max_binds(&self.datastore.read_exec());
        let chunk = EPISODE_AVAILABILITY_ID_CHUNK.min(limit).max(2);
        let mut statements: Vec<(Vec<String>, Vec<String>)> = Vec::new();
        let mut current: (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        if total_binds <= limit {
            let mut all_episode_ids = std::collections::BTreeSet::new();
            for (title_id, episode_ids) in &wanted {
                current.0.push(title_id.clone());
                all_episode_ids.extend(episode_ids.iter().cloned());
            }
            current.1 = all_episode_ids.into_iter().collect();
        } else {
            for (title_id, episode_ids) in &wanted {
                let episode_ids = episode_ids.iter().cloned().collect::<Vec<_>>();
                for part in episode_ids.chunks(chunk - 1) {
                    if current.0.len() + current.1.len() + part.len() + 1 > chunk {
                        statements.push(std::mem::take(&mut current));
                    }
                    if !current.0.contains(title_id) {
                        current.0.push(title_id.clone());
                    }
                    current.1.extend(part.iter().cloned());
                }
            }
        }
        if !current.1.is_empty() {
            statements.push(current);
        }

        let dialect = dialect_for_datastore(&self.datastore);
        let mut files_by_id: HashMap<String, EpisodeScopedMediaFile<F>> = HashMap::new();
        let mut order: Vec<(String, String)> = Vec::new();
        let statement_count = statements.len();
        let mut decoder = F::Decoder::default();
        for (title_ids, episode_ids) in statements {
            let sql = format!(
                "SELECT {},
                        mf.role AS title_role,
                        {} AS episode_ids_json,
                        {} AS primary_episode_ids_json
                 FROM media_files mf {}
                 INNER JOIN (
                     SELECT DISTINCT file_id
                     FROM file_episode_map
                     WHERE episode_id IN ({})
                 ) fem_target ON fem_target.file_id = mf.id
                 LEFT JOIN file_episode_map fem_all ON fem_all.file_id = mf.id
                 WHERE mf.title_id IN ({})
                   AND {}
                 GROUP BY mf.id{}
                 ORDER BY mf.created_at DESC",
                F::select_columns(dialect, "NULL", "'additional'"),
                episode_ids_aggregate(dialect),
                primary_episode_ids_aggregate(dialect),
                F::source_join(),
                placeholders(episode_ids.len()),
                placeholders(title_ids.len()),
                live_media_file_predicate(dialect, "mf"),
                F::source_group_by()
            );
            let args = episode_ids
                .into_iter()
                .chain(title_ids)
                .map(SqlArg::Text)
                .collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                let file = row_to_episode_scoped_media_file::<F>(&mut decoder, &row)?;
                if !files_by_id.contains_key(file.media_file.id()) {
                    order.push((
                        file.media_file.created_at().to_string(),
                        file.media_file.id().to_string(),
                    ));
                    files_by_id.insert(file.media_file.id().to_string(), file);
                }
            }
        }
        // Newest first, as the per-title read orders them. One statement keeps
        // the database's order. Rows from several are merged on created_at the
        // way the database compares it: the stored text on sqlite, the instant
        // on postgres. The merge is stable, so rows the sort key ties keep the
        // order they were read in; the per-title read has no tie-break either.
        if statement_count > 1 {
            match dialect {
                SqlDialect::Postgres => order.sort_by(|left, right| {
                    let instant = |stamp: &str| chrono::DateTime::parse_from_rfc3339(stamp).ok();
                    instant(&right.0)
                        .cmp(&instant(&left.0))
                        .then_with(|| right.0.cmp(&left.0))
                }),
                SqlDialect::Sqlite => order.sort_by(|left, right| right.0.cmp(&left.0)),
            }
        }

        let mut files_by_title: HashMap<&str, Vec<&EpisodeScopedMediaFile<F>>> = HashMap::new();
        for (_, id) in &order {
            if let Some(file) = files_by_id.get(id) {
                files_by_title
                    .entry(file.media_file.title_id())
                    .or_default()
                    .push(file);
            }
        }

        Ok(wanted
            .iter()
            .map(|(title_id, episode_ids)| {
                let files = files_by_title
                    .get(title_id.as_str())
                    .into_iter()
                    .flatten()
                    .filter(|file| file.episode_ids.iter().any(|id| episode_ids.contains(id)))
                    .map(|file| {
                        let mut file = (*file).clone();
                        // The per-title read marks a file primary when it is
                        // primary for any of that title's requested episodes.
                        file.media_file.set_role(
                            if file
                                .primary_episode_ids
                                .iter()
                                .any(|id| episode_ids.contains(id))
                            {
                                scryer_application::MediaFileRole::Primary
                            } else {
                                scryer_application::MediaFileRole::Additional
                            },
                        );
                        file
                    })
                    .collect();
                (title_id.clone(), files)
            })
            .collect())
    }

    async fn read_media_file_by_id<F: MediaFileRead>(&self, file_id: &str) -> AppResult<Option<F>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let sql = format!(
            "SELECT {}
             FROM media_files mf {}
             WHERE mf.id = {{}}",
            F::select_columns(dialect, "NULL", "mf.role"),
            F::source_join()
        );
        fetch_optional_media_file(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(file_id.to_string())],
        )
        .await
    }

    async fn read_media_files_by_ids<F: MediaFileRead>(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<F>> {
        if file_ids.is_empty() {
            return Ok(Vec::new());
        }
        // Same id space and no liveness filter, as `get_media_file_by_id`.
        let dialect = dialect_for_datastore(&self.datastore);
        let columns = F::select_columns(dialect, "NULL", "mf.role");
        let join = F::source_join();
        let (file_ids, per_statement) = self.title_id_statements(file_ids);
        let mut files = Vec::with_capacity(file_ids.len());
        for chunk in file_ids.chunks(per_statement) {
            let sql = format!(
                "SELECT {columns} FROM media_files mf {join} WHERE mf.id IN ({})",
                placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            files.extend(
                fetch_distinct_media_files::<F>(self.datastore.read_exec(), &sql, &args).await?,
            );
        }
        Ok(files)
    }

    async fn read_media_file_by_path<F: MediaFileRead>(
        &self,
        file_path: &str,
    ) -> AppResult<Option<F>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let (where_clause, args) = media_file_path_predicate(file_path);
        let sql = format!(
            "SELECT {}
             FROM media_files mf {}
             WHERE {where_clause}
             LIMIT 1",
            F::select_columns(dialect, "NULL", "mf.role"),
            F::source_join()
        );
        fetch_optional_media_file(self.datastore.read_exec(), &sql, &args).await
    }

    async fn read_media_files_by_paths<F: MediaFileRead + Clone>(
        &self,
        file_paths: &[String],
    ) -> AppResult<Vec<(String, F)>> {
        if file_paths.is_empty() {
            return Ok(Vec::new());
        }
        let dialect = dialect_for_datastore(&self.datastore);
        let mut media_files = Vec::new();
        // Each path keeps the same predicate the single-path lookup uses, so
        // Windows' stored-vs-plain path matching stays identical here.
        for chunk in file_paths.chunks(MEDIA_FILE_PATH_LOOKUP_CHUNK) {
            let mut predicates = Vec::with_capacity(chunk.len());
            let mut args = Vec::new();
            // Several requested paths can share a match key (Windows matches
            // case- and separator-insensitively), and the predicate matches a
            // row for each of them, so every one keeps its own result entry.
            let mut requested_by_match_key: HashMap<String, Vec<String>> =
                HashMap::with_capacity(chunk.len());
            for file_path in chunk {
                let (predicate, mut predicate_args) = media_file_path_predicate(file_path);
                predicates.push(predicate);
                args.append(&mut predicate_args);
                requested_by_match_key
                    .entry(media_file_path_match_key(file_path))
                    .or_default()
                    .push(file_path.clone());
            }
            let where_clause = predicates.join(" OR ");
            let sql = format!(
                "SELECT {}
                 FROM media_files mf {}
                 WHERE {where_clause}",
                F::select_columns(dialect, "NULL", "mf.role"),
                F::source_join()
            );
            for media_file in
                fetch_distinct_media_files::<F>(self.datastore.read_exec(), &sql, &args).await?
            {
                // Attribute each row to the path the caller asked for, using the
                // same equivalence the predicate above matched on.
                if let Some(requested_paths) =
                    requested_by_match_key.get(&media_file_path_match_key(media_file.file_path()))
                {
                    for requested in requested_paths {
                        media_files.push((requested.clone(), media_file.clone()));
                    }
                }
            }
        }
        Ok(media_files)
    }
}

#[async_trait]
impl MediaFileRepository for MediaFileStore {
    async fn score_refresh_page(
        &self,
        selection: &scryer_application::ScoreRefreshSelection,
        after: &str,
    ) -> AppResult<Vec<String>> {
        use scryer_application::ScoreRefreshSelection;
        let (field, ids) = match selection {
            ScoreRefreshSelection::Files(ids) => ("mf.id", ids),
            ScoreRefreshSelection::Titles(ids) => ("mf.title_id", ids),
            ScoreRefreshSelection::Seasons(ids) => ("e.collection_id", ids),
            ScoreRefreshSelection::Episodes(ids) => ("e.id", ids),
        };
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["{}"; ids.len()].join(", ");
        let predicate = live_media_file_predicate(dialect_for_datastore(&self.datastore), "mf");
        let scope = if matches!(
            selection,
            ScoreRefreshSelection::Seasons(_) | ScoreRefreshSelection::Episodes(_)
        ) {
            format!(
                "EXISTS (SELECT 1 FROM file_episode_map fem JOIN episodes e ON e.id = fem.episode_id WHERE fem.file_id = mf.id AND {field} IN ({placeholders}))"
            )
        } else {
            format!("{field} IN ({placeholders})")
        };
        let sql = format!(
            "SELECT mf.id FROM media_files mf WHERE {scope} AND mf.id > {{}} AND {predicate} ORDER BY mf.id LIMIT 100"
        );
        let mut args: Vec<_> = ids.iter().cloned().map(SqlArg::Text).collect();
        args.push(SqlArg::Text(after.to_owned()));
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .into_iter()
            .map(|row| row.text("id"))
            .collect()
    }

    async fn score_evaluation_episode_ids(&self, file: &TitleMediaFile) -> AppResult<Vec<String>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT episode_id FROM file_episode_map WHERE file_id = {} ORDER BY episode_id",
            &[SqlArg::Text(file.id.clone())],
        )
        .await?
        .into_iter()
        .map(|row| row.text("episode_id"))
        .collect()
    }

    async fn get_score_evaluation(
        &self,
        file_id: &str,
    ) -> AppResult<Option<scryer_application::FileScoreEvaluation>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT current_score_evaluation FROM media_files WHERE id = {}",
            &[SqlArg::Text(file_id.to_string())],
        )
        .await
        .map_err(repo_err)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let json = row.opt_text("current_score_evaluation")?;
        json.map(|json| scryer_codec::json::from_str(&json).map_err(repo_err))
            .transpose()
    }

    async fn save_score_evaluation(
        &self,
        file_id: &str,
        title_id: &str,
        evaluation: &scryer_application::FileScoreEvaluation,
    ) -> AppResult<()> {
        let json = scryer_codec::json::to_string(evaluation).map_err(repo_err)?;
        let changed = execute_write(
            &self.datastore,
            "save_score_evaluation",
            "UPDATE media_files SET current_score_evaluation = {} WHERE id = {} AND title_id = {}"
                .to_string(),
            vec![
                SqlArg::Text(json),
                SqlArg::Text(file_id.to_string()),
                SqlArg::Text(title_id.to_string()),
            ],
        )
        .await?;
        if changed != 1 {
            return Err(AppError::not_found_reason(
                crate::error_reasons::MediaFileReason::OwnershipChanged,
                "media file ownership changed",
            ));
        }
        Ok(())
    }

    async fn insert_media_file(&self, input: &InsertMediaFileInput) -> AppResult<String> {
        let id = Id::new().0;
        let args = media_file_insert_args(&self.datastore, input, &id)?;
        let file_path = input.file_path.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "insert_media_file", move |tx| {
            let args = args.clone();
            let file_path = file_path.clone();
            Box::pin(async move {
                insert_media_file_tx(tx, &file_path, &args)
                    .await
                    .map(|(id, _)| id)
            })
        })
        .await
    }

    async fn insert_scanned_media_file_if_missing(
        &self,
        input: &InsertMediaFileInput,
        verified_episode_ids: &[String],
    ) -> AppResult<Option<String>> {
        let id = Id::new().0;
        let args = media_file_insert_args(&self.datastore, input, &id)?;
        let title_id = input.title_id.clone();
        let profile_slot = input.profile_slot.clone();
        let mut episode_ids = verified_episode_ids.to_vec();
        episode_ids.sort_unstable();
        episode_ids.dedup();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "insert_scanned_media_file_if_missing",
            move |tx| {
                let args = args.clone();
                let title_id = title_id.clone();
                let profile_slot = profile_slot.clone();
                let episode_ids = episode_ids.clone();
                Box::pin(async move {
                    let Some(row) = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        INSERT_MEDIA_FILE_IF_MISSING_SQL,
                        &args,
                    )
                    .await?
                    else {
                        return Ok(None);
                    };
                    let file_id = row.text("id")?;
                    for episode_batch in episode_ids.chunks(256) {
                        // The row was inserted just above, so its quality
                        // profile is the input's and the links carry it.
                        let mut args = vec![
                            SqlArg::Text(file_id.clone()),
                            SqlArg::Text(profile_slot.as_str().to_string()),
                            SqlArg::Text(title_id.clone()),
                        ];
                        args.extend(episode_batch.iter().cloned().map(SqlArg::Text));
                        let placeholders = vec!["{}"; episode_batch.len()].join(", ");
                        let linked = SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!(
                                "INSERT INTO file_episode_map (file_id, episode_id, profile_slot)
                                 SELECT {{}}, id, {{}} FROM episodes
                                 WHERE title_id = {{}} AND id IN ({placeholders})"
                            ),
                            &args,
                        )
                        .await?;
                        if linked != episode_batch.len() as u64 {
                            return Err(AppError::Repository(
                                "verified scan episodes changed before the file could be linked"
                                    .into(),
                            ));
                        }
                    }
                    Ok(Some(file_id))
                })
            },
        )
        .await
    }

    async fn attach_arr_evidence_to_scanned_media_files(
        &self,
        title_id: &str,
        files: &[(String, InsertMediaFileInput)],
    ) -> AppResult<Vec<String>> {
        #[derive(serde::Serialize)]
        struct Adoption<'a> {
            file_id: &'a str,
            file_path: &'a str,
            size_bytes: i64,
            scene_name: Option<&'a str>,
            release_group: Option<&'a str>,
            edition: Option<&'a str>,
            source_type: Option<&'a str>,
            quality_label: Option<&'a str>,
            resolution: Option<&'a str>,
            evidence: &'a scryer_application::ArrFileEvidence,
        }
        let rows: Vec<_> = files
            .iter()
            .filter_map(|(id, input)| {
                Some(Adoption {
                    file_id: id,
                    file_path: &input.file_path,
                    size_bytes: input.size_bytes,
                    scene_name: input.scene_name.as_deref(),
                    release_group: input.release_group.as_deref(),
                    edition: input.edition.as_deref(),
                    source_type: input.source_type.as_deref(),
                    quality_label: input.quality_label.as_deref(),
                    resolution: input.resolution.as_deref(),
                    evidence: input.arr_file_evidence.as_deref()?,
                })
            })
            .collect();
        if rows.is_empty() {
            return Ok(Vec::new());
        }

        let (incoming, release_only, full_evidence) = match dialect_for_datastore(&self.datastore) {
            SqlDialect::Sqlite => (
                "SELECT json_extract(value, '$.file_id') AS file_id,
                        json_extract(value, '$.file_path') AS file_path,
                        json_extract(value, '$.size_bytes') AS size_bytes,
                        json_extract(value, '$.scene_name') AS scene_name,
                        json_extract(value, '$.release_group') AS release_group,
                        json_extract(value, '$.edition') AS edition,
                        json_extract(value, '$.source_type') AS source_type,
                        json_extract(value, '$.quality_label') AS quality_label,
                        json_extract(value, '$.resolution') AS resolution,
                        json_extract(value, '$.evidence') AS evidence
                 FROM json_each({})",
                "json_remove(incoming.evidence, '$.media', '$.atmos')",
                "incoming.evidence",
            ),
            SqlDialect::Postgres => (
                "SELECT * FROM jsonb_to_recordset(CAST({} AS jsonb)) AS entry(
                    file_id TEXT, file_path TEXT, size_bytes BIGINT, scene_name TEXT,
                    release_group TEXT, edition TEXT, source_type TEXT, quality_label TEXT,
                    resolution TEXT, evidence JSONB)",
                "(incoming.evidence - 'media' - 'atmos')::text",
                "incoming.evidence::text",
            ),
        };
        let scanned = MediaFileScanStatus::Scanned.code();
        let query = format!(
            "WITH incoming AS ({incoming})
             UPDATE media_files AS media SET
               scene_name = COALESCE(NULLIF(media.scene_name, ''), incoming.scene_name, media.scene_name),
               release_group = COALESCE(NULLIF(media.release_group, ''), incoming.release_group, media.release_group),
               edition = COALESCE(NULLIF(media.edition, ''), incoming.edition, media.edition),
               source_type = COALESCE(NULLIF(media.source_type, ''), incoming.source_type, media.source_type),
               quality_id = COALESCE(NULLIF(media.quality_id, ''), incoming.quality_label, media.quality_id),
               resolution = COALESCE(NULLIF(media.resolution, ''), incoming.resolution, media.resolution),
               arr_file_evidence = CASE
                   WHEN media.scan_status = '{scanned}' OR media.analysis_revision > 0 THEN {release_only}
                   ELSE {full_evidence}
               END
             FROM incoming
             WHERE media.id = incoming.file_id AND media.title_id = {{}}
               AND media.file_path = incoming.file_path AND media.size_bytes = incoming.size_bytes
               AND media.grabbed_release_title IS NULL AND media.indexer_source IS NULL
               AND media.arr_file_evidence IS NULL
             RETURNING id"
        );
        let args = [
            SqlArg::Text(canonical_json_text(&rows)?),
            SqlArg::Text(title_id.to_string()),
        ];
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "attach_arr_evidence_to_scanned_media_files",
            move |tx| {
                let (query, args) = (query.clone(), args.clone());
                Box::pin(async move {
                    SqlRuntime::fetch_all(SqlExec::Tx(tx), &query, &args)
                        .await?
                        .iter()
                        .map(|row| row.text("id"))
                        .collect()
                })
            },
        )
        .await
    }

    async fn attach_release_to_scanned_media_file(
        &self,
        file_id: &str,
        release: &InsertMediaFileInput,
    ) -> AppResult<bool> {
        // The scan names the release after the library file, so the release's
        // own name, group, edition and source win over what the row holds.
        // What the scan could only leave empty is filled.
        let affected = execute_write(
            &self.datastore,
            "attach_release_to_scanned_media_file",
            "UPDATE media_files SET
                acquisition_score = {},
                scoring_log = {},
                release_listing_json = {},
                grabbed_release_title = {},
                grabbed_at = {},
                announced_size_bytes = COALESCE({}, announced_size_bytes),
                scene_name = COALESCE({}, scene_name),
                release_group = COALESCE({}, release_group),
                edition = COALESCE({}, edition),
                source_type = COALESCE({}, source_type),
                quality_id = COALESCE(NULLIF(quality_id, ''), {}),
                resolution = COALESCE(NULLIF(resolution, ''), {}),
                video_codec_parsed = COALESCE(NULLIF(video_codec_parsed, ''), {}),
                audio_codec_parsed = COALESCE(NULLIF(audio_codec_parsed, ''), {}),
                audio_channels_parsed = COALESCE(NULLIF(audio_channels_parsed, ''), {})
             WHERE id = {} AND title_id = {} AND file_path = {}
               AND size_bytes = {} AND profile_slot = {}
               AND acquisition_score IS NULL AND grabbed_release_title IS NULL
               AND indexer_source IS NULL AND release_listing_json IS NULL
               AND arr_file_evidence IS NULL",
            vec![
                SqlArg::OptI32(release.acquisition_score),
                SqlArg::OptText(release.scoring_log.clone()),
                SqlArg::OptText(release.release_listing_json.clone()),
                SqlArg::OptText(release.grabbed_release_title.clone()),
                self.datastore
                    .opt_timestamp_text_arg(release.grabbed_at.as_deref())?,
                SqlArg::OptI64(release.announced_size_bytes),
                SqlArg::OptText(release.scene_name.clone()),
                SqlArg::OptText(release.release_group.clone()),
                SqlArg::OptText(release.edition.clone()),
                SqlArg::OptText(release.source_type.clone()),
                SqlArg::OptText(release.quality_label.clone()),
                SqlArg::OptText(release.resolution.clone()),
                SqlArg::OptText(release.video_codec_parsed.as_ref().map(ToString::to_string)),
                SqlArg::OptText(release.audio_codec_parsed.clone()),
                SqlArg::OptText(release.audio_channels_parsed.clone()),
                SqlArg::Text(file_id.to_string()),
                SqlArg::Text(release.title_id.clone()),
                SqlArg::Text(release.file_path.clone()),
                SqlArg::I64(release.size_bytes),
                SqlArg::Text(release.profile_slot.as_str().to_string()),
            ],
        )
        .await?;
        Ok(affected > 0)
    }

    async fn claim_import_destination(
        &self,
        input: &InsertMediaFileInput,
        associations: &MediaFileAssociations,
        hashes: Option<&scryer_application::location::model::PersistedContentHashes>,
    ) -> AppResult<ClaimedMediaFile> {
        let id = Id::new().0;
        let args = media_file_insert_args(&self.datastore, input, &id)?;
        // What the file was made from is written with the row, in the same
        // transaction; the first argument is the row's id.
        let source_args = input
            .produced_from
            .as_ref()
            .map(|source| media_file_source_insert_args(&self.datastore, source))
            .transpose()?;
        let file_path = input.file_path.clone();
        let input = input.clone();
        let associations = associations.clone();
        let hashes = hashes.cloned();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "claim_import_destination",
            move |tx| {
                let args = args.clone();
                let source_args = source_args.clone();
                let file_path = file_path.clone();
                let input = input.clone();
                let associations = associations.clone();
                let hashes = hashes.clone();
                Box::pin(async move {
                    if let Some(existing) = load_media_file_ownership_tx(tx, &file_path).await? {
                        if !import_destination_ownership_matches(
                            &input,
                            &associations,
                            &existing,
                        ) {
                            return Err(AppError::ManualReconciliationRequired(format!(
                                "import destination {file_path} is cataloged for a different logical import target"
                            )));
                        }
                        reconcile_media_file_associations_tx(
                            tx,
                            &existing.media_file_id,
                            None,
                            &associations,
                        )
                        .await?;
                        // The row now describes the file this import left
                        // at its path: it takes that file's size and
                        // signature, and keeps its stored hash only when
                        // neither changed.
                        clear_hash_unless_unchanged_tx(
                            tx,
                            &existing.media_file_id,
                            input.size_bytes,
                            input.source_signature_scheme.clone(),
                            input.source_signature_value.clone(),
                        )
                        .await?;
                        // A reuse that carries a grab's listing snapshot
                        // overwrites the one an earlier import left; a reuse
                        // without a grab behind it (an adopted or manual
                        // re-import of the same file) keeps the existing
                        // snapshot, which still matches the row's grab facts.
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "UPDATE media_files
                                SET release_listing_json = COALESCE({}, release_listing_json),
                                    size_bytes = {},
                                    source_signature_scheme = {},
                                    source_signature_value = {}
                              WHERE id = {}",
                            &[
                                SqlArg::OptText(input.release_listing_json.clone()),
                                SqlArg::I64(input.size_bytes),
                                SqlArg::OptText(input.source_signature_scheme.clone()),
                                SqlArg::OptText(input.source_signature_value.clone()),
                                SqlArg::Text(existing.media_file_id.clone()),
                            ],
                        )
                        .await?;
                        if let Some(hashes) = &hashes {
                            SqlRuntime::execute(
                                SqlExec::Tx(tx),
                                WRITE_CONTENT_HASHES_SQL,
                                &content_hash_args(&existing.media_file_id, hashes),
                            )
                            .await?;
                        }
                        record_claimed_source_tx(tx, source_args.as_deref(), &existing.media_file_id).await?;
                        return Ok(ClaimedMediaFile {
                            media_file_id: existing.media_file_id,
                            disposition: MediaFileCatalogDisposition::Reused,
                        });
                    }
                    let (file_id, profile_slot) =
                        insert_media_file_tx(tx, &file_path, &args).await?;
                    reconcile_media_file_associations_tx(
                        tx,
                        &file_id,
                        Some(&profile_slot),
                        &associations,
                    )
                    .await?;
                    if let Some(hashes) = &hashes {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            WRITE_CONTENT_HASHES_SQL,
                            &content_hash_args(&file_id, hashes),
                        )
                        .await?;
                    }
                    record_claimed_source_tx(tx, source_args.as_deref(), &file_id).await?;
                    Ok(ClaimedMediaFile {
                        media_file_id: file_id,
                        disposition: MediaFileCatalogDisposition::Created,
                    })
                })
            },
        )
        .await
    }

    async fn link_file_to_episode(&self, file_id: &str, episode_id: &str) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "link_file_to_episode",
            INSERT_FILE_EPISODE_LINK_IF_MISSING_SQL,
            insert_file_episode_link_if_missing_args(file_id, episode_id).to_vec(),
        )
        .await?;
        Ok(())
    }

    async fn replace_file_episode_links(
        &self,
        file_id: &str,
        expected_episode_ids: &[String],
        episode_ids: &[String],
    ) -> AppResult<EpisodeLinkReplacement> {
        let sorted = |ids: &[String]| {
            let mut ids = ids.to_vec();
            ids.sort();
            ids.dedup();
            ids
        };
        let expected_episode_ids = sorted(expected_episode_ids);
        let episode_ids = sorted(episode_ids);
        let dialect = dialect_for_datastore(&self.datastore);
        let file_id = file_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "replace_file_episode_links", move |tx| {
            let file_id = file_id.clone();
            let expected_episode_ids = expected_episode_ids.clone();
            let episode_ids = episode_ids.clone();
            Box::pin(async move {
                replace_file_episode_links_tx(
                    tx,
                    dialect,
                    &file_id,
                    &expected_episode_ids,
                    &episode_ids,
                )
                .await
            })
        })
        .await
    }

    async fn reassign_file_episode_links(
        &self,
        request: &EpisodeFileReassignRequest,
    ) -> AppResult<EpisodeFileReassignOutcome> {
        let mut request = request.clone();
        request.episode_ids.sort();
        request.episode_ids.dedup();
        if request.episode_ids.is_empty() {
            return Err(AppError::Validation(
                "a reassignment needs at least one episode".into(),
            ));
        }
        let dialect = dialect_for_datastore(&self.datastore);
        SqlRuntime::run_in_transaction(&self.datastore, "reassign_file_episode_links", move |tx| {
            let request = request.clone();
            Box::pin(async move { reassign_file_episode_links_tx(tx, dialect, &request).await })
        })
        .await
    }

    async fn restore_file_episode_links(
        &self,
        reassignment: &EpisodeFileReassignment,
    ) -> AppResult<()> {
        let reassignment = reassignment.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "restore_file_episode_links", move |tx| {
            let reassignment = reassignment.clone();
            Box::pin(async move { restore_file_episode_links_tx(tx, &reassignment).await })
        })
        .await
    }

    async fn move_media_file_profile_slot(
        &self,
        request: &MediaFileProfileMoveRequest,
    ) -> AppResult<MediaFileProfileMoveOutcome> {
        if request.from_profile_slot == request.to_profile_slot {
            return Ok(MediaFileProfileMoveOutcome::Stale);
        }
        let request = request.clone();
        let dialect = dialect_for_datastore(&self.datastore);
        SqlRuntime::run_in_transaction(&self.datastore, "move_media_file_profile_slot", move |tx| {
            let request = request.clone();
            Box::pin(async move { move_media_file_profile_slot_tx(tx, dialect, &request).await })
        })
        .await
    }

    async fn restore_media_file_profile_slot(
        &self,
        moved: &MediaFileProfileMove,
    ) -> AppResult<MediaFileProfileRestore> {
        let moved = moved.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "restore_media_file_profile_slot",
            move |tx| {
                let moved = moved.clone();
                Box::pin(async move { restore_media_file_profile_slot_tx(tx, &moved).await })
            },
        )
        .await
    }

    async fn link_file_to_series_movie(
        &self,
        file_id: &str,
        series_movie_link_id: &str,
    ) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "link_file_to_series_movie",
            "INSERT INTO file_series_movie_link_map (file_id, series_movie_link_id)
             VALUES ({}, {})
             ON CONFLICT(file_id, series_movie_link_id) DO NOTHING",
            vec![
                SqlArg::Text(file_id.to_string()),
                SqlArg::Text(series_movie_link_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn list_media_files_for_title(&self, title_id: &str) -> AppResult<Vec<TitleMediaFile>> {
        self.read_media_files_for_title(title_id).await
    }

    async fn list_media_file_summaries_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_application::MediaFileSummary>> {
        self.read_media_files_for_title(title_id).await
    }

    async fn list_film_files_for_title(
        &self,
        title_id: &str,
        series_movie_link_id: Option<&str>,
    ) -> AppResult<Vec<TitleMediaFile>> {
        self.read_film_files_for_title(title_id, series_movie_link_id)
            .await
    }

    async fn list_film_file_summaries_for_title(
        &self,
        title_id: &str,
        series_movie_link_id: Option<&str>,
    ) -> AppResult<Vec<scryer_application::MediaFileSummary>> {
        self.read_film_files_for_title(title_id, series_movie_link_id)
            .await
    }

    async fn title_has_media_files(&self, title_id: &str) -> AppResult<bool> {
        let dialect = dialect_for_datastore(&self.datastore);
        let sql = format!(
            "SELECT 1 AS present
             FROM media_files mf
             WHERE mf.title_id = {{}}
               AND {}
             LIMIT 1",
            live_media_file_predicate(dialect, "mf")
        );
        Ok(SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?
        .is_some())
    }

    async fn list_primary_file_cutoffs_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_application::MediaFileCutoffSummary>> {
        let dialect = dialect_for_datastore(&self.datastore);
        // A file produced from another meets or misses its cutoff by its source.
        let sql = primary_file_cutoffs_sql(
            dialect,
            QualityFacts::Ranked {
                alias: "mf",
                source: "mfs",
            },
        );
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(title_id.to_owned())],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(scryer_application::MediaFileCutoffSummary {
                id: row.text("id")?,
                file_path: row.text("file_path")?,
                original_file_path: row.opt_text("original_file_path")?,
                scene_name: row.opt_text("scene_name")?,
                grabbed_release_title: row.opt_text("grabbed_release_title")?,
                episode_id: row.opt_text("episode_id")?,
                series_movie_link_ids: string_array_from_json_column(
                    row,
                    "series_movie_link_ids_json",
                    "media_files.series_movie_link_ids_json",
                ),
                quality_label: row.opt_text("quality_id")?,
                resolution: row.opt_text("resolution")?,
                created_at: row.timestamp_text("created_at")?,
                profile_slot: scryer_domain::ProfileSlot::from_stored(row.text("profile_slot")?),
            })
        })
        .collect()
    }

    async fn list_media_files_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMediaFile>> {
        self.read_media_files_for_titles(title_ids).await
    }

    async fn list_media_file_summaries_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<scryer_application::MediaFileSummary>> {
        self.read_media_files_for_titles(title_ids).await
    }

    async fn list_media_file_subtitle_facts_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<scryer_application::MediaFileSubtitleFacts>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut files = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            files.extend(
                self.list_media_file_subtitle_facts_statement(SubtitleFactsKey::Title, chunk)
                    .await?,
            );
        }
        Ok(files)
    }

    async fn list_media_file_subtitle_facts_for_files(
        &self,
        _title_ids: &[String],
        media_file_ids: &[String],
    ) -> AppResult<Vec<scryer_application::MediaFileSubtitleFacts>> {
        let (file_ids, per_statement) = self.title_id_statements(media_file_ids);
        let mut files = Vec::new();
        for chunk in file_ids.chunks(per_statement) {
            files.extend(
                self.list_media_file_subtitle_facts_statement(SubtitleFactsKey::File, chunk)
                    .await?,
            );
        }
        Ok(files)
    }

    async fn list_live_media_files_for_episode_ids(
        &self,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeScopedMediaFile>> {
        self.read_live_media_files_for_episode_ids(title_id, episode_ids)
            .await
    }

    async fn list_live_media_file_summaries_for_episode_ids(
        &self,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<Vec<scryer_application::EpisodeScopedMediaFileSummary>> {
        self.read_live_media_files_for_episode_ids(title_id, episode_ids)
            .await
    }

    async fn list_live_media_files_for_titles_episode_ids(
        &self,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<Vec<(String, Vec<EpisodeScopedMediaFile>)>> {
        self.read_live_media_files_for_titles_episode_ids(requests)
            .await
    }

    async fn list_live_media_file_summaries_for_titles_episode_ids(
        &self,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<
        Vec<(
            String,
            Vec<scryer_application::EpisodeScopedMediaFileSummary>,
        )>,
    > {
        self.read_live_media_files_for_titles_episode_ids(requests)
            .await
    }

    async fn list_series_movie_link_ids_with_files_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<String>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT DISTINCT fsmlm.series_movie_link_id
                 FROM media_files mf
                 INNER JOIN file_series_movie_link_map fsmlm ON fsmlm.file_id = mf.id
                 WHERE mf.title_id = {{}}
                   AND {}",
                live_media_file_predicate(dialect, "mf")
            ),
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        rows.iter()
            .map(|row| row.text("series_movie_link_id"))
            .collect()
    }

    async fn list_episode_ids_with_files_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<String>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT DISTINCT fem.episode_id
                 FROM media_files mf
                 INNER JOIN file_episode_map fem ON fem.file_id = mf.id
                 WHERE mf.title_id = {{}}
                   AND {}",
                live_media_file_predicate(dialect, "mf")
            ),
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        rows.iter().map(|row| row.text("episode_id")).collect()
    }

    async fn list_linked_episode_ids_for_title(&self, title_id: &str) -> AppResult<Vec<String>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT DISTINCT fem.episode_id
             FROM media_files mf
             INNER JOIN file_episode_map fem ON fem.file_id = mf.id
             WHERE mf.title_id = {}",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        rows.iter().map(|row| row.text("episode_id")).collect()
    }

    async fn list_series_movie_link_ids_with_files_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut link_ids = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for chunk in title_ids.chunks(per_statement) {
            for link_id in self
                .list_series_movie_link_ids_with_files_for_titles_statement(chunk)
                .await?
            {
                if seen.insert(link_id.clone()) {
                    link_ids.push(link_id);
                }
            }
        }
        Ok(link_ids)
    }

    async fn list_title_media_size_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMediaSizeSummary>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            summaries.extend(
                self.list_title_media_size_summaries_statement(chunk)
                    .await?,
            );
        }
        Ok(summaries)
    }

    async fn list_collection_media_size_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<CollectionMediaSizeSummary>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            summaries.extend(
                self.list_collection_media_size_summaries_statement(chunk)
                    .await?,
            );
        }
        Ok(summaries)
    }

    async fn list_episode_media_size_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<EpisodeMediaSizeSummary>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            summaries.extend(
                self.list_episode_media_size_summaries_statement(chunk)
                    .await?,
            );
        }
        Ok(summaries)
    }

    async fn collection_media_size_bytes(
        &self,
        title_id: &str,
        ordered_path: &str,
    ) -> AppResult<Option<i64>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let total_size_expression = total_size_bytes_sum_expression(dialect, "mf.size_bytes");
        let sql = format!(
            "SELECT {total_size_expression} AS total_size_bytes
               FROM media_files mf
              WHERE mf.title_id = {{}}
                AND mf.file_path = {{}}
                AND mf.size_bytes > 0
                AND {}",
            live_media_file_predicate(dialect, "mf")
        );
        let total = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(ordered_path.to_string()),
            ],
        )
        .await?
        .map(|row| row.i64("total_size_bytes"))
        .transpose()?
        .unwrap_or_default();
        Ok((total > 0).then_some(total))
    }

    /// A title's quality is its lowest-quality primary file; a title with no
    /// primary file falls back to its best additional file. The catalog's
    /// quality sort ranks the same file.
    async fn list_title_quality_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleQualitySummary>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            summaries.extend(self.list_title_quality_summaries_statement(chunk).await?);
        }
        Ok(summaries)
    }

    async fn list_title_movie_media_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMovieMediaSummary>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            summaries.extend(
                self.list_title_movie_media_summaries_statement(chunk)
                    .await?,
            );
        }
        Ok(summaries)
    }

    async fn list_cutoff_unmet_quality_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<CutoffUnmetQualitySummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let dialect = dialect_for_datastore(&self.datastore);
        // A file produced from another ranks by its source, as scoring judges it.
        let ranked = QualityFacts::Ranked {
            alias: "media_files",
            source: "mfs",
        };
        // Each ranked group (an episode, or a movie title, under one quality
        // profile) belongs to one title, so a chunk by title never splits one.
        // Each quality profile's best primary file is its own row: one
        // profile's file never meets or misses another's cutoff.
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            let sql = cutoff_unmet_quality_sql(dialect, ranked, chunk.len());
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                summaries.push(CutoffUnmetQualitySummary {
                    title_id: row.text("title_id")?,
                    episode_id: row.opt_text("episode_id")?,
                    season_number: row.opt_text("season_number")?,
                    episode_number: row.opt_text("episode_number")?,
                    quality_tier: row.text("quality_tier")?,
                    profile_slot: ProfileSlot::from_stored(row.text("profile_slot")?),
                });
            }
        }
        Ok(summaries)
    }

    async fn list_missing_scope_candidates(&self) -> AppResult<MissingScopeCandidates> {
        self.list_missing_scope_candidates_for_title(None).await
    }

    async fn list_missing_scope_candidates_for_title(
        &self,
        title_id: Option<&str>,
    ) -> AppResult<MissingScopeCandidates> {
        self.list_missing_scope_candidates_for_search(title_id, true, true)
            .await
    }

    async fn list_missing_scope_candidates_for_search(
        &self,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        follow_linked_movies: bool,
    ) -> AppResult<MissingScopeCandidates> {
        self.list_missing_scope_candidates_for_slot(
            title_id,
            respect_title_monitoring,
            follow_linked_movies,
            &ProfileSlot::main(),
        )
        .await
    }

    /// The main quality profile's scopes are missing when no main file holds
    /// them, so a title with no added profile reads exactly as before. An
    /// added profile's scopes are read only for titles whose library adds it,
    /// and are missing when no file under that key holds them.
    async fn list_missing_scope_candidates_for_slot(
        &self,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        follow_linked_movies: bool,
        profile_slot: &ProfileSlot,
    ) -> AppResult<MissingScopeCandidates> {
        let dialect = dialect_for_datastore(&self.datastore);
        let title_monitoring = if respect_title_monitoring || title_id.is_none() {
            bool_column_is_true(dialect, "t.monitored")
        } else {
            "1 = 1".to_string()
        };
        // A file awaiting review is still the scope's file: the scope is not
        // missing, and it is searched only as an upgrade below cutoff. Leaving
        // it out made every review-held scope look missing, so each search
        // grabbed a release that import then refused against that same file.
        let live_file = live_media_file_predicate(dialect, "mf");
        let title_filter = if title_id.is_some() {
            "AND t.id = {}"
        } else {
            ""
        };
        let mut args: Vec<SqlArg> = title_id
            .into_iter()
            .map(|id| SqlArg::Text(id.to_string()))
            .collect();
        // Placed after the title filter, so the bound values follow it: the
        // library check, then the file's key.
        let (title_filter, file_slot) = if profile_slot.is_main() {
            (title_filter.to_string(), "''")
        } else {
            args.push(SqlArg::Text(profile_slot.as_str().to_string()));
            args.push(SqlArg::Text(profile_slot.as_str().to_string()));
            (
                format!(
                    "{title_filter}
                AND EXISTS (
                    SELECT 1 FROM library_quality_profile_slots ls
                     WHERE ls.library_id = t.library_id AND ls.profile_slot = {{}}
                )"
                ),
                "{}",
            )
        };
        let title_filter = title_filter.as_str();
        let live_file = format!("{live_file} AND mf.profile_slot = {file_slot}");

        let episode_sql =
            missing_scope_episode_sql(dialect, &title_monitoring, title_filter, &live_file);
        let episodes = SqlRuntime::fetch_all(self.datastore.read_exec(), &episode_sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(MissingEpisodeCandidate {
                    episode_id: row.text("episode_id")?,
                    title_id: row.text("title_id")?,
                    library_id: row.text("library_id")?,
                    title_facet: row.text("facet")?,
                    collection_id: row.opt_text("collection_id")?,
                    season_number: row.opt_text("season_number")?,
                    episode_number: row.opt_text("episode_number")?,
                    air_date: row.opt_text("air_date")?,
                    title_created_at: row.timestamp_text("title_created_at")?,
                })
            })
            .collect::<AppResult<Vec<_>>>()?;

        // Monitored titles with no live primary file at all. Includes episodic
        // titles — the application layer keeps only movie-shaped facets.
        let title_sql = format!(
            "SELECT t.id AS title_id, t.library_id, t.facet, t.min_availability,
                t.first_aired, t.digital_release_date, t.metadata_fetched_at,
                t.movie_release_dates_json, t.created_at
               FROM titles t
              WHERE {}
                {title_filter}
                AND t.deleted_at IS NULL
                AND NOT EXISTS (
                    SELECT 1 FROM media_files mf
                     WHERE mf.title_id = t.id
                       AND mf.role = 'primary'
                       AND {live_file}
                )
              ORDER BY t.id",
            title_monitoring,
        );
        let titles = SqlRuntime::fetch_all(self.datastore.read_exec(), &title_sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(MissingTitleCandidate {
                    title_id: row.text("title_id")?,
                    library_id: row.text("library_id")?,
                    title_facet: row.text("facet")?,
                    min_availability: row.opt_text("min_availability")?,
                    first_aired: row.opt_text("first_aired")?,
                    digital_release_date: row.opt_text("digital_release_date")?,
                    metadata_fetched: row.opt_timestamp("metadata_fetched_at")?.is_some(),
                    movie_release_dates: row
                        .opt_text("movie_release_dates_json")?
                        .map(|value| scryer_codec::json::from_str(&value).map_err(repo_err))
                        .transpose()?,
                    created_at: row.timestamp_text("created_at")?,
                })
            })
            .collect::<AppResult<Vec<_>>>()?;

        // A series movie that shares its file with a monitored movie title
        // follows that title's imports instead of searching.
        let follow_clause = if follow_linked_movies {
            format!(
                "AND NOT EXISTS (
                    SELECT 1 FROM titles film
                     WHERE film.id = sml.linked_movie_title_id
                       AND sml.file_link_state = 'linked'
                       AND {}
                       AND film.deleted_at IS NULL
                )",
                bool_column_is_true(dialect, "film.monitored"),
            )
        } else {
            String::new()
        };
        // Monitored series-movie links with no linked live file (any role, matching
        // list_series_movie_link_ids_with_files_for_title).
        let link_sql = format!(
            "SELECT sml.id AS series_movie_link_id, sml.series_title_id AS title_id,
                    t.library_id, t.facet, sml.continuity_status,
                    me.digital_release_date AS movie_digital_release_date,
                    sml.created_at AS link_created_at
               FROM series_movie_links sml
              INNER JOIN titles t ON t.id = sml.series_title_id
              INNER JOIN movie_entities me ON me.id = sml.movie_entity_id
              WHERE {} AND {}
                {title_filter}
                AND ({} OR {})
                AND t.deleted_at IS NULL
                AND NOT EXISTS (
                    SELECT 1 FROM file_series_movie_link_map fsmlm
                     INNER JOIN media_files mf ON mf.id = fsmlm.file_id
                     WHERE fsmlm.series_movie_link_id = sml.id
                       AND {live_file}
                )
                {follow_clause}
              ORDER BY sml.id",
            bool_column_is_true(dialect, "sml.monitored"),
            title_monitoring,
            bool_column_is_true(dialect, "sml.metadata_active"),
            bool_column_is_true(dialect, "sml.monitoring_override"),
        );
        let series_movie_links =
            SqlRuntime::fetch_all(self.datastore.read_exec(), &link_sql, &args)
                .await?
                .iter()
                .map(|row| {
                    Ok(MissingSeriesMovieLinkCandidate {
                        series_movie_link_id: row.text("series_movie_link_id")?,
                        title_id: row.text("title_id")?,
                        library_id: row.text("library_id")?,
                        title_facet: row.text("facet")?,
                        continuity_status: row.opt_text("continuity_status")?,
                        movie_digital_release_date: row.opt_text("movie_digital_release_date")?,
                        link_created_at: row.timestamp_text("link_created_at")?,
                    })
                })
                .collect::<AppResult<Vec<_>>>()?;

        Ok(MissingScopeCandidates {
            episodes,
            titles,
            series_movie_links,
        })
    }

    async fn list_title_episode_progress_summaries(
        &self,
        title_ids: &[String],
        aired_through: chrono::NaiveDate,
    ) -> AppResult<Vec<TitleEpisodeProgressSummary>> {
        let aired_through = aired_through.format("%Y-%m-%d").to_string();
        let (title_ids, per_statement) = self.episode_progress_title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            summaries.extend(
                self.list_title_episode_progress_summaries_statement(chunk, &aired_through)
                    .await?,
            );
        }
        Ok(summaries)
    }

    async fn list_episode_media_availability(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<EpisodeMediaAvailability>> {
        let (title_ids, per_statement) = self.title_id_statements(title_ids);
        let mut availability = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            availability.extend(
                list_episode_media_availability_query(
                    &self.datastore,
                    EpisodeAvailabilityScope::Titles,
                    chunk,
                )
                .await?,
            );
        }
        Ok(availability)
    }

    async fn list_episode_media_availability_for_episodes(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeMediaAvailability>> {
        // One statement for a list that fits the binds; only a longer list
        // is split.
        let (episode_ids, per_statement) = id_list_statements(
            episode_ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            EPISODE_AVAILABILITY_ID_CHUNK,
        );
        let mut availability = Vec::new();
        for chunk in episode_ids.chunks(per_statement) {
            availability.extend(
                list_episode_media_availability_query(
                    &self.datastore,
                    EpisodeAvailabilityScope::Episodes,
                    chunk,
                )
                .await?,
            );
        }
        Ok(availability)
    }

    async fn list_collection_episode_progress_summaries(
        &self,
        title_ids: &[String],
        aired_through: chrono::NaiveDate,
    ) -> AppResult<Vec<CollectionEpisodeProgressSummary>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }

        let dialect = dialect_for_datastore(&self.datastore);
        let aired_through = aired_through.format("%Y-%m-%d").to_string();
        // A collection belongs to one title, so a chunk by title never splits
        // a group.
        let (title_ids, per_statement) = self.episode_progress_title_id_statements(title_ids);
        let mut summaries = Vec::new();
        for chunk in title_ids.chunks(per_statement) {
            let placeholders = placeholders(chunk.len());
            // The record total counts every episode row so callers can tell "no
            // episodes at all" apart from "only placeholder episodes".
            let episode_rows = episode_progress_rows_sql(
                dialect,
                "e.collection_id",
                "",
                "",
                &format!("e.title_id IN ({placeholders}) AND e.collection_id IS NOT NULL"),
            );
            let sql = format!(
                "SELECT episode.owner_id AS collection_id,
                        {EPISODE_PROGRESS_COUNTS}
                   FROM ({episode_rows}) episode
                  GROUP BY episode.owner_id"
            );
            let mut args = vec![SqlArg::Text(aired_through.clone())];
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                summaries.push(CollectionEpisodeProgressSummary {
                    collection_id: row.text("collection_id")?,
                    owned_episodes: row.i64("owned_episodes")?,
                    monitored_episodes: row.i64("monitored_episodes")?,
                    total_episodes: row.i64("total_episodes")?,
                    episode_records_total: row.i64("episode_records_total")?,
                    episodes_on_disk: row.i64("episodes_on_disk")?,
                    episodes_expected: row.i64("episodes_expected")?,
                    episodes_aired: row.i64("episodes_aired")?,
                });
            }
        }
        Ok(summaries)
    }

    async fn update_media_file_analysis(
        &self,
        file_id: &str,
        analysis: MediaFileAnalysis,
    ) -> AppResult<()> {
        let update =
            media_analysis_update(file_id, analysis, dialect_for_datastore(&self.datastore))?;
        SqlRuntime::run_in_transaction(&self.datastore, "update_media_file_analysis", move |tx| {
            let update = update.clone();
            Box::pin(async move { apply_media_analysis_update_tx(tx, &update).await })
        })
        .await?;
        Ok(())
    }

    async fn update_media_file_analysis_if_unchanged(
        &self,
        expected: &TitleMediaFile,
        analysis: MediaFileAnalysis,
    ) -> AppResult<bool> {
        publish_media_analysis_if_unchanged(&self.datastore, expected, analysis, None).await
    }

    async fn update_media_file_analysis_recording_source(
        &self,
        expected: &TitleMediaFile,
        analysis: MediaFileAnalysis,
        source: &scryer_application::MediaFileSource,
    ) -> AppResult<bool> {
        let source_args = media_file_source_insert_args(&self.datastore, source)?;
        publish_media_analysis_if_unchanged(&self.datastore, expected, analysis, Some(source_args))
            .await
    }

    async fn record_media_file_source(
        &self,
        source: &scryer_application::MediaFileSource,
    ) -> AppResult<bool> {
        let args = media_file_source_insert_args(&self.datastore, source)?;
        let recorded = execute_write(
            &self.datastore,
            "record_media_file_source",
            INSERT_MEDIA_FILE_SOURCE_SQL,
            args,
        )
        .await?;
        Ok(recorded > 0)
    }

    async fn media_file_transcode_record(
        &self,
        media_file_id: &str,
    ) -> AppResult<Option<scryer_application::transcoding::record::TranscodeRecord>> {
        let Some(row) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT transcode_record FROM media_file_sources WHERE media_file_id = {}",
            &[SqlArg::Text(media_file_id.to_string())],
        )
        .await?
        else {
            return Ok(None);
        };
        row.opt_text("transcode_record")?
            .map(|stored| scryer_codec::json::from_str(&stored).map_err(repo_err))
            .transpose()
    }

    async fn list_media_file_sources(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<scryer_application::MediaFileSource>> {
        if file_ids.is_empty() {
            return Ok(Vec::new());
        }
        let (file_ids, per_statement) = self.title_id_statements(file_ids);
        let mut sources = Vec::new();
        for chunk in file_ids.chunks(per_statement) {
            let sql = format!(
                "SELECT {MEDIA_FILE_SOURCE_COLUMNS}, {MEDIA_FILE_SOURCE_FACT_COLUMNS}
                   FROM media_file_sources mfs
                  WHERE mfs.media_file_id IN ({})",
                placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                sources.push(row_to_media_file_source(&row)?);
            }
        }
        Ok(sources)
    }

    async fn list_media_files_produced_from(
        &self,
        title_id: &str,
        kind: scryer_application::MediaFileSourceKind,
        source_file_path: &str,
        size_bytes: i64,
    ) -> AppResult<Vec<(String, String)>> {
        // The title's rows of this size come from the covering
        // (title_id, file_path, size_bytes, id) index; each is joined to its
        // source row by primary key.
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT mf.id, mf.file_path
               FROM media_files mf
               JOIN media_file_sources mfs ON mfs.media_file_id = mf.id
              WHERE mf.title_id = {} AND mf.size_bytes = {}
                AND mfs.kind = {} AND mfs.file_path = {}
              ORDER BY mf.id",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::I64(size_bytes),
                SqlArg::Text(kind.as_str().to_string()),
                SqlArg::Text(source_file_path.to_string()),
            ],
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("id")?, row.text("file_path")?)))
        .collect()
    }

    async fn list_media_files_needing_analysis(
        &self,
        library_id: &str,
        revision: u32,
        retry_before: chrono::DateTime<chrono::Utc>,
        limit: usize,
    ) -> AppResult<Vec<TitleMediaFile>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let query = format!(
            "SELECT {} FROM media_files mf {MEDIA_FILE_SOURCE_JOIN} JOIN titles t ON t.id = mf.title_id
             WHERE t.library_id = {{}} AND mf.analysis_revision < {{}}
               AND (mf.analysis_attempt_revision IS NULL OR mf.analysis_attempt_revision != {{}}
                 OR mf.analysis_attempted_at IS NULL OR mf.analysis_attempted_at <= {{}}
                 OR (mf.analysis_attempt_source IS NOT NULL AND mf.analysis_attempt_source !=
                     CAST(mf.size_bytes AS TEXT) || ':' || COALESCE(mf.source_signature_scheme, '') || ':' || COALESCE(mf.source_signature_value, '')))
             ORDER BY mf.analysis_revision, mf.analysis_attempted_at, mf.id LIMIT {{}}",
            media_file_select_columns(dialect, "NULL", "mf.role"),
        );
        fetch_distinct_media_files(
            self.datastore.read_exec(),
            &query,
            &[
                SqlArg::Text(library_id.to_string()),
                SqlArg::I64(i64::from(revision)),
                SqlArg::I64(i64::from(revision)),
                SqlArg::Text(retry_before.to_rfc3339()),
                SqlArg::I64(limit.min(20) as i64),
            ],
        )
        .await
    }

    async fn record_media_analysis_attempt(
        &self,
        expected: &TitleMediaFile,
        analysis: &MediaFileAnalysis,
    ) -> AppResult<bool> {
        // A failed attempt to choose a different title must not invalidate the
        // saved choice. A reprobe of that saved choice can suspend availability
        // while retaining its metadata and association roles for review.
        let selection_review = expected
            .analysis_details
            .disc
            .as_ref()
            .zip(analysis.details.disc.as_ref())
            .is_some_and(|(saved, inspected)| {
                analysis.details.report.warnings.iter().any(|warning| {
                    match warning.code.as_str() {
                        "disc_selection_review" => saved.selection == inspected.selection,
                        // A title change still inspects the saved episode mappings.
                        "disc_episode_mapping_review" => {
                            saved.selection.episode_mappings == inspected.selection.episode_mappings
                        }
                        _ => false,
                    }
                })
            });
        let json = scryer_codec::json::to_string(analysis)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let attempt_args = vec![
            SqlArg::Text(expected.id.clone()),
            SqlArg::OptBytes(Some(encode_media_analysis(&json)?)),
        ];
        let status = AnalysisAttemptStatus::Probe(analysis.details.report.status)
            .code()
            .to_owned();
        let sql = "UPDATE media_files SET analysis_attempt_revision = {},
                analysis_attempted_at = {}, analysis_attempt_source =
                    CAST(size_bytes AS TEXT) || ':' || COALESCE(source_signature_scheme, '') || ':' || COALESCE(source_signature_value, ''),
                analysis_attempt_status = {}, analysis_attempt_json = NULL,
                scan_status = CASE WHEN {} = 1 THEN {} ELSE scan_status END
             WHERE id = {}";
        let args = vec![
            SqlArg::I64(i64::from(analysis.details.revision)),
            SqlArg::Text(chrono::Utc::now().to_rfc3339()),
            SqlArg::Text(status),
            SqlArg::I64(i64::from(selection_review)),
            SqlArg::Text(MediaFileScanStatus::ReviewRequired.code().to_owned()),
            SqlArg::Text(expected.id.clone()),
        ];
        let dialect = dialect_for_datastore(&self.datastore);
        let query = format!(
            "SELECT {} FROM media_files mf {MEDIA_FILE_SOURCE_JOIN} WHERE mf.id = {{}}{}",
            media_file_select_columns(dialect, "NULL", "mf.role"),
            // Only the file row is locked, as before the source was joined;
            // Postgres refuses to lock the nullable side of an outer join.
            if matches!(dialect, SqlDialect::Postgres) {
                " FOR UPDATE OF mf"
            } else {
                ""
            }
        );
        let expected = expected.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_unchanged_media_analysis_attempt",
            move |tx| {
                let (query, expected, args, attempt_args) = (
                    query.clone(),
                    expected.clone(),
                    args.clone(),
                    attempt_args.clone(),
                );
                Box::pin(async move {
                    let Some(current) = fetch_optional_media_file::<TitleMediaFile>(
                        SqlExec::Tx(tx),
                        &query,
                        &[SqlArg::Text(expected.id.clone())],
                    )
                    .await?
                    else {
                        return Ok(false);
                    };
                    if current.title_id != expected.title_id
                        || current.file_path != expected.file_path
                        || current.size_bytes != expected.size_bytes
                        || current.source_signature_scheme != expected.source_signature_scheme
                        || current.source_signature_value != expected.source_signature_value
                        || current.analysis_details != expected.analysis_details
                    {
                        return Ok(false);
                    }
                    if SqlRuntime::execute(SqlExec::Tx(tx), sql, &args).await? == 0 {
                        return Ok(false);
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        MEDIA_ANALYSIS_ATTEMPT_UPSERT,
                        &attempt_args,
                    )
                    .await?;
                    Ok(true)
                })
            },
        )
        .await
    }

    async fn update_media_file_source_signature(
        &self,
        file_id: &str,
        size_bytes: i64,
        source_signature_scheme: Option<String>,
        source_signature_value: Option<String>,
    ) -> AppResult<()> {
        self.refresh_media_file_source_signature(
            file_id,
            size_bytes,
            source_signature_scheme,
            source_signature_value,
            false,
        )
        .await
    }

    async fn refresh_media_file_source_signature(
        &self,
        file_id: &str,
        size_bytes: i64,
        source_signature_scheme: Option<String>,
        source_signature_value: Option<String>,
        invalidate_full_hashes: bool,
    ) -> AppResult<()> {
        // Without an invalidation the stored hash still goes when the size or
        // signature changes, a signature appearing where there was none
        // included: it describes the file the row described before.
        let invalidation = if invalidate_full_hashes {
            ", full_blake3 = NULL, move_crc = NULL, move_crc_algorithm = NULL, hash_computed_at = NULL, full_hash_mark = NULL"
        } else {
            ""
        };
        let sql = format!(
            "UPDATE media_files SET size_bytes = {{}},
                source_signature_scheme = {{}}, source_signature_value = {{}}{invalidation}
             WHERE id = {{}}"
        );
        let file_id = file_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_media_file_source_signature",
            move |tx| {
                let sql = sql.clone();
                let file_id = file_id.clone();
                let scheme = source_signature_scheme.clone();
                let value = source_signature_value.clone();
                Box::pin(async move {
                    if !invalidate_full_hashes {
                        clear_hash_unless_unchanged_tx(
                            tx,
                            &file_id,
                            size_bytes,
                            scheme.clone(),
                            value.clone(),
                        )
                        .await?;
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &sql,
                        &[
                            SqlArg::I64(size_bytes),
                            SqlArg::OptText(scheme),
                            SqlArg::OptText(value),
                            SqlArg::Text(file_id),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn update_media_file_path(&self, file_id: &str, file_path: &str) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "update_media_file_path",
            "UPDATE media_files SET file_path = {} WHERE id = {}",
            vec![
                SqlArg::Text(file_path.to_string()),
                SqlArg::Text(file_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn media_file_link_volumes(
        &self,
        file_ids: &[String],
    ) -> AppResult<HashMap<String, String>> {
        if file_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let (ids, per_statement) = id_list_statements(
            file_ids,
            1,
            0,
            max_binds(&self.datastore.read_exec()),
            EPISODE_AVAILABILITY_ID_CHUNK,
        );
        let mut volumes = HashMap::new();
        for chunk in ids.chunks(per_statement) {
            let sql = format!(
                "SELECT id, link_volume FROM media_files
                  WHERE link_volume IS NOT NULL AND id IN ({})",
                placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                if let Some(volume) = row.opt_text("link_volume")? {
                    volumes.insert(row.text("id")?, volume);
                }
            }
        }
        Ok(volumes)
    }

    async fn record_media_file_link_volumes(&self, volumes: &[(String, String)]) -> AppResult<()> {
        if volumes.is_empty() {
            return Ok(());
        }
        let volumes = volumes.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_media_file_link_volumes",
            move |tx| {
                let volumes = volumes.clone();
                Box::pin(async move {
                    for (file_id, volume) in volumes {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "UPDATE media_files SET link_volume = {} WHERE id = {}",
                            &[SqlArg::Text(volume), SqlArg::Text(file_id)],
                        )
                        .await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn update_media_file_paths(&self, paths: &[(String, String)]) -> AppResult<()> {
        match paths {
            [] => return Ok(()),
            [(file_id, file_path)] => return self.update_media_file_path(file_id, file_path).await,
            _ => {}
        }
        let paths = paths.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "update_media_file_paths", move |tx| {
            let paths = paths.clone();
            Box::pin(async move {
                for (file_id, file_path) in paths {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE media_files SET file_path = {} WHERE id = {}",
                        &[SqlArg::Text(file_path), SqlArg::Text(file_id)],
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn set_media_file_roles_for_title(
        &self,
        title_id: &str,
        primary_file_id: &str,
        additional_file_ids: &[String],
    ) -> AppResult<()> {
        let mut ids = Vec::with_capacity(additional_file_ids.len() + 1);
        ids.push(primary_file_id.to_string());
        for file_id in additional_file_ids {
            if file_id != primary_file_id && !ids.contains(file_id) {
                ids.push(file_id.clone());
            }
        }

        // Only files of the primary's quality profile take a role here; an id
        // from another quality profile is not updated, fails the count and
        // rolls the whole change back.
        let sql = format!(
            "UPDATE media_files
                SET role = CASE WHEN id = {{}} THEN 'primary' ELSE 'additional' END
              WHERE title_id = {{}}
                AND profile_slot = {PRIMARY_FILE_PROFILE_SLOT_SQL}
                AND id IN ({})",
            placeholders(ids.len())
        );
        let mut args = vec![
            SqlArg::Text(primary_file_id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(primary_file_id.to_string()),
        ];
        args.extend(ids.iter().cloned().map(SqlArg::Text));
        let expected = ids.len() as u64;

        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_media_file_roles_for_title",
            move |tx| {
                let sql = sql.clone();
                let args = args.clone();
                Box::pin(async move {
                    let updated = SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
                    if updated != expected {
                        return Err(AppError::Repository(format!(
                            "expected to update {expected} media file roles, updated {updated}"
                        )));
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn set_media_file_roles_for_episode(
        &self,
        title_id: &str,
        episode_id: &str,
        primary_file_id: &str,
        additional_file_ids: &[String],
    ) -> AppResult<()> {
        let mut ids = Vec::with_capacity(additional_file_ids.len() + 1);
        ids.push(primary_file_id.to_string());
        for file_id in additional_file_ids {
            if file_id != primary_file_id && !ids.contains(file_id) {
                ids.push(file_id.clone());
            }
        }

        let title_id = title_id.to_string();
        let episode_id = episode_id.to_string();
        let primary_file_id = primary_file_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_media_file_roles_for_episode",
            move |tx| {
                let title_id = title_id.clone();
                let episode_id = episode_id.clone();
                let primary_file_id = primary_file_id.clone();
                let ids = ids.clone();
                Box::pin(async move {
                    // Every statement keeps to the primary's quality profile:
                    // an id from another one fails the count, and that
                    // profile's primary keeps its role.
                    let mut candidate_args = vec![
                        SqlArg::Text(episode_id.clone()),
                        SqlArg::Text(primary_file_id.clone()),
                    ];
                    candidate_args.extend(ids.iter().cloned().map(SqlArg::Text));
                    candidate_args.push(SqlArg::Text(title_id.clone()));
                    let updated = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "UPDATE file_episode_map
                                SET role = 'additional'
                              WHERE episode_id = {{}}
                                AND profile_slot = {PRIMARY_FILE_PROFILE_SLOT_SQL}
                                AND file_id IN ({})
                                AND EXISTS (
                                    SELECT 1
                                    FROM media_files mf
                                    WHERE mf.id = file_episode_map.file_id
                                      AND mf.title_id = {{}}
                                )",
                            placeholders(ids.len())
                        ),
                        &candidate_args,
                    )
                    .await?;
                    if updated != ids.len() as u64 {
                        return Err(AppError::Repository(format!(
                            "expected to update {} episode media file roles, updated {updated}",
                            ids.len()
                        )));
                    }

                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "UPDATE file_episode_map
                                SET role = 'additional'
                              WHERE episode_id = {{}}
                                AND profile_slot = {PRIMARY_FILE_PROFILE_SLOT_SQL}
                                AND role = 'primary'"
                        ),
                        &[
                            SqlArg::Text(episode_id.clone()),
                            SqlArg::Text(primary_file_id.clone()),
                        ],
                    )
                    .await?;

                    let promoted = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE file_episode_map
                            SET role = 'primary'
                          WHERE episode_id = {}
                            AND file_id = {}
                            AND EXISTS (
                                SELECT 1
                                FROM media_files mf
                                WHERE mf.id = file_episode_map.file_id
                                  AND mf.title_id = {}
                            )",
                        &[
                            SqlArg::Text(episode_id),
                            SqlArg::Text(primary_file_id.clone()),
                            SqlArg::Text(title_id),
                        ],
                    )
                    .await?;
                    if promoted != 1 {
                        return Err(AppError::Repository(format!(
                            "expected to promote one episode media file, promoted {promoted}: {primary_file_id}"
                        )));
                    }

                    Ok(())
                })
            },
        )
        .await
    }

    async fn set_primary_media_file_for_episodes(
        &self,
        title_id: &str,
        episode_ids: &[String],
        primary_file_id: &str,
    ) -> AppResult<()> {
        // Keeps every statement well under both engines' bind limits.
        const MAX_ROLE_BATCH_EPISODES: usize = 1_000;
        // Each episode's writes touch only that episode's map rows, and
        // (file_id, episode_id) is the key, so the per-episode steps applied
        // to every episode at once end the same.
        let mut episodes = Vec::with_capacity(episode_ids.len());
        for episode_id in episode_ids {
            if !episodes.contains(episode_id) {
                episodes.push(episode_id.clone());
            }
        }
        if episodes.is_empty() {
            return Ok(());
        }
        if episodes.len() > MAX_ROLE_BATCH_EPISODES {
            for episode_id in &episodes {
                self.set_media_file_roles_for_episode(title_id, episode_id, primary_file_id, &[])
                    .await?;
            }
            return Ok(());
        }
        let title_id = title_id.to_string();
        let primary_file_id = primary_file_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_primary_media_file_for_episodes",
            move |tx| {
                let title_id = title_id.clone();
                let primary_file_id = primary_file_id.clone();
                let episodes = episodes.clone();
                Box::pin(async move {
                    let episode_placeholders = placeholders(episodes.len());
                    let episode_args = episodes.iter().cloned().map(SqlArg::Text);
                    let owned_args = || {
                        let mut args = episode_args.clone().collect::<Vec<_>>();
                        args.push(SqlArg::Text(primary_file_id.clone()));
                        args.push(SqlArg::Text(title_id.clone()));
                        args
                    };
                    let updated = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "UPDATE file_episode_map
                                SET role = 'additional'
                              WHERE episode_id IN ({episode_placeholders})
                                AND file_id = {{}}
                                AND EXISTS (
                                    SELECT 1
                                    FROM media_files mf
                                    WHERE mf.id = file_episode_map.file_id
                                      AND mf.title_id = {{}}
                                )"
                        ),
                        &owned_args(),
                    )
                    .await?;
                    if updated != episodes.len() as u64 {
                        return Err(AppError::Repository(format!(
                            "expected to update {} episode media file roles, updated {updated}",
                            episodes.len()
                        )));
                    }

                    // Only the primary's own quality profile steps down;
                    // another quality profile's primary keeps its role.
                    let mut demote_args = episode_args.clone().collect::<Vec<_>>();
                    demote_args.push(SqlArg::Text(primary_file_id.clone()));
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "UPDATE file_episode_map
                                SET role = 'additional'
                              WHERE episode_id IN ({episode_placeholders})
                                AND profile_slot = {PRIMARY_FILE_PROFILE_SLOT_SQL}
                                AND role = 'primary'"
                        ),
                        &demote_args,
                    )
                    .await?;

                    let promoted = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "UPDATE file_episode_map
                                SET role = 'primary'
                              WHERE episode_id IN ({episode_placeholders})
                                AND file_id = {{}}
                                AND EXISTS (
                                    SELECT 1
                                    FROM media_files mf
                                    WHERE mf.id = file_episode_map.file_id
                                      AND mf.title_id = {{}}
                                )"
                        ),
                        &owned_args(),
                    )
                    .await?;
                    if promoted != episodes.len() as u64 {
                        return Err(AppError::Repository(format!(
                            "expected to promote {} episode media file links, promoted {promoted}: {primary_file_id}",
                            episodes.len()
                        )));
                    }

                    Ok(())
                })
            },
        )
        .await
    }

    async fn replace_media_file_for_upgrade(
        &self,
        old_file_id: &str,
        replacement_file_id: &str,
        replacement_file_path: &str,
        superseded_file_ids: &[String],
    ) -> AppResult<()> {
        let old_file_id = old_file_id.to_string();
        let replacement_file_id = replacement_file_id.to_string();
        let replacement_file_path = replacement_file_path.to_string();
        // The old file and every other file the upgrade replaces. One
        // upgrade replaces the few files of one release's episodes.
        let mut replaced_file_ids = vec![old_file_id.clone()];
        for file_id in superseded_file_ids {
            if *file_id != replacement_file_id && !replaced_file_ids.contains(file_id) {
                replaced_file_ids.push(file_id.clone());
            }
        }

        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_media_file_for_upgrade",
            move |tx| {
                let old_file_id = old_file_id.clone();
                let replacement_file_id = replacement_file_id.clone();
                let replacement_file_path = replacement_file_path.clone();
                let replaced_file_ids = replaced_file_ids.clone();
                Box::pin(async move {
                    // A replacement takes over only within its own quality
                    // profile; one for another quality profile is refused
                    // before the old row is touched.
                    let profile_slots = SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        "SELECT profile_slot FROM media_files WHERE id IN ({}, {})",
                        &[
                            SqlArg::Text(old_file_id.clone()),
                            SqlArg::Text(replacement_file_id.clone()),
                        ],
                    )
                    .await?
                    .iter()
                    .map(|row| row.text("profile_slot"))
                    .collect::<AppResult<Vec<_>>>()?;
                    if profile_slots.len() == 2 && profile_slots[0] != profile_slots[1] {
                        return Err(AppError::validation_refused(
                            scryer_application::error_reasons::profile_slots::ProfileSlotsReason::ReplacementOtherProfile,
                            "A file replaces only a file kept for the same quality profile.",
                        ));
                    }
                    // The replacement inherits the replaced file's role, here
                    // in the swap; it was recorded as additional until now.
                    let old_role = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT role FROM media_files WHERE id = {}",
                        &[SqlArg::Text(old_file_id.clone())],
                    )
                    .await?
                    .map(|row| row.text("role"))
                    .transpose()?
                    .unwrap_or_else(|| MediaFileRole::Additional.as_str().to_string());
                    // The episodes the replacement takes over: each one it is
                    // linked to in the same quality profile whose primary is a
                    // file this upgrade replaces. Read before the old row and
                    // its links go.
                    let mut primary_args = vec![SqlArg::Text(replacement_file_id.clone())];
                    primary_args.extend(replaced_file_ids.iter().cloned().map(SqlArg::Text));
                    let mut primary_episode_ids = SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        &format!(
                            "SELECT replaced_link.episode_id
                               FROM file_episode_map replaced_link
                               INNER JOIN file_episode_map replacement_link
                                       ON replacement_link.episode_id = replaced_link.episode_id
                                      AND replacement_link.profile_slot = replaced_link.profile_slot
                                      AND replacement_link.file_id = {{}}
                              WHERE replaced_link.file_id IN ({})
                                AND replaced_link.role = 'primary'",
                            placeholders(replaced_file_ids.len())
                        ),
                        &primary_args,
                    )
                    .await?
                    .iter()
                    .map(|row| row.text("episode_id"))
                    .collect::<AppResult<Vec<_>>>()?;
                    // An episode the replacement also covers that has no
                    // other file in its quality profile is filled by this
                    // import, so the replacement is primary there too, as a
                    // fresh import would be. One that has files but no
                    // primary, a replaced additional file's included, is left
                    // so: only the operator promotes a file there.
                    let empty_episode_ids = SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        "SELECT replacement_link.episode_id
                           FROM file_episode_map replacement_link
                          WHERE replacement_link.file_id = {}
                            AND NOT EXISTS (
                                SELECT 1 FROM file_episode_map other_link
                                 WHERE other_link.episode_id = replacement_link.episode_id
                                   AND other_link.profile_slot = replacement_link.profile_slot
                                   AND other_link.file_id <> replacement_link.file_id
                            )",
                        &[SqlArg::Text(replacement_file_id.clone())],
                    )
                    .await?
                    .iter()
                    .map(|row| row.text("episode_id"))
                    .collect::<AppResult<Vec<_>>>()?;
                    primary_episode_ids.extend(empty_episode_ids);
                    primary_episode_ids.sort();
                    primary_episode_ids.dedup();

                    // The other replaced files step down for those episodes
                    // first: one primary per episode and quality profile is a
                    // unique index. They keep their role for any episode the
                    // replacement does not hold.
                    let superseded = replaced_file_ids
                        .iter()
                        .filter(|file_id| **file_id != old_file_id)
                        .cloned()
                        .collect::<Vec<_>>();
                    if !superseded.is_empty() && !primary_episode_ids.is_empty() {
                        let mut demote_args = superseded
                            .iter()
                            .cloned()
                            .map(SqlArg::Text)
                            .collect::<Vec<_>>();
                        demote_args.extend(primary_episode_ids.iter().cloned().map(SqlArg::Text));
                        demote_args.push(SqlArg::Text(replacement_file_id.clone()));
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!(
                                "UPDATE file_episode_map
                                    SET role = 'additional'
                                  WHERE file_id IN ({})
                                    AND episode_id IN ({})
                                    AND role = 'primary'
                                    AND profile_slot = {PRIMARY_FILE_PROFILE_SLOT_SQL}",
                                placeholders(superseded.len()),
                                placeholders(primary_episode_ids.len())
                            ),
                            &demote_args,
                        )
                        .await?;
                    }

                    let deleted = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "DELETE FROM media_files
                              WHERE id = {{}}
                                AND profile_slot = {PRIMARY_FILE_PROFILE_SLOT_SQL}"
                        ),
                        &[
                            SqlArg::Text(old_file_id.clone()),
                            SqlArg::Text(replacement_file_id.clone()),
                        ],
                    )
                    .await?;
                    if deleted != 1 {
                        return Err(AppError::Repository(format!(
                            "expected to delete one old media file during upgrade replacement, deleted {deleted}: {old_file_id}"
                        )));
                    }

                    if !primary_episode_ids.is_empty() {
                        let mut transfer_args = vec![SqlArg::Text(replacement_file_id.clone())];
                        transfer_args
                            .extend(primary_episode_ids.iter().cloned().map(SqlArg::Text));
                        let transferred = SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!(
                                "UPDATE file_episode_map
                                    SET role = 'primary'
                                  WHERE file_id = {{}}
                                    AND episode_id IN ({})",
                                placeholders(primary_episode_ids.len())
                            ),
                            &transfer_args,
                        )
                        .await?;
                        if transferred != primary_episode_ids.len() as u64 {
                            return Err(AppError::Repository(format!(
                                "expected to transfer {} episode primary roles, transferred {transferred}: {replacement_file_id}",
                                primary_episode_ids.len()
                            )));
                        }
                    }

                    // A replacement that is primary for an episode carries the
                    // primary title role too, as a fresh import into that
                    // episode would.
                    let replacement_role = if primary_episode_ids.is_empty() {
                        old_role
                    } else {
                        MediaFileRole::Primary.as_str().to_string()
                    };
                    let updated = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE media_files SET file_path = {}, role = {} WHERE id = {}",
                        &[
                            SqlArg::Text(replacement_file_path),
                            SqlArg::Text(replacement_role),
                            SqlArg::Text(replacement_file_id.clone()),
                        ],
                    )
                    .await?;
                    if updated != 1 {
                        return Err(AppError::Repository(format!(
                            "expected to update one replacement media file during upgrade replacement, updated {updated}: {replacement_file_id}"
                        )));
                    }

                    Ok(())
                })
            },
        )
        .await
    }

    async fn mark_scan_failed(&self, file_id: &str, error: &str) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "mark_scan_failed",
            "UPDATE media_files SET scan_status = {}, scan_error = {} WHERE id = {}",
            vec![
                SqlArg::Text(MediaFileScanStatus::ScanFailed.code().to_owned()),
                SqlArg::Text(error.to_string()),
                SqlArg::Text(file_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn get_media_file_by_id(&self, file_id: &str) -> AppResult<Option<TitleMediaFile>> {
        self.read_media_file_by_id(file_id).await
    }

    async fn get_media_file_summary_by_id(
        &self,
        file_id: &str,
    ) -> AppResult<Option<scryer_application::MediaFileSummary>> {
        self.read_media_file_by_id(file_id).await
    }

    async fn list_media_files_by_ids(&self, file_ids: &[String]) -> AppResult<Vec<TitleMediaFile>> {
        self.read_media_files_by_ids(file_ids).await
    }

    async fn list_media_file_summaries_by_ids(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<scryer_application::MediaFileSummary>> {
        self.read_media_files_by_ids(file_ids).await
    }

    async fn list_media_file_title_ids(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        if file_ids.is_empty() {
            return Ok(Vec::new());
        }
        // Same id space and no liveness filter, as `get_media_file_by_id`.
        let (file_ids, per_statement) = self.title_id_statements(file_ids);
        let mut owners = Vec::with_capacity(file_ids.len());
        for chunk in file_ids.chunks(per_statement) {
            let sql = format!(
                "SELECT mf.id, mf.title_id FROM media_files mf WHERE mf.id IN ({})",
                placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                owners.push((row.text("id")?, row.text("title_id")?));
            }
        }
        Ok(owners)
    }

    async fn library_media_files_page(
        &self,
        request: &scryer_application::LibraryMediaFilePageRequest,
    ) -> AppResult<scryer_application::LibraryMediaFilePage> {
        super::library_media_file_page::page(&self.datastore, request).await
    }

    async fn library_media_file_filter_options(
        &self,
        scope: &scryer_application::LibraryMediaFileScope,
        limit: usize,
    ) -> AppResult<scryer_application::LibraryMediaFileFilterOptions> {
        super::library_media_file_page::filter_options(&self.datastore, scope, limit).await
    }

    async fn list_media_file_episode_ids(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        if file_ids.is_empty() {
            return Ok(Vec::new());
        }
        let (file_ids, per_statement) = self.title_id_statements(file_ids);
        let mut links = Vec::with_capacity(file_ids.len());
        for chunk in file_ids.chunks(per_statement) {
            let sql = format!(
                "SELECT fem.file_id, fem.episode_id FROM file_episode_map fem
                  WHERE fem.file_id IN ({})",
                placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                links.push((row.text("file_id")?, row.text("episode_id")?));
            }
        }
        Ok(links)
    }

    async fn list_media_file_paths(&self, file_ids: &[String]) -> AppResult<Vec<(String, String)>> {
        if file_ids.is_empty() {
            return Ok(Vec::new());
        }
        // Same id space and no liveness filter, as `get_media_file_by_id`.
        let (file_ids, per_statement) = self.title_id_statements(file_ids);
        let mut paths = Vec::with_capacity(file_ids.len());
        for chunk in file_ids.chunks(per_statement) {
            let sql = format!(
                "SELECT mf.id, mf.file_path FROM media_files mf WHERE mf.id IN ({})",
                placeholders(chunk.len())
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                paths.push((row.text("id")?, row.text("file_path")?));
            }
        }
        Ok(paths)
    }

    async fn list_title_media_file_paths_of_size(
        &self,
        title_id: &str,
        size_bytes: i64,
    ) -> AppResult<Vec<(String, String)>> {
        let dialect = dialect_for_datastore(&self.datastore);
        let sql = format!(
            "SELECT mf.id, mf.file_path
             FROM media_files mf
             WHERE mf.title_id = {{}}
               AND mf.size_bytes = {{}}
               AND {}",
            live_media_file_predicate(dialect, "mf")
        );
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(title_id.to_string()), SqlArg::I64(size_bytes)],
        )
        .await?
        .into_iter()
        .map(|row| Ok((row.text("id")?, row.text("file_path")?)))
        .collect()
    }

    async fn get_media_file_by_path(&self, file_path: &str) -> AppResult<Option<TitleMediaFile>> {
        self.read_media_file_by_path(file_path).await
    }

    async fn get_media_file_summary_by_path(
        &self,
        file_path: &str,
    ) -> AppResult<Option<scryer_application::MediaFileSummary>> {
        self.read_media_file_by_path(file_path).await
    }

    async fn list_media_files_by_paths(
        &self,
        file_paths: &[String],
    ) -> AppResult<Vec<(String, TitleMediaFile)>> {
        self.read_media_files_by_paths(file_paths).await
    }

    async fn list_media_file_summaries_by_paths(
        &self,
        file_paths: &[String],
    ) -> AppResult<Vec<(String, scryer_application::MediaFileSummary)>> {
        self.read_media_files_by_paths(file_paths).await
    }

    async fn delete_media_file(&self, file_id: &str) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "delete_media_file",
            "DELETE FROM media_files WHERE id = {}",
            vec![SqlArg::Text(file_id.to_string())],
        )
        .await?;
        Ok(())
    }

    async fn list_media_files_missing_full_hash(
        &self,
        after_id: Option<&str>,
        limit: u32,
    ) -> AppResult<Vec<MediaFileHashCandidate>> {
        // `full_blake3 IS NULL` is exactly migration 0205's partial index
        // (`idx_media_files_full_hash_missing`), and ordering by id keeps the
        // cursor a single opaque value that survives a restart.
        //
        // A library with the backfill turned off is left out here, so the job
        // never learns of its files and never touches its disks. Its title
        // check is a primary-key lookup per queued row. A title without a
        // library belongs to its facet's default library, as everywhere else.
        let mut sql = String::from(
            "SELECT mf.id, mf.title_id, mf.file_path, mf.size_bytes
               FROM media_files mf
              WHERE mf.full_blake3 IS NULL
                AND NOT EXISTS (
                    SELECT 1
                      FROM titles t
                      JOIN libraries l
                        ON l.id = COALESCE(
                               t.library_id,
                               CASE t.facet
                                   WHEN 'movie' THEN 'movie_default_library'
                                   WHEN 'series' THEN 'series_default_library'
                                   WHEN 'anime' THEN 'anime_default_library'
                                   ELSE 'movie_default_library'
                               END
                           )
                     WHERE t.id = mf.title_id
                       AND l.full_hash_backfill_enabled = {}
                )",
        );
        let mut args = vec![SqlArg::Bool(false)];
        if let Some(after_id) = after_id {
            sql.push_str(" AND mf.id > {}");
            args.push(SqlArg::Text(after_id.to_string()));
        }
        sql.push_str(" ORDER BY mf.id LIMIT {}");
        args.push(SqlArg::I64(i64::from(limit)));

        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(MediaFileHashCandidate {
                    id: row.text("id")?,
                    title_id: row.text("title_id")?,
                    file_path: row.text("file_path")?,
                    size_bytes: row.i64("size_bytes")?,
                })
            })
            .collect()
    }

    async fn update_media_file_content_hashes(
        &self,
        file_id: &str,
        hashes: &scryer_application::location::model::PersistedContentHashes,
    ) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "update_media_file_content_hashes",
            WRITE_CONTENT_HASHES_SQL,
            content_hash_args(file_id, hashes),
        )
        .await?;
        Ok(())
    }

    async fn update_media_file_content_hashes_if_unchanged(
        &self,
        expected: &TitleMediaFile,
        hashes: &scryer_application::location::model::PersistedContentHashes,
    ) -> AppResult<bool> {
        let affected = execute_write(
            &self.datastore,
            "publish_unchanged_media_file_hashes",
            "UPDATE media_files SET full_blake3 = {}, move_crc = {},
                move_crc_algorithm = {}, hash_computed_at = {}, full_hash_mark = {}
             WHERE id = {} AND title_id = {} AND file_path = {} AND size_bytes = {}
               AND COALESCE(source_signature_scheme, '') = {}
               AND COALESCE(source_signature_value, '') = {}
               AND full_blake3 IS NULL AND full_hash_mark IS NULL",
            vec![
                SqlArg::Text(hashes.full_blake3.clone()),
                SqlArg::OptText(hashes.move_crc.map(|crc| crc.to_string())),
                SqlArg::OptText(
                    hashes
                        .crc_algorithm
                        .map(|algorithm| algorithm.as_str().to_string()),
                ),
                SqlArg::OptTimestamp(hashes.hash_computed_at),
                SqlArg::OptText(hashes.mark.clone()),
                SqlArg::Text(expected.id.clone()),
                SqlArg::Text(expected.title_id.clone()),
                SqlArg::Text(expected.file_path.clone()),
                SqlArg::I64(expected.size_bytes),
                SqlArg::Text(expected.source_signature_scheme.clone().unwrap_or_default()),
                SqlArg::Text(expected.source_signature_value.clone().unwrap_or_default()),
            ],
        )
        .await?;
        Ok(affected > 0)
    }

    async fn clear_media_file_content_hashes(&self, file_id: &str) -> AppResult<bool> {
        // The `full_blake3 IS NOT NULL` guard makes this a no-op write for the
        // overwhelmingly common case (a scan re-seeing an already-unhashed
        // file) and makes the returned flag mean "this file just re-entered the
        // backfill queue".
        let affected = execute_write(
            &self.datastore,
            "clear_media_file_content_hashes",
            "UPDATE media_files SET
                full_blake3 = NULL,
                move_crc = NULL,
                move_crc_algorithm = NULL,
                hash_computed_at = NULL,
                full_hash_mark = NULL
             WHERE id = {} AND full_blake3 IS NOT NULL",
            vec![SqlArg::Text(file_id.to_string())],
        )
        .await?;
        Ok(affected > 0)
    }

    async fn stored_media_file_full_hash(
        &self,
        row: &scryer_application::disk::HashRow,
    ) -> AppResult<Option<scryer_application::location::model::PersistedContentHashes>> {
        let (filter, args) = hash_row_filter(row);
        let sql = format!(
            "SELECT full_blake3, move_crc, move_crc_algorithm, hash_computed_at, full_hash_mark
             FROM media_files WHERE {filter} AND full_blake3 IS NOT NULL
             LIMIT 1"
        );
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        match rows.first() {
            Some(found) => row_to_persisted_content_hashes(found),
            None => Ok(None),
        }
    }

    async fn record_media_file_full_hash(
        &self,
        row: &scryer_application::disk::HashRow,
        size_bytes: i64,
        hashes: &scryer_application::location::model::PersistedContentHashes,
    ) -> AppResult<bool> {
        let (filter, row_args) = hash_row_filter(row);
        let mut args = vec![
            SqlArg::Text(hashes.full_blake3.clone()),
            SqlArg::OptText(hashes.move_crc.map(|crc| crc.to_string())),
            SqlArg::OptText(
                hashes
                    .crc_algorithm
                    .map(|algorithm| algorithm.as_str().to_string()),
            ),
            SqlArg::OptTimestamp(hashes.hash_computed_at),
            SqlArg::OptText(hashes.mark.clone()),
        ];
        args.extend(row_args);
        args.push(SqlArg::I64(size_bytes));
        let affected = execute_write(
            &self.datastore,
            "record_media_file_full_hash",
            &format!(
                "UPDATE media_files SET full_blake3 = {{}}, move_crc = {{}},
                    move_crc_algorithm = {{}}, hash_computed_at = {{}}, full_hash_mark = {{}}
                 WHERE {filter} AND size_bytes = {{}}"
            ),
            args,
        )
        .await?;
        Ok(affected > 0)
    }

    async fn restore_media_file_acquisition_metadata(
        &self,
        file_id: &str,
        snapshot: &scryer_application::recycle_bin::RecycledMediaRowSnapshot,
    ) -> AppResult<bool> {
        // COALESCE keeps whatever the rescan already established; the snapshot
        // only fills columns the recreated row left empty.
        let affected = execute_write(
            &self.datastore,
            "restore_media_file_acquisition_metadata",
            "UPDATE media_files SET
                acquisition_score = COALESCE(acquisition_score, {}),
                scoring_log = COALESCE(scoring_log, {}),
                announced_size_bytes = COALESCE(announced_size_bytes, {}),
                scene_name = COALESCE(scene_name, {}),
                release_group = COALESCE(release_group, {}),
                indexer_source = COALESCE(indexer_source, {}),
                grabbed_release_title = COALESCE(grabbed_release_title, {}),
                grabbed_at = COALESCE(grabbed_at, {}),
                edition = COALESCE(edition, {}),
                release_hash = COALESCE(release_hash, {}),
                release_listing_json = COALESCE(release_listing_json, {})
             WHERE id = {}",
            vec![
                SqlArg::OptI32(snapshot.acquisition_score),
                SqlArg::OptText(snapshot.scoring_log.clone()),
                SqlArg::OptI64(snapshot.announced_size_bytes),
                SqlArg::OptText(snapshot.scene_name.clone()),
                SqlArg::OptText(snapshot.release_group.clone()),
                SqlArg::OptText(snapshot.indexer_source.clone()),
                SqlArg::OptText(snapshot.grabbed_release_title.clone()),
                self.datastore
                    .opt_timestamp_text_arg(snapshot.grabbed_at.as_deref())?,
                SqlArg::OptText(snapshot.edition.clone()),
                SqlArg::OptText(snapshot.release_hash.clone()),
                SqlArg::OptText(snapshot.release_listing_json.clone()),
                SqlArg::Text(file_id.to_string()),
            ],
        )
        .await?;
        Ok(affected > 0)
    }
}

/// Paths per batched lookup. Windows spends two binds per path, so the chunk
/// stays well under sqlite's historical 999-variable ceiling.
const MEDIA_FILE_PATH_LOOKUP_CHUNK: usize = 400;

/// Episode ids per availability lookup, one bind each, under sqlite's
/// historical 999-variable ceiling.
const EPISODE_AVAILABILITY_ID_CHUNK: usize = 900;

/// Which column the ids handed to [`list_episode_media_availability_query`]
/// name.
#[derive(Clone, Copy)]
enum EpisodeAvailabilityScope {
    /// Every episode of these titles.
    Titles,
    /// Exactly these episodes.
    Episodes,
}

/// Each requested episode's availability, read from its best file. The scope
/// only decides which episodes are requested; an episode's answer is the same
/// whichever way it was asked for.
async fn list_episode_media_availability_query(
    datastore: &StoreDatastore,
    scope: EpisodeAvailabilityScope,
    ids: &[String],
) -> AppResult<Vec<EpisodeMediaAvailability>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let dialect = dialect_for_datastore(datastore);
    let placeholders = placeholders(ids.len());
    let requested_column = match scope {
        EpisodeAvailabilityScope::Titles => "title_id",
        EpisodeAvailabilityScope::Episodes => "id",
    };
    let review_required = MediaFileScanStatus::ReviewRequired.code();
    let sql = format!(
        "WITH requested_episodes AS (
            SELECT id, title_id, monitored
            FROM episodes
            WHERE {requested_column} IN ({placeholders})
         ), ranked_availability_files AS (
            SELECT fem.episode_id,
                   mf.scan_status,
                   mf.video_width,
                   mf.video_height,
                   mf.quality_id,
                   mf.resolution,
                   ROW_NUMBER() OVER (
                       PARTITION BY fem.episode_id
                       ORDER BY CASE WHEN mf.scan_status = '{review_required}' THEN 1 ELSE 0 END,
                                CASE WHEN fem.role = 'primary' THEN 0 ELSE 1 END,
                                CASE WHEN fem.profile_slot = '' THEN 0 ELSE 1 END,
                                CASE WHEN fem.role = 'primary' THEN 0 ELSE mf.size_bytes END DESC,
                                mf.created_at DESC,
                                mf.id DESC
                   ) AS row_number
            FROM file_episode_map fem
            INNER JOIN requested_episodes e ON e.id = fem.episode_id
            INNER JOIN media_files mf ON mf.id = fem.file_id
            WHERE {} AND fem.role IN ('primary', 'additional')
         )
         SELECT e.title_id,
                e.id AS episode_id,
                e.monitored,
                availability_file.scan_status,
                availability_file.video_width,
                availability_file.video_height,
                availability_file.quality_id,
                availability_file.resolution
         FROM requested_episodes e
         LEFT JOIN ranked_availability_files availability_file
           ON availability_file.episode_id = e.id AND availability_file.row_number = 1",
        live_media_file_predicate(dialect, "mf"),
    );
    let args = ids.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
    SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args)
        .await?
        .iter()
        .map(|row| {
            let scan_status = row.opt_text("scan_status")?;
            let state = match scan_status.map(MediaFileScanStatus::from_stored) {
                Some(MediaFileScanStatus::Imported) => EpisodeMediaAvailabilityState::PendingScan,
                Some(MediaFileScanStatus::ScanFailed) => EpisodeMediaAvailabilityState::ScanFailed,
                Some(MediaFileScanStatus::ReviewRequired) => {
                    EpisodeMediaAvailabilityState::ReviewRequired
                }
                // A status this build does not know reads as available, as
                // every other status does.
                Some(
                    MediaFileScanStatus::Pending
                    | MediaFileScanStatus::Scanned
                    | MediaFileScanStatus::Other(_),
                ) => EpisodeMediaAvailabilityState::Available,
                None if row.bool("monitored")? => EpisodeMediaAvailabilityState::Missing,
                None => EpisodeMediaAvailabilityState::Unmonitored,
            };
            let primary_quality_label = if state == EpisodeMediaAvailabilityState::Available {
                let quality_label = row.opt_text("quality_id")?;
                let resolution = row.opt_text("resolution")?;
                derive_primary_quality_label(
                    row.opt_i32("video_width")?,
                    row.opt_i32("video_height")?,
                    quality_label.as_deref(),
                    resolution.as_deref(),
                )
            } else {
                None
            };
            Ok(EpisodeMediaAvailability {
                title_id: row.text("title_id")?,
                episode_id: row.text("episode_id")?,
                state,
                primary_quality_label,
            })
        })
        .collect()
}

/// The key two paths share when [`media_file_path_predicate`] treats them as
/// the same file, used to attribute batched rows back to a requested path.
fn media_file_path_match_key(file_path: &str) -> String {
    #[cfg(windows)]
    {
        if file_path.starts_with("scryer-path-v1:") {
            return file_path.to_string();
        }
        normalize_windows_plain_media_file_path_lookup(file_path)
    }
    #[cfg(not(windows))]
    {
        file_path.to_string()
    }
}

/// The `WHERE` fragment matching one stored media-file path, with its binds.
fn media_file_path_predicate(file_path: &str) -> (String, Vec<SqlArg>) {
    #[cfg(windows)]
    {
        if file_path.starts_with("scryer-path-v1:") {
            return (
                "mf.file_path = {}".to_string(),
                vec![SqlArg::Text(file_path.to_string())],
            );
        }
        let normalized_path = normalize_windows_plain_media_file_path_lookup(file_path);
        (
            "(
                mf.file_path = {}
                OR (
                    mf.file_path NOT LIKE 'scryer-path-v1:%'
                    AND lower(replace(mf.file_path, '/', '\\')) = {}
                )
            )"
            .to_string(),
            vec![
                SqlArg::Text(file_path.to_string()),
                SqlArg::Text(normalized_path),
            ],
        )
    }
    #[cfg(not(windows))]
    {
        (
            "mf.file_path = {}".to_string(),
            vec![SqlArg::Text(file_path.to_string())],
        )
    }
}

#[cfg(windows)]
fn normalize_windows_plain_media_file_path_lookup(file_path: &str) -> String {
    file_path.replace('/', "\\").to_lowercase()
}

fn dialect_for_datastore(datastore: &StoreDatastore) -> SqlDialect {
    match datastore {
        StoreDatastore::Sqlite { .. } => SqlDialect::Sqlite,
        StoreDatastore::Postgres { .. } => SqlDialect::Postgres,
    }
}

/// The predicate that keeps a media file row out of reads while it sits in
/// the recycle bin or is an upgrade replacement, for `alias`.
pub(crate) fn live_media_file_predicate_for(datastore: &StoreDatastore, alias: &str) -> String {
    live_media_file_predicate(dialect_for_datastore(datastore), alias)
}

fn placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

fn live_media_file_predicate(dialect: SqlDialect, alias: &str) -> String {
    match dialect {
        SqlDialect::Sqlite => format!(
            "(instr({alias}.file_path, '{RECYCLE_BIN_PATH_SEGMENT}') = 0
              AND instr({alias}.file_path, '/{UPGRADE_REPLACEMENT_PREFIX}') = 0
              AND instr({alias}.file_path, '/{LEGACY_UPGRADE_REPLACEMENT_PREFIX}') = 0)"
        ),
        SqlDialect::Postgres => format!(
            "(POSITION('{RECYCLE_BIN_PATH_SEGMENT}' IN {alias}.file_path) = 0
              AND POSITION('/{UPGRADE_REPLACEMENT_PREFIX}' IN {alias}.file_path) = 0
              AND POSITION('/{LEGACY_UPGRADE_REPLACEMENT_PREFIX}' IN {alias}.file_path) = 0)"
        ),
    }
}

fn total_size_bytes_sum_expression(dialect: SqlDialect, expr: &str) -> String {
    match dialect {
        SqlDialect::Sqlite => format!("COALESCE(SUM({expr}), 0)"),
        SqlDialect::Postgres => format!("COALESCE(SUM({expr}), 0)::BIGINT"),
    }
}

/// The primary files of one title with the quality and resolution their
/// cutoff is judged by, newest first.
fn primary_file_cutoffs_sql(dialect: SqlDialect, facts: QualityFacts<'_>) -> String {
    format!(
        "SELECT mf.id, mf.file_path, mf.original_file_path, mf.scene_name,
                mf.grabbed_release_title, fem.episode_id, {} AS series_movie_link_ids_json,
                {} AS quality_id, {} AS resolution, mf.created_at, mf.profile_slot
         FROM media_files mf
         LEFT JOIN file_episode_map fem ON fem.file_id = mf.id{}
         WHERE mf.title_id = {{}} AND {}
           AND COALESCE(fem.role, mf.role) = 'primary'
         ORDER BY mf.created_at DESC",
        series_movie_link_ids_aggregate(dialect),
        facts.column("quality_id"),
        facts.column("resolution"),
        facts.source_join("mf"),
        live_media_file_predicate(dialect, "mf")
    )
}

/// The best primary file's quality tier per episode, or per movie title, and
/// quality profile, for `title_count` titles bound in order. A file counts for
/// an episode only where it is that episode's primary, whatever its own role.
fn cutoff_unmet_quality_sql(
    dialect: SqlDialect,
    facts: QualityFacts<'_>,
    title_count: usize,
) -> String {
    let normalized_quality = normalized_quality_expression(facts);
    let quality_rank = quality_rank_expression(facts);
    let placeholders = placeholders(title_count);
    format!(
        "SELECT title_id, episode_id, season_number, episode_number, quality_tier, profile_slot
         FROM (
            SELECT media_files.title_id AS title_id,
                   media_files.profile_slot AS profile_slot,
                   fem.episode_id AS episode_id,
                   e.season_number AS season_number,
                   e.episode_number AS episode_number,
                   {normalized_quality} AS quality_tier,
                   ROW_NUMBER() OVER (
                      PARTITION BY CASE
                          WHEN fem.episode_id IS NOT NULL THEN fem.episode_id
                          ELSE {}
                      END, media_files.profile_slot
                      ORDER BY {quality_rank} DESC,
                               media_files.created_at DESC,
                               media_files.id DESC
                   ) AS quality_row
              FROM media_files
              LEFT JOIN file_episode_map fem ON fem.file_id = media_files.id
              LEFT JOIN episodes e ON e.id = fem.episode_id{}
             WHERE media_files.title_id IN ({placeholders})
               AND {}
               AND COALESCE(fem.role, media_files.role) = 'primary'
               AND {normalized_quality} IS NOT NULL
               AND (fem.episode_id IS NULL OR ({} AND {}))
         ) ranked
         WHERE quality_row = 1
           AND quality_tier IS NOT NULL",
        title_partition_fallback(dialect, "media_files.title_id"),
        facts.source_join("media_files"),
        live_media_file_predicate(dialect, "media_files"),
        bool_column_is_true(dialect, "e.monitored"),
        searchable_episode_sql("e")
    )
}

/// Where shown quality comes from: a file made from another file shows the
/// quality it came from.
const DISPLAYED_QUALITY: QualityFacts<'static> = QualityFacts::Ranked {
    alias: "media_files",
    source: "mfs",
};

/// Each title's displayed quality tier, for `count` bound title ids: its
/// lowest-quality primary file, or its best additional file when it has no
/// primary, among the main quality profile's files.
fn title_quality_summaries_sql(
    dialect: SqlDialect,
    facts: QualityFacts<'_>,
    count: usize,
) -> String {
    let normalized_quality = normalized_quality_expression(facts);
    let quality_rank = quality_rank_expression(facts);
    let review_required = MediaFileScanStatus::ReviewRequired.code();
    format!(
        "SELECT title_id, quality_tier
         FROM (
            SELECT media_files.title_id AS title_id,
                   {normalized_quality} AS quality_tier,
                   ROW_NUMBER() OVER (
                      PARTITION BY media_files.title_id
                      ORDER BY CASE WHEN media_files.role = 'primary' THEN 0 ELSE 1 END ASC,
                               CASE WHEN media_files.role = 'primary' THEN -({quality_rank}) ELSE {quality_rank} END ASC,
                               media_files.created_at DESC,
                               media_files.id DESC
                   ) AS quality_row
              FROM media_files{}
             WHERE media_files.title_id IN ({})
               AND {}
               AND media_files.profile_slot = ''
               AND media_files.role IN ('primary', 'additional')
               AND media_files.scan_status <> '{review_required}'
               AND {normalized_quality} IS NOT NULL
         ) ranked
         WHERE quality_row = 1
           AND quality_tier IS NOT NULL",
        facts.source_join("media_files"),
        placeholders(count),
        live_media_file_predicate(dialect, "media_files")
    )
}

/// Each movie's displayed media facts from its largest primary file, for
/// `count` bound title ids. The resolution follows `facts`; the HDR format
/// and audio codec are the file's own.
fn title_movie_media_summaries_sql(
    dialect: SqlDialect,
    facts: QualityFacts<'_>,
    count: usize,
) -> String {
    let resolution_expression = normalized_quality_expression(facts);
    let audio_codec_expression = "COALESCE(NULLIF(TRIM(media_files.audio_codec_parsed), ''), NULLIF(TRIM(media_files.audio_codec), ''))";
    let hdr_expression = "NULLIF(TRIM(media_files.video_hdr_format), '')";
    let review_required = MediaFileScanStatus::ReviewRequired.code();
    format!(
        "SELECT title_id, resolution, hdr_format, audio_codec
         FROM (
            SELECT media_files.title_id AS title_id,
                   {resolution_expression} AS resolution,
                   {hdr_expression} AS hdr_format,
                   {audio_codec_expression} AS audio_codec,
                   ROW_NUMBER() OVER (
                      PARTITION BY media_files.title_id
                      ORDER BY CASE WHEN media_files.size_bytes > 0 THEN media_files.size_bytes ELSE 0 END DESC,
                               media_files.created_at DESC,
                               media_files.id DESC
                   ) AS media_row
              FROM media_files
              JOIN titles ON titles.id = media_files.title_id{}
             WHERE media_files.title_id IN ({})
               AND titles.facet = 'movie'
               AND {}
               AND media_files.profile_slot = ''
               AND media_files.role = 'primary' AND media_files.scan_status <> '{review_required}'
         ) ranked
         WHERE media_row = 1",
        facts.source_join("media_files"),
        placeholders(count),
        live_media_file_predicate(dialect, "media_files")
    )
}

/// Where a quality expression reads a media file's picture size and quality
/// label: its source's when it has one, else its own. A file made
/// from another file is ranked, shown and filtered by the quality it came from;
/// its codec and size stay its own. A read of the source joins
/// `LEFT JOIN media_file_sources {source} ON {source}.media_file_id = {alias}.id`,
/// one probe of the source's primary key per file.
#[derive(Clone, Copy)]
pub(crate) enum QualityFacts<'a> {
    /// The file's own columns only: how these reads ran before sources were
    /// recorded, kept for tests that compare against it.
    #[cfg(test)]
    Own(&'a str),
    Ranked {
        alias: &'a str,
        source: &'a str,
    },
}

impl QualityFacts<'_> {
    /// The join a ranking read needs, keyed on the source's primary key;
    /// nothing for a read of the file's own columns. `alias` must be the
    /// alias the facts were built with.
    pub(crate) fn source_join(self, alias: &str) -> String {
        match self {
            #[cfg(test)]
            Self::Own(_) => String::new(),
            Self::Ranked { source, .. } => format!(
                "\n              LEFT JOIN media_file_sources {source} ON {source}.media_file_id = {alias}.id"
            ),
        }
    }

    pub(crate) fn column(self, column: &str) -> String {
        match self {
            #[cfg(test)]
            Self::Own(alias) => format!("{alias}.{column}"),
            Self::Ranked { alias, source } => format!(
                "(CASE WHEN {source}.media_file_id IS NULL THEN {alias}.{column} ELSE {source}.{column} END)"
            ),
        }
    }
}

// Mirrors `quality_from_video_dimensions` in scryer-application; the two must change together.
fn normalized_quality_expression(facts: QualityFacts<'_>) -> String {
    let width = facts.column("video_width");
    let height = facts.column("video_height");
    let quality_id = facts.column("quality_id");
    format!(
        "CASE
            WHEN {width} >= 7680 OR {height} >= 4200 THEN '4320P'
            WHEN {width} >= 3200 OR {height} >= 2100 THEN '2160P'
            WHEN {width} >= 2400 OR {height} >= 1300 THEN '1440P'
            WHEN {width} >= 1800 OR {height} >= 1000 THEN '1080P'
            WHEN {width} >= 1200 OR {height} >= 700 THEN '720P'
            WHEN {width} >= 1000 OR {height} >= 560 THEN '576P'
            WHEN {width} > 0 AND {height} > 0 THEN '480P'
            WHEN trim(COALESCE({quality_id}, '')) = '' THEN NULL
            ELSE upper(trim({quality_id}))
         END"
    )
}

// Mirrors `quality_from_video_dimensions` in scryer-application; the two must change together.
fn quality_rank_expression(facts: QualityFacts<'_>) -> String {
    let width = facts.column("video_width");
    let height = facts.column("video_height");
    let quality_id = facts.column("quality_id");
    format!(
        "CASE
            WHEN {width} >= 7680 OR {height} >= 4200 THEN 0
            WHEN {width} >= 3200 OR {height} >= 2100 THEN 1
            WHEN {width} >= 2400 OR {height} >= 1300 THEN 2
            WHEN {width} >= 1800 OR {height} >= 1000 THEN 3
            WHEN {width} >= 1200 OR {height} >= 700 THEN 5
            WHEN {width} >= 1000 OR {height} >= 560 THEN 6
            WHEN {width} > 0 AND {height} > 0 THEN 7
            ELSE CASE upper(trim(COALESCE({quality_id}, '')))
                WHEN '4320P' THEN 0
                WHEN '2160P' THEN 1
                WHEN '1440P' THEN 2
                WHEN '1080P' THEN 3
                WHEN '1080I' THEN 4
                WHEN '720P' THEN 5
                WHEN '576P' THEN 6
                WHEN '480P' THEN 7
                WHEN '360P' THEN 8
                ELSE 999
            END
         END"
    )
}

/// An analysis write: the summary columns on the media file row and the
/// analysis document in its own table.
#[derive(Clone)]
struct MediaAnalysisUpdate {
    sql: String,
    args: Vec<SqlArg>,
    analysis_args: Vec<SqlArg>,
}

const MEDIA_ANALYSIS_UPSERT: &str =
    "INSERT INTO media_file_analyses (media_file_id, analysis) VALUES ({}, {})
     ON CONFLICT(media_file_id) DO UPDATE SET analysis = excluded.analysis";

/// Applies an analysis write inside `tx`. The document is stored only when
/// Publishes `analysis` only while the source row and previous analysis still
/// match `expected`. `source_args`, when given, record what the file was
/// produced from in the same write, before the row takes its new analysis.
async fn publish_media_analysis_if_unchanged(
    datastore: &StoreDatastore,
    expected: &TitleMediaFile,
    analysis: MediaFileAnalysis,
    source_args: Option<Vec<SqlArg>>,
) -> AppResult<bool> {
    let disc_links = analysis
        .details
        .disc
        .as_ref()
        .map(|disc| {
            let mut ids = std::collections::BTreeSet::new();
            for mapping in &disc.selection.episode_mappings {
                if mapping.episode_ids.len() != 1
                    || !disc.titles.iter().any(|title| {
                        (title.id == mapping.disc_title_id
                            || title.aliases.contains(&mapping.disc_title_id))
                            && title.report.status == scryer_media_types::ProbeStatus::Complete
                    })
                {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::DiscEpisodeReason::MappingInvalid,
                        "invalid or incomplete disc episode mapping",
                    ));
                }
                for id in &mapping.episode_ids {
                    if !ids.insert(id.clone()) {
                        return Err(AppError::validation_refused(
                            crate::error_reasons::DiscEpisodeReason::MappingDuplicate,
                            "duplicate disc episode mapping",
                        ));
                    }
                }
            }
            Ok(ids.into_iter().collect::<Vec<_>>())
        })
        .transpose()?;
    let dialect = dialect_for_datastore(datastore);
    let update = media_analysis_update(&expected.id, analysis, dialect)?;
    let query = format!(
        "SELECT {} FROM media_files mf {MEDIA_FILE_SOURCE_JOIN} WHERE mf.id = {{}}{}",
        media_file_select_columns(dialect, "NULL", "mf.role"),
        // Only the file row is locked, as before the source was joined;
        // Postgres refuses to lock the nullable side of an outer join.
        if matches!(dialect, SqlDialect::Postgres) {
            " FOR UPDATE OF mf"
        } else {
            ""
        }
    );
    let expected = expected.clone();
    SqlRuntime::run_in_transaction(datastore, "publish_unchanged_media_analysis", move |tx| {
            let (query, expected, update) = (query.clone(), expected.clone(), update.clone());
            let disc_links = disc_links.clone();
            let source_args = source_args.clone();
            Box::pin(async move {
                let Some(current) = fetch_optional_media_file::<TitleMediaFile>(SqlExec::Tx(tx), &query, &[SqlArg::Text(expected.id.clone())]).await? else { return Ok(false); };
                if current.title_id != expected.title_id || current.file_path != expected.file_path
                    || current.size_bytes != expected.size_bytes
                    || current.source_signature_scheme != expected.source_signature_scheme
                    || current.source_signature_value != expected.source_signature_value
                    || current.analysis_details != expected.analysis_details
                { return Ok(false); }
                if let Some(episode_ids) = disc_links {
                    for episode_id in &episode_ids {
                        if SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                            "SELECT id FROM episodes WHERE id = {} AND title_id = {}",
                            &[SqlArg::Text(episode_id.clone()), SqlArg::Text(expected.title_id.clone())]).await?.is_none()
                        { return Err(AppError::validation_refused(crate::error_reasons::DiscEpisodeReason::TitleMismatch, "disc episode belongs to a different title or no longer exists")); }
                    }
                    let mut delete_args = vec![SqlArg::Text(expected.id.clone())];
                    let delete_sql = if episode_ids.is_empty() { "DELETE FROM file_episode_map WHERE file_id = {}".to_string() }
                        else {
                            delete_args.extend(episode_ids.iter().cloned().map(SqlArg::Text));
                            format!("DELETE FROM file_episode_map WHERE file_id = {{}} AND episode_id NOT IN ({})", placeholders(episode_ids.len()))
                        };
                    SqlRuntime::execute(SqlExec::Tx(tx), &delete_sql, &delete_args).await?;
                    for episode_id in episode_ids {
                        SqlRuntime::execute(SqlExec::Tx(tx),
                            INSERT_FILE_EPISODE_LINK_WITH_PROFILE_SLOT_IF_MISSING_SQL,
                            &insert_file_episode_link_with_profile_slot_args(&expected.id, &episode_id, current.profile_slot.as_str())).await?;
                    }
                }
                if let Some(source_args) = &source_args {
                    SqlRuntime::execute(SqlExec::Tx(tx), INSERT_MEDIA_FILE_SOURCE_SQL, source_args).await?;
                }
                apply_media_analysis_update_tx(tx, &update).await
            })
        }).await
}

/// the file row still exists, so a vanished file leaves nothing behind.
async fn apply_media_analysis_update_tx(
    tx: &mut SqlTx<'_>,
    update: &MediaAnalysisUpdate,
) -> AppResult<bool> {
    if SqlRuntime::execute(SqlExec::Tx(tx), &update.sql, &update.args).await? == 0 {
        return Ok(false);
    }
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        MEDIA_ANALYSIS_UPSERT,
        &update.analysis_args,
    )
    .await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        MEDIA_ANALYSIS_ATTEMPT_CLEAR,
        &update.analysis_args[..1],
    )
    .await?;
    Ok(true)
}

fn media_analysis_update(
    file_id: &str,
    analysis: MediaFileAnalysis,
    dialect: SqlDialect,
) -> AppResult<MediaAnalysisUpdate> {
    let analysis_args = vec![
        SqlArg::Text(file_id.to_string()),
        SqlArg::OptBytes(Some(encode_media_analysis(&serialized_media_analysis(
            &analysis,
        )?)?)),
    ];
    let labels = analysis.derived_labels();
    let audio_languages = scryer_application::stored_audio_languages(&analysis.audio_languages);
    let (arr_release_evidence, arr_video_codec) = match dialect {
        SqlDialect::Sqlite => (
            "json_remove(arr_file_evidence, '$.media', '$.atmos')",
            "json_extract(arr_file_evidence, '$.media.video_codec')",
        ),
        SqlDialect::Postgres => (
            "(arr_file_evidence::jsonb - 'media' - 'atmos')::text",
            "arr_file_evidence::jsonb -> 'media' ->> 'video_codec'",
        ),
    };
    Ok(MediaAnalysisUpdate {
        analysis_args,
        sql: format!(
            "UPDATE media_files SET
                resolution = COALESCE({{}}, resolution),
                video_codec_parsed = COALESCE({{}}, video_codec_parsed, {arr_video_codec}),
                arr_file_evidence = {arr_release_evidence},
                audio_codec_parsed = {{}},
                audio_channels_parsed = {{}},
                video_codec = {{}},
                video_width = {{}},
                video_height = {{}},
                video_bitrate_kbps = {{}},
                video_bit_depth = {{}},
                video_hdr_format = {{}},
                video_frame_rate = {{}},
                video_profile = {{}},
                audio_codec = {{}},
                audio_profile = {{}},
                audio_channels = {{}},
                audio_bitrate_kbps = {{}},
                duration_seconds = {{}},
                num_chapters = {{}},
                container_format = {{}},
                analysis_revision = {{}},
                analysis_attempt_revision = {{}},
                analysis_attempted_at = {{}},
                analysis_attempt_status = {{}},
                analysis_attempt_json = NULL,
                analysis_attempt_source = NULL,
                has_multiaudio = {{}},
                audio_languages = {{}},
                scan_status = {{}}
             WHERE id = {{}}"
        ),
        args: vec![
            SqlArg::OptText(labels.resolution),
            SqlArg::OptText(labels.video_codec.as_ref().map(ToString::to_string)),
            SqlArg::OptText(labels.audio_codec),
            SqlArg::OptText(labels.audio_channels),
            SqlArg::OptText(analysis.video_codec.as_ref().map(ToString::to_string)),
            SqlArg::OptI32(analysis.video_width),
            SqlArg::OptI32(analysis.video_height),
            SqlArg::OptI32(analysis.video_bitrate_kbps),
            SqlArg::OptI32(analysis.video_bit_depth),
            SqlArg::OptText(analysis.video_hdr_format),
            SqlArg::OptText(analysis.video_frame_rate),
            SqlArg::OptText(analysis.video_profile),
            SqlArg::OptText(analysis.audio_codec),
            SqlArg::OptText(analysis.audio_profile),
            SqlArg::OptI32(analysis.audio_channels),
            SqlArg::OptI32(analysis.audio_bitrate_kbps),
            SqlArg::OptI32(analysis.duration_seconds),
            SqlArg::OptI32(analysis.num_chapters),
            SqlArg::OptText(analysis.container_format),
            SqlArg::I64(i64::from(analysis.details.revision)),
            SqlArg::I64(i64::from(analysis.details.revision)),
            SqlArg::Text(chrono::Utc::now().to_rfc3339()),
            SqlArg::Text(AnalysisAttemptStatus::Succeeded.code().to_owned()),
            SqlArg::Bool(analysis.has_multiaudio),
            SqlArg::Text(audio_languages),
            SqlArg::Text(MediaFileScanStatus::Scanned.code().to_owned()),
            SqlArg::Text(file_id.to_string()),
        ],
    })
}

fn serialized_media_analysis(analysis: &MediaFileAnalysis) -> AppResult<String> {
    canonical_json_text(analysis)
}

fn media_file_select_columns(dialect: SqlDialect, episode_expr: &str, role_expr: &str) -> String {
    let series_movie_link_ids_json = series_movie_link_ids_aggregate(dialect);
    format!(
        "mf.id, mf.title_id, {episode_expr} AS episode_id,
            {series_movie_link_ids_json} AS series_movie_link_ids_json,
            mf.file_path,
            mf.size_bytes, mf.announced_size_bytes, {role_expr} AS role, mf.profile_slot,
            mf.source_signature_scheme, mf.source_signature_value,
            mf.full_blake3, mf.move_crc, mf.move_crc_algorithm, mf.hash_computed_at, mf.full_hash_mark,
            mf.quality_id, mf.scan_status, mf.created_at,
            mf.video_codec, mf.video_width, mf.video_height,
            mf.video_bitrate_kbps, mf.video_bit_depth,
            mf.video_hdr_format, mf.video_frame_rate, mf.video_profile,
            mf.audio_codec, mf.audio_profile, mf.audio_channels, mf.audio_bitrate_kbps,
            mf.duration_seconds, mf.num_chapters, mf.container_format,
            (SELECT mfa.analysis FROM media_file_analyses mfa WHERE mfa.media_file_id = mf.id)
                AS analysis,
            mf.analysis_attempt_revision, mf.analysis_attempted_at, mf.analysis_attempt_status,
            (SELECT mfat.analysis FROM media_file_analysis_attempts mfat WHERE mfat.media_file_id = mf.id)
                AS analysis_attempt,
            mf.analysis_attempt_json, mf.analysis_attempt_source,
            mf.has_multiaudio,
            mf.scene_name, mf.release_group, mf.source_type, mf.resolution,
            mf.video_codec_parsed, mf.audio_codec_parsed, mf.audio_channels_parsed,
            mf.acquisition_score, mf.scoring_log,
            mf.indexer_source, mf.grabbed_release_title, mf.grabbed_at,
            mf.edition, mf.original_file_path, mf.release_hash, mf.release_listing_json,
            mf.arr_file_evidence,
            {source_columns}",
        source_columns = MEDIA_FILE_SOURCE_FACT_COLUMNS,
    )
}

/// Joins each media file row (`mf`) to its source (`mfs`), when it has one,
/// for [`MEDIA_FILE_SOURCE_FACT_COLUMNS`]. A file has at most one source, so
/// the join adds no rows.
const MEDIA_FILE_SOURCE_JOIN: &str =
    "LEFT JOIN media_file_sources mfs ON mfs.media_file_id = mf.id";

/// The `GROUP BY` addition a grouped full read needs for the joined source:
/// its primary key, so Postgres takes the other source columns as given by
/// it.
const MEDIA_FILE_SOURCE_GROUP_BY: &str = ", mfs.media_file_id";

/// The columns of a `media_file_sources` row (aliased `mfs`) that judge the
/// file produced from it, each as `source_<column>`. `source_media_file_id`
/// is null when the file has no source. The analysis travels compressed, as
/// it is stored.
const MEDIA_FILE_SOURCE_FACT_COLUMNS: &str = "mfs.media_file_id AS source_media_file_id,
            mfs.kind AS source_kind, mfs.file_path AS source_file_path,
            mfs.size_bytes AS source_size_bytes,
            mfs.announced_size_bytes AS source_announced_size_bytes,
            mfs.scan_status AS source_scan_status, mfs.quality_id AS source_quality_id,
            mfs.resolution AS source_resolution, mfs.scene_name AS source_scene_name,
            mfs.release_group AS source_release_group, mfs.source_type AS source_source_type,
            mfs.video_codec_parsed AS source_video_codec_parsed,
            mfs.audio_codec_parsed AS source_audio_codec_parsed,
            mfs.audio_channels_parsed AS source_audio_channels_parsed,
            mfs.edition AS source_edition,
            mfs.grabbed_release_title AS source_grabbed_release_title,
            mfs.indexer_source AS source_indexer_source, mfs.release_hash AS source_release_hash,
            mfs.release_listing_json AS source_release_listing_json,
            mfs.arr_file_evidence AS source_arr_file_evidence,
            mfs.acquisition_score AS source_acquisition_score,
            mfs.transcode_profile_id AS source_transcode_profile_id,
            mfs.transcode_profile_revision AS source_transcode_profile_revision,
            (SELECT tp.name FROM transcode_profiles tp WHERE tp.id = mfs.transcode_profile_id)
                AS source_transcode_profile_name,
            CASE WHEN mfs.kind = 'kept_transcode' THEN
                CASE WHEN EXISTS (SELECT 1 FROM media_files kept
                                    JOIN media_files sibling ON sibling.title_id = kept.title_id
                                   WHERE kept.id = mfs.media_file_id AND sibling.id <> kept.id
                                     AND sibling.size_bytes = mfs.size_bytes)
                     THEN 0 ELSE 1 END
            END AS source_original_replaced,
            mfs.analysis AS source_analysis";
// The producing profile's current name is read by its primary key; only a
// file Scryer encoded from a profile has one. A kept transcode's original is
// still the title's while another of the title's files has the size its
// record holds; the title's rows come from the covering (title_id,
// file_path, size_bytes, id) index. Only a kept transcode is looked at.

/// Reads the source facts a media file read selected, `None` when the file
/// has no source.
fn media_file_source_facts_from_row(
    row: &SqlRow,
) -> AppResult<Option<scryer_application::MediaFileSourceFacts>> {
    if row.opt_text("source_media_file_id")?.is_none() {
        return Ok(None);
    }
    let stored_kind = row.text("source_kind")?;
    let kind =
        scryer_application::MediaFileSourceKind::from_stored(&stored_kind).ok_or_else(|| {
            repo_err(format!(
                "invalid stored media file source kind {stored_kind:?}"
            ))
        })?;
    let analysis = row
        .opt_bytes("source_analysis")?
        .map(|stored| {
            let json = scryer_infrastructure_sql::compressed_blob::decompress_text(
                &stored,
                ANALYSIS_MAX_BYTES,
            )?;
            scryer_codec::json::from_str::<MediaFileAnalysis>(&json).map_err(repo_err)
        })
        .transpose()?;
    Ok(Some(scryer_application::MediaFileSourceFacts {
        kind,
        file_path: row.text("source_file_path")?,
        size_bytes: row.i64("source_size_bytes")?,
        announced_size_bytes: row.opt_i64("source_announced_size_bytes")?,
        scan_status: MediaFileScanStatus::from_stored(row.text("source_scan_status")?),
        analysis,
        quality_label: row.opt_text("source_quality_id")?,
        resolution: row.opt_text("source_resolution")?,
        scene_name: row.opt_text("source_scene_name")?,
        release_group: row.opt_text("source_release_group")?,
        source_type: row.opt_text("source_source_type")?,
        video_codec_parsed: parse_stored_video_codec(row.opt_text("source_video_codec_parsed")?)?,
        audio_codec_parsed: row.opt_text("source_audio_codec_parsed")?,
        audio_channels_parsed: row.opt_text("source_audio_channels_parsed")?,
        edition: row.opt_text("source_edition")?,
        grabbed_release_title: row.opt_text("source_grabbed_release_title")?,
        indexer_source: row.opt_text("source_indexer_source")?,
        release_hash: row.opt_text("source_release_hash")?,
        release_listing_json: row.opt_text("source_release_listing_json")?,
        arr_file_evidence: row
            .opt_text("source_arr_file_evidence")?
            .as_deref()
            .map(scryer_codec::json::from_str)
            .transpose()
            .map_err(repo_err)?,
        acquisition_score: row
            .opt_i64("source_acquisition_score")?
            .map(i32::try_from)
            .transpose()
            .map_err(repo_err)?,
        transcode_profile_id: row.opt_text("source_transcode_profile_id")?,
        transcode_profile_revision: row.opt_i64("source_transcode_profile_revision")?,
        transcode_profile_name: row.opt_text("source_transcode_profile_name")?,
        original_replaced: row.opt_i64("source_original_replaced")? == Some(1),
    }))
}

const MEDIA_FILE_SOURCE_COLUMNS: &str = "media_file_id, kind, file_path, original_file_path,
    size_bytes, announced_size_bytes, scan_status, analysis,
    full_blake3, move_crc, move_crc_algorithm, hash_computed_at, full_hash_mark,
    quality_id, resolution, scene_name, release_group, source_type,
    video_codec_parsed, audio_codec_parsed, audio_channels_parsed, edition,
    grabbed_release_title, grabbed_at, indexer_source, release_hash,
    release_listing_json, arr_file_evidence, acquisition_score,
    transcode_profile_id, transcode_profile_revision, executor, encoder_name,
    encoder_version, started_at, finished_at, recorded_at";

/// Records a source while its media file row exists; a file that already has
/// one keeps it, transcode record and all. The transcode record is written
/// only here, with the row it belongs to.
const INSERT_MEDIA_FILE_SOURCE_SQL: &str = "INSERT INTO media_file_sources (
    media_file_id, kind, file_path, original_file_path,
    size_bytes, announced_size_bytes, scan_status, analysis, video_width, video_height,
    full_blake3, move_crc, move_crc_algorithm, hash_computed_at, full_hash_mark,
    quality_id, resolution, scene_name, release_group, source_type,
    video_codec_parsed, audio_codec_parsed, audio_channels_parsed, edition,
    grabbed_release_title, grabbed_at, indexer_source, release_hash,
    release_listing_json, arr_file_evidence, acquisition_score,
    transcode_profile_id, transcode_profile_revision, executor, encoder_name,
    encoder_version, started_at, finished_at, recorded_at, transcode_record)
 SELECT {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {},
        {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}
  WHERE EXISTS (SELECT 1 FROM media_files WHERE id = {})
 ON CONFLICT (media_file_id) DO NOTHING";

fn media_file_source_insert_args(
    datastore: &StoreDatastore,
    source: &scryer_application::MediaFileSource,
) -> AppResult<Vec<SqlArg>> {
    let facts = &source.facts;
    let hashes = source.content_hashes.as_ref();
    let analysis = facts
        .analysis
        .as_ref()
        .map(|analysis| encode_media_analysis(&serialized_media_analysis(analysis)?))
        .transpose()?;
    Ok(vec![
        SqlArg::Text(source.media_file_id.clone()),
        SqlArg::Text(facts.kind.as_str().to_string()),
        SqlArg::Text(facts.file_path.clone()),
        SqlArg::OptText(source.original_file_path.clone()),
        SqlArg::I64(facts.size_bytes),
        SqlArg::OptI64(facts.announced_size_bytes),
        SqlArg::Text(facts.scan_status.code().to_string()),
        SqlArg::OptBytes(analysis),
        SqlArg::OptI32(
            facts
                .analysis
                .as_ref()
                .and_then(|analysis| analysis.video_width),
        ),
        SqlArg::OptI32(
            facts
                .analysis
                .as_ref()
                .and_then(|analysis| analysis.video_height),
        ),
        SqlArg::OptText(hashes.map(|hashes| hashes.full_blake3.clone())),
        SqlArg::OptText(hashes.and_then(|hashes| hashes.move_crc.map(|crc| crc.to_string()))),
        SqlArg::OptText(
            hashes
                .and_then(|hashes| hashes.crc_algorithm)
                .map(|algorithm| algorithm.as_str().to_string()),
        ),
        SqlArg::OptTimestamp(hashes.and_then(|hashes| hashes.hash_computed_at)),
        SqlArg::OptText(hashes.and_then(|hashes| hashes.mark.clone())),
        SqlArg::OptText(facts.quality_label.clone()),
        SqlArg::OptText(facts.resolution.clone()),
        SqlArg::OptText(facts.scene_name.clone()),
        SqlArg::OptText(facts.release_group.clone()),
        SqlArg::OptText(facts.source_type.clone()),
        SqlArg::OptText(facts.video_codec_parsed.as_ref().map(ToString::to_string)),
        SqlArg::OptText(facts.audio_codec_parsed.clone()),
        SqlArg::OptText(facts.audio_channels_parsed.clone()),
        SqlArg::OptText(facts.edition.clone()),
        SqlArg::OptText(facts.grabbed_release_title.clone()),
        datastore.opt_timestamp_text_arg(source.grabbed_at.as_deref())?,
        SqlArg::OptText(facts.indexer_source.clone()),
        SqlArg::OptText(facts.release_hash.clone()),
        SqlArg::OptText(facts.release_listing_json.clone()),
        SqlArg::OptText(
            facts
                .arr_file_evidence
                .as_deref()
                .map(scryer_codec::json::to_string)
                .transpose()
                .map_err(repo_err)?,
        ),
        SqlArg::OptI32(facts.acquisition_score),
        SqlArg::OptText(source.transcode_profile_id.clone()),
        SqlArg::OptI64(source.transcode_profile_revision),
        SqlArg::OptText(source.executor.clone()),
        SqlArg::OptText(source.encoder_name.clone()),
        SqlArg::OptText(source.encoder_version.clone()),
        SqlArg::OptTimestamp(source.started_at),
        SqlArg::OptTimestamp(source.finished_at),
        SqlArg::Timestamp(source.recorded_at),
        SqlArg::OptText(
            source
                .transcode_record
                .as_deref()
                .map(scryer_codec::json::to_string)
                .transpose()
                .map_err(repo_err)?,
        ),
        SqlArg::Text(source.media_file_id.clone()),
    ])
}

fn row_to_media_file_source(row: &SqlRow) -> AppResult<scryer_application::MediaFileSource> {
    let facts = media_file_source_facts_from_row(row)?
        .ok_or_else(|| repo_err("media file source row without its facts"))?;
    Ok(scryer_application::MediaFileSource {
        media_file_id: row.text("media_file_id")?,
        facts,
        content_hashes: row_to_persisted_content_hashes(row)?,
        original_file_path: row.opt_text("original_file_path")?,
        grabbed_at: row.opt_timestamp_text("grabbed_at")?,
        transcode_profile_id: row.opt_text("transcode_profile_id")?,
        transcode_profile_revision: row.opt_i64("transcode_profile_revision")?,
        executor: row.opt_text("executor")?,
        encoder_name: row.opt_text("encoder_name")?,
        encoder_version: row.opt_text("encoder_version")?,
        started_at: row.opt_timestamp("started_at")?,
        finished_at: row.opt_timestamp("finished_at")?,
        recorded_at: row.timestamp("recorded_at")?,
        // Read only by itself (`media_file_transcode_record`).
        transcode_record: None,
    })
}

fn series_movie_link_ids_aggregate(dialect: SqlDialect) -> &'static str {
    match dialect {
        SqlDialect::Sqlite => {
            "COALESCE(
                (
                    SELECT json_group_array(series_movie_link_id)
                      FROM (
                           SELECT DISTINCT fsmlm.series_movie_link_id AS series_movie_link_id
                             FROM file_series_movie_link_map fsmlm
                            WHERE fsmlm.file_id = mf.id
                            ORDER BY fsmlm.series_movie_link_id
                      )
                ),
                '[]'
            )"
        }
        SqlDialect::Postgres => {
            "COALESCE(
                (
                    SELECT jsonb_agg(DISTINCT fsmlm.series_movie_link_id)
                      FROM file_series_movie_link_map fsmlm
                     WHERE fsmlm.file_id = mf.id
                ),
                '[]'::jsonb
            )::text"
        }
    }
}

fn episode_ids_aggregate(dialect: SqlDialect) -> &'static str {
    match dialect {
        SqlDialect::Sqlite => "COALESCE(json_group_array(DISTINCT fem_all.episode_id), '[]')",
        SqlDialect::Postgres => {
            "COALESCE(
                jsonb_agg(DISTINCT fem_all.episode_id)
                    FILTER (WHERE fem_all.episode_id IS NOT NULL),
                '[]'::jsonb
             )::text"
        }
    }
}

fn primary_episode_ids_aggregate(dialect: SqlDialect) -> &'static str {
    match dialect {
        SqlDialect::Sqlite => {
            "COALESCE(
                json_group_array(DISTINCT fem_all.episode_id)
                    FILTER (WHERE fem_all.role = 'primary'),
                '[]'
             )"
        }
        SqlDialect::Postgres => {
            "COALESCE(
                jsonb_agg(DISTINCT fem_all.episode_id)
                    FILTER (WHERE fem_all.role = 'primary'),
                '[]'::jsonb
             )::text"
        }
    }
}

fn title_partition_fallback(dialect: SqlDialect, title_id_expr: &str) -> String {
    match dialect {
        SqlDialect::Sqlite => format!("printf('title:%s', {title_id_expr})"),
        SqlDialect::Postgres => format!("('title:' || {title_id_expr})"),
    }
}

fn bool_column_is_true(dialect: SqlDialect, column: &str) -> String {
    match dialect {
        SqlDialect::Sqlite => format!("{column} = 1"),
        SqlDialect::Postgres => column.to_string(),
    }
}

/// What one media file read decodes each row to, and the columns it selects
/// for that: the full [`TitleMediaFile`], or its [`MediaFileSummary`], which
/// selects nothing from the stored analysis, attempt or source.
///
/// [`MediaFileSummary`]: scryer_application::MediaFileSummary
trait MediaFileRead: Sized {
    /// State kept across the rows of one read.
    type Decoder: Default;

    /// The select list, with the episode and role expressions the read's
    /// joins give.
    fn select_columns(dialect: SqlDialect, episode_expr: &str, role_expr: &str) -> String;

    /// The joins the select list needs after `FROM media_files mf`.
    fn source_join() -> &'static str;

    /// What a read grouped by `mf.id` adds to its `GROUP BY` for those joins.
    fn source_group_by() -> &'static str;

    /// Decodes a row of a read that can return one file on several rows.
    fn decode(decoder: &mut Self::Decoder, row: &SqlRow) -> AppResult<Self>;

    /// Decodes a row of a read that returns each file at most once.
    fn decode_one(row: &SqlRow) -> AppResult<Self>;

    fn id(&self) -> &str;
    fn title_id(&self) -> &str;
    fn file_path(&self) -> &str;
    fn created_at(&self) -> &str;
    fn set_role(&mut self, role: scryer_application::MediaFileRole);
}

impl MediaFileRead for TitleMediaFile {
    type Decoder = MediaFileRowDecoder;

    fn select_columns(dialect: SqlDialect, episode_expr: &str, role_expr: &str) -> String {
        media_file_select_columns(dialect, episode_expr, role_expr)
    }

    fn source_join() -> &'static str {
        MEDIA_FILE_SOURCE_JOIN
    }

    fn source_group_by() -> &'static str {
        MEDIA_FILE_SOURCE_GROUP_BY
    }

    fn decode(decoder: &mut Self::Decoder, row: &SqlRow) -> AppResult<Self> {
        decoder.title_media_file(row)
    }

    fn decode_one(row: &SqlRow) -> AppResult<Self> {
        row_to_title_media_file(row)
    }

    fn id(&self) -> &str {
        &self.id
    }

    fn title_id(&self) -> &str {
        &self.title_id
    }

    fn file_path(&self) -> &str {
        &self.file_path
    }

    fn created_at(&self) -> &str {
        &self.created_at
    }

    fn set_role(&mut self, role: scryer_application::MediaFileRole) {
        self.role = role;
    }
}

impl MediaFileRead for scryer_application::MediaFileSummary {
    type Decoder = ();

    fn select_columns(dialect: SqlDialect, episode_expr: &str, role_expr: &str) -> String {
        media_file_summary_select_columns(dialect, episode_expr, role_expr)
    }

    fn source_join() -> &'static str {
        ""
    }

    fn source_group_by() -> &'static str {
        ""
    }

    fn decode((): &mut Self::Decoder, row: &SqlRow) -> AppResult<Self> {
        media_file_summary_from_row(row)
    }

    fn decode_one(row: &SqlRow) -> AppResult<Self> {
        media_file_summary_from_row(row)
    }

    fn id(&self) -> &str {
        &self.id
    }

    fn title_id(&self) -> &str {
        &self.title_id
    }

    fn file_path(&self) -> &str {
        &self.file_path
    }

    fn created_at(&self) -> &str {
        &self.created_at
    }

    fn set_role(&mut self, role: scryer_application::MediaFileRole) {
        self.role = role;
    }
}

/// The columns a [`scryer_application::MediaFileSummary`] reads: the media
/// file row's own scalar columns and its series movie links, without the
/// analysis, the attempt document, the source subselects or the release
/// columns only the full read uses.
fn media_file_summary_select_columns(
    dialect: SqlDialect,
    episode_expr: &str,
    role_expr: &str,
) -> String {
    let series_movie_link_ids_json = series_movie_link_ids_aggregate(dialect);
    format!(
        "mf.id, mf.title_id, {episode_expr} AS episode_id,
            {series_movie_link_ids_json} AS series_movie_link_ids_json,
            mf.file_path,
            mf.size_bytes, mf.announced_size_bytes, {role_expr} AS role, mf.profile_slot,
            mf.source_signature_scheme, mf.source_signature_value,
            mf.full_blake3, mf.move_crc, mf.move_crc_algorithm, mf.hash_computed_at, mf.full_hash_mark,
            mf.quality_id, mf.scan_status, mf.created_at,
            mf.scene_name, mf.release_group, mf.source_type, mf.edition,
            mf.acquisition_score, mf.indexer_source, mf.grabbed_release_title, mf.grabbed_at,
            mf.original_file_path, mf.release_hash"
    )
}

/// The summary columns of a media file row, decoded as the full read
/// decodes them; [`title_media_file_columns`] reads them through here.
fn media_file_summary_from_row(row: &SqlRow) -> AppResult<scryer_application::MediaFileSummary> {
    Ok(scryer_application::MediaFileSummary {
        id: row.text("id")?,
        title_id: row.text("title_id")?,
        episode_id: row.opt_text("episode_id")?,
        series_movie_link_ids: string_array_from_json_column(
            row,
            "series_movie_link_ids_json",
            "media_files.series_movie_link_ids_json",
        ),
        file_path: row.text("file_path")?,
        size_bytes: row.i64("size_bytes")?,
        announced_size_bytes: row.opt_i64("announced_size_bytes")?,
        role: row
            .opt_text("role")?
            .as_deref()
            .map(scryer_application::MediaFileRole::from_label)
            .unwrap_or_default(),
        profile_slot: ProfileSlot::from_stored(row.text("profile_slot")?),
        source_signature_scheme: row.opt_text("source_signature_scheme")?,
        source_signature_value: row.opt_text("source_signature_value")?,
        content_hashes: row_to_persisted_content_hashes(row)?,
        quality_label: row.opt_text("quality_id")?,
        scan_status: MediaFileScanStatus::from_stored(row.text("scan_status")?),
        created_at: row.timestamp_text("created_at")?,
        scene_name: row.opt_text("scene_name")?,
        release_group: row.opt_text("release_group")?,
        source_type: row.opt_text("source_type")?,
        edition: row.opt_text("edition")?,
        acquisition_score: row.opt_i32("acquisition_score")?,
        indexer_source: row.opt_text("indexer_source")?,
        grabbed_release_title: row.opt_text("grabbed_release_title")?,
        grabbed_at: row.opt_timestamp_text("grabbed_at")?,
        original_file_path: row.opt_text("original_file_path")?,
        release_hash: row.opt_text("release_hash")?,
    })
}

/// Reads media file rows from a statement that can return one file on several
/// rows (one per linked episode), decoding each file's analysis once.
async fn fetch_media_files<F: MediaFileRead>(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<F>> {
    let mut decoder = F::Decoder::default();
    SqlRuntime::fetch_all(exec, sql, args)
        .await?
        .iter()
        .map(|row| F::decode(&mut decoder, row))
        .collect()
}

/// Reads media file rows from a statement that returns each file at most
/// once. Every row's analysis is decoded and moved into its result, with
/// nothing kept for later rows.
async fn fetch_distinct_media_files<F: MediaFileRead>(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<F>> {
    SqlRuntime::fetch_all(exec, sql, args)
        .await?
        .iter()
        .map(F::decode_one)
        .collect()
}

async fn fetch_optional_media_file<F: MediaFileRead>(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Option<F>> {
    SqlRuntime::fetch_optional(exec, sql, args)
        .await?
        .as_ref()
        .map(F::decode_one)
        .transpose()
}

/// `succeeded_parts` yields the stored analysis's report and disc; it is
/// called only for a succeeded attempt.
fn media_analysis_attempt_from_row(
    row: &SqlRow,
    succeeded_parts: impl FnOnce() -> (
        Option<scryer_media_types::ProbeReport>,
        Option<scryer_media_types::DiscMetadata>,
    ),
) -> AppResult<Option<scryer_media_types::AnalysisAttempt>> {
    let Some(revision) = row
        .opt_i64("analysis_attempt_revision")?
        .and_then(|value| u32::try_from(value).ok())
    else {
        return Ok(None);
    };
    let Some(attempted_at) = row.opt_text("analysis_attempted_at")? else {
        return Ok(None);
    };
    let status = row
        .opt_text("analysis_attempt_status")?
        .and_then(|code| AnalysisAttemptStatus::parse(&code));
    let succeeded = status == Some(AnalysisAttemptStatus::Succeeded);
    let (report, disc) = if succeeded {
        succeeded_parts()
    } else {
        let document = stored_attempt_document(row)?;
        let document = document.as_deref();
        (
            document.and_then(stored_attempt_part::<AttemptReportKey, _>),
            document.and_then(stored_attempt_part::<AttemptDiscKey, _>),
        )
    };
    let report = report.unwrap_or_else(|| scryer_media_types::ProbeReport {
        status: match status {
            Some(AnalysisAttemptStatus::Probe(status)) => status,
            Some(AnalysisAttemptStatus::Succeeded) | None => {
                scryer_media_types::ProbeStatus::default()
            }
        },
        ..Default::default()
    });
    Ok(Some(scryer_media_types::AnalysisAttempt {
        revision,
        attempted_at,
        succeeded,
        report,
        disc,
    }))
}

/// The stored document of a failed analysis attempt: its row in
/// `media_file_analysis_attempts`, or, for a file the background move has not
/// reached yet, the old `analysis_attempt_json` column. An unreadable frame
/// reads as no document, as unparseable text always did.
fn stored_attempt_document(row: &SqlRow) -> AppResult<Option<String>> {
    if let Some(stored) = row.opt_bytes("analysis_attempt")? {
        return Ok(scryer_infrastructure_sql::compressed_blob::decompress_text(
            &stored,
            ANALYSIS_MAX_BYTES,
        )
        .ok());
    }
    row.opt_text("analysis_attempt_json")
}

/// Stores a failed analysis attempt for a file whose row the same
/// transaction just updated.
const MEDIA_ANALYSIS_ATTEMPT_UPSERT: &str =
    "INSERT INTO media_file_analysis_attempts (media_file_id, analysis) VALUES ({}, {})
     ON CONFLICT(media_file_id) DO UPDATE SET analysis = excluded.analysis";

/// A published analysis supersedes any failed attempt.
const MEDIA_ANALYSIS_ATTEMPT_CLEAR: &str =
    "DELETE FROM media_file_analysis_attempts WHERE media_file_id = {}";

/// Reads `details.<K::KEY>` of a stored analysis attempt document. It is
/// absent when the document does not parse, when `details` or the part is
/// missing or not an object where one is needed, or when the part does not
/// decode as `T`. A repeated `details` or part key yields its last value only
/// when every occurrence decodes; one that does not makes the part absent,
/// even when a later occurrence would decode. Each part is read on its own,
/// so a bad report leaves the disc readable and the other way round.
fn stored_attempt_part<K: ObjectKey, T: DeserializeOwned>(document: &str) -> Option<T> {
    scryer_codec::json::from_str::<ObjectEntry<AttemptDetailsKey, ObjectEntry<K, T>>>(document)
        .ok()?
        .value?
        .value
}

/// Names the one key an [`ObjectEntry`] reads.
trait ObjectKey {
    const KEY: &'static str;
}

struct AttemptDetailsKey;
impl ObjectKey for AttemptDetailsKey {
    const KEY: &'static str = "details";
}

struct AttemptReportKey;
impl ObjectKey for AttemptReportKey {
    const KEY: &'static str = "report";
}

struct AttemptDiscKey;
impl ObjectKey for AttemptDiscKey {
    const KEY: &'static str = "disc";
}

/// The value at `K::KEY` of a JSON object, decoded as `T`, skipping every
/// other key. Any other JSON value, and an object without the key, read as
/// absent. Every occurrence of a repeated key must decode as `T`: the last
/// one is kept when all do, and one that does not fails the whole object.
struct ObjectEntry<K, T> {
    value: Option<T>,
    key: std::marker::PhantomData<K>,
}

impl<'de, K: ObjectKey, T: Deserialize<'de>> Deserialize<'de> for ObjectEntry<K, T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ObjectEntryVisitor(std::marker::PhantomData::<(K, T)>))
    }
}

struct ObjectEntryVisitor<K, T>(std::marker::PhantomData<(K, T)>);

impl<K, T> ObjectEntryVisitor<K, T> {
    fn absent<E>(self) -> Result<ObjectEntry<K, T>, E> {
        Ok(ObjectEntry {
            value: None,
            key: std::marker::PhantomData,
        })
    }
}

/// Whether a map key is `K::KEY`, without keeping the key.
struct IsObjectKey<K>(std::marker::PhantomData<K>);

impl<'de, K: ObjectKey> serde::de::DeserializeSeed<'de> for IsObjectKey<K> {
    type Value = bool;

    fn deserialize<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<bool, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de, K: ObjectKey> serde::de::Visitor<'de> for IsObjectKey<K> {
    type Value = bool;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("an object key")
    }

    fn visit_str<E: serde::de::Error>(self, key: &str) -> Result<bool, E> {
        Ok(key == K::KEY)
    }
}

impl<'de, K: ObjectKey, T: Deserialize<'de>> serde::de::Visitor<'de> for ObjectEntryVisitor<K, T> {
    type Value = ObjectEntry<K, T>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("any JSON value")
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut value = None;
        while let Some(is_key) = map.next_key_seed(IsObjectKey::<K>(std::marker::PhantomData))? {
            if is_key {
                value = Some(map.next_value::<T>()?);
            } else {
                map.next_value::<serde::de::IgnoredAny>()?;
            }
        }
        Ok(ObjectEntry {
            value,
            key: std::marker::PhantomData,
        })
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
        self.absent()
    }

    fn visit_some<D: serde::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_any(self)
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_i128<E: serde::de::Error>(self, _: i128) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_u128<E: serde::de::Error>(self, _: u128) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<Self::Value, E> {
        self.absent()
    }

    fn visit_bytes<E: serde::de::Error>(self, _: &[u8]) -> Result<Self::Value, E> {
        self.absent()
    }
}

/// Decodes one media file row on its own, moving its decoded analysis into
/// the result.
fn row_to_title_media_file(row: &SqlRow) -> AppResult<TitleMediaFile> {
    let mut analysis = {
        let stored = row.opt_bytes("analysis").ok();
        AnalysisParts::from_stored(stored.as_ref().map(|stored| stored.as_deref()))
    };
    let analysis_attempt = media_analysis_attempt_from_row(row, || {
        (analysis.attempt_report.take(), analysis.attempt_disc.take())
    })?;
    let AnalysisParts {
        details,
        audio_languages,
        audio_streams,
        subtitle_languages,
        subtitle_codecs,
        subtitle_streams,
        dovi_profile,
        dovi_bl_compat_id,
        ..
    } = analysis;
    Ok(TitleMediaFile {
        analysis_details: details,
        dovi_profile,
        dovi_bl_compat_id,
        audio_languages,
        audio_streams,
        subtitle_languages,
        subtitle_codecs,
        subtitle_streams,
        ..title_media_file_columns(
            row,
            analysis_attempt,
            media_file_source_facts_from_row(row)?.map(Box::new),
        )?
    }
    .with_arr_media_fallback())
}

/// The analysis fields the subtitle facts read, deserialized straight from
/// the stored document; everything else in it, `details` included, is
/// skipped unread. A document these fields do not deserialize from is read
/// by [`AnalysisParts::from_json`], so it falls back exactly as the full read
/// does.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct StoredSubtitleAnalysisFields {
    audio_languages: Vec<String>,
    subtitle_languages: Vec<String>,
    subtitle_streams: Vec<scryer_application::SubtitleStreamDetail>,
}

/// What a file's stored analysis contributes to its subtitle facts, as
/// [`AnalysisParts`] would give it.
#[derive(Clone, Default)]
struct SubtitleAnalysisParts {
    /// `details.revision`; read only when the Arr fallback can apply.
    revision: u32,
    audio_languages: Vec<String>,
    subtitle_languages: Vec<String>,
    subtitle_streams: Vec<scryer_application::SubtitleStreamDetail>,
}

impl SubtitleAnalysisParts {
    /// `with_details`: the whole analysis is read, for the revision the Arr
    /// fallback decides on. Otherwise `details` is skipped and the revision
    /// left at zero.
    fn from_stored(stored: Option<Option<&[u8]>>, with_details: bool) -> Self {
        let Some(Some(stored)) = stored else {
            // No row, or a column that does not read: the full read's
            // defaults.
            return Self::from_parts(AnalysisParts::from_stored(stored));
        };
        let json = match scryer_infrastructure_sql::compressed_blob::decompress_text(
            stored,
            ANALYSIS_MAX_BYTES,
        ) {
            Ok(json) => json,
            Err(_) => return Self::from_parts(AnalysisParts::from_value(&JsonValue::Null)),
        };
        if !with_details
            && json.trim_start().starts_with('{')
            && let Ok(fields) = scryer_codec::json::from_str::<StoredSubtitleAnalysisFields>(&json)
        {
            return Self {
                revision: 0,
                audio_languages: scryer_application::normalize_detected_audio_languages(
                    fields.audio_languages.iter().map(String::as_str),
                ),
                subtitle_languages: scryer_application::normalize_detected_subtitle_languages(
                    fields.subtitle_languages.iter().map(String::as_str),
                ),
                subtitle_streams: normalized_subtitle_streams(fields.subtitle_streams),
            };
        }
        if json.trim().is_empty() {
            return Self::from_parts(AnalysisParts::from_stored(Some(Some(stored))));
        }
        Self::from_parts(AnalysisParts::from_json(&json))
    }

    fn from_parts(parts: AnalysisParts) -> Self {
        Self {
            revision: parts.details.revision,
            audio_languages: parts.audio_languages,
            subtitle_languages: parts.subtitle_languages,
            subtitle_streams: parts.subtitle_streams,
        }
    }
}

/// Subtitle streams with their languages normalized, as
/// [`AnalysisParts::normalized`] leaves them.
fn normalized_subtitle_streams(
    mut streams: Vec<scryer_application::SubtitleStreamDetail>,
) -> Vec<scryer_application::SubtitleStreamDetail> {
    for stream in &mut streams {
        stream.language = stream
            .language
            .as_deref()
            .and_then(scryer_application::normalize_detected_subtitle_language_code);
    }
    streams
}

/// What the ids of a subtitle facts read name.
#[derive(Clone, Copy)]
enum SubtitleFactsKey {
    Title,
    File,
}

/// A season or episode number, which `episodes` holds as text; zero when there
/// is none or it is no number.
fn stored_number(row: &SqlRow, column: &str) -> AppResult<i64> {
    Ok(row
        .opt_text(column)?
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0))
}

/// Decodes the rows of one subtitle facts read. A file on several rows, one
/// per episode, has its stored analysis decoded once.
#[derive(Default)]
struct SubtitleFactsRowDecoder {
    analyses: HashMap<String, (StoredAnalysis, bool, std::sync::Arc<SubtitleAnalysisParts>)>,
}

impl SubtitleFactsRowDecoder {
    fn subtitle_facts(
        &mut self,
        row: &SqlRow,
    ) -> AppResult<scryer_application::MediaFileSubtitleFacts> {
        let id = row.text("id")?;
        let scan_status = MediaFileScanStatus::from_stored(row.text("scan_status")?);
        let arr_file_evidence = row.opt_text("arr_file_evidence")?;
        // The full read replaces these facts with the Arr evidence while the
        // file has no published local analysis: never for a scanned file or
        // one without evidence. Only then is the analysis revision needed.
        let fallback_possible =
            scan_status != MediaFileScanStatus::Scanned && arr_file_evidence.is_some();
        let stored = row.opt_bytes("analysis").ok();
        let analysis = match self.analyses.get(&id) {
            Some((cached_stored, cached_with_details, parts))
                if *cached_stored == stored && *cached_with_details == fallback_possible =>
            {
                parts.clone()
            }
            _ => {
                let parts = std::sync::Arc::new(SubtitleAnalysisParts::from_stored(
                    stored.as_ref().map(|stored| stored.as_deref()),
                    fallback_possible,
                ));
                self.analyses
                    .insert(id.clone(), (stored, fallback_possible, parts.clone()));
                parts
            }
        };
        let mut facts = scryer_application::MediaFileSubtitleFacts {
            id,
            title_id: row.text("title_id")?,
            episode_id: row.opt_text("episode_id")?,
            position: scryer_application::subtitles::missing::SubtitleMissingPosition {
                season: stored_number(row, "season_number")?,
                episode: stored_number(row, "episode_number")?,
            },
            file_path: row.text("file_path")?,
            size_bytes: row.i64("size_bytes")?,
            container_format: row.opt_text("container_format")?,
            audio_languages: analysis.audio_languages.clone(),
            subtitle_languages: analysis.subtitle_languages.clone(),
            subtitle_streams: analysis.subtitle_streams.clone(),
        };
        if fallback_possible {
            let arr_file_evidence = arr_file_evidence
                .as_deref()
                .map(scryer_codec::json::from_str)
                .transpose()
                .map_err(repo_err)?;
            // The full read's own fallback, over the fields these facts hold.
            let file = TitleMediaFile {
                analysis_details: scryer_media_types::AnalysisDetails {
                    revision: analysis.revision,
                    ..Default::default()
                },
                scan_status,
                arr_file_evidence,
                container_format: facts.container_format.take(),
                audio_languages: std::mem::take(&mut facts.audio_languages),
                subtitle_languages: std::mem::take(&mut facts.subtitle_languages),
                subtitle_streams: std::mem::take(&mut facts.subtitle_streams),
                ..Default::default()
            }
            .with_arr_media_fallback();
            facts.container_format = file.container_format;
            facts.audio_languages = file.audio_languages;
            facts.subtitle_languages = file.subtitle_languages;
            facts.subtitle_streams = file.subtitle_streams;
        }
        Ok(facts)
    }
}

/// What a file's stored analysis contributes to a decoded media file row.
#[derive(Clone)]
struct AnalysisParts {
    details: scryer_media_types::AnalysisDetails,
    audio_languages: Vec<String>,
    audio_streams: Vec<scryer_application::AudioStreamDetail>,
    subtitle_languages: Vec<String>,
    subtitle_codecs: Vec<String>,
    subtitle_streams: Vec<scryer_application::SubtitleStreamDetail>,
    dovi_profile: Option<u8>,
    dovi_bl_compat_id: Option<u8>,
    /// `details.report` when the document carries a readable one; a succeeded
    /// attempt reports it.
    attempt_report: Option<scryer_media_types::ProbeReport>,
    /// `details.disc` when the document carries a readable one.
    attempt_disc: Option<scryer_media_types::DiscMetadata>,
}

/// The analysis fields a media file row reads, deserialized straight from the
/// stored document. Any field that does not deserialize sends the whole
/// document through [`AnalysisParts::from_value`], which falls back field by
/// field.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct StoredAnalysisFields {
    details: Option<scryer_media_types::AnalysisDetails>,
    audio_languages: Vec<String>,
    audio_streams: Vec<scryer_application::AudioStreamDetail>,
    subtitle_languages: Vec<String>,
    subtitle_codecs: Vec<String>,
    subtitle_streams: Vec<scryer_application::SubtitleStreamDetail>,
    dovi_profile: Option<u8>,
    dovi_bl_compat_id: Option<u8>,
}

/// Whether a stored analysis document carries `details.report`, read without
/// building the document. A `null` report reads as absent, as it never
/// deserializes into a report.
#[derive(serde::Deserialize)]
struct StoredReportPresence {
    #[serde(default)]
    details: Option<StoredDetailsReportPresence>,
}

#[derive(serde::Deserialize)]
struct StoredDetailsReportPresence {
    #[serde(default)]
    report: Option<serde::de::IgnoredAny>,
}

/// What `analysis_attempt_status` holds: `succeeded` for an attempt whose
/// analysis was stored, otherwise how the failed attempt's probe ended, by the
/// probe status's snake_case name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AnalysisAttemptStatus {
    Succeeded,
    Probe(scryer_media_types::ProbeStatus),
}

impl AnalysisAttemptStatus {
    /// The stored code.
    fn code(self) -> &'static str {
        use scryer_media_types::ProbeStatus;
        match self {
            Self::Succeeded => "succeeded",
            Self::Probe(ProbeStatus::Unknown) => "unknown",
            Self::Probe(ProbeStatus::Complete) => "complete",
            Self::Probe(ProbeStatus::Incomplete) => "incomplete",
            Self::Probe(ProbeStatus::Unsupported) => "unsupported",
            Self::Probe(ProbeStatus::Encrypted) => "encrypted",
            Self::Probe(ProbeStatus::Malformed) => "malformed",
        }
    }

    /// The status a stored code names; `None` for a code this build does not
    /// know.
    fn parse(code: &str) -> Option<Self> {
        use scryer_media_types::ProbeStatus;
        Some(match code {
            "succeeded" => Self::Succeeded,
            "unknown" => Self::Probe(ProbeStatus::Unknown),
            "complete" => Self::Probe(ProbeStatus::Complete),
            "incomplete" => Self::Probe(ProbeStatus::Incomplete),
            "unsupported" => Self::Probe(ProbeStatus::Unsupported),
            "encrypted" => Self::Probe(ProbeStatus::Encrypted),
            "malformed" => Self::Probe(ProbeStatus::Malformed),
            _ => return None,
        })
    }
}

impl AnalysisParts {
    /// Reads a stored analysis column value. A file without a stored analysis
    /// reads as the empty document, as a blank one always did; an unreadable
    /// one reads as null. Both give every field its default.
    fn from_stored(stored: Option<Option<&[u8]>>) -> Self {
        let empty = || Self::from_value(&JsonValue::Object(Default::default()));
        let stored = match stored {
            Some(Some(stored)) => stored,
            Some(None) => return empty(),
            None => return Self::from_value(&JsonValue::Null),
        };
        match scryer_infrastructure_sql::compressed_blob::decompress_text(
            stored,
            ANALYSIS_MAX_BYTES,
        ) {
            Ok(json) if json.trim().is_empty() => empty(),
            Ok(json) => Self::from_json(&json),
            Err(_) => Self::from_value(&JsonValue::Null),
        }
    }

    fn from_json(json: &str) -> Self {
        if json.trim_start().starts_with('{')
            && let Ok(fields) = scryer_codec::json::from_str::<StoredAnalysisFields>(json)
        {
            let (details, attempt_report) = match fields.details {
                None => (Default::default(), None),
                // A default report may also mean the details carry no report,
                // which a succeeded attempt reads differently; settle it from
                // the document itself.
                // The details read, so a report that is present read as this
                // default; only whether the key is there is left to settle.
                Some(details) if details.report == scryer_media_types::ProbeReport::default() => {
                    let attempt_report = scryer_codec::json::from_str::<StoredReportPresence>(json)
                        .ok()
                        .and_then(|presence| presence.details?.report)
                        .map(|_| scryer_media_types::ProbeReport::default());
                    (details, attempt_report)
                }
                Some(details) => {
                    let attempt_report = Some(details.report.clone());
                    (details, attempt_report)
                }
            };
            let attempt_disc = details.disc.clone();
            return Self::normalized(
                details,
                fields.audio_languages,
                fields.audio_streams,
                fields.subtitle_languages,
                fields.subtitle_codecs,
                fields.subtitle_streams,
                fields.dovi_profile,
                fields.dovi_bl_compat_id,
                attempt_report,
                attempt_disc,
            );
        }
        Self::from_value(&scryer_codec::json::from_str(json).unwrap_or(JsonValue::Null))
    }

    /// Reads each field on its own, so one unreadable field falls back to its
    /// default without affecting the others.
    fn from_value(analysis: &JsonValue) -> Self {
        Self::normalized(
            analysis
                .get("details")
                .and_then(|details| scryer_media_types::AnalysisDetails::deserialize(details).ok())
                .unwrap_or_default(),
            analysis_array_field(analysis, "audio_languages"),
            analysis_array_field(analysis, "audio_streams"),
            analysis_array_field(analysis, "subtitle_languages"),
            analysis_array_field(analysis, "subtitle_codecs"),
            analysis_array_field(analysis, "subtitle_streams"),
            analysis_u8_field(analysis, "dovi_profile"),
            analysis_u8_field(analysis, "dovi_bl_compat_id"),
            attempt_report_from_value(analysis),
            analysis
                .get("details")
                .and_then(|details| details.get("disc"))
                .and_then(|disc| scryer_media_types::DiscMetadata::deserialize(disc).ok()),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn normalized(
        details: scryer_media_types::AnalysisDetails,
        audio_language_values: Vec<String>,
        mut audio_streams: Vec<scryer_application::AudioStreamDetail>,
        subtitle_language_values: Vec<String>,
        subtitle_codecs: Vec<String>,
        subtitle_streams: Vec<scryer_application::SubtitleStreamDetail>,
        dovi_profile: Option<u8>,
        dovi_bl_compat_id: Option<u8>,
        attempt_report: Option<scryer_media_types::ProbeReport>,
        attempt_disc: Option<scryer_media_types::DiscMetadata>,
    ) -> Self {
        let audio_languages = scryer_application::normalize_detected_audio_languages(
            audio_language_values.iter().map(String::as_str),
        );
        for stream in &mut audio_streams {
            stream.language = stream
                .language
                .as_deref()
                .and_then(scryer_application::normalize_detected_audio_language_code);
        }
        let subtitle_languages = scryer_application::normalize_detected_subtitle_languages(
            subtitle_language_values.iter().map(String::as_str),
        );
        let subtitle_streams = normalized_subtitle_streams(subtitle_streams);
        Self {
            details,
            audio_languages,
            audio_streams,
            subtitle_languages,
            subtitle_codecs,
            subtitle_streams,
            dovi_profile,
            dovi_bl_compat_id,
            attempt_report,
            attempt_disc,
        }
    }
}

fn attempt_report_from_value(analysis: &JsonValue) -> Option<scryer_media_types::ProbeReport> {
    analysis
        .get("details")
        .and_then(|details| details.get("report"))
        .and_then(|report| scryer_media_types::ProbeReport::deserialize(report).ok())
}

type StoredAnalysis = Option<Option<Vec<u8>>>;

/// Decodes the media file rows of one read. A statement that returns a file
/// on several rows, one per episode, decodes its stored analysis once.
#[derive(Default)]
struct MediaFileRowDecoder {
    analyses: HashMap<String, (StoredAnalysis, std::sync::Arc<AnalysisParts>)>,
    /// Each file's source facts, decoded once, with the stored source
    /// analysis they were decoded from.
    sources: HashMap<
        String,
        (
            Option<Vec<u8>>,
            Option<scryer_application::MediaFileSourceFacts>,
        ),
    >,
}

impl MediaFileRowDecoder {
    fn analysis(&mut self, row: &SqlRow) -> std::sync::Arc<AnalysisParts> {
        let stored = row.opt_bytes("analysis").ok();
        let decode = |stored: &StoredAnalysis| {
            std::sync::Arc::new(AnalysisParts::from_stored(
                stored.as_ref().map(|stored| stored.as_deref()),
            ))
        };
        let Ok(id) = row.text("id") else {
            return decode(&stored);
        };
        if let Some((cached_stored, parts)) = self.analyses.get(&id)
            && *cached_stored == stored
        {
            return parts.clone();
        }
        let parts = decode(&stored);
        self.analyses.insert(id, (stored, parts.clone()));
        parts
    }

    /// The row's source facts; a file the read already decoded on an earlier
    /// row, with the same stored source analysis, reuses that decode.
    fn source(
        &mut self,
        row: &SqlRow,
    ) -> AppResult<Option<Box<scryer_application::MediaFileSourceFacts>>> {
        let Some(id) = row.opt_text("source_media_file_id")? else {
            return Ok(None);
        };
        let stored = row.opt_bytes("source_analysis")?;
        if let Some((cached_stored, facts)) = self.sources.get(&id)
            && *cached_stored == stored
        {
            return Ok(facts.clone().map(Box::new));
        }
        let facts = media_file_source_facts_from_row(row)?;
        self.sources.insert(id, (stored, facts.clone()));
        Ok(facts.map(Box::new))
    }

    fn title_media_file(&mut self, row: &SqlRow) -> AppResult<TitleMediaFile> {
        let analysis = self.analysis(row);
        let analysis_attempt = media_analysis_attempt_from_row(row, || {
            (
                analysis.attempt_report.clone(),
                analysis.attempt_disc.clone(),
            )
        })?;
        Ok(TitleMediaFile {
            analysis_details: analysis.details.clone(),
            // Dolby Vision has no dedicated column: it rides in the serialized
            // analysis, so rows written before it was captured read as `None`.
            dovi_profile: analysis.dovi_profile,
            dovi_bl_compat_id: analysis.dovi_bl_compat_id,
            audio_languages: analysis.audio_languages.clone(),
            audio_streams: analysis.audio_streams.clone(),
            subtitle_languages: analysis.subtitle_languages.clone(),
            subtitle_codecs: analysis.subtitle_codecs.clone(),
            subtitle_streams: analysis.subtitle_streams.clone(),
            ..title_media_file_columns(row, analysis_attempt, self.source(row)?)?
        }
        .with_arr_media_fallback())
    }
}

/// Every column-backed field of a media file row, with `analysis_attempt`
/// placed first; the fields read from the stored analysis are left at their
/// defaults for the caller to fill.
fn title_media_file_columns(
    row: &SqlRow,
    analysis_attempt: Option<scryer_media_types::AnalysisAttempt>,
    source: Option<Box<scryer_application::MediaFileSourceFacts>>,
) -> AppResult<TitleMediaFile> {
    let scryer_application::MediaFileSummary {
        id,
        title_id,
        episode_id,
        series_movie_link_ids,
        file_path,
        size_bytes,
        announced_size_bytes,
        role,
        profile_slot,
        source_signature_scheme,
        source_signature_value,
        content_hashes,
        quality_label,
        scan_status,
        created_at,
        scene_name,
        release_group,
        source_type,
        edition,
        acquisition_score,
        indexer_source,
        grabbed_release_title,
        grabbed_at,
        original_file_path,
        release_hash,
    } = media_file_summary_from_row(row)?;
    // As `record_media_analysis_attempt` writes it.
    let analysis_attempt_of_this_source =
        row.opt_text("analysis_attempt_source")?
            .is_some_and(|source| {
                source
                    == format!(
                        "{size_bytes}:{}:{}",
                        source_signature_scheme.as_deref().unwrap_or_default(),
                        source_signature_value.as_deref().unwrap_or_default()
                    )
            });
    Ok(TitleMediaFile {
        analysis_attempt,
        analysis_attempt_of_this_source,
        id,
        title_id,
        episode_id,
        series_movie_link_ids,
        file_path,
        size_bytes,
        announced_size_bytes,
        role,
        profile_slot,
        source_signature_scheme,
        source_signature_value,
        content_hashes,
        quality_label,
        scan_status,
        created_at,
        video_codec: parse_stored_video_codec(row.opt_text("video_codec")?)?,
        video_width: row.opt_i32("video_width")?,
        video_height: row.opt_i32("video_height")?,
        video_bitrate_kbps: row.opt_i32("video_bitrate_kbps")?,
        video_bit_depth: row.opt_i32("video_bit_depth")?,
        video_hdr_format: row.opt_text("video_hdr_format")?,
        video_frame_rate: row.opt_text("video_frame_rate")?,
        video_profile: row.opt_text("video_profile")?,
        audio_codec: row.opt_text("audio_codec")?,
        audio_profile: row.opt_text("audio_profile")?,
        audio_channels: row.opt_i32("audio_channels")?,
        audio_bitrate_kbps: row.opt_i32("audio_bitrate_kbps")?,
        has_multiaudio: row.opt_bool("has_multiaudio")?.unwrap_or(false),
        duration_seconds: row.opt_i32("duration_seconds")?,
        num_chapters: row.opt_i32("num_chapters")?,
        container_format: row.opt_text("container_format")?,
        scene_name,
        release_group,
        source_type,
        resolution: row.opt_text("resolution")?,
        video_codec_parsed: parse_stored_video_codec(row.opt_text("video_codec_parsed")?)?,
        audio_codec_parsed: row.opt_text("audio_codec_parsed")?,
        audio_channels_parsed: row.opt_text("audio_channels_parsed")?,
        acquisition_score,
        scoring_log: row.opt_text("scoring_log")?,
        indexer_source,
        grabbed_release_title,
        grabbed_at,
        edition,
        original_file_path,
        release_hash,
        release_listing_json: row.opt_text("release_listing_json")?,
        arr_file_evidence: row
            .opt_text("arr_file_evidence")?
            .as_deref()
            .map(scryer_codec::json::from_str)
            .transpose()
            .map_err(repo_err)?,
        source,
        ..Default::default()
    })
}

/// The `WHERE` filter, and its arguments, naming one media file row: by its
/// id, or by its title and stored path. Both are served by an index.
fn hash_row_filter(row: &scryer_application::disk::HashRow) -> (&'static str, Vec<SqlArg>) {
    use scryer_application::disk::HashRow;
    match row {
        HashRow::Id(id) => ("id = {}", vec![SqlArg::Text(id.clone())]),
        HashRow::TitlePath { title_id, path } => (
            "title_id = {} AND file_path = {}",
            vec![SqlArg::Text(title_id.clone()), SqlArg::Text(path.clone())],
        ),
    }
}

/// Reads the migration-0205 columns off a media file row.
///
/// The CRC is stored as text because it is a `u64` and neither engine has an
/// unsigned 64-bit column; an unparseable or untagged CRC reads back as absent
/// rather than as a number nothing can compare against. A missing
/// `full_blake3` means the whole group is absent — that is exactly the state
/// FR-046 invalidation writes.
fn row_to_persisted_content_hashes(
    row: &SqlRow,
) -> AppResult<Option<scryer_application::location::model::PersistedContentHashes>> {
    use scryer_application::location::model::{MoveCrcAlgorithm, PersistedContentHashes};

    let Some(full_blake3) = row
        .opt_text("full_blake3")?
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };

    let crc_algorithm = row
        .opt_text("move_crc_algorithm")?
        .and_then(|value| MoveCrcAlgorithm::from_setting(&value).ok());
    let move_crc = row
        .opt_text("move_crc")?
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|_| crc_algorithm.is_some());

    Ok(Some(PersistedContentHashes {
        full_blake3,
        move_crc,
        crc_algorithm,
        hash_computed_at: row.opt_timestamp("hash_computed_at")?,
        mark: row
            .opt_text("full_hash_mark")?
            .filter(|mark| !mark.trim().is_empty()),
    }))
}

fn string_array_from_json_column(row: &SqlRow, column: &str, context: &str) -> Vec<String> {
    match row.opt_text(column) {
        Ok(Some(json)) => match scryer_codec::json::from_str::<Vec<String>>(&json) {
            Ok(mut values) => {
                values.sort();
                values.dedup();
                values
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    column,
                    context,
                    "failed to parse media file JSON string array column; treating row as empty"
                );
                Vec::new()
            }
        },
        Ok(None) | Err(_) => Vec::new(),
    }
}

pub(super) fn parse_stored_video_codec(
    raw: Option<String>,
) -> AppResult<Option<scryer_application::VideoCodec>> {
    raw.map(|value| {
        scryer_application::VideoCodec::parse(value.as_str())
            .ok_or_else(|| repo_err(format!("invalid stored video codec {value:?}")))
    })
    .transpose()
}

fn row_to_episode_scoped_media_file<F: MediaFileRead>(
    decoder: &mut F::Decoder,
    row: &SqlRow,
) -> AppResult<EpisodeScopedMediaFile<F>> {
    let media_file = F::decode(decoder, row)?;
    let title_role = row
        .opt_text("title_role")?
        .as_deref()
        .map(scryer_application::MediaFileRole::from_label)
        .unwrap_or_default();
    let mut episode_ids =
        string_array_from_json_column(row, "episode_ids_json", "media_files.episode_ids_json");
    episode_ids.sort();
    episode_ids.dedup();
    let mut primary_episode_ids = string_array_from_json_column(
        row,
        "primary_episode_ids_json",
        "media_files.primary_episode_ids_json",
    );
    primary_episode_ids.sort();
    primary_episode_ids.dedup();

    Ok(EpisodeScopedMediaFile {
        media_file,
        title_role,
        episode_ids,
        primary_episode_ids,
    })
}

use scryer_infrastructure_sql::compressed_blob::MEDIA_ANALYSIS_MAX_BYTES as ANALYSIS_MAX_BYTES;

/// Stores an analysis document as one zstd frame.
fn encode_media_analysis(analysis_json: &str) -> AppResult<Vec<u8>> {
    scryer_infrastructure_sql::compressed_blob::compress_text(analysis_json, ANALYSIS_MAX_BYTES)
}

fn analysis_u8_field(analysis: &JsonValue, field: &str) -> Option<u8> {
    analysis
        .get(field)
        .and_then(JsonValue::as_u64)
        .and_then(|value| u8::try_from(value).ok())
}

fn analysis_array_field<T: DeserializeOwned>(analysis: &JsonValue, field: &str) -> Vec<T> {
    analysis
        .get(field)
        .and_then(|value| Vec::<T>::deserialize(value).ok())
        .unwrap_or_default()
}

async fn execute_write(
    datastore: &StoreDatastore,
    op_name: &'static str,
    sql: impl Into<String>,
    args: Vec<SqlArg>,
) -> AppResult<u64> {
    let sql = sql.into();
    SqlRuntime::run_in_transaction(datastore, op_name, move |tx| {
        let sql = sql.clone();
        let args = args.clone();
        Box::pin(async move { SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await })
    })
    .await
}

/// The missing-episode anti-join, built once so the planner shape can be
/// asserted in a test without going through the repository method.
///
/// Episode monitoring is authoritative; a season does not veto an
/// individually monitored episode. Keep the collection ownership join.
fn missing_scope_episode_sql(
    dialect: SqlDialect,
    title_monitoring: &str,
    title_filter: &str,
    live_file: &str,
) -> String {
    format!(
        "SELECT e.id AS episode_id, e.title_id, t.library_id, t.facet,
                e.collection_id, e.season_number, e.episode_number, e.air_date,
                t.created_at AS title_created_at
           FROM episodes e
          INNER JOIN titles t ON t.id = e.title_id
          INNER JOIN collections c ON c.id = e.collection_id AND c.title_id = t.id
          WHERE {} AND {} AND {}
            {title_filter}
            AND t.deleted_at IS NULL
            AND NOT EXISTS (
                SELECT 1 FROM file_episode_map fem
                 INNER JOIN media_files mf ON mf.id = fem.file_id
                 WHERE fem.episode_id = e.id
                   AND fem.role = 'primary'
                   AND {live_file}
            )
          ORDER BY e.id",
        title_monitoring,
        bool_column_is_true(dialect, "e.monitored"),
        searchable_episode_sql("e"),
    )
}

#[cfg(test)]
#[path = "media_file_store_profile_slot_tests.rs"]
mod profile_slot_tests;

#[cfg(test)]
#[path = "media_file_store_source_tests.rs"]
mod source_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn analysis_attempt_status_codes_are_the_stored_names_and_read_back() {
        use super::AnalysisAttemptStatus;
        use scryer_media_types::ProbeStatus;
        for (status, code) in [
            (AnalysisAttemptStatus::Succeeded, "succeeded"),
            (
                AnalysisAttemptStatus::Probe(ProbeStatus::Unknown),
                "unknown",
            ),
            (
                AnalysisAttemptStatus::Probe(ProbeStatus::Complete),
                "complete",
            ),
            (
                AnalysisAttemptStatus::Probe(ProbeStatus::Incomplete),
                "incomplete",
            ),
            (
                AnalysisAttemptStatus::Probe(ProbeStatus::Unsupported),
                "unsupported",
            ),
            (
                AnalysisAttemptStatus::Probe(ProbeStatus::Encrypted),
                "encrypted",
            ),
            (
                AnalysisAttemptStatus::Probe(ProbeStatus::Malformed),
                "malformed",
            ),
        ] {
            assert_eq!(status.code(), code);
            assert_eq!(AnalysisAttemptStatus::parse(code), Some(status));
        }
        for unknown in ["", "Succeeded", "complete ", "probing"] {
            assert_eq!(AnalysisAttemptStatus::parse(unknown), None, "{unknown:?}");
        }
    }

    /// The stored scan-status codes, byte for byte; each reads back as its
    /// status, and is a plain lowercase word a query may carry as a literal.
    #[test]
    fn scan_status_codes_are_the_stored_names_and_read_back() {
        use super::MediaFileScanStatus;
        for (status, code) in [
            (MediaFileScanStatus::Pending, "pending"),
            (MediaFileScanStatus::Imported, "imported"),
            (MediaFileScanStatus::Scanned, "scanned"),
            (MediaFileScanStatus::ScanFailed, "scan_failed"),
            (MediaFileScanStatus::ReviewRequired, "review_required"),
        ] {
            assert_eq!(status.code(), code);
            assert_eq!(MediaFileScanStatus::from_stored(code.to_owned()), status);
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'_'),
                "{code:?}"
            );
        }
        for unknown in ["", "Scanned", "scanned ", "failed"] {
            assert_eq!(
                MediaFileScanStatus::from_stored(unknown.to_owned()),
                MediaFileScanStatus::Other(unknown.to_owned())
            );
        }
    }

    #[test]
    fn report_presence_reads_only_whether_details_carry_a_report() {
        let present = |json: &str| {
            scryer_codec::json::from_str::<super::StoredReportPresence>(json)
                .ok()
                .and_then(|presence| presence.details?.report)
                .is_some()
        };
        assert!(present(
            r#"{"details":{"report":{"status":"unknown"}},"audio_languages":[]}"#
        ));
        assert!(!present(r#"{"details":{"revision":1}}"#));
        assert!(!present(r#"{"details":{"report":null}}"#));
        assert!(!present(r#"{"audio_languages":["eng"]}"#));
    }

    use super::*;
    use crate::media::shows::store::ShowStore;
    use crate::media::titles::store::TitleStore;
    use chrono::Utc;
    use scryer_application::{
        AudioStreamDetail, MediaFileAnalysis, MediaFileAssociations, MediaFileRepository,
        MediaFileRole, ShowRepository, TitleRepository,
    };
    use scryer_domain::{
        Collection, CollectionType, Episode, MediaFacet, MovieEntity, SeriesMovieLink, Title,
    };
    use scryer_infrastructure_datastore::SqliteServices;

    /// The stored path of each asked file that has a row, in one read; ids
    /// with no row are left out.
    #[tokio::test]
    async fn media_file_paths_are_read_for_the_asked_ids_only() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("paths.db").to_string_lossy())
            .await
            .unwrap();
        title_store(&services)
            .create(make_test_series_title("selected"))
            .await
            .unwrap();
        let files = media_file_store(&services);
        let mut ids = Vec::new();
        for name in ["first", "second", "unasked"] {
            ids.push(
                files
                    .insert_media_file(&InsertMediaFileInput {
                        title_id: "selected".into(),
                        file_path: format!("/synthetic/{name}.mkv"),
                        ..Default::default()
                    })
                    .await
                    .unwrap(),
            );
        }
        let mut paths = files
            .list_media_file_paths(&[ids[0].clone(), ids[1].clone(), "no-such-file".into()])
            .await
            .unwrap();
        paths.sort();
        let mut expected = vec![
            (ids[0].clone(), "/synthetic/first.mkv".to_string()),
            (ids[1].clone(), "/synthetic/second.mkv".to_string()),
        ];
        expected.sort();
        assert_eq!(paths, expected);
        assert!(files.list_media_file_paths(&[]).await.unwrap().is_empty());
    }

    /// Only the title's own live files of the asked size are read, each once.
    #[tokio::test]
    async fn title_media_file_paths_of_a_size_are_the_titles_files_of_that_size() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("sizes.db").to_string_lossy())
            .await
            .unwrap();
        for title in ["selected", "other"] {
            title_store(&services)
                .create(make_test_series_title(title))
                .await
                .unwrap();
        }
        let files = media_file_store(&services);
        let mut ids = Vec::new();
        for (title, name, size) in [
            ("selected", "same-a", 4096),
            ("selected", "same-b", 4096),
            ("selected", "bigger", 8192),
            ("other", "same-other", 4096),
        ] {
            ids.push(
                files
                    .insert_media_file(&InsertMediaFileInput {
                        title_id: title.into(),
                        file_path: format!("/synthetic/{name}.mkv"),
                        size_bytes: size,
                        ..Default::default()
                    })
                    .await
                    .unwrap(),
            );
        }
        let mut paths = files
            .list_title_media_file_paths_of_size("selected", 4096)
            .await
            .unwrap();
        paths.sort();
        let mut expected = vec![
            (ids[0].clone(), "/synthetic/same-a.mkv".to_string()),
            (ids[1].clone(), "/synthetic/same-b.mkv".to_string()),
        ];
        expected.sort();
        assert_eq!(paths, expected);
        assert!(
            files
                .list_title_media_file_paths_of_size("selected", 1)
                .await
                .unwrap()
                .is_empty()
        );
    }

    /// The several-title read answers every link id the one-title read
    /// answers for any of the titles, each once.
    #[tokio::test]
    async fn series_movie_links_with_files_read_for_several_titles_as_one_by_one() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("links.db").to_string_lossy())
            .await
            .unwrap();
        for id in ["series-a", "series-b", "series-c"] {
            title_store(&services)
                .create(make_test_series_title(id))
                .await
                .unwrap();
        }
        let datastore = services.datastore();
        execute_write(
            &datastore,
            "test_movie_entity",
            "INSERT INTO movie_entities (id, title, created_at, updated_at)
             VALUES ('entity-1', 'Synthetic Interlude', '2026-01-01T00:00:00Z',
                     '2026-01-01T00:00:00Z')",
            vec![],
        )
        .await
        .unwrap();
        for (link, series) in [
            ("link-a", "series-a"),
            ("link-b", "series-b"),
            ("link-c", "series-c"),
        ] {
            execute_write(
                &datastore,
                "test_series_movie_link",
                "INSERT INTO series_movie_links (id, series_title_id, movie_entity_id,
                                                 created_at, updated_at)
                 VALUES ({}, {}, 'entity-1', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                vec![SqlArg::Text(link.into()), SqlArg::Text(series.into())],
            )
            .await
            .unwrap();
        }
        let files = media_file_store(&services);
        // Series a's file carries its own link and series b's; series b's
        // carries b's; series c has a link but no file.
        for (series, links) in [
            ("series-a", vec!["link-a", "link-b"]),
            ("series-b", vec!["link-b"]),
        ] {
            let file_id = files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: series.into(),
                    file_path: format!("/synthetic/{series}.mkv"),
                    ..Default::default()
                })
                .await
                .unwrap();
            for link in links {
                execute_write(
                    &datastore,
                    "test_file_link",
                    "INSERT INTO file_series_movie_link_map (file_id, series_movie_link_id)
                     VALUES ({}, {})",
                    vec![SqlArg::Text(file_id.clone()), SqlArg::Text(link.into())],
                )
                .await
                .unwrap();
            }
        }
        let titles: Vec<String> = ["series-a", "series-b", "series-c"]
            .into_iter()
            .map(String::from)
            .collect();
        let mut one_by_one = std::collections::BTreeSet::new();
        for title in &titles {
            one_by_one.extend(
                files
                    .list_series_movie_link_ids_with_files_for_title(title)
                    .await
                    .unwrap(),
            );
        }
        let together = files
            .list_series_movie_link_ids_with_files_for_titles(&titles)
            .await
            .unwrap();
        let unique: std::collections::BTreeSet<String> = together.iter().cloned().collect();
        assert_eq!(
            together.len(),
            unique.len(),
            "each link id once: {together:?}"
        );
        assert_eq!(unique, one_by_one);
        assert_eq!(
            unique.into_iter().collect::<Vec<_>>(),
            vec!["link-a".to_string(), "link-b".to_string()]
        );
        assert!(
            files
                .list_series_movie_link_ids_with_files_for_titles(&[])
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn score_evaluation_episode_selection_deduplicates_shared_files() {
        use scryer_application::ScoreRefreshSelection;
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("episodes.db").to_string_lossy())
            .await
            .unwrap();
        title_store(&services)
            .create(make_test_series_title("selected"))
            .await
            .unwrap();
        let shows = show_store(&services);
        let files = media_file_store(&services);
        for id in ["episode-a", "episode-b", "unselected"] {
            shows
                .create_episode(Episode {
                    layout: None,
                    id: id.into(),
                    title_id: "selected".into(),
                    collection_id: None,
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: None,
                    season_number: Some("1".into()),
                    episode_label: None,
                    title: None,
                    air_date: None,
                    duration_seconds: Some(1800),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: false,
                    created_at: Utc::now(),
                })
                .await
                .unwrap();
        }
        let mut expected = Vec::new();
        for (path, episodes) in [
            ("shared", vec!["episode-a", "episode-b"]),
            ("individual", vec!["episode-b"]),
            ("unrelated", vec!["unselected"]),
        ] {
            let id = files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: "selected".into(),
                    file_path: format!("/synthetic/{path}.mkv"),
                    ..Default::default()
                })
                .await
                .unwrap();
            for episode in episodes {
                files.link_file_to_episode(&id, episode).await.unwrap();
            }
            if path != "unrelated" {
                expected.push(id);
            }
        }
        expected.sort();
        let scope = ScoreRefreshSelection::Episodes(vec![
            "episode-a".into(),
            "episode-b".into(),
            "episode-a".into(),
        ]);
        assert_eq!(
            files.score_refresh_page(&scope, "").await.unwrap(),
            expected
        );
        assert_eq!(
            files
                .score_refresh_page(&scope, &expected[0])
                .await
                .unwrap(),
            vec![expected[1].clone()]
        );
        assert_eq!(
            files
                .score_refresh_page(
                    &ScoreRefreshSelection::Episodes(vec!["episode-a".into()]),
                    ""
                )
                .await
                .unwrap()
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn score_evaluation_selection_and_persistence_preserve_acquisition_evidence() {
        use scryer_application::{FileScoreEvaluation, ScoreRefreshSelection};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scores.db");
        let services = SqliteServices::new(path.to_string_lossy()).await.unwrap();
        let files = media_file_store(&services);
        let titles = title_store(&services);
        for id in ["selected", "unselected"] {
            titles.create(make_test_series_title(id)).await.unwrap();
        }
        let mut selected = Vec::new();
        for (index, role) in [MediaFileRole::Primary, MediaFileRole::Additional]
            .into_iter()
            .enumerate()
        {
            selected.push(
                files
                    .insert_media_file(&InsertMediaFileInput {
                        title_id: "selected".into(),
                        file_path: format!("/synthetic/{index}.mkv"),
                        role,
                        acquisition_score: Some(17),
                        scoring_log: Some("acquisition evidence".into()),
                        ..Default::default()
                    })
                    .await
                    .unwrap(),
            );
        }
        files
            .insert_media_file(&InsertMediaFileInput {
                title_id: "unselected".into(),
                file_path: "/synthetic/other.mkv".into(),
                ..Default::default()
            })
            .await
            .unwrap();
        selected.sort();
        let scope = ScoreRefreshSelection::Titles(vec!["selected".into(), "selected".into()]);
        assert_eq!(
            files.score_refresh_page(&scope, "").await.unwrap(),
            selected
        );
        assert_eq!(
            files
                .score_refresh_page(&scope, &selected[0])
                .await
                .unwrap(),
            vec![selected[1].clone()]
        );
        assert!(
            files
                .score_refresh_page(&ScoreRefreshSelection::Files(vec![]), "")
                .await
                .unwrap()
                .is_empty()
        );
        let evaluation = FileScoreEvaluation {
            score: -5,
            evaluated_at: "2026-01-01T00:00:00Z".into(),
            fingerprint: "inputs-a".into(),
            time_sensitive: false,
            entries: vec![],
            rejection_codes: vec!["minimum_score".into()],
        };
        assert!(
            files
                .get_score_evaluation(&selected[0])
                .await
                .unwrap()
                .is_none()
        );
        files
            .save_score_evaluation(&selected[0], "selected", &evaluation)
            .await
            .unwrap();
        assert!(
            files
                .save_score_evaluation(&selected[0], "unselected", &evaluation)
                .await
                .is_err()
        );
        let row = files
            .get_media_file_by_id(&selected[0])
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.acquisition_score, Some(17));
        assert_eq!(row.scoring_log.as_deref(), Some("acquisition evidence"));
        let reopened = SqliteServices::new(path.to_string_lossy()).await.unwrap();
        assert_eq!(
            media_file_store(&reopened)
                .get_score_evaluation(&selected[0])
                .await
                .unwrap()
                .unwrap()
                .score,
            -5
        );
    }

    /// A single-title missing-scope derivation must be driven by the episode
    /// index on `title_id`, not by a full scan of `episodes`. The catalog-wide
    /// form of this query reads the whole btree by design (it has no filter to
    /// narrow it); the per-title form is what interactive and per-title
    /// acquisition work runs, and it must stay bounded as the catalog grows.
    #[tokio::test]
    async fn single_title_missing_episode_query_uses_the_title_index() {
        let db = std::env::temp_dir().join(format!(
            "scryer_missing_scope_plan_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");

        let live_file = live_media_file_predicate(SqlDialect::Sqlite, "mf");
        let sql = missing_scope_episode_sql(
            SqlDialect::Sqlite,
            &bool_column_is_true(SqlDialect::Sqlite, "t.monitored"),
            "AND t.id = {}",
            &live_file,
        );

        let datastore = services.datastore();
        let plan = SqlRuntime::fetch_all(
            datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &[SqlArg::Text("some-title".to_string())],
        )
        .await
        .expect("query plan should explain");
        let plan_text = plan
            .iter()
            .map(|row| row.text("detail").expect("plan detail should read"))
            .collect::<Vec<_>>()
            .join("\n");

        assert!(
            !plan_text.contains("SCAN e"),
            "the per-title missing-episode query must not scan all episodes; plan was:\n{plan_text}"
        );
        assert!(
            plan_text.contains("SEARCH e USING INDEX idx_episodes_title"),
            "the per-title missing-episode query should drive off idx_episodes_title; \
             plan was:\n{plan_text}"
        );
        assert!(
            !plan_text.contains("SCAN fem") && !plan_text.contains("SCAN mf"),
            "the primary-file anti-join must stay indexed; plan was:\n{plan_text}"
        );

        let _ = std::fs::remove_file(db);
    }

    #[cfg(windows)]
    #[test]
    fn windows_plain_media_file_path_lookup_normalizes_case_and_separators() {
        assert_eq!(
            normalize_windows_plain_media_file_path_lookup("C:/Media/Show/Episode.mkv"),
            "c:\\media\\show\\episode.mkv"
        );
    }

    fn make_test_series_title(id: &str) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: id.to_string(),
            name: "Live Query Test".to_string(),
            facet: MediaFacet::Series,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/series"),
            created_by: None,
            created_at: Utc::now(),
            year: Some(2026),
            overview: Some("overview".to_string()),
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

    fn title_store(services: &SqliteServices) -> TitleStore {
        TitleStore::new(services.datastore())
    }

    fn show_store(services: &SqliteServices) -> ShowStore {
        ShowStore::new(crate::queries::sql_runtime::StoreDatastore::Sqlite {
            pool: services.pool().clone(),
            writer_gate: services.writer_gate(),
        })
    }

    fn media_file_store(services: &SqliteServices) -> MediaFileStore {
        MediaFileStore::new(services.datastore())
    }

    #[tokio::test]
    async fn media_file_source_round_trips_and_keeps_the_first_recorded() {
        use scryer_application::location::model::PersistedContentHashes;
        use scryer_application::{MediaFileSource, MediaFileSourceKind, VideoCodec};

        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("sources.db").to_string_lossy())
            .await
            .unwrap();
        let store = media_file_store(&services);
        let title = make_test_series_title("source-owner");
        title_store(&services).create(title.clone()).await.unwrap();

        let id = store
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/data/series/Sample.Show.S01E01.mkv".into(),
                size_bytes: 30_000,
                announced_size_bytes: Some(30_500),
                quality_label: Some("1080p".into()),
                scene_name: Some("Sample.Show.S01E01.1080p.BluRay.REMUX-SYNTH".into()),
                release_group: Some("SYNTH".into()),
                source_type: Some("Remux".into()),
                video_codec_parsed: Some(VideoCodec::H264),
                grabbed_release_title: Some("Sample.Show.S01E01.1080p.BluRay.REMUX-SYNTH".into()),
                grabbed_at: Some("2026-01-02T03:04:05Z".into()),
                acquisition_score: Some(1_234),
                ..Default::default()
            })
            .await
            .unwrap();
        store
            .update_media_file_analysis(
                &id,
                MediaFileAnalysis {
                    video_codec: Some(VideoCodec::H264),
                    video_width: Some(1920),
                    video_height: Some(1080),
                    duration_seconds: Some(2_700),
                    audio_languages: vec!["eng".into()],
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let original = store.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert!(original.source.is_none());

        let mut source = MediaFileSource::external_encode_of(&original, Utc::now());
        source.content_hashes = Some(PersistedContentHashes {
            full_blake3: "synthetic-blake3".into(),
            move_crc: None,
            crc_algorithm: None,
            hash_computed_at: Some(Utc::now()),
            mark: None,
        });
        source.encoder_name = Some("synthetic-encoder".into());
        assert!(store.record_media_file_source(&source).await.unwrap());

        // A second source never replaces the first.
        let mut later = source.clone();
        later.facts.size_bytes = 1;
        later.facts.kind = MediaFileSourceKind::Transcode;
        assert!(!store.record_media_file_source(&later).await.unwrap());

        // No source is recorded for a file that does not exist.
        let mut orphan = source.clone();
        orphan.media_file_id = "missing-file".into();
        assert!(!store.record_media_file_source(&orphan).await.unwrap());

        for file in [
            store.get_media_file_by_id(&id).await.unwrap().unwrap(),
            store
                .list_media_files_for_title(&title.id)
                .await
                .unwrap()
                .remove(0),
        ] {
            let facts = file.source.as_deref().expect("source facts are read");
            assert_eq!(facts.kind, MediaFileSourceKind::ExternalEncode);
            assert_eq!(facts.size_bytes, 30_000);
            assert_eq!(facts.announced_size_bytes, Some(30_500));
            assert_eq!(facts.quality_label.as_deref(), Some("1080p"));
            assert_eq!(facts.release_group.as_deref(), Some("SYNTH"));
            assert_eq!(facts.video_codec_parsed, Some(VideoCodec::H264));
            assert_eq!(facts.acquisition_score, Some(1_234));
            let analysis = facts.analysis.as_ref().expect("source analysis is read");
            assert_eq!(analysis.video_codec, Some(VideoCodec::H264));
            assert_eq!(analysis.duration_seconds, Some(2_700));
            assert_eq!(analysis.audio_languages, ["eng"]);
        }

        let sources = store
            .list_media_file_sources(&[id.clone(), "missing-file".into()])
            .await
            .unwrap();
        assert_eq!(sources.len(), 1);
        let stored = &sources[0];
        assert_eq!(stored.media_file_id, id);
        assert_eq!(stored.encoder_name.as_deref(), Some("synthetic-encoder"));
        assert_eq!(
            stored
                .content_hashes
                .as_ref()
                .map(|hashes| hashes.full_blake3.as_str()),
            Some("synthetic-blake3")
        );
        assert!(stored.grabbed_at.is_some());
        assert_eq!(stored.transcode_profile_id, None);
        assert_eq!(
            stored.recorded_at.timestamp(),
            source.recorded_at.timestamp()
        );
    }

    /// A transcode record is written only with the source row its own insert
    /// writes: a file that already has a source keeps it without one, and
    /// source reads leave the record out.
    #[tokio::test]
    async fn a_transcode_record_rides_only_on_the_row_it_inserts() {
        use scryer_application::MediaFileSource;
        use scryer_application::transcoding::record::{
            ProfileSnapshot, RecordChoices, TranscodeRecord,
        };

        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("records.db").to_string_lossy())
            .await
            .unwrap();
        let store = media_file_store(&services);
        let title = make_test_series_title("record-owner");
        title_store(&services).create(title.clone()).await.unwrap();
        let record = TranscodeRecord {
            run: 3,
            profile: ProfileSnapshot {
                profile_id: "profile-synthetic".into(),
                name: "Synthetic".into(),
                kind: scryer_application::transcode_profiles::TranscodeProfileKind::Remux,
                level: None,
                video: None,
                audio: None,
                expert: None,
                revision: 1,
            },
            choices: RecordChoices::default(),
            input: None,
            tool: None,
        };
        let insert = |name: &str| InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: format!("/data/series/{name}.mkv"),
            size_bytes: 10_000,
            ..Default::default()
        };

        let held = store
            .insert_media_file(&insert("Sample.Show.S01E02"))
            .await
            .unwrap();
        let file = store.get_media_file_by_id(&held).await.unwrap().unwrap();
        let first = MediaFileSource::external_encode_of(&file, Utc::now());
        assert!(store.record_media_file_source(&first).await.unwrap());
        let mut stamped = first.clone();
        stamped.transcode_record = Some(Box::new(record.clone()));
        assert!(!store.record_media_file_source(&stamped).await.unwrap());
        assert_eq!(
            store.media_file_transcode_record(&held).await.unwrap(),
            None
        );

        let placed = store
            .insert_media_file(&insert("Sample.Show.S01E03"))
            .await
            .unwrap();
        let file = store.get_media_file_by_id(&placed).await.unwrap().unwrap();
        let mut source = MediaFileSource::external_encode_of(&file, Utc::now());
        source.transcode_record = Some(Box::new(record.clone()));
        assert!(store.record_media_file_source(&source).await.unwrap());
        assert_eq!(
            store.media_file_transcode_record(&placed).await.unwrap(),
            Some(record)
        );
        let sources = store
            .list_media_file_sources(std::slice::from_ref(&placed))
            .await
            .unwrap();
        assert_eq!(sources.len(), 1);
        assert!(sources[0].transcode_record.is_none());
    }

    /// The ranking reads reach a file's source through the source table's
    /// primary key, one probe per media file row they already read, and plan
    /// the rest of the statement as the own-column reads did.
    #[tokio::test]
    async fn ranking_reads_probe_the_source_by_its_key() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("ranking-plan.db").to_string_lossy())
            .await
            .unwrap();
        let plan = |sql: String, binds: usize| {
            let services = &services;
            async move {
                let args = (0..binds)
                    .map(|index| SqlArg::Text(format!("title-{index}")))
                    .collect::<Vec<_>>();
                SqlRuntime::fetch_all(
                    services.datastore().read_exec(),
                    &format!("EXPLAIN QUERY PLAN {sql}"),
                    &args,
                )
                .await
                .unwrap()
                .iter()
                .map(|row| row.text("detail").unwrap())
                .collect::<Vec<_>>()
            }
        };
        let probe = "SEARCH mfs USING INDEX sqlite_autoindex_media_file_sources_1 (media_file_id=?) LEFT-JOIN";
        for (name, own, ranked, binds) in [
            (
                "primary file cutoffs",
                primary_file_cutoffs_sql(SqlDialect::Sqlite, QualityFacts::Own("mf")),
                primary_file_cutoffs_sql(
                    SqlDialect::Sqlite,
                    QualityFacts::Ranked {
                        alias: "mf",
                        source: "mfs",
                    },
                ),
                1,
            ),
            (
                "cutoff unmet quality",
                cutoff_unmet_quality_sql(SqlDialect::Sqlite, QualityFacts::Own("media_files"), 3),
                cutoff_unmet_quality_sql(
                    SqlDialect::Sqlite,
                    QualityFacts::Ranked {
                        alias: "media_files",
                        source: "mfs",
                    },
                    3,
                ),
                3,
            ),
            (
                "title quality summaries",
                title_quality_summaries_sql(
                    SqlDialect::Sqlite,
                    QualityFacts::Own("media_files"),
                    3,
                ),
                title_quality_summaries_sql(SqlDialect::Sqlite, DISPLAYED_QUALITY, 3),
                3,
            ),
            (
                "title movie media summaries",
                title_movie_media_summaries_sql(
                    SqlDialect::Sqlite,
                    QualityFacts::Own("media_files"),
                    3,
                ),
                title_movie_media_summaries_sql(SqlDialect::Sqlite, DISPLAYED_QUALITY, 3),
                3,
            ),
        ] {
            let own = plan(own, binds).await;
            let ranked = plan(ranked, binds).await;
            println!("{name}, own columns:\n  {}", own.join("\n  "));
            println!("{name}, ranked:\n  {}", ranked.join("\n  "));
            assert_eq!(
                ranked.iter().filter(|line| line.as_str() == probe).count(),
                1,
                "{name}: {ranked:?}"
            );
            let rest = ranked
                .iter()
                .filter(|line| line.as_str() != probe)
                .cloned()
                .collect::<Vec<_>>();
            assert_eq!(rest, own, "{name}");
        }
    }

    /// Ranking and display reads judge a file with a source by that source;
    /// files without a source return what they did before, and a movie's HDR
    /// format and audio codec stay its file's own.
    #[tokio::test]
    async fn ranking_reads_judge_a_file_by_its_source() {
        use scryer_application::{MediaFileSource, MediaFileSourceKind};

        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("ranking.db").to_string_lossy())
            .await
            .unwrap();
        let titles = title_store(&services);
        let store = media_file_store(&services);

        // (name, own quality label, own width x height or none)
        #[allow(clippy::type_complexity)]
        let seeds: [(&str, Option<&str>, Option<(i32, i32)>); 5] = [
            ("plain-labelled", Some("1080p"), None),
            ("plain-measured", Some("720p"), Some((3840, 2160))),
            ("plain-unknown", None, None),
            ("plain-576", Some("576p"), Some((1024, 576))),
            ("encoded", Some("720p"), Some((1280, 720))),
        ];
        let mut title_ids = Vec::new();
        let mut file_ids = Vec::new();
        for (name, quality, dimensions) in seeds {
            let mut title = make_test_series_title(&format!("ranking-{name}"));
            title.facet = MediaFacet::Movie;
            title.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
            title.root_folder_id = scryer_domain::root_folder_id_for_path("/data/movies");
            titles.create(title.clone()).await.unwrap();
            let id = store
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: format!("/data/movies/Sample Film {name} (2026).mkv"),
                    size_bytes: 1_000,
                    quality_label: quality.map(str::to_string),
                    resolution: quality.map(str::to_string),
                    ..Default::default()
                })
                .await
                .unwrap();
            if let Some((width, height)) = dimensions {
                store
                    .update_media_file_analysis(
                        &id,
                        MediaFileAnalysis {
                            video_width: Some(width),
                            video_height: Some(height),
                            ..Default::default()
                        },
                    )
                    .await
                    .unwrap();
            }
            title_ids.push(title.id);
            file_ids.push(id);
        }

        let unmet = |summaries: Vec<scryer_application::CutoffUnmetQualitySummary>| {
            summaries
                .into_iter()
                .map(|summary| (summary.title_id, summary.episode_id, summary.quality_tier))
                .collect::<Vec<_>>()
        };

        let read_cutoffs = || async {
            let mut rows = Vec::new();
            for title_id in &title_ids {
                rows.push(
                    store
                        .list_primary_file_cutoffs_for_title(title_id)
                        .await
                        .unwrap(),
                );
            }
            rows
        };
        let display = || async {
            store
                .list_title_quality_summaries(&title_ids)
                .await
                .unwrap()
                .into_iter()
                .map(|summary| (summary.title_id, summary.quality_tier))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
        };
        let movie_media = || async {
            store
                .list_title_movie_media_summaries(&title_ids)
                .await
                .unwrap()
                .into_iter()
                .map(|summary| {
                    (
                        summary.title_id,
                        summary.resolution,
                        summary.hdr_format,
                        summary.audio_codec,
                    )
                })
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
        };
        // The same statements reading the file's own columns: the reads as
        // they were before sources were recorded.
        let own_columns = |sql: String, column: &'static str| {
            let services = &services;
            let title_ids = &title_ids;
            async move {
                let args = title_ids
                    .iter()
                    .cloned()
                    .map(SqlArg::Text)
                    .collect::<Vec<_>>();
                SqlRuntime::fetch_all(services.datastore().read_exec(), &sql, &args)
                    .await
                    .unwrap()
                    .iter()
                    .map(|row| (row.text("title_id").unwrap(), row.opt_text(column).unwrap()))
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
            }
        };
        let own_display = || {
            own_columns(
                title_quality_summaries_sql(
                    SqlDialect::Sqlite,
                    QualityFacts::Own("media_files"),
                    title_ids.len(),
                ),
                "quality_tier",
            )
        };
        let own_resolution = || {
            own_columns(
                title_movie_media_summaries_sql(
                    SqlDialect::Sqlite,
                    QualityFacts::Own("media_files"),
                    title_ids.len(),
                ),
                "resolution",
            )
        };
        let shown = |rows: Vec<(String, String)>| {
            rows.into_iter()
                .map(|(title_id, tier)| (title_id, Some(tier)))
                .collect::<Vec<_>>()
        };
        #[allow(clippy::type_complexity)]
        let resolutions = |rows: &[(String, Option<String>, Option<String>, Option<String>)]| {
            rows.iter()
                .map(|(title_id, resolution, ..)| (title_id.clone(), resolution.clone()))
                .collect::<Vec<_>>()
        };

        // The ranked expressions equal the old, own-column ones for every row
        // without a source.
        let compare = format!(
            "SELECT media_files.id AS id,
                    {} AS own_tier, {} AS ranked_tier,
                    {} AS own_rank, {} AS ranked_rank
               FROM media_files
               LEFT JOIN media_file_sources mfs ON mfs.media_file_id = media_files.id
              ORDER BY media_files.id",
            normalized_quality_expression(QualityFacts::Own("media_files")),
            normalized_quality_expression(QualityFacts::Ranked {
                alias: "media_files",
                source: "mfs"
            }),
            quality_rank_expression(QualityFacts::Own("media_files")),
            quality_rank_expression(QualityFacts::Ranked {
                alias: "media_files",
                source: "mfs"
            }),
        );
        let rows = SqlRuntime::fetch_all(services.datastore().read_exec(), &compare, &[])
            .await
            .unwrap();
        assert_eq!(rows.len(), file_ids.len());
        for row in &rows {
            assert_eq!(
                row.opt_text("own_tier").unwrap(),
                row.opt_text("ranked_tier").unwrap()
            );
            assert_eq!(
                row.i64("own_rank").unwrap(),
                row.i64("ranked_rank").unwrap()
            );
        }

        let unmet_before = unmet(
            store
                .list_cutoff_unmet_quality_summaries(&title_ids)
                .await
                .unwrap(),
        );
        let cutoffs_before = read_cutoffs().await;
        let display_before = display().await;
        let movie_media_before = movie_media().await;
        // Without a source the reads return exactly what the own-column reads do.
        assert_eq!(shown(display_before.clone()), own_display().await);
        assert_eq!(resolutions(&movie_media_before), own_resolution().await);
        assert_eq!(display_before.len(), 4);
        assert_eq!(
            unmet_before.len(),
            4,
            "the unknown-quality file has no tier"
        );
        let encoded_title = &title_ids[4];
        let tier_of = |rows: &[(String, Option<String>, String)]| {
            rows.iter()
                .find(|(title_id, ..)| title_id == encoded_title)
                .map(|(.., tier)| tier.clone())
        };
        assert_eq!(tier_of(&unmet_before).as_deref(), Some("720P"));

        // The encode records the 2160p file it was made from.
        let encoded = store
            .get_media_file_by_id(&file_ids[4])
            .await
            .unwrap()
            .unwrap();
        let mut source = MediaFileSource::external_encode_of(&encoded, Utc::now());
        source.facts.kind = MediaFileSourceKind::Transcode;
        source.facts.quality_label = Some("2160p".into());
        source.facts.resolution = Some("2160p".into());
        source.facts.analysis = Some(MediaFileAnalysis {
            video_width: Some(3840),
            video_height: Some(2160),
            ..Default::default()
        });
        assert!(store.record_media_file_source(&source).await.unwrap());

        let unmet_after = unmet(
            store
                .list_cutoff_unmet_quality_summaries(&title_ids)
                .await
                .unwrap(),
        );
        assert_eq!(tier_of(&unmet_after).as_deref(), Some("2160P"));
        let others = |rows: &[(String, Option<String>, String)]| {
            rows.iter()
                .filter(|(title_id, ..)| title_id != encoded_title)
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(others(&unmet_after), others(&unmet_before));

        let cutoffs_after = read_cutoffs().await;
        assert_eq!(cutoffs_after[..4], cutoffs_before[..4]);
        let encoded_cutoff = &cutoffs_after[4][0];
        assert_eq!(encoded_cutoff.quality_label.as_deref(), Some("2160p"));
        assert_eq!(encoded_cutoff.resolution.as_deref(), Some("2160p"));
        let expected = scryer_application::MediaFileCutoffSummary {
            quality_label: Some("2160p".into()),
            resolution: Some("2160p".into()),
            ..cutoffs_before[4][0].clone()
        };
        assert_eq!(*encoded_cutoff, expected);

        // The title shows the quality the encode came from; every other
        // title shows what it did, which is still the own-column result.
        let encoded_shown = |rows: &[(String, String)]| {
            rows.iter()
                .find(|(title_id, _)| title_id == encoded_title)
                .map(|(_, tier)| tier.clone())
        };
        let display_after = display().await;
        assert_eq!(encoded_shown(&display_before).as_deref(), Some("720P"));
        assert_eq!(encoded_shown(&display_after).as_deref(), Some("2160P"));
        let not_encoded = |rows: Vec<(String, Option<String>)>| {
            rows.into_iter()
                .filter(|(title_id, _)| title_id != encoded_title)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            not_encoded(shown(display_after.clone())),
            not_encoded(shown(display_before.clone()))
        );
        assert_eq!(
            not_encoded(shown(display_after)),
            not_encoded(own_display().await)
        );

        let movie_media_after = movie_media().await;
        #[allow(clippy::type_complexity)]
        let encoded_media =
            |rows: &[(String, Option<String>, Option<String>, Option<String>)]| {
                rows.iter()
                    .find(|(title_id, ..)| title_id == encoded_title)
                    .cloned()
                    .unwrap()
            };
        let (_, resolution_before, hdr_before, audio_before) = encoded_media(&movie_media_before);
        let (_, resolution_after, hdr_after, audio_after) = encoded_media(&movie_media_after);
        assert_eq!(resolution_before.as_deref(), Some("720P"));
        assert_eq!(resolution_after.as_deref(), Some("2160P"));
        assert_eq!((hdr_after, audio_after), (hdr_before, audio_before));
        assert_eq!(
            not_encoded(resolutions(&movie_media_after)),
            not_encoded(resolutions(&movie_media_before))
        );
        assert_eq!(
            not_encoded(resolutions(&movie_media_after)),
            not_encoded(own_resolution().await)
        );
    }

    #[tokio::test]
    async fn media_file_source_is_recorded_with_the_analysis_it_replaces() {
        use scryer_application::{MediaFileSource, MediaFileSourceKind, VideoCodec};

        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("encode.db").to_string_lossy())
            .await
            .unwrap();
        let store = media_file_store(&services);
        let title = make_test_series_title("encode-owner");
        title_store(&services).create(title.clone()).await.unwrap();

        let id = store
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/data/series/Sample.Show.S01E02.mkv".into(),
                size_bytes: 40_000,
                quality_label: Some("1080p".into()),
                release_group: Some("SYNTH".into()),
                video_codec_parsed: Some(VideoCodec::H264),
                ..Default::default()
            })
            .await
            .unwrap();
        store
            .update_media_file_analysis(
                &id,
                MediaFileAnalysis {
                    video_codec: Some(VideoCodec::H264),
                    duration_seconds: Some(2_700),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let original = store.get_media_file_by_id(&id).await.unwrap().unwrap();
        let source = MediaFileSource::external_encode_of(&original, Utc::now());
        let encoded = MediaFileAnalysis {
            video_codec: Some(VideoCodec::H265),
            duration_seconds: Some(2_701),
            ..Default::default()
        };

        // A row that moved on since it was read publishes nothing and records nothing.
        let mut stale = original.clone();
        stale.size_bytes += 1;
        assert!(
            !store
                .update_media_file_analysis_recording_source(&stale, encoded.clone(), &source)
                .await
                .unwrap()
        );
        assert!(
            store
                .list_media_file_sources(std::slice::from_ref(&id))
                .await
                .unwrap()
                .is_empty()
        );

        assert!(
            store
                .update_media_file_analysis_recording_source(&original, encoded.clone(), &source)
                .await
                .unwrap()
        );
        let current = store.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(current.video_codec, Some(VideoCodec::H265));
        let facts = current.source.as_deref().expect("source is recorded");
        assert_eq!(facts.kind, MediaFileSourceKind::ExternalEncode);
        assert_eq!(facts.size_bytes, 40_000);
        assert_eq!(facts.release_group.as_deref(), Some("SYNTH"));
        assert_eq!(
            facts
                .analysis
                .as_ref()
                .and_then(|analysis| analysis.video_codec),
            Some(VideoCodec::H264)
        );

        // A later publish keeps the first source.
        let mut later = MediaFileSource::external_encode_of(&current, Utc::now());
        later.facts.size_bytes = 1;
        assert!(
            store
                .update_media_file_analysis_recording_source(&current, encoded, &later)
                .await
                .unwrap()
        );
        let kept = store.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(
            kept.source.as_deref().map(|facts| facts.size_bytes),
            Some(40_000)
        );
    }

    #[tokio::test]
    async fn arr_file_evidence_round_trips_and_yields_to_local_analysis() {
        use scryer_application::{
            ArrFileEvidence, ArrFileOrigin, ArrFileReleaseType, ReleaseSource, VideoCodec,
        };

        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("arr.db").to_string_lossy())
            .await
            .unwrap();
        let store = media_file_store(&services);
        let title = make_test_series_title("arr-owner");
        let other_title = make_test_series_title("other-owner");
        title_store(&services).create(title.clone()).await.unwrap();
        title_store(&services)
            .create(other_title.clone())
            .await
            .unwrap();

        let input = InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/data/series/example.mkv".into(),
            size_bytes: 8_000,
            ..Default::default()
        }
        .with_arr_file_evidence(ArrFileEvidence {
            origin: ArrFileOrigin::Sonarr,
            scene_name: Some("Example.S01E01".into()),
            grabbed_release_title: Some("Example.S01E01.BluRay.DV.Atmos-GRP".into()),
            release_group: Some("GRP".into()),
            quality: Some("2160p".into()),
            source: Some(ReleaseSource::BluRay),
            is_remux: Some(true),
            release_type: Some(ArrFileReleaseType::SingleEpisode),
            atmos: Some(true),
            media: MediaFileAnalysis {
                video_codec: Some(VideoCodec::H265),
                video_width: Some(3840),
                video_height: Some(2160),
                video_hdr_format: Some("Dolby Vision + HDR10".into()),
                dovi_profile: Some(8),
                audio_languages: vec!["eng".into()],
                ..Default::default()
            },
            ..Default::default()
        });
        let id = store
            .insert_scanned_media_file_if_missing(&input, &[])
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            store
                .insert_scanned_media_file_if_missing(
                    &InsertMediaFileInput {
                        title_id: other_title.id,
                        ..input
                    },
                    &[],
                )
                .await
                .unwrap(),
            None
        );
        let files = store.list_media_files_for_title(&title.id).await.unwrap();
        let initial = files.first().unwrap();
        assert_eq!(initial.id, id);
        assert_eq!(initial.scene_name.as_deref(), Some("Example.S01E01"));
        assert_eq!(initial.source_type.as_deref(), Some("Remux"));
        assert_eq!(initial.resolution.as_deref(), Some("2160p"));
        assert_eq!(initial.dovi_profile, Some(8));
        assert_eq!(initial.audio_languages, ["eng"]);

        assert!(
            store
                .record_media_analysis_attempt(initial, &MediaFileAnalysis::default())
                .await
                .unwrap()
        );
        let files = store.list_media_files_for_title(&title.id).await.unwrap();
        assert_eq!(files[0].dovi_profile, Some(8));
        assert_eq!(files[0].audio_languages, ["eng"]);

        assert!(
            store
                .update_media_file_analysis_if_unchanged(&files[0], MediaFileAnalysis::default())
                .await
                .unwrap()
        );
        let files = store.list_media_files_for_title(&title.id).await.unwrap();
        let empty_probe = files.first().unwrap();
        assert_eq!(empty_probe.resolution.as_deref(), Some("2160p"));
        assert_eq!(empty_probe.video_codec_parsed, Some(VideoCodec::H265));
        assert_eq!(empty_probe.video_codec, None);
        assert_eq!(empty_probe.dovi_profile, None);
        assert!(empty_probe.audio_languages.is_empty());
        assert!(
            empty_probe
                .arr_file_evidence
                .as_ref()
                .unwrap()
                .atmos
                .is_none()
        );

        assert!(
            store
                .update_media_file_analysis_if_unchanged(
                    &files[0],
                    MediaFileAnalysis {
                        video_codec: Some(VideoCodec::H264),
                        video_width: Some(1920),
                        video_height: Some(1080),
                        ..Default::default()
                    }
                )
                .await
                .unwrap()
        );
        let files = store.list_media_files_for_title(&title.id).await.unwrap();
        let local = files.first().unwrap();
        assert_eq!(local.scene_name, initial.scene_name);
        assert_eq!(local.grabbed_release_title, initial.grabbed_release_title);
        assert_eq!(local.quality_label.as_deref(), Some("2160p"));
        assert_eq!(local.resolution.as_deref(), Some("1080p"));
        assert_eq!(local.video_codec, Some(VideoCodec::H264));
        assert_eq!(local.dovi_profile, None);
        assert!(local.audio_languages.is_empty());
        let arr = local.arr_file_evidence.as_deref().unwrap();
        assert_eq!(arr.release_type, Some(ArrFileReleaseType::SingleEpisode));
        assert_eq!(arr.atmos, None);
        assert_eq!(arr.media.video_width, None);
    }

    #[tokio::test]
    async fn a_release_is_attached_only_to_an_unchanged_row_that_names_none() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("attach.db").to_string_lossy())
            .await
            .unwrap();
        let store = media_file_store(&services);
        let title = make_test_series_title("attach-release-title");
        title_store(&services).create(title.clone()).await.unwrap();

        let release_for = |name: &str, size_bytes: i64| InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: format!("/data/series/{name}.mkv"),
            size_bytes,
            scene_name: Some("Keel.S01E01.1080p.WEB-DL.x264-HARBOR".into()),
            release_group: Some("HARBOR".into()),
            quality_label: Some("1080p".into()),
            resolution: Some("1080p".into()),
            grabbed_release_title: Some("Keel.S01E01.1080p.WEB-DL.x264-HARBOR".into()),
            grabbed_at: Some("2026-05-01T00:00:00Z".into()),
            acquisition_score: Some(420),
            scoring_log: Some("{}".into()),
            ..Default::default()
        };
        for (name, size_bytes, expected) in [
            ("scanned", 4_000, true),
            ("scored", 4_000, false),
            ("resized", 4_001, false),
        ] {
            let id = store
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: format!("/data/series/{name}.mkv"),
                    size_bytes: 4_000,
                    scene_name: Some("Keel - S01E01".into()),
                    resolution: Some("720p".into()),
                    acquisition_score: (name == "scored").then_some(7),
                    ..Default::default()
                })
                .await
                .unwrap();
            let release = release_for(name, size_bytes);
            assert_eq!(
                store
                    .attach_release_to_scanned_media_file(&id, &release)
                    .await
                    .unwrap(),
                expected,
                "{name}"
            );
            // A second write finds the details and is refused.
            assert!(
                !store
                    .attach_release_to_scanned_media_file(&id, &release)
                    .await
                    .unwrap()
            );
            let row = store
                .get_media_file_by_path(&format!("/data/series/{name}.mkv"))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(row.resolution.as_deref(), Some("720p"));
            if expected {
                assert_eq!(row.acquisition_score, Some(420));
                assert_eq!(row.scene_name, release.scene_name);
                assert_eq!(row.release_group.as_deref(), Some("HARBOR"));
                assert_eq!(row.grabbed_release_title, release.grabbed_release_title);
                assert!(row.grabbed_at.is_some());
                assert_eq!(row.quality_label.as_deref(), Some("1080p"));
            } else {
                assert_eq!(row.scene_name.as_deref(), Some("Keel - S01E01"));
                assert_eq!(row.release_group, None);
                assert_eq!(row.grabbed_release_title, None);
            }
        }
    }

    #[tokio::test]
    async fn arr_evidence_batch_only_fills_eligible_existing_scanned_files() {
        use scryer_application::{ArrFileEvidence, ReleaseSource, VideoCodec};

        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("arr-existing.db").to_string_lossy())
            .await
            .unwrap();
        let store = media_file_store(&services);
        let title = make_test_series_title("arr-existing-title");
        title_store(&services).create(title.clone()).await.unwrap();
        let evidence = ArrFileEvidence {
            scene_name: Some("Keel.2024.2160p.BluRay.REMUX-HarborCut".into()),
            release_group: Some("HarborCut".into()),
            edition: Some("Extended".into()),
            quality: Some("2160p".into()),
            source: Some(ReleaseSource::BluRay),
            is_remux: Some(true),
            atmos: Some(true),
            media: MediaFileAnalysis {
                video_codec: Some(VideoCodec::H265),
                video_width: Some(3840),
                video_height: Some(2160),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut candidates = Vec::new();
        for name in ["offline", "probed", "grabbed", "indexed", "changed"] {
            let input = InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: format!("/data/series/{name}.mkv"),
                size_bytes: 4_000,
                role: MediaFileRole::Additional,
                scene_name: Some("Original local label".into()),
                release_group: Some(String::new()),
                grabbed_release_title: (name == "grabbed").then(|| "Local.Grab-GRP".into()),
                indexer_source: (name == "indexed").then(|| "Synthetic Indexer".into()),
                ..Default::default()
            };
            let id = store.insert_media_file(&input).await.unwrap();
            if name == "probed" {
                store
                    .update_media_file_analysis(
                        &id,
                        MediaFileAnalysis {
                            video_width: Some(1920),
                            video_height: Some(1080),
                            ..Default::default()
                        },
                    )
                    .await
                    .unwrap();
            }
            candidates.push((
                id,
                InsertMediaFileInput {
                    size_bytes: if name == "changed" { 4_001 } else { 4_000 },
                    ..input
                }
                .with_arr_file_evidence(evidence.clone()),
            ));
        }

        let mut updated = store
            .attach_arr_evidence_to_scanned_media_files(&title.id, &candidates)
            .await
            .unwrap();
        updated.sort();
        let mut expected = [candidates[0].0.clone(), candidates[1].0.clone()];
        expected.sort();
        assert_eq!(updated, expected);
        assert!(
            store
                .attach_arr_evidence_to_scanned_media_files(&title.id, &candidates)
                .await
                .unwrap()
                .is_empty()
        );

        let mut files = store.list_media_files_for_title(&title.id).await.unwrap();
        let offline = files
            .iter()
            .find(|file| file.id == candidates[0].0)
            .unwrap();
        assert_eq!(offline.role, MediaFileRole::Additional);
        assert_eq!(offline.scene_name.as_deref(), Some("Original local label"));
        assert_eq!(offline.release_group.as_deref(), Some("HarborCut"));
        assert_eq!(offline.edition.as_deref(), Some("Extended"));
        assert_eq!(offline.source_type.as_deref(), Some("Remux"));
        assert_eq!(offline.resolution.as_deref(), Some("2160p"));
        let offline_evidence = offline.arr_file_evidence.as_ref().unwrap();
        assert_eq!(offline_evidence.atmos, Some(true));
        assert_eq!(offline_evidence.media.video_width, Some(3840));

        let probed = files
            .iter()
            .find(|file| file.id == candidates[1].0)
            .unwrap();
        assert_eq!(probed.resolution.as_deref(), Some("1080p"));
        let probed_evidence = probed.arr_file_evidence.as_ref().unwrap();
        assert_eq!(probed_evidence.atmos, None);
        assert_eq!(probed_evidence.media.video_width, None);
        assert!(
            files
                .iter()
                .filter(|file| !updated.contains(&file.id))
                .all(|file| file.arr_file_evidence.is_none())
        );

        store
            .update_media_file_analysis(&candidates[0].0, MediaFileAnalysis::default())
            .await
            .unwrap();
        files = store.list_media_files_for_title(&title.id).await.unwrap();
        let offline = files
            .iter()
            .find(|file| file.id == candidates[0].0)
            .unwrap();
        assert_eq!(offline.video_codec_parsed, Some(VideoCodec::H265));
        assert_eq!(offline.video_codec, None);
    }

    #[tokio::test]
    async fn arr_pack_insert_rolls_back_failed_links_and_retries_as_a_new_file() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("arr-pack.db").to_string_lossy())
            .await
            .unwrap();
        let title = make_test_series_title("pack-owner");
        title_store(&services).create(title.clone()).await.unwrap();
        let shows = show_store(&services);
        let episode_ids = vec![
            "pack-episode-one".to_string(),
            "pack-episode-two".to_string(),
        ];
        for id in &episode_ids {
            ShowRepository::create_episode(
                &shows,
                Episode {
                    layout: None,
                    id: id.clone(),
                    title_id: title.id.clone(),
                    collection_id: None,
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: None,
                    season_number: Some("1".into()),
                    episode_label: None,
                    title: None,
                    air_date: None,
                    duration_seconds: None,
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                },
            )
            .await
            .unwrap();
        }
        let input = InsertMediaFileInput {
            title_id: title.id,
            file_path: "/synthetic/episode-pack.mkv".into(),
            ..Default::default()
        }
        .with_arr_file_evidence(scryer_application::ArrFileEvidence {
            release_group: Some("PackGroup".into()),
            ..Default::default()
        });
        let files = media_file_store(&services);
        sqlx::query(
            "CREATE TRIGGER reject_pack_link BEFORE INSERT ON file_episode_map
             WHEN NEW.episode_id = 'pack-episode-two'
             BEGIN SELECT RAISE(ABORT, 'injected link failure'); END",
        )
        .execute(services.pool())
        .await
        .unwrap();
        assert!(
            files
                .insert_scanned_media_file_if_missing(&input, &episode_ids)
                .await
                .is_err()
        );
        assert!(
            files
                .get_media_file_by_path(&input.file_path)
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM file_episode_map")
                .fetch_one(services.pool())
                .await
                .unwrap(),
            0
        );
        sqlx::query("DROP TRIGGER reject_pack_link")
            .execute(services.pool())
            .await
            .unwrap();

        let id = files
            .insert_scanned_media_file_if_missing(&input, &episode_ids)
            .await
            .unwrap()
            .unwrap();
        let conflicting_input = InsertMediaFileInput {
            release_group: Some("DifferentGroup".into()),
            ..input.clone()
        };
        assert_eq!(
            files
                .insert_scanned_media_file_if_missing(
                    &conflicting_input,
                    &["missing-episode".into()]
                )
                .await
                .unwrap(),
            None
        );
        let links = sqlx::query_scalar::<_, String>(
            "SELECT episode_id FROM file_episode_map WHERE file_id = ? ORDER BY episode_id",
        )
        .bind(&id)
        .fetch_all(services.pool())
        .await
        .unwrap();
        assert_eq!(links, episode_ids);
        let file = files
            .get_media_file_by_path(&input.file_path)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(file.id, id);
        assert_eq!(file.release_group.as_deref(), Some("PackGroup"));
    }

    #[tokio::test]
    async fn rss_primary_cutoff_projection_matches_live_primary_links() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("cutoff.db").to_string_lossy())
            .await
            .unwrap();
        let title = make_test_series_title("cutoff-owner");
        let foreign = make_test_series_title("cutoff-foreign");
        title_store(&services).create(title.clone()).await.unwrap();
        title_store(&services)
            .create(foreign.clone())
            .await
            .unwrap();
        let shows = show_store(&services);
        for id in ["cutoff-episode-1", "cutoff-episode-2"] {
            ShowRepository::create_episode(
                &shows,
                Episode {
                    layout: None,
                    id: id.into(),
                    title_id: title.id.clone(),
                    collection_id: None,
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: None,
                    season_number: Some("1".into()),
                    episode_label: None,
                    title: None,
                    air_date: None,
                    duration_seconds: Some(1800),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                },
            )
            .await
            .unwrap();
        }
        let files = media_file_store(&services);
        let mut linked_id = String::new();
        for (owner, path, role) in [
            (&title.id, "/synthetic/linked.mkv", MediaFileRole::Primary),
            (&title.id, "/synthetic/movie.mkv", MediaFileRole::Primary),
            (
                &title.id,
                "/synthetic/additional.mkv",
                MediaFileRole::Additional,
            ),
            (
                &title.id,
                "/synthetic/.scryer-recycle/recycled.mkv",
                MediaFileRole::Primary,
            ),
            (
                &title.id,
                "/synthetic/.scryer-upgrade-replacement-staged.mkv",
                MediaFileRole::Primary,
            ),
            (
                &title.id,
                "/synthetic/.scry-ur-staged.mkv",
                MediaFileRole::Primary,
            ),
            (
                &foreign.id,
                "/synthetic/foreign.mkv",
                MediaFileRole::Primary,
            ),
        ] {
            let id = files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: owner.clone(),
                    file_path: path.into(),
                    role,
                    quality_label: Some("1080p".into()),
                    resolution: Some("720p".into()),
                    scoring_log: Some("large unused scoring payload".repeat(4096)),
                    ..Default::default()
                })
                .await
                .unwrap();
            if path == "/synthetic/linked.mkv" {
                linked_id = id;
            }
        }
        files
            .link_file_to_episode(&linked_id, "cutoff-episode-1")
            .await
            .unwrap();
        files
            .link_file_to_episode(&linked_id, "cutoff-episode-2")
            .await
            .unwrap();
        sqlx::query(
            "UPDATE file_episode_map SET role = CASE WHEN episode_id = ? THEN 'primary' ELSE 'additional' END WHERE file_id = ?",
        )
        .bind("cutoff-episode-1")
        .bind(&linked_id)
        .execute(services.pool())
        .await
        .unwrap();
        let full = files.list_media_files_for_title(&title.id).await.unwrap();
        let mut expected: Vec<_> = full
            .iter()
            .filter(|file| file.role.is_primary())
            .map(scryer_application::MediaFileCutoffSummary::from)
            .collect();
        let mut compact = files
            .list_primary_file_cutoffs_for_title(&title.id)
            .await
            .unwrap();
        expected.sort_by(|a, b| (&a.id, &a.episode_id).cmp(&(&b.id, &b.episode_id)));
        compact.sort_by(|a, b| (&a.id, &a.episode_id).cmp(&(&b.id, &b.episode_id)));
        assert_eq!(compact, expected);
        assert!(
            compact
                .iter()
                .all(|row| row.resolution.as_deref() == Some("720p")),
            "the compact read carries the scanned resolution"
        );
        assert_eq!(
            compact.len(),
            2,
            "one primary episode link and one unlinked file"
        );
        assert!(
            compact
                .iter()
                .any(|row| row.episode_id.as_deref() == Some("cutoff-episode-1"))
        );
        assert!(compact.iter().any(|row| row.episode_id.is_none()));
    }

    #[tokio::test]
    async fn disc_episode_mappings_are_atomic_and_count_one_physical_image() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("mapping.db").to_string_lossy())
            .await
            .unwrap();
        let title = make_test_series_title("disc-mapping");
        let foreign = make_test_series_title("other-disc-series");
        title_store(&services).create(title.clone()).await.unwrap();
        title_store(&services)
            .create(foreign.clone())
            .await
            .unwrap();
        let shows = show_store(&services);
        for (id, owner) in [
            ("episode-1", &title.id),
            ("episode-2", &title.id),
            ("foreign-episode", &foreign.id),
        ] {
            ShowRepository::create_episode(
                &shows,
                Episode {
                    layout: None,
                    id: id.into(),
                    title_id: owner.clone(),
                    collection_id: None,
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: None,
                    season_number: Some("1".into()),
                    episode_label: Some(id.into()),
                    title: None,
                    air_date: None,
                    duration_seconds: Some(1800),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                },
            )
            .await
            .unwrap();
        }
        let files = media_file_store(&services);
        let id = files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/season-disc.iso".into(),
                size_bytes: 50_000_000_000,
                ..Default::default()
            })
            .await
            .unwrap();
        let mut analysis = MediaFileAnalysis::default();
        analysis.details.revision = 1;
        analysis.details.disc = Some(
            serde_json::from_value(serde_json::json!({
                "disc_type":"bluray", "selected_title_id":"00001",
                "titles":[
                    {"id":"00001", "duration_seconds":1800.0,"report":{"status":"complete"}},
                    {"id":"00002", "duration_seconds":1900.0,"report":{"status":"complete"}}
                ],
                "selection":{"episode_mappings":[
                    {"disc_title_id":"00001","episode_ids":["episode-1"]},
                    {"disc_title_id":"00002","episode_ids":["episode-2"]}
                ]}
            }))
            .unwrap(),
        );
        let initial = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert!(
            files
                .update_media_file_analysis_if_unchanged(&initial, analysis.clone())
                .await
                .unwrap()
        );
        let scoped = files
            .list_live_media_files_for_episode_ids(
                &title.id,
                &["episode-1".into(), "episode-2".into()],
            )
            .await
            .unwrap();
        assert_eq!(scoped.len(), 1);
        assert_eq!(scoped[0].episode_ids.len(), 2);
        assert_eq!(scoped[0].media_file.id, id);
        let mut with_files = files
            .list_episode_ids_with_files_for_title(&title.id)
            .await
            .unwrap();
        with_files.sort();
        assert_eq!(
            with_files,
            vec!["episode-1".to_string(), "episode-2".to_string()]
        );
        assert!(
            files
                .list_episode_ids_with_files_for_title("another-title")
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            files
                .list_title_media_size_summaries(std::slice::from_ref(&title.id))
                .await
                .unwrap()[0]
                .total_size_bytes,
            50_000_000_000
        );

        let saved = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        let mut invalid = analysis.clone();
        let mut review = analysis.clone();
        review.details.report.status = scryer_media_types::ProbeStatus::Incomplete;
        review
            .details
            .report
            .warnings
            .push(scryer_media_types::ProbeWarning {
                code: "disc_selection_review".into(),
                message: "A saved playback title no longer exists".into(),
                ..Default::default()
            });
        review.details.disc.as_mut().unwrap().selection.title_id = Some("99999".into());
        assert!(
            files
                .record_media_analysis_attempt(&saved, &review)
                .await
                .unwrap()
        );
        assert_eq!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .scan_status,
            scryer_application::MediaFileScanStatus::Scanned,
            "a rejected replacement selection must not invalidate the saved selection"
        );
        review.details.report.warnings[0].code = "disc_episode_mapping_review".into();
        let saved_mappings = review
            .details
            .disc
            .as_ref()
            .unwrap()
            .selection
            .episode_mappings
            .clone();
        review
            .details
            .disc
            .as_mut()
            .unwrap()
            .selection
            .episode_mappings[0]
            .episode_ids = vec!["foreign-episode".into()];
        assert!(
            files
                .record_media_analysis_attempt(&saved, &review)
                .await
                .unwrap()
        );
        assert_eq!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .scan_status,
            scryer_application::MediaFileScanStatus::Scanned,
            "a rejected replacement mapping must not invalidate saved episode coverage"
        );
        review
            .details
            .disc
            .as_mut()
            .unwrap()
            .selection
            .episode_mappings = saved_mappings;
        review
            .details
            .disc
            .as_mut()
            .unwrap()
            .titles
            .push(scryer_media_types::DiscTitle {
                id: "00077".into(),
                ..Default::default()
            });
        assert!(
            files
                .record_media_analysis_attempt(&saved, &review)
                .await
                .unwrap()
        );
        let held = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(
            held.scan_status,
            scryer_application::MediaFileScanStatus::ReviewRequired
        );
        assert_eq!(held.analysis_details, saved.analysis_details);
        assert_eq!(
            held.analysis_attempt.as_ref().unwrap().disc,
            review.details.disc
        );
        assert_ne!(
            held.analysis_attempt.as_ref().unwrap().disc,
            held.analysis_details.disc
        );
        let availability = files
            .list_episode_media_availability(std::slice::from_ref(&title.id))
            .await
            .unwrap();
        assert_eq!(availability.len(), 2);
        assert!(availability.iter().all(|episode| episode.state
            == EpisodeMediaAvailabilityState::ReviewRequired
            && episode.primary_quality_label.is_none()));
        let associations = files
            .list_live_media_files_for_episode_ids(
                &title.id,
                &["episode-1".into(), "episode-2".into()],
            )
            .await
            .unwrap();
        assert_eq!(
            associations[0].episode_ids.len(),
            2,
            "preserve saved association roles for review"
        );
        assert!(
            files
                .update_media_file_analysis_if_unchanged(&held, analysis.clone())
                .await
                .unwrap()
        );
        assert_eq!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .scan_status,
            scryer_application::MediaFileScanStatus::Scanned
        );
        invalid
            .details
            .disc
            .as_mut()
            .unwrap()
            .selection
            .episode_mappings[1]
            .episode_ids = vec!["foreign-episode".into()];
        assert!(
            files
                .update_media_file_analysis_if_unchanged(&saved, invalid)
                .await
                .is_err()
        );
        assert_eq!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .analysis_details,
            saved.analysis_details
        );
        assert_eq!(
            files
                .list_live_media_files_for_episode_ids(&title.id, &["episode-2".into()])
                .await
                .unwrap()
                .len(),
            1
        );

        analysis
            .details
            .disc
            .as_mut()
            .unwrap()
            .selection
            .episode_mappings
            .pop();
        assert!(
            files
                .update_media_file_analysis_if_unchanged(&saved, analysis.clone())
                .await
                .unwrap()
        );
        assert!(
            files
                .list_live_media_files_for_episode_ids(&title.id, &["episode-2".into()])
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            files
                .list_episode_ids_with_files_for_title(&title.id)
                .await
                .unwrap(),
            vec!["episode-1".to_string()]
        );
        assert!(
            !files
                .update_media_file_analysis_if_unchanged(&saved, analysis)
                .await
                .unwrap()
        );
        assert_eq!(
            files
                .list_media_files_for_title(&title.id)
                .await
                .unwrap()
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn analysed_stream_pointers_leave_the_revision_queue_to_real_files() {
        use scryer_application::MediaAnalyzer as _;

        let db = std::env::temp_dir().join(format!(
            "scryer_analysis_pointers_{}.db",
            uuid::Uuid::new_v4()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("initialize migrated database");
        let title = make_test_series_title("analysis-pointers");
        title_store(&services).create(title.clone()).await.unwrap();
        let files = media_file_store(&services);
        let dir = tempfile::tempdir().unwrap();
        let current = scryer_media_types::ANALYSIS_REVISION;
        let retry_before = Utc::now() - chrono::Duration::hours(24);
        for index in 0..30 {
            let pointer = index < 25;
            let extension = if pointer { "strm" } else { "mkv" };
            let path = dir.path().join(format!("episode-{index}.{extension}"));
            std::fs::write(&path, b"media fixture").unwrap();
            let id = files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: path.to_string_lossy().into_owned(),
                    size_bytes: 13,
                    ..Default::default()
                })
                .await
                .unwrap();
            // A row an earlier release analysed: a pointer without a
            // revision, a real file with an older one.
            let row = files.get_media_file_by_id(&id).await.unwrap().unwrap();
            let mut earlier = MediaFileAnalysis::default();
            earlier.details.revision = if pointer { 0 } else { current - 1 };
            assert!(
                files
                    .update_media_file_analysis_if_unchanged(&row, earlier)
                    .await
                    .unwrap()
            );
        }
        let batch = async || {
            files
                .list_media_files_needing_analysis(&title.library_id, current, retry_before, 20)
                .await
                .unwrap()
        };

        for (pointers, real) in [(20, 0), (5, 5)] {
            let rows = batch().await;
            let listed = rows
                .iter()
                .filter(|row| row.file_path.ends_with(".strm"))
                .count();
            assert_eq!((listed, rows.len() - listed), (pointers, real));
            for row in rows {
                let analysis = if row.file_path.ends_with(".strm") {
                    let outcome = scryer_application::NativeMediaAnalyzer
                        .analyze_file(row.file_path.clone().into())
                        .await
                        .unwrap();
                    let scryer_application::MediaAnalysisOutcome::Valid(analysis) = outcome else {
                        panic!("a stream pointer has a valid analysis");
                    };
                    *analysis
                } else {
                    let mut analysis = MediaFileAnalysis::default();
                    analysis.details.revision = current;
                    analysis
                };
                assert!(
                    files
                        .update_media_file_analysis_if_unchanged(&row, analysis)
                        .await
                        .unwrap()
                );
            }
        }
        assert!(batch().await.is_empty());
    }

    #[tokio::test]
    async fn analysis_revision_queue_preserves_success_and_guards_saved_disc_selection() {
        let db = std::env::temp_dir().join(format!(
            "scryer_analysis_revision_{}.db",
            uuid::Uuid::new_v4()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("initialize migrated database");
        let title = make_test_series_title("analysis-revision");
        title_store(&services).create(title.clone()).await.unwrap();
        let files = media_file_store(&services);
        let id = files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/disc.iso".into(),
                size_bytes: 100,
                ..Default::default()
            })
            .await
            .unwrap();
        let before = Utc::now() - chrono::Duration::hours(24);
        let legacy = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(legacy.analysis_details.revision, 0);
        assert_eq!(
            files
                .list_media_files_needing_analysis(&title.library_id, 1, before, 100)
                .await
                .unwrap()
                .len(),
            1
        );

        let mut analysis = MediaFileAnalysis::default();
        analysis.details.revision = 1;
        analysis.duration_seconds = Some(7200);
        analysis.details.disc = Some(
            serde_json::from_value(serde_json::json!({
                "disc_type": "bluray", "selected_title_id": "00001",
                "selection": { "title_id": "00001" }
            }))
            .unwrap(),
        );
        assert!(
            files
                .update_media_file_analysis_if_unchanged(&legacy, analysis.clone())
                .await
                .unwrap()
        );
        assert!(
            files
                .list_media_files_needing_analysis(&title.library_id, 1, before, 20)
                .await
                .unwrap()
                .is_empty()
        );
        let saved = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(saved.analysis_details, analysis.details);
        assert!(saved.analysis_attempt.as_ref().unwrap().succeeded);
        assert_eq!(saved.analysis_attempt.as_ref().unwrap().revision, 1);

        let mut failed = MediaFileAnalysis::default();
        failed.details.revision = 2;
        failed.details.report =
            serde_json::from_value(serde_json::json!({"status":"encrypted"})).unwrap();
        assert!(
            files
                .record_media_analysis_attempt(&saved, &failed)
                .await
                .unwrap()
        );
        let attempted = files
            .get_media_file_by_id(&id)
            .await
            .unwrap()
            .unwrap()
            .analysis_attempt
            .unwrap();
        assert!(!attempted.succeeded);
        assert_eq!(attempted.revision, 2);
        assert_eq!(
            attempted.report.status,
            scryer_media_types::ProbeStatus::Encrypted
        );
        assert!(chrono::DateTime::parse_from_rfc3339(&attempted.attempted_at).is_ok());
        assert!(
            files
                .list_media_files_needing_analysis(&title.library_id, 2, before, 20)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .duration_seconds,
            Some(7200)
        );
        assert_eq!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .analysis_details,
            saved.analysis_details
        );
        assert_eq!(
            files
                .list_media_files_needing_analysis(
                    &title.library_id,
                    2,
                    Utc::now() + chrono::Duration::hours(25),
                    20
                )
                .await
                .unwrap()
                .len(),
            1
        );

        analysis.details.disc.as_mut().unwrap().selection.title_id = Some("00002".into());
        analysis.details.disc.as_mut().unwrap().selected_title_id = Some("00002".into());
        assert!(
            files
                .update_media_file_analysis_if_unchanged(&saved, analysis.clone())
                .await
                .unwrap()
        );
        assert!(
            !files
                .update_media_file_analysis_if_unchanged(&saved, MediaFileAnalysis::default())
                .await
                .unwrap()
        );
        assert_eq!(
            files
                .get_media_file_by_id(&id)
                .await
                .unwrap()
                .unwrap()
                .analysis_details,
            analysis.details
        );

        assert!(
            !files
                .record_media_analysis_attempt(&saved, &failed)
                .await
                .unwrap(),
            "stale title selections must not overwrite the latest attempt"
        );
        let selected = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert!(
            files
                .record_media_analysis_attempt(&selected, &failed)
                .await
                .unwrap()
        );
        let attempted = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert!(attempted.analysis_attempt_of_this_source);
        files
            .update_media_file_source_signature(
                &id,
                200,
                Some("stat-v1".into()),
                Some("changed".into()),
            )
            .await
            .unwrap();
        let replaced = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert!(replaced.analysis_attempt.is_some());
        assert!(
            !replaced.analysis_attempt_of_this_source,
            "the attempt was at the bytes since replaced"
        );
        assert!(
            !files
                .record_media_analysis_attempt(&selected, &failed)
                .await
                .unwrap(),
            "a source replacement must not inherit the old source's retry suppression"
        );
        assert_eq!(
            files
                .list_media_files_needing_analysis(&title.library_id, 2, before, 20)
                .await
                .unwrap()
                .len(),
            1
        );
        assert!(
            !files
                .update_media_file_analysis_if_unchanged(&saved, analysis)
                .await
                .unwrap()
        );
    }

    /// FR-047 / FR-046 round trip: the queue predicate, the write, and the
    /// invalidation, over the real SQL rather than a double.
    #[tokio::test]
    async fn source_signature_refresh_and_hash_invalidation_are_atomic() {
        use scryer_application::location::model::PersistedContentHashes;
        let temp = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(temp.path().join("atomic.db").to_string_lossy())
            .await
            .unwrap();
        let titles = title_store(&services);
        let files = media_file_store(&services);
        let title = make_test_series_title("atomic-hash");
        titles.create(title.clone()).await.unwrap();
        let id = files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id,
                file_path: "/synthetic/atomic.mkv".into(),
                size_bytes: 4,
                role: MediaFileRole::Primary,
                source_signature_scheme: Some("sample".into()),
                source_signature_value: Some("old".into()),
                ..Default::default()
            })
            .await
            .unwrap();
        let hashes = PersistedContentHashes {
            full_blake3: "ab".repeat(32),
            move_crc: None,
            crc_algorithm: None,
            hash_computed_at: Some(Utc::now()),
            mark: None,
        };
        files
            .update_media_file_content_hashes(&id, &hashes)
            .await
            .unwrap();
        sqlx::query(
            "CREATE TRIGGER fail_signature BEFORE UPDATE OF source_signature_value ON media_files
            BEGIN SELECT RAISE(ABORT, 'injected signature failure'); END",
        )
        .execute(services.pool())
        .await
        .unwrap();
        assert!(
            files
                .refresh_media_file_source_signature(
                    &id,
                    5,
                    Some("sample".into()),
                    Some("new".into()),
                    true
                )
                .await
                .is_err()
        );
        let prior = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(prior.source_signature_value.as_deref(), Some("old"));
        assert_eq!(prior.size_bytes, 4);
        assert_eq!(prior.content_hashes, Some(hashes.clone()));
        sqlx::query("DROP TRIGGER fail_signature")
            .execute(services.pool())
            .await
            .unwrap();
        files
            .refresh_media_file_source_signature(
                &id,
                5,
                Some("sample".into()),
                Some("new".into()),
                true,
            )
            .await
            .unwrap();
        let current = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(current.source_signature_value.as_deref(), Some("new"));
        assert_eq!(current.size_bytes, 5);
        assert!(current.content_hashes.is_none());
        assert!(
            !files
                .update_media_file_content_hashes_if_unchanged(&prior, &hashes)
                .await
                .unwrap()
        );
        assert_eq!(
            files
                .list_media_files_missing_full_hash(None, 10)
                .await
                .unwrap()
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn full_hash_columns_round_trip_and_drive_the_backfill_queue() {
        use scryer_application::location::model::{MoveCrcAlgorithm, PersistedContentHashes};

        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_full_hashes_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-full-hashes");
        titles.create(title.clone()).await.expect("insert title");

        let mut ids = Vec::new();
        for index in 0..3 {
            ids.push(
                media_files
                    .insert_media_file(&InsertMediaFileInput {
                        title_id: title.id.clone(),
                        file_path: format!("/library/show/file-{index}.mkv"),
                        size_bytes: 100 + index,
                        role: MediaFileRole::Primary,
                        ..Default::default()
                    })
                    .await
                    .expect("insert media file"),
            );
        }
        ids.sort();

        // Everything starts on the queue: the 0205 columns are nullable exactly
        // so an existing catalog enters the backfill wholesale.
        let queued = media_files
            .list_media_files_missing_full_hash(None, 10)
            .await
            .expect("read queue");
        assert_eq!(
            queued.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
            ids
        );
        assert_eq!(queued[0].title_id, title.id);

        // The cursor is "everything after this id", in id order.
        let after_first = media_files
            .list_media_files_missing_full_hash(Some(&ids[0]), 10)
            .await
            .expect("read queue after cursor");
        assert_eq!(
            after_first
                .iter()
                .map(|row| row.id.clone())
                .collect::<Vec<_>>(),
            ids[1..]
        );

        // The limit is honoured, or a bounded run is not bounded.
        assert_eq!(
            media_files
                .list_media_files_missing_full_hash(None, 2)
                .await
                .expect("read limited queue")
                .len(),
            2
        );

        // A CRC is a u64 and is stored as text; a round trip that loses it
        // would silently disarm the move-corruption check.
        let computed_at = Utc::now();
        let hashes = PersistedContentHashes {
            full_blake3: "ab".repeat(32),
            move_crc: Some(u64::MAX - 1),
            crc_algorithm: Some(MoveCrcAlgorithm::Crc64Nvme),
            hash_computed_at: Some(computed_at),
            mark: None,
        };
        let expected = media_files
            .get_media_file_by_id(&ids[0])
            .await
            .unwrap()
            .unwrap();
        media_files
            .update_media_file_source_signature(
                &ids[0],
                expected.size_bytes,
                Some("stat-v1".into()),
                Some("replacement".into()),
            )
            .await
            .unwrap();
        assert!(
            !media_files
                .update_media_file_content_hashes_if_unchanged(&expected, &hashes)
                .await
                .unwrap(),
            "a scan replacing the signature must invalidate the pending hash"
        );
        let current = media_files
            .get_media_file_by_id(&ids[0])
            .await
            .unwrap()
            .unwrap();
        assert!(current.content_hashes.is_none());
        assert!(
            media_files
                .update_media_file_content_hashes_if_unchanged(&current, &hashes)
                .await
                .unwrap(),
            "an unchanged file can leave the backfill queue"
        );
        media_files
            .update_media_file_content_hashes(&ids[0], &hashes)
            .await
            .expect("persist hashes");

        let stored = media_files
            .get_media_file_by_id(&ids[0])
            .await
            .expect("load media file")
            .expect("media file exists")
            .content_hashes
            .expect("persisted hashes");
        assert_eq!(stored.full_blake3, hashes.full_blake3);
        assert_eq!(stored.move_crc, Some(u64::MAX - 1));
        assert_eq!(stored.crc_algorithm, Some(MoveCrcAlgorithm::Crc64Nvme));
        assert_eq!(
            stored.hash_computed_at.map(|value| value.timestamp()),
            Some(computed_at.timestamp())
        );

        // A hashed row leaves the queue; that is what makes the sweep converge.
        assert_eq!(
            media_files
                .list_media_files_missing_full_hash(None, 10)
                .await
                .expect("read queue after hashing")
                .iter()
                .map(|row| row.id.clone())
                .collect::<Vec<_>>(),
            ids[1..]
        );

        // FR-046: invalidation clears the whole group and re-queues the row.
        assert!(
            media_files
                .clear_media_file_content_hashes(&ids[0])
                .await
                .expect("clear hashes"),
            "clearing a hashed row reports that it re-entered the queue"
        );
        assert!(
            media_files
                .get_media_file_by_id(&ids[0])
                .await
                .expect("load media file")
                .expect("media file exists")
                .content_hashes
                .is_none()
        );
        assert_eq!(
            media_files
                .list_media_files_missing_full_hash(None, 10)
                .await
                .expect("read queue after invalidation")
                .len(),
            3
        );

        // Clearing an already-unhashed row is a no-op, so a scan that keeps
        // seeing an unhashed file does not report an invalidation every time.
        assert!(
            !media_files
                .clear_media_file_content_hashes(&ids[0])
                .await
                .expect("clear an unhashed row")
        );
    }

    #[tokio::test]
    async fn a_full_hash_is_stored_and_read_with_its_mark_by_id_or_title_and_path() {
        use scryer_application::disk::HashRow;
        use scryer_application::location::model::{MoveCrcAlgorithm, PersistedContentHashes};

        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_hash_rows_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-hash-rows");
        titles.create(title.clone()).await.expect("insert title");
        let path = "/library/show/file-a.mkv".to_string();
        let id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: path.clone(),
                size_bytes: 4096,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("insert media file");
        let by_id = HashRow::Id(id.clone());
        let by_path = HashRow::TitlePath {
            title_id: title.id.clone(),
            path: path.clone(),
        };

        assert_eq!(
            media_files
                .stored_media_file_full_hash(&by_id)
                .await
                .unwrap(),
            None,
            "an unhashed row stores nothing"
        );

        let hashes = PersistedContentHashes {
            full_blake3: "cd".repeat(32),
            move_crc: Some(u64::MAX - 2),
            crc_algorithm: Some(MoveCrcAlgorithm::Crc64Nvme),
            hash_computed_at: Some(Utc::now()),
            mark: Some("synthetic-mark".to_string()),
        };
        assert!(
            !media_files
                .record_media_file_full_hash(&by_path, 4097, &hashes)
                .await
                .unwrap(),
            "a row recording another size is not written"
        );
        assert!(
            media_files
                .record_media_file_full_hash(&by_path, 4096, &hashes)
                .await
                .unwrap()
        );

        for row in [&by_id, &by_path] {
            let stored = media_files
                .stored_media_file_full_hash(row)
                .await
                .unwrap()
                .expect("stored hash");
            assert_eq!(stored.full_blake3, hashes.full_blake3);
            assert_eq!(stored.move_crc, hashes.move_crc);
            assert_eq!(stored.mark.as_deref(), Some("synthetic-mark"));
        }
        let other_title = HashRow::TitlePath {
            title_id: "title-elsewhere".to_string(),
            path,
        };
        assert_eq!(
            media_files
                .stored_media_file_full_hash(&other_title)
                .await
                .unwrap(),
            None,
            "a path is only ever read under its own title"
        );

        // The mark goes with the hash: an invalidation clears both.
        media_files
            .refresh_media_file_source_signature(
                &id,
                4096,
                Some("stat-v1".into()),
                Some("replacement".into()),
                true,
            )
            .await
            .unwrap();
        assert_eq!(
            media_files
                .stored_media_file_full_hash(&by_id)
                .await
                .unwrap(),
            None
        );
        media_files
            .update_media_file_content_hashes(&id, &hashes)
            .await
            .unwrap();
        assert!(
            media_files
                .clear_media_file_content_hashes(&id)
                .await
                .unwrap()
        );
        let cleared = media_files
            .get_media_file_by_id(&id)
            .await
            .unwrap()
            .unwrap();
        assert!(cleared.content_hashes.is_none());
        let unmarked = PersistedContentHashes {
            mark: None,
            ..hashes.clone()
        };
        media_files
            .update_media_file_content_hashes(&id, &unmarked)
            .await
            .unwrap();
        assert_eq!(
            media_files
                .stored_media_file_full_hash(&by_id)
                .await
                .unwrap()
                .expect("stored hash")
                .mark,
            None,
            "a clear leaves no mark behind for a later hash stored without one"
        );
    }

    /// A stored hash describes the file its row described when it was taken:
    /// every writer that changes the row's size or signature clears it, a
    /// signature appearing where there was none included, and keeps it while
    /// neither changes. A claim that reuses a row writes the new size,
    /// signature and hash together.
    #[tokio::test]
    async fn a_stored_hash_goes_when_its_rows_size_or_signature_changes() {
        use scryer_application::disk::HashRow;
        use scryer_application::location::model::{MoveCrcAlgorithm, PersistedContentHashes};

        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("hash-writers.db").to_string_lossy())
            .await
            .unwrap();
        let title = make_test_series_title("title-hash-writers");
        title_store(&services).create(title.clone()).await.unwrap();
        let files = media_file_store(&services);
        let path = "/synthetic/show/file-hash-writers.mkv".to_string();
        let row = HashRow::TitlePath {
            title_id: title.id.clone(),
            path: path.clone(),
        };
        let input = |size_bytes: i64, signature: Option<&str>| InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: path.clone(),
            size_bytes,
            role: MediaFileRole::Primary,
            source_signature_scheme: signature.map(|_| "stat-v1".to_string()),
            source_signature_value: signature.map(str::to_string),
            ..Default::default()
        };
        let hashes = PersistedContentHashes {
            full_blake3: "ef".repeat(32),
            move_crc: Some(7),
            crc_algorithm: Some(MoveCrcAlgorithm::Crc64Nvme),
            hash_computed_at: Some(Utc::now()),
            mark: Some("synthetic-mark".to_string()),
        };
        let stored = || async { files.stored_media_file_full_hash(&row).await.unwrap() };

        let id = files
            .insert_media_file(&input(4096, Some("one")))
            .await
            .unwrap();
        files
            .update_media_file_content_hashes(&id, &hashes)
            .await
            .unwrap();

        // The upsert by path.
        files
            .insert_media_file(&input(4096, Some("one")))
            .await
            .unwrap();
        assert!(
            stored().await.is_some(),
            "an unchanged upsert keeps the hash"
        );
        files
            .insert_media_file(&input(4096, Some("two")))
            .await
            .unwrap();
        assert_eq!(stored().await, None, "a new signature clears the hash");
        files
            .update_media_file_content_hashes(&id, &hashes)
            .await
            .unwrap();
        files
            .insert_media_file(&input(8192, Some("two")))
            .await
            .unwrap();
        assert_eq!(stored().await, None, "a new size clears the hash");

        // A refresh that does not ask to invalidate.
        files.insert_media_file(&input(8192, None)).await.unwrap();
        files
            .update_media_file_content_hashes(&id, &hashes)
            .await
            .unwrap();
        files
            .refresh_media_file_source_signature(&id, 8192, None, None, false)
            .await
            .unwrap();
        assert!(
            stored().await.is_some(),
            "an unchanged refresh keeps the hash"
        );
        files
            .refresh_media_file_source_signature(
                &id,
                8192,
                Some("stat-v1".into()),
                Some("three".into()),
                false,
            )
            .await
            .unwrap();
        assert_eq!(
            stored().await,
            None,
            "a signature appearing where there was none clears the hash"
        );

        // A claim that reuses a row an import claimed.
        let claimed_path = "/synthetic/show/file-hash-claimed.mkv".to_string();
        let claimed_row = HashRow::TitlePath {
            title_id: title.id.clone(),
            path: claimed_path.clone(),
        };
        let input = |size_bytes: i64, signature: Option<&str>| InsertMediaFileInput {
            file_path: claimed_path.clone(),
            original_file_path: Some("/synthetic/downloads/file-hash-claimed.mkv".to_string()),
            ..input(size_bytes, signature)
        };
        let stored = || async {
            files
                .stored_media_file_full_hash(&claimed_row)
                .await
                .unwrap()
        };
        let id = files
            .claim_import_destination(
                &input(512, Some("zero")),
                &MediaFileAssociations::default(),
                None,
            )
            .await
            .unwrap()
            .media_file_id;
        files
            .update_media_file_content_hashes(&id, &hashes)
            .await
            .unwrap();
        let claimed = files
            .claim_import_destination(
                &input(1024, Some("four")),
                &MediaFileAssociations::default(),
                None,
            )
            .await
            .unwrap();
        assert_eq!(claimed.disposition, MediaFileCatalogDisposition::Reused);
        assert_eq!(
            stored().await,
            None,
            "a reuse of another file clears the hash"
        );
        let placed = PersistedContentHashes {
            full_blake3: "a1".repeat(32),
            mark: Some("placed-mark".to_string()),
            ..hashes.clone()
        };
        files
            .claim_import_destination(
                &input(2048, Some("five")),
                &MediaFileAssociations::default(),
                Some(&placed),
            )
            .await
            .unwrap();
        let reused = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(reused.size_bytes, 2048);
        assert_eq!(reused.source_signature_value.as_deref(), Some("five"));
        let written = stored().await.expect("the claim's hash");
        assert_eq!(written.full_blake3, placed.full_blake3);
        assert_eq!(written.mark.as_deref(), Some("placed-mark"));
    }

    /// The existence read answers what the full listing implies: no file,
    /// only a recycled file, and a live file beside a recycled one.
    #[tokio::test]
    async fn title_media_file_existence_matches_the_live_listing() {
        async fn agrees(media_files: &MediaFileStore, title_id: &str, label: &str) -> bool {
            let listed = !media_files
                .list_media_files_for_title(title_id)
                .await
                .expect("listing")
                .is_empty();
            let exists = media_files
                .title_has_media_files(title_id)
                .await
                .expect("existence read");
            assert_eq!(exists, listed, "{label}");
            exists
        }

        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_exists_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-file-exists");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        assert!(!agrees(&media_files, &title.id, "no files").await);
        media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Sample/.scryer-recycle/20260404_000000_deadbeef/Sample.mkv"
                    .to_string(),
                size_bytes: 10,
                ..Default::default()
            })
            .await
            .expect("recycled file should insert");
        assert!(!agrees(&media_files, &title.id, "only a recycled file").await);
        media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Sample/Sample.mkv".to_string(),
                size_bytes: 10,
                ..Default::default()
            })
            .await
            .expect("live file should insert");
        assert!(agrees(&media_files, &title.id, "a live file").await);

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn recycled_media_files_are_excluded_from_live_title_queries() {
        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_live_query_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-live-query");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        let collection = Collection {
            id: "collection-live-query".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");

        let episode_one = Episode {
            layout: None,
            id: "episode-live-query-1".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Episode 1".to_string()),
            air_date: Some("2026-04-01".to_string()),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let episode_two = Episode {
            layout: None,
            id: "episode-live-query-2".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("2".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E02".to_string()),
            title: Some("Episode 2".to_string()),
            air_date: Some("2026-04-08".to_string()),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_episode(&shows, episode_one.clone())
            .await
            .expect("episode one should insert");
        ShowRepository::create_episode(&shows, episode_two.clone())
            .await
            .expect("episode two should insert");

        let live_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01E01.mkv".to_string(),
                size_bytes: 1_000,
                ..Default::default()
            })
            .await
            .expect("live media file should insert");
        media_files
            .link_file_to_episode(&live_file_id, &episode_one.id)
            .await
            .expect("live file should link");
        media_files
            .set_media_file_roles_for_episode(&title.id, &episode_one.id, &live_file_id, &[])
            .await
            .expect("live file should promote for episode one");

        let recycled_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path:
                    "/library/Show/.scryer-recycle/20260404_000000_deadbeef/Show - S01E02.mkv"
                        .to_string(),
                size_bytes: 9_999,
                ..Default::default()
            })
            .await
            .expect("recycled media file should insert");
        media_files
            .link_file_to_episode(&recycled_file_id, &episode_two.id)
            .await
            .expect("recycled file should link");

        let live_files = media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files should succeed");
        assert_eq!(live_files.len(), 1);
        assert_eq!(live_files[0].id, live_file_id);
        assert_eq!(
            live_files[0].file_path,
            "/library/Show/Season 01/Show - S01E01.mkv"
        );

        let size_summaries = media_files
            .list_title_media_size_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("size summaries should succeed");
        assert_eq!(size_summaries.len(), 1);
        assert_eq!(size_summaries[0].title_id, title.id);
        assert_eq!(size_summaries[0].total_size_bytes, 1_000);

        let collection_size_summaries = media_files
            .list_collection_media_size_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("collection size summaries should succeed");
        assert_eq!(collection_size_summaries.len(), 1);
        assert_eq!(collection_size_summaries[0].collection_id, collection.id);
        assert_eq!(collection_size_summaries[0].total_size_bytes, 1_000);

        let episode_size_summaries = media_files
            .list_episode_media_size_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("episode size summaries should succeed");
        assert_eq!(episode_size_summaries.len(), 1);
        assert_eq!(episode_size_summaries[0].episode_id, episode_one.id);
        assert_eq!(episode_size_summaries[0].total_size_bytes, 1_000);

        let episode_progress = media_files
            .list_title_episode_progress_summaries(
                std::slice::from_ref(&title.id),
                episode_progress_day(2026, 5, 1),
            )
            .await
            .expect("episode progress summaries should succeed");
        assert_eq!(episode_progress.len(), 1);
        assert_eq!(episode_progress[0].title_id, title.id);
        assert_eq!(episode_progress[0].total_episodes, 2);
        assert_eq!(episode_progress[0].monitored_episodes, 2);
        assert_eq!(episode_progress[0].owned_episodes, 1);

        let collection_progress = media_files
            .list_collection_episode_progress_summaries(
                std::slice::from_ref(&title.id),
                episode_progress_day(2026, 5, 1),
            )
            .await
            .expect("collection episode progress summaries should succeed");
        assert_eq!(collection_progress.len(), 1);
        assert_eq!(collection_progress[0].collection_id, collection.id);
        assert_eq!(collection_progress[0].total_episodes, 2);
        assert_eq!(collection_progress[0].monitored_episodes, 2);
        assert_eq!(collection_progress[0].owned_episodes, 1);

        let direct_collection = Collection {
            id: "collection-direct-file".to_string(),
            collection_index: "2".to_string(),
            ordered_path: Some("/library/Show/Season 01/Show - S01E01.mkv".to_string()),
            ..collection.clone()
        };
        ShowRepository::create_collection(&shows, direct_collection.clone())
            .await
            .expect("direct collection should insert");
        // The same physical file can cover multiple episodes, but counts once
        // in the season total and is also visible through a direct association.
        media_files
            .link_file_to_episode(&live_file_id, &episode_two.id)
            .await
            .expect("multi-episode file should link");
        let summaries = media_files
            .list_collection_media_size_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("direct and episode totals should succeed");
        assert_eq!(summaries.len(), 2);
        for id in [&collection.id, &direct_collection.id] {
            assert_eq!(
                summaries
                    .iter()
                    .find(|summary| &summary.collection_id == id)
                    .expect("collection should have a size")
                    .total_size_bytes,
                1_000,
            );
        }

        let _ = std::fs::remove_file(db);
    }

    fn episode_progress_day(year: i32, month: u32, day: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(year, month, day).expect("valid fixture day")
    }

    /// Series progress counts an episode once it is monitored and has aired,
    /// or as soon as it has a file, across every season including specials;
    /// the record total counts every episode. The older owned, monitored and
    /// total counts keep leaving specials and placeholders out.
    #[tokio::test]
    async fn episode_progress_counts_aired_monitored_or_owned_episodes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new(dir.path().join("progress.db").to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-progress-rule");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let quiet = make_test_series_title("title-progress-quiet");
        titles
            .create(quiet.clone())
            .await
            .expect("quiet title should insert");

        let collection = |id: &str, title_id: &str, kind: CollectionType, index: &str| Collection {
            id: id.to_string(),
            title_id: title_id.to_string(),
            collection_type: kind,
            collection_index: index.to_string(),
            label: None,
            ordered_path: None,
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let season = collection("progress-season", &title.id, CollectionType::Season, "1");
        let specials = collection(
            "progress-specials",
            &title.id,
            CollectionType::Specials,
            "0",
        );
        let quiet_season = collection(
            "progress-quiet-season",
            &quiet.id,
            CollectionType::Season,
            "1",
        );
        for collection in [&season, &specials, &quiet_season] {
            ShowRepository::create_collection(&shows, collection.clone())
                .await
                .expect("collection should insert");
        }

        // (id, title, collection, air date, monitored, has a file)
        type EpisodeFixture<'a> = (
            &'a str,
            &'a Title,
            &'a Collection,
            Option<&'a str>,
            bool,
            bool,
        );
        let episodes: [EpisodeFixture<'_>; 15] = [
            (
                "progress-e1",
                &title,
                &season,
                Some("2001-01-01"),
                true,
                true,
            ),
            (
                "progress-e2",
                &title,
                &season,
                Some("2001-01-08"),
                true,
                false,
            ),
            (
                "progress-e3",
                &title,
                &season,
                Some("2999-01-01"),
                true,
                false,
            ),
            (
                "progress-e4",
                &title,
                &season,
                Some("2001-01-15"),
                false,
                true,
            ),
            (
                "progress-e5",
                &title,
                &season,
                Some("2001-01-22"),
                false,
                false,
            ),
            ("progress-e6", &title, &season, None, true, false),
            (
                "progress-e7",
                &title,
                &season,
                Some("2026-05-01"),
                true,
                false,
            ),
            (
                "progress-e8",
                &title,
                &season,
                Some("2026-05-02"),
                true,
                false,
            ),
            (
                "progress-s1",
                &title,
                &specials,
                Some("2001-02-01"),
                false,
                true,
            ),
            (
                "progress-s2",
                &title,
                &specials,
                Some("2001-02-08"),
                false,
                false,
            ),
            (
                "progress-s3",
                &title,
                &specials,
                Some("2001-02-15"),
                true,
                false,
            ),
            (
                "progress-q1",
                &quiet,
                &quiet_season,
                Some("2999-01-01"),
                true,
                false,
            ),
            (
                "progress-q2",
                &quiet,
                &quiet_season,
                Some("2001-01-01"),
                false,
                false,
            ),
            // Only a year or a month is known: not aired yet.
            (
                "progress-q3",
                &quiet,
                &quiet_season,
                Some("2026"),
                true,
                false,
            ),
            (
                "progress-q4",
                &quiet,
                &quiet_season,
                Some("2026-04"),
                true,
                false,
            ),
        ];
        for (index, (id, owner, collection, air_date, monitored, has_file)) in
            episodes.into_iter().enumerate()
        {
            let number = (index + 1).to_string();
            let episode = Episode {
                id: id.to_string(),
                title_id: owner.id.clone(),
                collection_id: Some(collection.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(number.clone()),
                season_number: Some(collection.collection_index.clone()),
                episode_label: None,
                title: Some(format!("Lantern {number}")),
                air_date: air_date.map(str::to_string),
                duration_seconds: None,
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: false,
                is_recap: false,
                absolute_number: None,
                contiguous_absolute_number: None,
                overview: None,
                tvdb_id: None,
                tmdb_id: None,
                image_url: None,
                monitored,
                layout: None,
                created_at: Utc::now(),
            };
            ShowRepository::create_episode(&shows, episode)
                .await
                .expect("episode should insert");
            if has_file {
                let file_id = media_files
                    .insert_media_file(&InsertMediaFileInput {
                        title_id: owner.id.clone(),
                        file_path: format!("/library/Lantern/{id}.mkv"),
                        size_bytes: 1_000,
                        ..Default::default()
                    })
                    .await
                    .expect("media file should insert");
                media_files
                    .link_file_to_episode(&file_id, id)
                    .await
                    .expect("file should link");
                media_files
                    .set_media_file_roles_for_episode(&owner.id, id, &file_id, &[])
                    .await
                    .expect("file should be the episode's primary");
            }
        }

        let today = episode_progress_day(2026, 5, 1);
        let ids = vec![title.id.clone(), quiet.id.clone()];
        let by_title = media_files
            .list_title_episode_progress_summaries(&ids, today)
            .await
            .expect("title progress should load")
            .into_iter()
            .map(|summary| (summary.title_id.clone(), summary))
            .collect::<HashMap<_, _>>();
        assert_eq!(by_title.len(), 2);

        // Expected: e1 and e4 (on disk), e2 and e7 (monitored, aired by the
        // day itself), s1 (an unmonitored special on disk) and s3 (a monitored
        // aired special). Unaired e3 and e8, unmonitored e5 and s2 and undated
        // e6 are left out.
        let rule = &by_title[&title.id];
        assert_eq!(rule.episodes_expected, 6);
        assert_eq!(rule.episodes_on_disk, 3);
        assert_eq!(rule.episode_records_total, 11);
        assert_eq!(
            (
                rule.owned_episodes,
                rule.monitored_episodes,
                rule.total_episodes
            ),
            (2, 5, 7)
        );

        // Nothing has aired monitored and nothing is on disk: nothing is
        // expected, which shows as complete. A year or a month alone does not
        // count as aired, even though it sorts before the day.
        let quiet_summary = &by_title[&quiet.id];
        assert_eq!(quiet_summary.episodes_expected, 0);
        assert_eq!(quiet_summary.episodes_on_disk, 0);
        assert_eq!(quiet_summary.episode_records_total, 4);

        // A day later e8 has aired too.
        let tomorrow = media_files
            .list_title_episode_progress_summaries(
                std::slice::from_ref(&title.id),
                episode_progress_day(2026, 5, 2),
            )
            .await
            .expect("title progress should load");
        assert_eq!(tomorrow[0].episodes_expected, 7);

        let by_collection = media_files
            .list_collection_episode_progress_summaries(&ids, today)
            .await
            .expect("collection progress should load")
            .into_iter()
            .map(|summary| (summary.collection_id.clone(), summary))
            .collect::<HashMap<_, _>>();
        let season_summary = &by_collection[&season.id];
        assert_eq!(
            (
                season_summary.episodes_on_disk,
                season_summary.episodes_expected,
                // Unmonitored e5 has aired too, so the season has five aired
                // episodes and four expected ones.
                season_summary.episodes_aired,
                season_summary.episode_records_total
            ),
            (2, 4, 5, 8)
        );
        let specials_summary = &by_collection[&specials.id];
        assert_eq!(
            (
                specials_summary.episodes_on_disk,
                specials_summary.episodes_expected,
                specials_summary.episodes_aired,
                specials_summary.episode_records_total
            ),
            (1, 2, 3, 3)
        );
        let quiet_season_summary = &by_collection[&quiet_season.id];
        assert_eq!(quiet_season_summary.episodes_expected, 0);
        assert_eq!(quiet_season_summary.episodes_aired, 1);
        assert_eq!(quiet_season_summary.episode_records_total, 4);

        // An episode, then the whole season, of a type this version does not
        // know keeps its place, so the title's counts stay what they were.
        let before = media_files
            .list_title_episode_progress_summaries(std::slice::from_ref(&title.id), today)
            .await
            .expect("title progress should load");
        for sql in [
            "UPDATE episodes SET episode_type = 'chapter' WHERE id = 'progress-e1'",
            "UPDATE collections SET collection_type = 'volume' WHERE id = 'progress-season'",
        ] {
            sqlx::query(sql)
                .execute(services.pool())
                .await
                .expect("store an unknown type");
            let counted = media_files
                .list_title_episode_progress_summaries(std::slice::from_ref(&title.id), today)
                .await
                .expect("title progress should load");
            assert_eq!(format!("{counted:?}"), format!("{before:?}"));
        }
    }

    /// A scope whose Primary file awaits review keeps that file for search
    /// purposes: it is not a missing candidate (so the missing walk never
    /// grabs a release that import would refuse against it again), and it is
    /// still enumerated as an upgrade candidate below cutoff.
    #[tokio::test]
    async fn a_file_awaiting_review_keeps_its_scope_out_of_the_missing_search() {
        let dir = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new(dir.path().join("review.db").to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-review-held");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let collection = Collection {
            id: "collection-review-held".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");
        for number in ["1", "2"] {
            ShowRepository::create_episode(
                &shows,
                Episode {
                    layout: None,
                    id: format!("episode-review-held-{number}"),
                    title_id: title.id.clone(),
                    collection_id: Some(collection.id.clone()),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(number.to_string()),
                    season_number: Some("1".to_string()),
                    episode_label: Some(format!("S01E0{number}")),
                    title: Some(format!("Episode {number}")),
                    air_date: Some("2026-04-01".to_string()),
                    duration_seconds: None,
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                },
            )
            .await
            .expect("episode should insert");
        }
        let file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/data/series/Harbor Lights/Season 1/Harbor Lights - S01E01.mkv"
                    .to_string(),
                size_bytes: 1_000,
                quality_label: Some("720p".to_string()),
                ..Default::default()
            })
            .await
            .expect("media file should insert");
        media_files
            .link_file_to_episode(&file_id, "episode-review-held-1")
            .await
            .expect("file should link");
        media_files
            .set_media_file_roles_for_episode(&title.id, "episode-review-held-1", &file_id, &[])
            .await
            .expect("file should be primary");
        execute_write(
            &services.datastore(),
            "test_hold_for_review",
            "UPDATE media_files SET scan_status = 'review_required' WHERE id = {}",
            vec![SqlArg::Text(file_id.clone())],
        )
        .await
        .expect("hold file for review");

        let missing = media_files
            .list_missing_scope_candidates_for_title(Some(&title.id))
            .await
            .expect("missing candidates");
        assert_eq!(
            missing
                .episodes
                .iter()
                .map(|episode| episode.episode_id.as_str())
                .collect::<Vec<_>>(),
            vec!["episode-review-held-2"],
            "only the episode with no file at all is missing"
        );
        let cutoff = media_files
            .list_cutoff_unmet_quality_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("cutoff summaries");
        assert_eq!(
            cutoff
                .iter()
                .map(|summary| summary.episode_id.as_deref())
                .collect::<Vec<_>>(),
            vec![Some("episode-review-held-1")],
            "the held file is still weighed as an upgrade candidate"
        );
        let availability = media_files
            .list_episode_media_availability(std::slice::from_ref(&title.id))
            .await
            .expect("availability");
        assert!(
            availability
                .iter()
                .any(|episode| episode.episode_id == "episode-review-held-1"
                    && episode.state == EpisodeMediaAvailabilityState::ReviewRequired)
        );
    }

    /// Making one file Primary for several episodes at once leaves the map as
    /// the per-episode writes do, and a batch that cannot complete keeps
    /// nothing.
    #[tokio::test]
    async fn primary_for_several_episodes_matches_per_episode_writes() {
        use sqlx::Row;

        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_primary_for_episodes_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-emberfall-multi");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let collection = Collection {
            id: "collection-emberfall-multi".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("6".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");
        let mut episode_ids = Vec::new();
        for number in 1..=6 {
            let episode = Episode {
                layout: None,
                id: format!("episode-emberfall-multi-{number}"),
                title_id: title.id.clone(),
                collection_id: Some(collection.id.clone()),
                episode_type: scryer_domain::EpisodeType::Standard,
                episode_number: Some(number.to_string()),
                season_number: Some("1".to_string()),
                episode_label: Some(format!("S01E0{number}")),
                title: Some(format!("Episode {number}")),
                air_date: Some("2026-04-01".to_string()),
                duration_seconds: None,
                has_multi_audio: false,
                has_subtitle: false,
                is_filler: false,
                is_recap: false,
                absolute_number: None,
                contiguous_absolute_number: None,
                overview: None,
                tvdb_id: None,
                tmdb_id: None,
                image_url: None,
                monitored: true,
                created_at: Utc::now(),
            };
            ShowRepository::create_episode(&shows, episode.clone())
                .await
                .expect("episode should insert");
            episode_ids.push(episode.id);
        }
        let add_file = |name: &'static str, episodes: Vec<String>| {
            let media_files = &media_files;
            let title_id = title.id.clone();
            async move {
                let file_id = media_files
                    .insert_media_file(&InsertMediaFileInput {
                        title_id,
                        file_path: format!("/data/series/Emberfall/Season 1/{name}.mkv"),
                        size_bytes: 1_000,
                        ..Default::default()
                    })
                    .await
                    .expect("media file should insert");
                for episode_id in episodes {
                    media_files
                        .link_file_to_episode(&file_id, &episode_id)
                        .await
                        .expect("file should link");
                }
                file_id
            }
        };
        // Each half holds an older Primary on its first episode, then a
        // three-episode file arrives for the half.
        let old_batch = add_file("old-batch", vec![episode_ids[0].clone()]).await;
        let old_single = add_file("old-single", vec![episode_ids[3].clone()]).await;
        let new_batch = add_file("new-batch", episode_ids[0..3].to_vec()).await;
        let new_single = add_file("new-single", episode_ids[3..6].to_vec()).await;
        // Labels each map row by which file of its half it is, so the halves
        // compare.
        let map_of = |episodes: Vec<String>, old: String, new: String| {
            let pool = services.pool().clone();
            async move {
                let mut rows = Vec::new();
                for (position, episode_id) in episodes.iter().enumerate() {
                    for row in sqlx::query(
                        "SELECT file_id, role FROM file_episode_map
                          WHERE episode_id = ? ORDER BY file_id",
                    )
                    .bind(episode_id)
                    .fetch_all(&pool)
                    .await
                    .expect("map should load")
                    {
                        let file_id = row.get::<String, _>("file_id");
                        let label = if file_id == old {
                            "old"
                        } else if file_id == new {
                            "new"
                        } else {
                            "other"
                        };
                        rows.push((position, label, row.get::<String, _>("role")));
                    }
                }
                rows.sort();
                rows
            }
        };

        media_files
            .set_primary_media_file_for_episodes(&title.id, &episode_ids[0..3], &new_batch)
            .await
            .expect("batched roles should write");
        for episode_id in &episode_ids[3..6] {
            media_files
                .set_media_file_roles_for_episode(&title.id, episode_id, &new_single, &[])
                .await
                .expect("roles should write");
        }
        let batched = map_of(
            episode_ids[0..3].to_vec(),
            old_batch.clone(),
            new_batch.clone(),
        )
        .await;
        assert_eq!(
            batched,
            map_of(episode_ids[3..6].to_vec(), old_single, new_single).await
        );
        assert_eq!(
            batched,
            vec![
                (0, "new", "primary".to_string()),
                (0, "old", "additional".to_string()),
                (1, "new", "primary".to_string()),
                (2, "new", "primary".to_string()),
            ]
        );

        // A file linked to only two of three episodes cannot be made Primary
        // for all three: the batch fails and leaves every role as it was.
        let partial = add_file("partial", episode_ids[0..2].to_vec()).await;
        let before = map_of(
            episode_ids[0..3].to_vec(),
            old_batch.clone(),
            new_batch.clone(),
        )
        .await;
        assert!(
            media_files
                .set_primary_media_file_for_episodes(&title.id, &episode_ids[0..3], &partial)
                .await
                .is_err()
        );
        assert_eq!(
            map_of(episode_ids[0..3].to_vec(), old_batch, new_batch).await,
            before
        );
        let _ = std::fs::remove_file(db);
    }

    /// An in-flight same-path upgrade stages the replacement beside the final
    /// file under a `.scryer-upgrade-replacement-<uuid>-` name and inserts a
    /// media-file row at that staged path *before* the rename and the DB swap
    /// land. Until the swap commits, the staged file is not part of the
    /// library: the episode must still resolve to the old file, and the
    /// staged dotfile path must never surface on a live title/episode query.
    ///
    /// Regression: gate 7 `sqlite-upgrade` read the title state inside that
    /// window and saw two media files for S01E01 — the old one plus the
    /// staged `.scryer-upgrade-replacement-…` row carrying the new
    /// acquisition score — and reported the dotfile as the imported path.
    #[tokio::test]
    async fn staged_upgrade_replacements_are_excluded_from_live_title_queries() {
        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_staged_upgrade_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-staged-upgrade");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        let collection = Collection {
            id: "collection-staged-upgrade".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");

        let episode = Episode {
            layout: None,
            id: "episode-staged-upgrade-1".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Episode 1".to_string()),
            air_date: Some("2026-04-01".to_string()),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_episode(&shows, episode.clone())
            .await
            .expect("episode should insert");

        let old_file_path = "/data/series/Bluey (2018)/Season 1/Bluey (2018) - S01E01 - 720p.mkv";
        let old_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: old_file_path.to_string(),
                size_bytes: 1_000,
                ..Default::default()
            })
            .await
            .expect("old media file should insert");
        media_files
            .link_file_to_episode(&old_file_id, &episode.id)
            .await
            .expect("old file should link");
        media_files
            .set_media_file_roles_for_episode(&title.id, &episode.id, &old_file_id, &[])
            .await
            .expect("old file should be primary for the episode");

        let staged_replacement_path = "/data/series/Bluey (2018)/Season 1/.scryer-upgrade-replacement-bc2daab6-e1ef-42c3-a36f-0c6a125c22b7-Bluey (2018) - S01E01 - 720p.mkv";
        let staged_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: staged_replacement_path.to_string(),
                size_bytes: 77_514_091,
                ..Default::default()
            })
            .await
            .expect("staged replacement should insert");
        media_files
            .link_file_to_episode(&staged_file_id, &episode.id)
            .await
            .expect("staged replacement should link");

        let title_files = media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files should succeed");
        assert_eq!(
            title_files
                .iter()
                .map(|file| file.file_path.as_str())
                .collect::<Vec<_>>(),
            vec![old_file_path],
            "an in-flight staged upgrade replacement must not surface as a live title media file"
        );

        let scoped = media_files
            .list_live_media_files_for_episode_ids(
                &title.id,
                std::slice::from_ref(&episode.id.clone()),
            )
            .await
            .expect("scoped media files should succeed");
        assert_eq!(
            scoped
                .iter()
                .map(|file| file.media_file.file_path.as_str())
                .collect::<Vec<_>>(),
            vec![old_file_path],
            "an in-flight staged upgrade replacement must not surface on the episode"
        );

        // Once the swap commits the replacement row carries the final path and
        // becomes the single live file for the episode.
        media_files
            .replace_media_file_for_upgrade(&old_file_id, &staged_file_id, old_file_path, &[])
            .await
            .expect("upgrade swap should succeed");
        let swapped = media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files should succeed after the swap");
        assert_eq!(
            swapped
                .iter()
                .map(|file| (file.id.as_str(), file.file_path.as_str()))
                .collect::<Vec<_>>(),
            vec![(staged_file_id.as_str(), old_file_path)],
            "after the swap the replacement is the only live file, at the final path"
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn destination_claim_reuses_the_row_with_every_episode_association() {
        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_path_ownership_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-path-ownership");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let collection = Collection {
            id: "collection-path-ownership".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("2".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");
        for (id, number) in [
            ("episode-path-ownership-1", "1"),
            ("episode-path-ownership-2", "2"),
        ] {
            ShowRepository::create_episode(
                &shows,
                Episode {
                    layout: None,
                    id: id.to_string(),
                    title_id: title.id.clone(),
                    collection_id: Some(collection.id.clone()),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(number.to_string()),
                    season_number: Some("1".to_string()),
                    episode_label: Some(format!("S01E0{number}")),
                    title: Some(format!("Episode {number}")),
                    air_date: None,
                    duration_seconds: None,
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                },
            )
            .await
            .expect("episode should insert");
        }
        let path = "C:\\Media\\Show\\Season 01\\Show - S01E01-E02.mkv";
        let input = InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: path.to_string(),
            original_file_path: Some("C:\\Downloads\\Show.S01E01-E02.mkv".to_string()),
            size_bytes: 1_000,
            ..Default::default()
        };
        let associations = MediaFileAssociations {
            episode_ids: vec![
                "episode-path-ownership-1".to_string(),
                "episode-path-ownership-2".to_string(),
            ],
            series_movie_link_ids: Vec::new(),
        };
        let created = media_files
            .claim_import_destination(&input, &associations, None)
            .await
            .expect("media file and associations should insert atomically");
        assert_eq!(created.disposition, MediaFileCatalogDisposition::Created);

        let score_selection = scryer_application::ScoreRefreshSelection::Seasons(vec![
            collection.id.clone(),
            collection.id.clone(),
        ]);
        assert_eq!(
            media_files
                .score_refresh_page(&score_selection, "")
                .await
                .unwrap(),
            vec![created.media_file_id.clone()]
        );
        let score_file = media_files
            .get_media_file_by_id(&created.media_file_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            media_files
                .score_evaluation_episode_ids(&score_file)
                .await
                .unwrap(),
            associations.episode_ids
        );

        #[cfg(windows)]
        let lookup_path = "c:/media/show/season 01/show - s01e01-e02.mkv";
        #[cfg(not(windows))]
        let lookup_path = path;
        let reused = media_files
            .claim_import_destination(
                &InsertMediaFileInput {
                    file_path: lookup_path.to_string(),
                    ..input.clone()
                },
                &associations,
                None,
            )
            .await
            .expect("matching ownership should be reusable");
        assert_eq!(reused.media_file_id, created.media_file_id);
        assert_eq!(reused.disposition, MediaFileCatalogDisposition::Reused);

        let link_count =
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM file_episode_map WHERE file_id = ?")
                .bind(&created.media_file_id)
                .fetch_one(services.pool())
                .await
                .expect("episode associations should load");
        assert_eq!(link_count, 2);

        let partial_input = InsertMediaFileInput {
            file_path: "C:\\Media\\Show\\Season 01\\Show - S01E01-E02 partial.mkv".to_string(),
            original_file_path: Some("C:\\Downloads\\Show.partial.mkv".to_string()),
            ..input.clone()
        };
        let partial_id = media_files
            .insert_media_file(&partial_input)
            .await
            .expect("partial media row should insert");
        media_files
            .link_file_to_episode(&partial_id, "episode-path-ownership-1")
            .await
            .expect("partial association should insert");
        let recovered = media_files
            .claim_import_destination(&partial_input, &associations, None)
            .await
            .expect("a partial same-target pack should be recovered");
        assert_eq!(recovered.media_file_id, partial_id);
        assert_eq!(recovered.disposition, MediaFileCatalogDisposition::Reused);
        let recovered_link_count =
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM file_episode_map WHERE file_id = ?")
                .bind(&partial_id)
                .fetch_one(services.pool())
                .await
                .expect("recovered episode associations should load");
        assert_eq!(recovered_link_count, 2);
        media_files
            .claim_import_destination(
                &partial_input,
                &MediaFileAssociations {
                    episode_ids: vec!["episode-path-ownership-1".to_string()],
                    series_movie_link_ids: Vec::new(),
                },
                None,
            )
            .await
            .expect_err("an additional existing association must remain a conflict");

        let unassociated_input = InsertMediaFileInput {
            file_path: "C:\\Media\\Show\\Movie.mkv".to_string(),
            original_file_path: Some("C:\\Downloads\\Movie.mkv".to_string()),
            ..input
        };
        let unassociated_id = media_files
            .insert_media_file(&unassociated_input)
            .await
            .expect("unassociated media row should insert");
        media_files
            .claim_import_destination(
                &InsertMediaFileInput {
                    original_file_path: Some("C:\\Downloads\\Other.mkv".to_string()),
                    ..unassociated_input.clone()
                },
                &MediaFileAssociations::default(),
                None,
            )
            .await
            .expect_err("unassociated rows require matching source provenance");
        let recovered = media_files
            .claim_import_destination(&unassociated_input, &MediaFileAssociations::default(), None)
            .await
            .expect("matching source provenance should recover an unassociated row");
        assert_eq!(recovered.media_file_id, unassociated_id);
        assert_eq!(recovered.disposition, MediaFileCatalogDisposition::Reused);

        let _ = std::fs::remove_file(db);
    }

    async fn episode_link_rows(
        services: &SqliteServices,
        file_id: &str,
    ) -> Vec<(String, String, bool)> {
        sqlx::query_as::<_, (String, String, bool)>(
            "SELECT episode_id, role, COALESCE(is_filler, 0) != 0
               FROM file_episode_map
              WHERE file_id = ?
              ORDER BY episode_id",
        )
        .bind(file_id)
        .fetch_all(services.pool())
        .await
        .expect("episode links should load")
    }

    #[tokio::test]
    async fn an_upsert_without_an_original_path_keeps_the_stored_import_marker() {
        let dir = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new(dir.path().join("marker.db").to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-marker");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let file_path = "/library/Marker Show/Season 01/Marker Show - S01E01.mkv";
        let imported_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: file_path.to_string(),
                size_bytes: 1_000,
                original_file_path: Some("/downloads/Marker Show - S01E01.mkv".to_string()),
                ..Default::default()
            })
            .await
            .expect("imported file should insert");
        let rescanned_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: file_path.to_string(),
                size_bytes: 2_000,
                original_file_path: None,
                ..Default::default()
            })
            .await
            .expect("rescanned file should upsert");
        assert_eq!(rescanned_id, imported_id);

        let (size_bytes, original_file_path) = sqlx::query_as::<_, (i64, Option<String>)>(
            "SELECT size_bytes, original_file_path FROM media_files WHERE id = ?",
        )
        .bind(&imported_id)
        .fetch_one(services.pool())
        .await
        .expect("media file should load");
        assert_eq!(size_bytes, 2_000, "the upsert still refreshes the row");
        assert_eq!(
            original_file_path.as_deref(),
            Some("/downloads/Marker Show - S01E01.mkv"),
            "an upsert that carries no original path keeps the stored one"
        );

        media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: file_path.to_string(),
                size_bytes: 2_000,
                original_file_path: Some("/downloads/Marker Show - S01E01 v2.mkv".to_string()),
                ..Default::default()
            })
            .await
            .expect("reimported file should upsert");
        let original_file_path = sqlx::query_scalar::<_, Option<String>>(
            "SELECT original_file_path FROM media_files WHERE id = ?",
        )
        .bind(&imported_id)
        .fetch_one(services.pool())
        .await
        .expect("media file should load");
        assert_eq!(
            original_file_path.as_deref(),
            Some("/downloads/Marker Show - S01E01 v2.mkv"),
            "an upsert that carries an original path replaces the stored one"
        );
    }

    #[tokio::test]
    async fn replacing_episode_links_touches_only_the_stale_rows_of_one_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new(dir.path().join("relink.db").to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-relink");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let collection = Collection {
            id: "collection-relink".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("3".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");
        for number in 1..=3 {
            ShowRepository::create_episode(
                &shows,
                Episode {
                    layout: None,
                    id: format!("episode-relink-{number}"),
                    title_id: title.id.clone(),
                    collection_id: Some(collection.id.clone()),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(number.to_string()),
                    season_number: Some("1".to_string()),
                    episode_label: Some(format!("S01E0{number}")),
                    title: Some(format!("Episode {number}")),
                    air_date: None,
                    duration_seconds: None,
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                },
            )
            .await
            .expect("episode should insert");
        }
        let insert = |path: &str| InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: path.to_string(),
            size_bytes: 1_000,
            ..Default::default()
        };
        let relinked_id = media_files
            .insert_media_file(&insert(
                "/library/Relink Show/Season 01/Relink Show - S01E03.mkv",
            ))
            .await
            .expect("relinked file should insert");
        let other_id = media_files
            .insert_media_file(&insert(
                "/library/Relink Show/Season 01/Relink Show - S01E02.mkv",
            ))
            .await
            .expect("other file should insert");
        for (file_id, episode_id) in [
            (&relinked_id, "episode-relink-1"),
            (&relinked_id, "episode-relink-2"),
            (&other_id, "episode-relink-2"),
        ] {
            media_files
                .link_file_to_episode(file_id, episode_id)
                .await
                .expect("seed link should insert");
        }
        // The surviving link carries a role and filler flag of its own.
        sqlx::query(
            "UPDATE file_episode_map SET role = 'primary', is_filler = 1
              WHERE file_id = ? AND episode_id = 'episode-relink-1'",
        )
        .bind(&relinked_id)
        .execute(services.pool())
        .await
        .expect("seed role should update");
        let other_rows_before = episode_link_rows(&services, &other_id).await;
        let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

        let outcome = media_files
            .replace_file_episode_links(
                &relinked_id,
                &ids(&["episode-relink-2", "episode-relink-1"]),
                &ids(&["episode-relink-3", "episode-relink-1"]),
            )
            .await
            .expect("replacement should commit");
        assert_eq!(outcome, EpisodeLinkReplacement::Replaced);

        let replaced_rows = vec![
            ("episode-relink-1".to_string(), "primary".to_string(), true),
            (
                "episode-relink-3".to_string(),
                "additional".to_string(),
                false,
            ),
        ];
        assert_eq!(
            episode_link_rows(&services, &relinked_id).await,
            replaced_rows
        );
        assert_eq!(
            episode_link_rows(&services, &other_id).await,
            other_rows_before
        );

        // A caller holding the links it read before that write is stale, so
        // nothing changes.
        let outcome = media_files
            .replace_file_episode_links(
                &relinked_id,
                &ids(&["episode-relink-1", "episode-relink-2"]),
                &ids(&["episode-relink-2"]),
            )
            .await
            .expect("a stale expectation is not an error");
        assert_eq!(outcome, EpisodeLinkReplacement::Skipped);
        assert_eq!(
            episode_link_rows(&services, &relinked_id).await,
            replaced_rows
        );

        // A write that fails after the delete must leave every old row in place.
        media_files
            .replace_file_episode_links(
                &relinked_id,
                &ids(&["episode-relink-1", "episode-relink-3"]),
                &ids(&["episode-relink-2", "episode-relink-missing"]),
            )
            .await
            .expect_err("a link to a missing episode must fail");
        assert_eq!(
            episode_link_rows(&services, &relinked_id).await,
            replaced_rows
        );
        assert_eq!(
            episode_link_rows(&services, &other_id).await,
            other_rows_before
        );

        // A file that arrived through an import, or that is linked to a series
        // movie, keeps its links even when the caller's expectation holds.
        let imported_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                original_file_path: Some("/downloads/Relink Show - S01E01.mkv".to_string()),
                ..insert("/library/Relink Show/Season 01/Relink Show - S01E01.mkv")
            })
            .await
            .expect("imported file should insert");
        let series_movie_file_id = media_files
            .insert_media_file(&insert("/library/Relink Show/Relink Show - The Movie.mkv"))
            .await
            .expect("series movie file should insert");
        seed_series_movie_link(&shows, &title.id, "series-movie-link-relink").await;
        media_files
            .link_file_to_series_movie(&series_movie_file_id, "series-movie-link-relink")
            .await
            .expect("series movie link should insert");
        for file_id in [&imported_id, &series_movie_file_id] {
            media_files
                .link_file_to_episode(file_id, "episode-relink-1")
                .await
                .expect("seed link should insert");
            let rows_before = episode_link_rows(&services, file_id).await;
            let outcome = media_files
                .replace_file_episode_links(
                    file_id,
                    &ids(&["episode-relink-1"]),
                    &ids(&["episode-relink-2"]),
                )
                .await
                .expect("a guarded file is not an error");
            assert_eq!(outcome, EpisodeLinkReplacement::Skipped);
            assert_eq!(episode_link_rows(&services, file_id).await, rows_before);
        }

        // A file that is gone has nothing to replace.
        let outcome = media_files
            .replace_file_episode_links("media-file-missing", &[], &ids(&["episode-relink-2"]))
            .await
            .expect("a missing file is not an error");
        assert_eq!(outcome, EpisodeLinkReplacement::Skipped);
    }

    fn synthetic_episode(title_id: &str, collection_id: &str, id: &str, number: u32) -> Episode {
        Episode {
            layout: None,
            id: id.to_string(),
            title_id: title_id.to_string(),
            collection_id: Some(collection_id.to_string()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(number.to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some(format!("S01E0{number}")),
            title: Some(format!("Episode {number}")),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        }
    }

    #[tokio::test]
    async fn reassigning_episode_links_moves_demotes_and_restores_in_one_transaction() {
        use scryer_application::{EpisodeFileReassignOutcome, EpisodeFileReassignRequest};
        let services = SqliteServices::new(":memory:")
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);
        for title_id in ["title-reassign", "title-elsewhere"] {
            titles
                .create(make_test_series_title(title_id))
                .await
                .expect("title should insert");
            ShowRepository::create_collection(
                &shows,
                Collection {
                    id: format!("{title_id}-season-1"),
                    title_id: title_id.to_string(),
                    collection_type: CollectionType::Season,
                    collection_index: "1".to_string(),
                    label: Some("Season 1".to_string()),
                    ordered_path: None,
                    narrative_order: None,
                    first_episode_number: Some("1".to_string()),
                    last_episode_number: Some("3".to_string()),
                    monitored: true,
                    created_at: Utc::now(),
                },
            )
            .await
            .expect("collection should insert");
        }
        for number in 1..=3 {
            ShowRepository::create_episode(
                &shows,
                synthetic_episode(
                    "title-reassign",
                    "title-reassign-season-1",
                    &format!("episode-reassign-{number}"),
                    number,
                ),
            )
            .await
            .expect("episode should insert");
        }
        ShowRepository::create_episode(
            &shows,
            synthetic_episode(
                "title-elsewhere",
                "title-elsewhere-season-1",
                "episode-elsewhere-1",
                1,
            ),
        )
        .await
        .expect("episode should insert");
        let insert = |path: &str| InsertMediaFileInput {
            title_id: "title-reassign".to_string(),
            file_path: path.to_string(),
            size_bytes: 1_000,
            ..Default::default()
        };
        let moving_id = media_files
            .insert_media_file(&insert(
                "/synthetic/Reassign Show/Reassign Show - S01E01.mkv",
            ))
            .await
            .expect("moving file should insert");
        let sibling_id = media_files
            .insert_media_file(&insert(
                "/synthetic/Reassign Show/Reassign Show - S01E01 v2.mkv",
            ))
            .await
            .expect("sibling file should insert");
        let holder_id = media_files
            .insert_media_file(&insert(
                "/synthetic/Reassign Show/Reassign Show - S01E02.mkv",
            ))
            .await
            .expect("holder file should insert");
        for (file_id, episode_id) in [
            (&moving_id, "episode-reassign-1"),
            (&sibling_id, "episode-reassign-1"),
            (&holder_id, "episode-reassign-2"),
        ] {
            media_files
                .link_file_to_episode(file_id, episode_id)
                .await
                .expect("seed link should insert");
        }
        for file_id in [&moving_id, &holder_id] {
            sqlx::query("UPDATE file_episode_map SET role = 'primary' WHERE file_id = ?")
                .bind(file_id)
                .execute(services.pool())
                .await
                .expect("seed role should update");
        }
        let before = [
            episode_link_rows(&services, &moving_id).await,
            episode_link_rows(&services, &sibling_id).await,
            episode_link_rows(&services, &holder_id).await,
        ];
        let rows_now = || async {
            [
                episode_link_rows(&services, &moving_id).await,
                episode_link_rows(&services, &sibling_id).await,
                episode_link_rows(&services, &holder_id).await,
            ]
        };
        let request = |episode_id: &str, replace: bool| EpisodeFileReassignRequest {
            file_id: moving_id.clone(),
            title_id: "title-reassign".to_string(),
            episode_ids: vec![episode_id.to_string()],
            replace,
        };

        // An episode of another title is refused and nothing is written.
        let outcome = media_files
            .reassign_file_episode_links(&request("episode-elsewhere-1", false))
            .await
            .expect("refusal is not an error");
        assert_eq!(
            outcome,
            EpisodeFileReassignOutcome::EpisodeOutsideTitle {
                episode_id: "episode-elsewhere-1".to_string()
            }
        );
        assert_eq!(rows_now().await, before);

        // A primary on the target refuses without `replace` and names it.
        let outcome = media_files
            .reassign_file_episode_links(&request("episode-reassign-2", false))
            .await
            .expect("refusal is not an error");
        assert_eq!(
            outcome,
            EpisodeFileReassignOutcome::PrimaryConflict {
                episode_id: "episode-reassign-2".to_string(),
                file_id: holder_id.clone(),
            }
        );
        assert_eq!(rows_now().await, before);

        // With `replace`, the holder is demoted and the file is primary on the
        // target. The sibling left behind on the first episode stays additional:
        // a reassignment promotes no other file.
        let EpisodeFileReassignOutcome::Reassigned(reassignment) = media_files
            .reassign_file_episode_links(&request("episode-reassign-2", true))
            .await
            .expect("reassignment should commit")
        else {
            panic!("expected a reassignment");
        };
        assert_eq!(
            reassignment.previous_episode_ids(),
            vec!["episode-reassign-1"]
        );
        assert_eq!(reassignment.demoted_file_ids(), vec![holder_id.clone()]);
        let primary = |episode: &str| (episode.to_string(), "primary".to_string(), false);
        let additional = |episode: &str| (episode.to_string(), "additional".to_string(), false);
        assert_eq!(
            rows_now().await,
            [
                vec![primary("episode-reassign-2")],
                vec![additional("episode-reassign-1")],
                vec![additional("episode-reassign-2")],
            ]
        );
        // Restoring puts every link and role back exactly.
        media_files
            .restore_file_episode_links(&reassignment)
            .await
            .expect("restore should commit");
        assert_eq!(rows_now().await, before);

        // A file that is gone is reported, not invented.
        let outcome = media_files
            .reassign_file_episode_links(&EpisodeFileReassignRequest {
                file_id: "media-file-missing".to_string(),
                ..request("episode-reassign-3", false)
            })
            .await
            .expect("a missing file is not an error");
        assert_eq!(outcome, EpisodeFileReassignOutcome::FileNotFound);
    }

    async fn seed_series_movie_link(
        shows: &impl ShowRepository,
        series_title_id: &str,
        link_id: &str,
    ) {
        let now = Utc::now();
        let link = SeriesMovieLink {
            id: link_id.to_string(),
            series_title_id: series_title_id.to_string(),
            movie: MovieEntity {
                id: format!("{link_id}-movie"),
                title: "Relink Show The Movie".to_string(),
                sort_title: None,
                slug: None,
                year: Some(2026),
                overview: None,
                poster_url: None,
                background_url: None,
                language: None,
                runtime_minutes: Some(90),
                content_status: None,
                studio: None,
                digital_release_date: None,
                imdb_id: None,
                tvdb_id: None,
                tmdb_id: None,
                mal_id: None,
                anidb_id: None,
                ratings: None,
                credits: None,
                created_at: now,
                updated_at: now,
            },
            placement: None,
            narrative_order: None,
            after_season: None,
            before_season: None,
            linked_episode_id: None,
            association_confidence: None,
            continuity_status: None,
            movie_form: None,
            confidence: None,
            signal_summary: None,
            source: None,
            monitoring_override: None,
            metadata_active: true,
            monitored: true,
            legacy_collection_id: None,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        ShowRepository::upsert_series_movie_link(shows, link)
            .await
            .expect("series movie link should insert");
    }

    #[tokio::test]
    async fn atomic_media_file_association_failure_rolls_back_the_media_row() {
        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_association_rollback_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-association-rollback");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let path = "/library/Show/Season 01/Show - S01E01.mkv";

        media_files
            .claim_import_destination(
                &InsertMediaFileInput {
                    title_id: title.id,
                    file_path: path.to_string(),
                    size_bytes: 1_000,
                    ..Default::default()
                },
                &MediaFileAssociations {
                    episode_ids: vec!["missing-episode".to_string()],
                    series_movie_link_ids: Vec::new(),
                },
                None,
            )
            .await
            .expect_err("a missing association must roll back the media row");

        assert!(
            media_files
                .get_media_file_by_path(path)
                .await
                .expect("media lookup should succeed")
                .is_none()
        );
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn reused_import_destination_takes_the_new_listing_snapshot() {
        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_reuse_listing_snapshot_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-reuse-listing-snapshot");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let first = InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: "/library/Synthetic Show/Synthetic Show.mkv".to_string(),
            original_file_path: Some("/downloads/Synthetic.Show.mkv".to_string()),
            size_bytes: 1_000,
            release_listing_json: Some(r#"{"votes":{"up":1}}"#.to_string()),
            ..Default::default()
        };
        let created = media_files
            .claim_import_destination(&first, &MediaFileAssociations::default(), None)
            .await
            .expect("destination should be claimed");
        assert_eq!(created.disposition, MediaFileCatalogDisposition::Created);

        let stored = |id: String| {
            let pool = services.pool().clone();
            async move {
                sqlx::query_scalar::<_, Option<String>>(
                    "SELECT release_listing_json FROM media_files WHERE id = ?",
                )
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("listing snapshot should load")
            }
        };
        assert_eq!(
            stored(created.media_file_id.clone()).await.as_deref(),
            Some(r#"{"votes":{"up":1}}"#)
        );

        let reused = media_files
            .claim_import_destination(
                &InsertMediaFileInput {
                    release_listing_json: Some(r#"{"votes":{"up":7}}"#.to_string()),
                    ..first.clone()
                },
                &MediaFileAssociations::default(),
                None,
            )
            .await
            .expect("same import target should reuse the row");
        assert_eq!(reused.disposition, MediaFileCatalogDisposition::Reused);
        assert_eq!(reused.media_file_id, created.media_file_id);
        assert_eq!(
            stored(created.media_file_id.clone()).await.as_deref(),
            Some(r#"{"votes":{"up":7}}"#)
        );

        media_files
            .claim_import_destination(
                &InsertMediaFileInput {
                    release_listing_json: None,
                    ..first
                },
                &MediaFileAssociations::default(),
                None,
            )
            .await
            .expect("same import target should reuse the row");
        assert_eq!(
            stored(created.media_file_id).await.as_deref(),
            Some(r#"{"votes":{"up":7}}"#),
            "a reuse without a grab keeps the existing snapshot"
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn restoring_acquisition_metadata_fills_only_empty_columns_of_one_row() {
        let dir = tempfile::tempdir().expect("temp dir");
        let services = SqliteServices::new(dir.path().join("restore.db").to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let title = make_test_series_title("title-restore-metadata");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let restored_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Brindlewick/Season 01/Brindlewick - S01E02.mkv".to_string(),
                size_bytes: 1_000,
                release_group: Some("SCANNED".to_string()),
                ..Default::default()
            })
            .await
            .expect("restored row should insert");
        let sibling_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Brindlewick/Season 01/Brindlewick - S01E03.mkv".to_string(),
                size_bytes: 1_000,
                ..Default::default()
            })
            .await
            .expect("sibling row should insert");

        let snapshot = scryer_application::recycle_bin::RecycledMediaRowSnapshot {
            acquisition_score: Some(777),
            scoring_log: Some("invented scoring log".to_string()),
            release_group: Some("SNAPSHOT".to_string()),
            grabbed_at: Some("2031-02-03T04:05:06Z".to_string()),
            release_listing_json: Some(r#"{"votes":{"up":5}}"#.to_string()),
            ..Default::default()
        };
        assert!(
            media_files
                .restore_media_file_acquisition_metadata(&restored_id, &snapshot)
                .await
                .expect("restore metadata")
        );
        assert!(
            !media_files
                .restore_media_file_acquisition_metadata("no-such-media-file", &snapshot)
                .await
                .expect("restore metadata on a missing row")
        );

        let restored = media_files
            .get_media_file_by_id(&restored_id)
            .await
            .expect("load restored row")
            .expect("restored row exists");
        assert_eq!(restored.acquisition_score, Some(777));
        assert_eq!(
            restored.scoring_log.as_deref(),
            Some("invented scoring log")
        );
        assert_eq!(
            restored.release_group.as_deref(),
            Some("SCANNED"),
            "a value the rescan established wins over the snapshot"
        );
        assert!(restored.grabbed_at.is_some());
        assert_eq!(
            restored.release_listing_json.as_deref(),
            Some(r#"{"votes":{"up":5}}"#)
        );

        let sibling = media_files
            .get_media_file_by_id(&sibling_id)
            .await
            .expect("load sibling row")
            .expect("sibling row exists");
        assert_eq!(sibling.acquisition_score, None);
        assert_eq!(sibling.scoring_log, None);
        assert_eq!(sibling.release_group, None);
        assert_eq!(sibling.release_listing_json, None);
    }

    #[tokio::test]
    async fn missing_scope_candidates_include_monitored_titles_episodes_and_series_movies() {
        let db = std::env::temp_dir().join(format!(
            "scryer_missing_scope_candidates_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-missing-scope");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        let collection = Collection {
            id: "collection-missing-scope".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("1".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");

        let episode = Episode {
            layout: None,
            id: "episode-missing-scope".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Episode 1".to_string()),
            air_date: Some("2026-04-01".to_string()),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_episode(&shows, episode.clone())
            .await
            .expect("episode should insert");

        let now = Utc::now();
        let link = SeriesMovieLink {
            id: "series-movie-link-missing-scope".to_string(),
            series_title_id: title.id.clone(),
            movie: MovieEntity {
                id: "movie-entity-missing-scope".to_string(),
                title: "Live Query Movie".to_string(),
                sort_title: None,
                slug: None,
                year: Some(2026),
                overview: None,
                poster_url: None,
                background_url: None,
                language: None,
                runtime_minutes: Some(90),
                content_status: None,
                studio: None,
                digital_release_date: Some("2026-05-01".to_string()),
                imdb_id: None,
                tvdb_id: Some("999001".to_string()),
                tmdb_id: None,
                mal_id: None,
                anidb_id: None,
                ratings: None,
                credits: None,
                created_at: now,
                updated_at: now,
            },
            placement: Some("ordered".to_string()),
            narrative_order: Some("1.5".to_string()),
            after_season: Some(1),
            before_season: None,
            linked_episode_id: None,
            association_confidence: Some("high".to_string()),
            continuity_status: Some("canon".to_string()),
            movie_form: Some("movie".to_string()),
            confidence: Some("high".to_string()),
            signal_summary: None,
            source: Some("anibridge".to_string()),
            monitoring_override: None,
            metadata_active: true,
            monitored: true,
            legacy_collection_id: None,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        ShowRepository::upsert_series_movie_link(&shows, link.clone())
            .await
            .expect("series movie link should insert");

        let missing = media_files
            .list_missing_scope_candidates()
            .await
            .expect("missing scope candidates should load");

        let scoped = media_files
            .list_missing_scope_candidates_for_title(Some(&title.id))
            .await
            .expect("title-filtered candidates");
        assert_eq!(
            scoped.episodes.len(),
            missing
                .episodes
                .iter()
                .filter(|item| item.title_id == title.id)
                .count()
        );
        assert_eq!(
            scoped.titles.len(),
            missing
                .titles
                .iter()
                .filter(|item| item.title_id == title.id)
                .count()
        );
        assert_eq!(
            scoped.series_movie_links.len(),
            missing
                .series_movie_links
                .iter()
                .filter(|item| item.title_id == title.id)
                .count()
        );
        assert!(scoped.episodes.iter().all(|item| item.title_id == title.id));
        assert!(scoped.titles.iter().all(|item| item.title_id == title.id));
        assert!(
            scoped
                .series_movie_links
                .iter()
                .all(|item| item.title_id == title.id)
        );
        shows
            .set_collections_monitored(std::slice::from_ref(&collection.id), false)
            .await
            .unwrap();
        assert_eq!(
            media_files
                .list_missing_scope_candidates_for_title(Some(&title.id))
                .await
                .unwrap()
                .episodes
                .len(),
            1,
            "an unmonitored season must not veto its monitored episode"
        );
        titles.update_monitored(&title.id, false).await.unwrap();
        assert!(
            media_files
                .list_missing_scope_candidates_for_title(Some(&title.id))
                .await
                .unwrap()
                .episodes
                .is_empty(),
            "background acquisition still respects title monitoring"
        );
        let explicit = media_files
            .list_missing_scope_candidates_for_search(Some(&title.id), false, true)
            .await
            .unwrap();
        assert_eq!(
            explicit.episodes.len(),
            1,
            "explicit search overrides only title monitoring"
        );
        assert_eq!(explicit.series_movie_links.len(), 1);
        assert!(
            !titles
                .get_by_id(&title.id)
                .await
                .unwrap()
                .unwrap()
                .monitored,
            "a search must not alter persisted monitoring"
        );
        shows
            .set_episodes_monitored(std::slice::from_ref(&episode.id), false)
            .await
            .unwrap();
        assert!(
            media_files
                .list_missing_scope_candidates_for_search(Some(&title.id), false, true)
                .await
                .unwrap()
                .episodes
                .is_empty(),
            "explicit title search still respects episode monitoring"
        );
        shows
            .set_episodes_monitored(std::slice::from_ref(&episode.id), true)
            .await
            .unwrap();
        titles.update_monitored(&title.id, true).await.unwrap();

        let absent = media_files
            .list_missing_scope_candidates_for_title(Some("absent-title"))
            .await
            .expect("absent title");
        assert!(
            absent.episodes.is_empty()
                && absent.titles.is_empty()
                && absent.series_movie_links.is_empty()
        );

        let episode_candidate = missing
            .episodes
            .iter()
            .find(|candidate| candidate.episode_id == episode.id)
            .expect("missing episode candidate should be present");
        assert_eq!(episode_candidate.title_id, title.id);
        assert_eq!(
            episode_candidate.collection_id.as_deref(),
            Some(collection.id.as_str())
        );
        assert!(
            !episode_candidate.title_created_at.is_empty(),
            "episode title timestamp should be serialized"
        );

        let title_candidate = missing
            .titles
            .iter()
            .find(|candidate| candidate.title_id == title.id)
            .expect("missing title candidate should be present");
        assert_eq!(title_candidate.library_id, title.library_id);
        assert!(
            !title_candidate.created_at.is_empty(),
            "title timestamp should be serialized"
        );

        let link_candidate = missing
            .series_movie_links
            .iter()
            .find(|candidate| candidate.series_movie_link_id == link.id)
            .expect("missing series movie candidate should be present");
        assert_eq!(link_candidate.title_id, title.id);
        assert_eq!(link_candidate.continuity_status.as_deref(), Some("canon"));
        assert!(
            !link_candidate.link_created_at.is_empty(),
            "series movie link timestamp should be serialized"
        );

        ShowRepository::delete_stale_series_movie_links(&shows, &title.id, &[])
            .await
            .expect("stale series movie link should become inactive");
        let mut inactive_link =
            ShowRepository::list_series_movie_links_for_title(&shows, &title.id)
                .await
                .expect("series movie links should list")
                .into_iter()
                .find(|candidate| candidate.id == link.id)
                .expect("stale series movie link should be retained");
        assert!(!inactive_link.metadata_active);
        assert!(!inactive_link.monitored);
        let inactive = media_files
            .list_missing_scope_candidates()
            .await
            .expect("missing scope candidates should load");
        assert!(
            inactive
                .series_movie_links
                .iter()
                .all(|candidate| candidate.series_movie_link_id != link.id),
            "policy-disabled inactive links must not be acquired"
        );

        inactive_link.monitoring_override = Some(true);
        inactive_link.monitored = true;
        ShowRepository::upsert_series_movie_link(&shows, inactive_link)
            .await
            .expect("explicitly enabled inactive series movie link should update");
        let explicitly_enabled = media_files
            .list_missing_scope_candidates()
            .await
            .expect("missing scope candidates should load");
        assert!(
            explicitly_enabled
                .series_movie_links
                .iter()
                .any(|candidate| candidate.series_movie_link_id == link.id),
            "an explicit operator choice remains eligible after metadata retires the link"
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn a_series_movie_sharing_its_file_with_a_monitored_movie_title_does_not_search() {
        let db = std::env::temp_dir().join(format!(
            "scryer_film_link_missing_scope_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);

        let series = make_test_series_title("title-film-link-series");
        titles.create(series.clone()).await.expect("series inserts");
        let mut movie = make_test_series_title("title-film-link-movie");
        movie.name = "Film Link Movie".to_string();
        movie.facet = MediaFacet::Movie;
        movie.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
        movie.root_folder_id = scryer_domain::root_folder_id_for_path("/data/movies");
        titles.create(movie.clone()).await.expect("movie inserts");

        let now = Utc::now();
        let link = SeriesMovieLink {
            id: "series-movie-film-link".to_string(),
            series_title_id: series.id.clone(),
            movie: MovieEntity {
                id: "movie-entity-film-link".to_string(),
                title: "Film Link Movie".to_string(),
                sort_title: None,
                slug: None,
                year: Some(2026),
                overview: None,
                poster_url: None,
                background_url: None,
                language: None,
                runtime_minutes: Some(90),
                content_status: None,
                studio: None,
                digital_release_date: Some("2026-05-01".to_string()),
                imdb_id: None,
                tvdb_id: None,
                tmdb_id: Some("930001".to_string()),
                mal_id: None,
                anidb_id: None,
                ratings: None,
                credits: None,
                created_at: now,
                updated_at: now,
            },
            placement: Some("ordered".to_string()),
            narrative_order: Some("1.5".to_string()),
            after_season: Some(1),
            before_season: None,
            linked_episode_id: None,
            association_confidence: Some("high".to_string()),
            continuity_status: Some("canon".to_string()),
            movie_form: Some("movie".to_string()),
            confidence: Some("high".to_string()),
            signal_summary: None,
            source: Some("test".to_string()),
            monitoring_override: None,
            metadata_active: true,
            monitored: true,
            legacy_collection_id: None,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        ShowRepository::upsert_series_movie_link(&shows, link.clone())
            .await
            .expect("series movie inserts");

        let searches = |candidates: scryer_application::MissingScopeCandidates| {
            candidates
                .series_movie_links
                .iter()
                .any(|candidate| candidate.series_movie_link_id == link.id)
        };
        assert!(
            searches(media_files.list_missing_scope_candidates().await.unwrap()),
            "an unpaired series movie searches"
        );

        let mut record = scryer_application::FilmFileLink {
            series_movie_link_id: link.id.clone(),
            series_title_id: series.id.clone(),
            movie_title_id: movie.id.clone(),
            state: scryer_application::FilmFileLinkState::Linked,
            reason: None,
            linked_at: Some(now.to_rfc3339()),
        };
        ShowRepository::set_film_file_link(&shows, &record)
            .await
            .expect("record the pair");
        assert!(
            !searches(media_files.list_missing_scope_candidates().await.unwrap()),
            "the movie title searches; the series movie follows it"
        );
        assert!(
            !searches(
                media_files
                    .list_missing_scope_candidates_for_search(Some(&series.id), false, true)
                    .await
                    .unwrap()
            ),
            "an explicit series search leaves the film to the movie title"
        );
        assert!(
            searches(
                media_files
                    .list_missing_scope_candidates_for_search(None, true, false)
                    .await
                    .unwrap()
            ),
            "with the Movie facet off the series movie searches for itself"
        );

        titles.update_monitored(&movie.id, false).await.unwrap();
        assert!(
            searches(media_files.list_missing_scope_candidates().await.unwrap()),
            "with the movie title unmonitored the series movie searches"
        );
        titles.update_monitored(&movie.id, true).await.unwrap();

        record.state = scryer_application::FilmFileLinkState::Broken;
        record.reason = Some("FILM_LINK_CROSS_VOLUME".to_string());
        ShowRepository::set_film_file_link(&shows, &record)
            .await
            .expect("record the broken pair");
        assert!(
            searches(media_files.list_missing_scope_candidates().await.unwrap()),
            "a broken pair no longer follows, so the series movie searches"
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn title_quality_summaries_use_lowest_live_quality_and_ignore_recycled_files() {
        let db = std::env::temp_dir().join(format!(
            "scryer_title_quality_summary_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-quality-summary");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01E01.mkv".to_string(),
                size_bytes: 1_000,
                quality_label: Some("2160p".to_string()),
                ..Default::default()
            })
            .await
            .expect("high quality file should insert");

        media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01E02.mkv".to_string(),
                size_bytes: 1_000,
                quality_label: Some("720p".to_string()),
                ..Default::default()
            })
            .await
            .expect("lower quality file should insert");

        media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path:
                    "/library/Show/.scryer-recycle/20260404_000000_deadbeef/Show - S01E03.mkv"
                        .to_string(),
                size_bytes: 1_000,
                quality_label: Some("360p".to_string()),
                ..Default::default()
            })
            .await
            .expect("recycled file should insert");

        let quality_summaries = media_files
            .list_title_quality_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("quality summaries should succeed");
        assert_eq!(quality_summaries.len(), 1);
        assert_eq!(quality_summaries[0].title_id, title.id);
        assert_eq!(quality_summaries[0].quality_tier, "720P");

        let _ = std::fs::remove_file(db);
    }

    /// Each quality profile's primary is summarised on its own: a better file
    /// of an added profile never stands in for main's.
    #[tokio::test]
    async fn cutoff_unmet_quality_summaries_keep_each_quality_profile_apart() {
        let db = std::env::temp_dir().join(format!(
            "scryer_cutoff_unmet_quality_summary_profiles_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);

        let mut title = make_test_series_title("title-cutoff-summary-profiles");
        title.facet = MediaFacet::Movie;
        title.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
        title.root_folder_id = scryer_domain::root_folder_id_for_path("/data/movies");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let added = ProfileSlot::parse_added("q00000000000000c1").expect("generated form");
        for (name, quality, profile_slot) in [
            ("main", "480p", ProfileSlot::main()),
            ("added", "1080p", added.clone()),
        ] {
            media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: format!("/data/movies/Harbor Lights ({name}).mkv"),
                    size_bytes: 1_000,
                    quality_label: Some(quality.to_string()),
                    profile_slot,
                    ..Default::default()
                })
                .await
                .expect("media file should insert");
        }

        let mut summaries = media_files
            .list_cutoff_unmet_quality_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("cutoff summaries should succeed");
        summaries.sort_by(|left, right| left.profile_slot.cmp(&right.profile_slot));

        assert_eq!(
            summaries
                .iter()
                .map(|summary| (summary.profile_slot.clone(), summary.quality_tier.as_str()))
                .collect::<Vec<_>>(),
            vec![(ProfileSlot::main(), "480P"), (added, "1080P")]
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn cutoff_unmet_quality_summaries_expand_season_pack_links() {
        let db = std::env::temp_dir().join(format!(
            "scryer_cutoff_unmet_quality_summary_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let shows = show_store(&services);

        let title = make_test_series_title("title-cutoff-summary");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        let collection = Collection {
            id: "collection-cutoff-summary".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("3".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");

        let monitored_episode_one = Episode {
            layout: None,
            id: "episode-cutoff-summary-1".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Episode 1".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let monitored_episode_two = Episode {
            layout: None,
            id: "episode-cutoff-summary-2".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("2".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E02".to_string()),
            title: Some("Episode 2".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let unmonitored_episode_three = Episode {
            layout: None,
            id: "episode-cutoff-summary-3".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("3".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E03".to_string()),
            title: Some("Episode 3".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: false,
            created_at: Utc::now(),
        };
        for episode in [
            &monitored_episode_one,
            &monitored_episode_two,
            &unmonitored_episode_three,
        ] {
            ShowRepository::create_episode(&shows, episode.clone())
                .await
                .expect("episode should insert");
        }

        let pack_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01 pack.mkv".to_string(),
                size_bytes: 1_000,
                quality_label: Some("720p".to_string()),
                ..Default::default()
            })
            .await
            .expect("season pack should insert");

        for episode_id in [
            &monitored_episode_one.id,
            &monitored_episode_two.id,
            &unmonitored_episode_three.id,
        ] {
            media_files
                .link_file_to_episode(&pack_file_id, episode_id)
                .await
                .expect("season pack should link");
        }
        // An imported pack is primary for each episode it fills.
        sqlx::query("UPDATE file_episode_map SET role = 'primary' WHERE file_id = ?")
            .bind(&pack_file_id)
            .execute(services.pool())
            .await
            .expect("seed episode roles");
        media_files
            .update_media_file_analysis(
                &pack_file_id,
                MediaFileAnalysis {
                    details: Default::default(),
                    video_codec: None,
                    video_width: Some(1920),
                    video_height: Some(800),
                    video_bitrate_kbps: None,
                    video_bit_depth: None,
                    video_hdr_format: None,
                    dovi_profile: None,
                    dovi_bl_compat_id: None,
                    video_frame_rate: None,
                    video_profile: None,
                    audio_codec: None,
                    audio_profile: None,
                    audio_channels: None,
                    audio_bitrate_kbps: None,
                    audio_languages: vec![],
                    audio_streams: vec![],
                    subtitle_languages: vec![],
                    subtitle_codecs: vec![],
                    subtitle_streams: vec![],
                    has_multiaudio: false,
                    duration_seconds: None,
                    num_chapters: None,
                    container_format: None,
                },
            )
            .await
            .expect("season pack analysis should update");

        let summaries = media_files
            .list_cutoff_unmet_quality_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("cutoff summaries should succeed");

        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[0].title_id, title.id);
        assert_eq!(summaries[0].quality_tier, "1080P");
        assert_eq!(summaries[0].season_number.as_deref(), Some("1"));
        assert_eq!(summaries[0].episode_number.as_deref(), Some("1"));
        assert_eq!(summaries[1].quality_tier, "1080P");
        assert_eq!(summaries[1].season_number.as_deref(), Some("1"));
        assert_eq!(summaries[1].episode_number.as_deref(), Some("2"));

        // An episode of a type this version does not know is no upgrade
        // candidate and, once it has no file, no missing one either.
        sqlx::query("UPDATE episodes SET episode_type = 'chapter' WHERE id = ?")
            .bind(&monitored_episode_two.id)
            .execute(services.pool())
            .await
            .expect("store an unknown type");
        let summaries = media_files
            .list_cutoff_unmet_quality_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("cutoff summaries should succeed");
        assert_eq!(
            summaries
                .iter()
                .map(|summary| summary.episode_id.as_deref())
                .collect::<Vec<_>>(),
            vec![Some(monitored_episode_one.id.as_str())]
        );
        sqlx::query("DELETE FROM file_episode_map")
            .execute(services.pool())
            .await
            .expect("unlink the pack");
        assert_eq!(
            media_files
                .list_missing_scope_candidates()
                .await
                .expect("missing candidates should load")
                .episodes
                .iter()
                .map(|candidate| candidate.episode_id.as_str())
                .collect::<Vec<_>>(),
            vec![monitored_episode_one.id.as_str()]
        );

        let _ = std::fs::remove_file(db);
    }

    /// A file primary for one episode and additional for another is primary
    /// on its own record. Its quality never stands for the episode it is only
    /// additional for: that episode's cutoff is judged by its own primary.
    #[tokio::test]
    async fn cutoff_unmet_quality_summaries_judge_an_episode_by_its_own_primary() {
        let db = std::env::temp_dir().join(format!(
            "scryer_cutoff_unmet_own_primary_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let shows = show_store(&services);

        let title = make_test_series_title("title-cutoff-own-primary");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let episode = |number: &str| Episode {
            layout: None,
            id: format!("episode-cutoff-own-primary-{number}"),
            title_id: title.id.clone(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(number.to_string()),
            season_number: Some("1".to_string()),
            episode_label: None,
            title: None,
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let (first, second) = (episode("1"), episode("2"));
        for episode in [&first, &second] {
            ShowRepository::create_episode(&shows, episode.clone())
                .await
                .expect("episode should insert");
        }

        let insert = |path: &str, quality: &str| InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: path.to_string(),
            size_bytes: 1_000,
            role: MediaFileRole::Primary,
            quality_label: Some(quality.to_string()),
            resolution: Some(quality.to_string()),
            ..Default::default()
        };
        let own_primary = media_files
            .insert_media_file(&insert("/synthetic/Show - S01E01.mkv", "720p"))
            .await
            .expect("first episode's primary should insert");
        media_files
            .link_file_to_episode(&own_primary, &first.id)
            .await
            .expect("first episode's primary should link");
        let double = media_files
            .insert_media_file(&insert("/synthetic/Show - S01E01-E02.mkv", "2160p"))
            .await
            .expect("double episode file should insert");
        for episode in [&first, &second] {
            media_files
                .link_file_to_episode(&double, &episode.id)
                .await
                .expect("double episode file should link");
        }
        sqlx::query(
            "UPDATE file_episode_map SET role = CASE WHEN episode_id = ? THEN 'primary' ELSE 'additional' END WHERE file_id = ?",
        )
        .bind(&second.id)
        .bind(&double)
        .execute(services.pool())
        .await
        .expect("seed episode roles");
        sqlx::query("UPDATE file_episode_map SET role = 'primary' WHERE file_id = ?")
            .bind(&own_primary)
            .execute(services.pool())
            .await
            .expect("seed episode role");

        let mut summaries = media_files
            .list_cutoff_unmet_quality_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("cutoff summaries should succeed")
            .into_iter()
            .map(|summary| (summary.episode_id, summary.quality_tier))
            .collect::<Vec<_>>();
        summaries.sort();
        assert_eq!(
            summaries,
            vec![
                (Some(first.id.clone()), "720P".to_string()),
                (Some(second.id.clone()), "2160P".to_string()),
            ]
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn episode_media_availability_prefers_primary_then_largest_additional_file() {
        let db = std::env::temp_dir().join(format!(
            "scryer_episode_media_availability_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-episode-media-availability");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");
        let collection = Collection {
            id: "collection-episode-media-availability".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("7".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");
        let episode = |id: &str, number: &str, monitored: bool| Episode {
            layout: None,
            id: id.to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(number.to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some(format!("S01E{number}")),
            title: Some(format!("Episode {number}")),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored,
            created_at: Utc::now(),
        };
        let available = episode("episode-availability-available", "01", true);
        let missing = episode("episode-availability-missing", "02", true);
        let unmonitored = episode("episode-availability-unmonitored", "03", false);
        let pending = episode("episode-availability-pending", "04", true);
        let failed = episode("episode-availability-failed", "05", true);
        let unmonitored_owned = episode("episode-availability-unmonitored-owned", "06", false);
        let additional_only = episode("episode-availability-additional-only", "07", true);
        let legacy_multiple_primary =
            episode("episode-availability-legacy-multiple-primary", "08", true);
        let two_quality_profiles = episode("episode-availability-two-quality-profiles", "09", true);
        for episode in [
            &available,
            &missing,
            &unmonitored,
            &pending,
            &failed,
            &unmonitored_owned,
            &additional_only,
            &legacy_multiple_primary,
            &two_quality_profiles,
        ] {
            ShowRepository::create_episode(&shows, episode.clone())
                .await
                .expect("episode should insert");
        }

        let analysis = |width| MediaFileAnalysis {
            details: Default::default(),
            video_codec: None,
            video_width: Some(width),
            video_height: None,
            video_bitrate_kbps: None,
            video_bit_depth: None,
            video_hdr_format: None,
            dovi_profile: None,
            dovi_bl_compat_id: None,
            video_frame_rate: None,
            video_profile: None,
            audio_codec: None,
            audio_profile: None,
            audio_channels: None,
            audio_bitrate_kbps: None,
            audio_languages: vec![],
            audio_streams: vec![],
            subtitle_languages: vec![],
            subtitle_codecs: vec![],
            subtitle_streams: vec![],
            has_multiaudio: false,
            duration_seconds: None,
            num_chapters: None,
            container_format: None,
        };
        let insert_file = |path: &str, role| InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: format!("/library/Show/{path}.mkv"),
            size_bytes: 1_000,
            role,
            ..Default::default()
        };

        let available_file = media_files
            .insert_media_file(&insert_file("S01E01", MediaFileRole::Primary))
            .await
            .expect("available primary should insert");
        media_files
            .link_file_to_episode(&available_file, &available.id)
            .await
            .expect("available primary should link");
        media_files
            .update_media_file_analysis(&available_file, analysis(1920))
            .await
            .expect("available primary should scan");

        let mut larger_additional_for_primary_input =
            insert_file("S01E01-extra", MediaFileRole::Additional);
        larger_additional_for_primary_input.size_bytes = 2_000;
        let larger_additional_for_primary = media_files
            .insert_media_file(&larger_additional_for_primary_input)
            .await
            .expect("larger additional file should insert");
        media_files
            .link_file_to_episode(&larger_additional_for_primary, &available.id)
            .await
            .expect("larger additional file should link");
        media_files
            .update_media_file_analysis(&larger_additional_for_primary, analysis(3840))
            .await
            .expect("larger additional file should scan");
        media_files
            .set_media_file_roles_for_episode(
                &title.id,
                &available.id,
                &available_file,
                std::slice::from_ref(&larger_additional_for_primary),
            )
            .await
            .expect("available episode association should promote");

        let pending_file = media_files
            .insert_media_file(&insert_file("S01E04", MediaFileRole::Primary))
            .await
            .expect("pending primary should insert");
        media_files
            .link_file_to_episode(&pending_file, &pending.id)
            .await
            .expect("pending primary should link");
        media_files
            .set_media_file_roles_for_episode(&title.id, &pending.id, &pending_file, &[])
            .await
            .expect("pending episode association should promote");

        let failed_file = media_files
            .insert_media_file(&insert_file("S01E05", MediaFileRole::Primary))
            .await
            .expect("failed primary should insert");
        media_files
            .link_file_to_episode(&failed_file, &failed.id)
            .await
            .expect("failed primary should link");
        media_files
            .set_media_file_roles_for_episode(&title.id, &failed.id, &failed_file, &[])
            .await
            .expect("failed episode association should promote");
        media_files
            .mark_scan_failed(&failed_file, "test failure")
            .await
            .expect("failed primary should be marked");

        let unmonitored_owned_file = media_files
            .insert_media_file(&insert_file("S01E06", MediaFileRole::Primary))
            .await
            .expect("unmonitored primary should insert");
        media_files
            .link_file_to_episode(&unmonitored_owned_file, &unmonitored_owned.id)
            .await
            .expect("unmonitored primary should link");
        media_files
            .set_media_file_roles_for_episode(
                &title.id,
                &unmonitored_owned.id,
                &unmonitored_owned_file,
                &[],
            )
            .await
            .expect("unmonitored episode association should promote");
        media_files
            .update_media_file_analysis(&unmonitored_owned_file, analysis(1280))
            .await
            .expect("unmonitored primary should scan");

        let additional_file = media_files
            .insert_media_file(&insert_file("S01E07-extra", MediaFileRole::Additional))
            .await
            .expect("additional file should insert");
        media_files
            .link_file_to_episode(&additional_file, &additional_only.id)
            .await
            .expect("additional file should link");
        media_files
            .update_media_file_analysis(&additional_file, analysis(3840))
            .await
            .expect("additional file should scan");

        let mut smaller_additional_input =
            insert_file("S01E07-extra-small", MediaFileRole::Additional);
        smaller_additional_input.size_bytes = 500;
        let smaller_additional_file = media_files
            .insert_media_file(&smaller_additional_input)
            .await
            .expect("smaller additional file should insert");
        media_files
            .link_file_to_episode(&smaller_additional_file, &additional_only.id)
            .await
            .expect("smaller additional file should link");
        media_files
            .update_media_file_analysis(&smaller_additional_file, analysis(1280))
            .await
            .expect("smaller additional file should scan");

        let older_legacy_primary = media_files
            .insert_media_file(&insert_file("S01E08-legacy-old", MediaFileRole::Primary))
            .await
            .expect("older legacy primary should insert");
        media_files
            .link_file_to_episode(&older_legacy_primary, &legacy_multiple_primary.id)
            .await
            .expect("older legacy primary should link");
        media_files
            .update_media_file_analysis(&older_legacy_primary, analysis(1280))
            .await
            .expect("older legacy primary should scan");

        let newer_legacy_primary = media_files
            .insert_media_file(&insert_file("S01E08-legacy-new", MediaFileRole::Primary))
            .await
            .expect("newer legacy primary should insert");
        media_files
            .link_file_to_episode(&newer_legacy_primary, &legacy_multiple_primary.id)
            .await
            .expect("newer legacy primary should link");
        media_files
            .update_media_file_analysis(&newer_legacy_primary, analysis(1920))
            .await
            .expect("newer legacy primary should scan");
        media_files
            .set_media_file_roles_for_episode(
                &title.id,
                &legacy_multiple_primary.id,
                &newer_legacy_primary,
                std::slice::from_ref(&older_legacy_primary),
            )
            .await
            .expect("newer episode association should promote");

        // The episode holds a primary for the main quality profile and a
        // newer, larger primary for an added one; the row describes main.
        let main_profile_primary = media_files
            .insert_media_file(&insert_file("S01E09-main", MediaFileRole::Primary))
            .await
            .expect("main quality profile primary should insert");
        media_files
            .link_file_to_episode(&main_profile_primary, &two_quality_profiles.id)
            .await
            .expect("main quality profile primary should link");
        media_files
            .update_media_file_analysis(&main_profile_primary, analysis(1280))
            .await
            .expect("main quality profile primary should scan");
        media_files
            .set_media_file_roles_for_episode(
                &title.id,
                &two_quality_profiles.id,
                &main_profile_primary,
                &[],
            )
            .await
            .expect("main quality profile association should promote");

        let mut added_profile_input = insert_file("S01E09-added", MediaFileRole::Primary);
        added_profile_input.size_bytes = 9_000;
        added_profile_input.profile_slot =
            scryer_domain::ProfileSlot::from_stored("q00000000000000c1".to_string());
        let added_profile_primary = media_files
            .insert_media_file(&added_profile_input)
            .await
            .expect("added quality profile primary should insert");
        media_files
            .link_file_to_episode(&added_profile_primary, &two_quality_profiles.id)
            .await
            .expect("added quality profile primary should link");
        media_files
            .update_media_file_analysis(&added_profile_primary, analysis(3840))
            .await
            .expect("added quality profile primary should scan");
        media_files
            .set_media_file_roles_for_episode(
                &title.id,
                &two_quality_profiles.id,
                &added_profile_primary,
                &[],
            )
            .await
            .expect("added quality profile association should promote");

        let summaries = media_files
            .list_episode_media_availability(std::slice::from_ref(&title.id))
            .await
            .expect("availability summaries should load");
        let summary = |episode_id: &str| {
            summaries
                .iter()
                .find(|summary| summary.episode_id == episode_id)
                .expect("episode availability summary")
        };

        assert_eq!(
            summary(&available.id).state,
            EpisodeMediaAvailabilityState::Available
        );
        assert_eq!(
            summary(&available.id).primary_quality_label.as_deref(),
            Some("1080p")
        );
        assert_eq!(
            summary(&missing.id).state,
            EpisodeMediaAvailabilityState::Missing
        );
        assert_eq!(
            summary(&unmonitored.id).state,
            EpisodeMediaAvailabilityState::Unmonitored
        );
        assert_eq!(
            summary(&pending.id).state,
            EpisodeMediaAvailabilityState::PendingScan
        );
        assert_eq!(
            summary(&failed.id).state,
            EpisodeMediaAvailabilityState::ScanFailed
        );
        assert_eq!(
            summary(&unmonitored_owned.id).state,
            EpisodeMediaAvailabilityState::Available,
            "an unmonitored episode with a primary file remains available"
        );
        assert_eq!(
            summary(&unmonitored_owned.id)
                .primary_quality_label
                .as_deref(),
            Some("720p")
        );
        assert_eq!(
            summary(&additional_only.id).state,
            EpisodeMediaAvailabilityState::Available,
            "the largest additional file supplies availability when primary is absent"
        );
        assert_eq!(
            summary(&additional_only.id)
                .primary_quality_label
                .as_deref(),
            Some("4K"),
            "the largest additional file supplies the collapsed-row quality"
        );
        assert_eq!(
            summary(&legacy_multiple_primary.id)
                .primary_quality_label
                .as_deref(),
            Some("1080p"),
            "the episode-scoped primary supplies the collapsed-row quality"
        );
        assert_eq!(
            summary(&two_quality_profiles.id)
                .primary_quality_label
                .as_deref(),
            Some("720p"),
            "the main quality profile's primary supplies the collapsed-row quality"
        );

        // Asking for chosen episodes reads only those, with the answers the
        // title-scoped read gives them. An unknown id contributes nothing.
        let requested = [
            available.id.clone(),
            missing.id.clone(),
            additional_only.id.clone(),
            legacy_multiple_primary.id.clone(),
            "episode-availability-unknown".to_string(),
        ];
        let mut scoped = media_files
            .list_episode_media_availability_for_episodes(&requested)
            .await
            .expect("episode-scoped availability should load");
        scoped.sort_by(|left, right| left.episode_id.cmp(&right.episode_id));
        let mut expected = summaries
            .iter()
            .filter(|summary| requested.contains(&summary.episode_id))
            .cloned()
            .collect::<Vec<_>>();
        expected.sort_by(|left, right| left.episode_id.cmp(&right.episode_id));
        assert_eq!(scoped.len(), 4);
        assert_eq!(scoped, expected);
        // A list longer than the binds allow is split and gives the same rows.
        let mut split = {
            let _limit = crate::media::id_list_statements::lower_max_binds_for_tests(2);
            media_files
                .list_episode_media_availability_for_episodes(&requested)
                .await
                .expect("split episode-scoped availability should load")
        };
        split.sort_by(|left, right| left.episode_id.cmp(&right.episode_id));
        assert_eq!(split, expected);
        assert!(
            media_files
                .list_episode_media_availability_for_episodes(&[])
                .await
                .expect("an empty request should load")
                .is_empty()
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn episode_scoped_media_file_query_dedupes_file_ids_and_returns_full_episode_set() {
        let db = std::env::temp_dir().join(format!(
            "scryer_episode_scoped_media_files_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let shows = show_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-episode-scope");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        let collection = Collection {
            id: "collection-episode-scope".to_string(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: None,
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("3".to_string()),
            monitored: true,
            created_at: Utc::now(),
        };
        ShowRepository::create_collection(&shows, collection.clone())
            .await
            .expect("collection should insert");

        let episode_one = Episode {
            layout: None,
            id: "episode-episode-scope-1".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E01".to_string()),
            title: Some("Episode 1".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let episode_two = Episode {
            layout: None,
            id: "episode-episode-scope-2".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("2".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E02".to_string()),
            title: Some("Episode 2".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let episode_three = Episode {
            layout: None,
            id: "episode-episode-scope-3".to_string(),
            title_id: title.id.clone(),
            collection_id: Some(collection.id.clone()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("3".to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some("S01E03".to_string()),
            title: Some("Episode 3".to_string()),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        for episode in [&episode_one, &episode_two, &episode_three] {
            ShowRepository::create_episode(&shows, episode.clone())
                .await
                .expect("episode should insert");
        }

        let pack_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01E01-E02.mkv".to_string(),
                size_bytes: 2_000,
                ..Default::default()
            })
            .await
            .expect("pack file should insert");
        media_files
            .link_file_to_episode(&pack_file_id, &episode_one.id)
            .await
            .expect("pack should link episode one");
        media_files
            .link_file_to_episode(&pack_file_id, &episode_two.id)
            .await
            .expect("pack should link episode two");
        let linked_pack = media_files
            .list_live_media_files_for_episode_ids(
                &title.id,
                &[episode_one.id.clone(), episode_two.id.clone()],
            )
            .await
            .expect("neutral episode links should load")
            .into_iter()
            .next()
            .expect("linked pack should be returned");
        assert!(linked_pack.title_role.is_primary());
        assert!(linked_pack.primary_episode_ids.is_empty());

        for episode_id in [&episode_one.id, &episode_two.id] {
            media_files
                .set_media_file_roles_for_episode(&title.id, episode_id, &pack_file_id, &[])
                .await
                .expect("pack should promote for linked episode");
        }

        let single_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01E03.mkv".to_string(),
                size_bytes: 1_000,
                ..Default::default()
            })
            .await
            .expect("single file should insert");
        media_files
            .link_file_to_episode(&single_file_id, &episode_three.id)
            .await
            .expect("single should link episode three");

        let recycled_file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path:
                    "/library/Show/.scryer-recycle/20260404_000000_deadbeef/Show - S01E01.mkv"
                        .to_string(),
                size_bytes: 999,
                ..Default::default()
            })
            .await
            .expect("recycled file should insert");
        media_files
            .link_file_to_episode(&recycled_file_id, &episode_one.id)
            .await
            .expect("recycled should link episode one");

        let scoped = media_files
            .list_live_media_files_for_episode_ids(
                &title.id,
                &[episode_one.id.clone(), episode_two.id.clone()],
            )
            .await
            .expect("episode scoped query should succeed");

        let duplicated = media_files
            .list_live_media_files_for_episode_ids(
                &title.id,
                &[
                    episode_one.id.clone(),
                    episode_two.id.clone(),
                    episode_one.id.clone(),
                ],
            )
            .await
            .unwrap();
        assert_eq!(duplicated.len(), scoped.len());
        assert_eq!(duplicated[0].media_file.id, scoped[0].media_file.id);
        assert_eq!(duplicated[0].episode_ids, scoped[0].episode_ids);
        assert!(
            media_files
                .list_live_media_files_for_episode_ids(&title.id, &[])
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            media_files
                .list_live_media_files_for_episode_ids(
                    "different-title",
                    std::slice::from_ref(&episode_one.id)
                )
                .await
                .unwrap()
                .is_empty()
        );

        assert_eq!(scoped.len(), 1);
        assert_eq!(scoped[0].media_file.id, pack_file_id);
        assert_eq!(
            scoped[0].episode_ids,
            vec![episode_one.id.clone(), episode_two.id.clone()]
        );
        assert_eq!(
            scoped[0].primary_episode_ids,
            vec![episode_one.id.clone(), episode_two.id.clone()]
        );

        let episode_two_replacement_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01E02 alternate.mkv".to_string(),
                size_bytes: 2_500,
                ..Default::default()
            })
            .await
            .expect("episode two replacement should insert");
        media_files
            .link_file_to_episode(&episode_two_replacement_id, &episode_two.id)
            .await
            .expect("replacement should link episode two");
        media_files
            .set_media_file_roles_for_episode(
                &title.id,
                &episode_two.id,
                &episode_two_replacement_id,
                std::slice::from_ref(&pack_file_id),
            )
            .await
            .expect("episode two replacement should promote");

        let scoped = media_files
            .list_live_media_files_for_episode_ids(
                &title.id,
                &[episode_one.id.clone(), episode_two.id.clone()],
            )
            .await
            .expect("promoted episode scoped query should succeed");
        let requested_additional = media_files
            .list_live_media_files_for_episode_ids(&title.id, std::slice::from_ref(&episode_two.id))
            .await
            .unwrap();
        let requested_pack = requested_additional
            .iter()
            .find(|file| file.media_file.id == pack_file_id)
            .unwrap();
        assert!(!requested_pack.media_file.role.is_primary());
        assert_eq!(
            requested_pack.episode_ids,
            vec![episode_one.id.clone(), episode_two.id.clone()]
        );
        assert_eq!(
            requested_pack.primary_episode_ids,
            vec![episode_one.id.clone()]
        );
        let pack = scoped
            .iter()
            .find(|file| file.media_file.id == pack_file_id)
            .expect("shared pack should remain linked");
        assert_eq!(pack.primary_episode_ids, vec![episode_one.id.clone()]);
        let replacement = scoped
            .iter()
            .find(|file| file.media_file.id == episode_two_replacement_id)
            .expect("replacement should be returned");
        assert_eq!(
            replacement.primary_episode_ids,
            vec![episode_two.id.clone()]
        );

        let episode_two_files = media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("title media files should load")
            .into_iter()
            .filter(|file| file.episode_id.as_deref() == Some(episode_two.id.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            episode_two_files
                .iter()
                .filter(|file| file.role.is_primary())
                .count(),
            1
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn media_file_roundtrip_persists_audio_profile_and_parsed_channel_backup() {
        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_audio_profile_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);

        let title = make_test_series_title("title-audio-profile");
        titles
            .create(title.clone())
            .await
            .expect("title should insert");

        let file_id = media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/library/Show/Season 01/Show - S01E01.mkv".to_string(),
                size_bytes: 1_000,
                quality_label: Some("720p".to_string()),
                resolution: Some("720p".to_string()),
                source_type: Some("WEB-DL".to_string()),
                audio_channels_parsed: Some("7.1".to_string()),
                ..Default::default()
            })
            .await
            .expect("media file should insert");

        media_files
            .update_media_file_analysis(
                &file_id,
                MediaFileAnalysis {
                    details: Default::default(),
                    video_codec: Some(
                        scryer_application::VideoCodec::parse("hevc").expect("parse codec"),
                    ),
                    video_width: Some(1920),
                    video_height: Some(800),
                    video_bitrate_kbps: None,
                    video_bit_depth: Some(10),
                    video_hdr_format: Some("HDR10".to_string()),
                    dovi_profile: None,
                    dovi_bl_compat_id: None,
                    video_frame_rate: Some("23.976".to_string()),
                    video_profile: Some("Main 10".to_string()),
                    audio_codec: Some("dts".to_string()),
                    audio_profile: Some("DTS-HD MA + DTS:X IMAX".to_string()),
                    audio_channels: Some(8),
                    audio_bitrate_kbps: Some(4_000),
                    audio_languages: vec!["eng".to_string()],
                    audio_streams: vec![AudioStreamDetail {
                        codec: Some("dts".to_string()),
                        profile: Some("DTS-HD MA + DTS:X IMAX".to_string()),
                        channels: Some(8),
                        language: Some("eng".to_string()),
                        name: None,
                        bitrate_kbps: Some(4_000),
                    }],
                    subtitle_languages: vec![],
                    subtitle_codecs: vec![],
                    subtitle_streams: vec![],
                    has_multiaudio: false,
                    duration_seconds: Some(1800),
                    num_chapters: Some(4),
                    container_format: Some("matroska".to_string()),
                },
            )
            .await
            .expect("analysis should update");

        let files = media_files
            .list_media_files_for_title(&title.id)
            .await
            .expect("list media files should succeed");

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].quality_label.as_deref(), Some("720p"));
        // Successful analysis replaces the parsed resolution with the measured tier.
        assert_eq!(files[0].resolution.as_deref(), Some("1080p"));
        assert_eq!(files[0].source_type.as_deref(), Some("WEB-DL"));
        assert_eq!(
            files[0].audio_profile.as_deref(),
            Some("DTS-HD MA + DTS:X IMAX")
        );
        assert_eq!(files[0].audio_channels_parsed.as_deref(), Some("7.1"));
        assert_eq!(
            files[0].audio_streams[0].profile.as_deref(),
            Some("DTS-HD MA + DTS:X IMAX")
        );
        let quality_summaries = media_files
            .list_title_quality_summaries(std::slice::from_ref(&title.id))
            .await
            .expect("quality summaries should succeed");
        assert_eq!(quality_summaries.len(), 1);
        assert_eq!(quality_summaries[0].quality_tier, "1080P");

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn title_quality_summaries_classify_cropped_dimensions_like_import() {
        let db = std::env::temp_dir().join(format!(
            "scryer_title_quality_cropped_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        let titles = title_store(&services);
        let media_files = media_file_store(&services);

        let analysis = |width: i32, height: i32| MediaFileAnalysis {
            details: Default::default(),
            video_codec: None,
            video_width: Some(width),
            video_height: Some(height),
            video_bitrate_kbps: None,
            video_bit_depth: None,
            video_hdr_format: None,
            dovi_profile: None,
            dovi_bl_compat_id: None,
            video_frame_rate: None,
            video_profile: None,
            audio_codec: None,
            audio_profile: None,
            audio_channels: None,
            audio_bitrate_kbps: None,
            audio_languages: vec![],
            audio_streams: vec![],
            subtitle_languages: vec![],
            subtitle_codecs: vec![],
            subtitle_streams: vec![],
            has_multiaudio: false,
            duration_seconds: None,
            num_chapters: None,
            container_format: None,
        };

        let cases = [
            ("cropped-1080", 1916, 800, "1080P"),
            ("cropped-720", 1276, 536, "720P"),
            ("cropped-1440", 2556, 1068, "1440P"),
            ("pal-576", 720, 576, "576P"),
            ("small-480", 640, 360, "480P"),
        ];
        let mut title_ids = Vec::new();
        for (key, width, height, _) in cases {
            let title = make_test_series_title(&format!("title-quality-{key}"));
            titles
                .create(title.clone())
                .await
                .expect("title should insert");
            let file_id = media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: format!("/library/Synthetic {key}/Season 01/Episode 01.mkv"),
                    size_bytes: 1_000,
                    ..Default::default()
                })
                .await
                .expect("media file should insert");
            media_files
                .update_media_file_analysis(&file_id, analysis(width, height))
                .await
                .expect("analysis should update");
            title_ids.push(title.id);
        }

        let quality_summaries = media_files
            .list_title_quality_summaries(&title_ids)
            .await
            .expect("quality summaries should succeed");
        assert_eq!(quality_summaries.len(), cases.len());
        for (title_id, (key, width, height, expected)) in title_ids.iter().zip(cases) {
            let summary = quality_summaries
                .iter()
                .find(|summary| &summary.title_id == title_id)
                .unwrap_or_else(|| panic!("{key} should have a quality summary"));
            assert_eq!(
                summary.quality_tier, expected,
                "{width}x{height} should rank as {expected}"
            );
        }

        let _ = std::fs::remove_file(db);
    }

    /// Several paths written together land as the same writes one at a time
    /// would, and a write naming a missing file keeps none of them. The owner
    /// read answers what reading each file would, past the bind limit too.
    #[tokio::test]
    async fn grouped_path_writes_and_owner_reads_match_the_per_file_calls() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("grouped.db").to_string_lossy())
            .await
            .unwrap();
        let owner = make_test_series_title("grouped-owner");
        let other = make_test_series_title("grouped-other");
        title_store(&services).create(owner.clone()).await.unwrap();
        title_store(&services).create(other.clone()).await.unwrap();
        let files = media_file_store(&services);
        let mut ids = Vec::new();
        for (title, path) in [
            (&owner, "/synthetic/one.mkv"),
            (&owner, "/synthetic/two.mkv"),
            (&other, "/synthetic/three.mkv"),
        ] {
            ids.push(
                files
                    .insert_media_file(&InsertMediaFileInput {
                        title_id: title.id.clone(),
                        file_path: path.into(),
                        ..Default::default()
                    })
                    .await
                    .unwrap(),
            );
        }

        let refused = vec![
            (ids[0].clone(), "/synthetic/moved/one.mkv".to_string()),
            (
                "missing-file".to_string(),
                "/synthetic/moved/none.mkv".to_string(),
            ),
        ];
        // The single-row write refuses a missing id; the grouped write keeps
        // nothing when any statement fails.
        let refused_result = files.update_media_file_paths(&refused).await;
        if refused_result.is_err() {
            assert_eq!(
                files
                    .get_media_file_by_id(&ids[0])
                    .await
                    .unwrap()
                    .unwrap()
                    .file_path,
                "/synthetic/one.mkv"
            );
        }

        let paths = vec![
            (ids[0].clone(), "/synthetic/moved/one.mkv".to_string()),
            (ids[2].clone(), "/synthetic/moved/three.mkv".to_string()),
        ];
        files.update_media_file_paths(&paths).await.unwrap();
        for (id, expected) in [
            (&ids[0], "/synthetic/moved/one.mkv"),
            (&ids[1], "/synthetic/two.mkv"),
            (&ids[2], "/synthetic/moved/three.mkv"),
        ] {
            assert_eq!(
                files
                    .get_media_file_by_id(id)
                    .await
                    .unwrap()
                    .unwrap()
                    .file_path,
                expected
            );
        }

        let mut asked = ids.clone();
        asked.push(ids[0].clone());
        asked.push("missing-file".to_string());
        let mut expected = Vec::new();
        for id in &asked {
            if let Some(file) = files.get_media_file_by_id(id).await.unwrap() {
                expected.push((id.clone(), file.title_id));
            }
        }
        let normalize = |mut rows: Vec<(String, String)>| {
            rows.sort();
            rows.dedup();
            rows
        };
        let single = files.list_media_file_title_ids(&asked).await.unwrap();
        let chunked = {
            let _limit = crate::media::id_list_statements::lower_max_binds_for_tests(2);
            files.list_media_file_title_ids(&asked).await.unwrap()
        };
        assert_eq!(normalize(single.clone()), normalize(expected.clone()));
        assert_eq!(normalize(chunked), normalize(expected));
    }

    fn stream_analysis(language: &str) -> MediaFileAnalysis {
        MediaFileAnalysis {
            details: Default::default(),
            video_codec: None,
            video_width: Some(1920),
            video_height: Some(1080),
            video_bitrate_kbps: None,
            video_bit_depth: None,
            video_hdr_format: None,
            dovi_profile: None,
            dovi_bl_compat_id: None,
            video_frame_rate: None,
            video_profile: None,
            audio_codec: Some("aac".to_string()),
            audio_profile: None,
            audio_channels: Some(2),
            audio_bitrate_kbps: None,
            audio_languages: vec![language.to_string()],
            audio_streams: vec![AudioStreamDetail {
                codec: Some("aac".to_string()),
                profile: None,
                channels: Some(2),
                language: Some(language.to_string()),
                name: None,
                bitrate_kbps: None,
            }],
            subtitle_languages: vec![],
            subtitle_codecs: vec![],
            subtitle_streams: vec![],
            has_multiaudio: false,
            duration_seconds: Some(60),
            num_chapters: None,
            container_format: Some("matroska".to_string()),
        }
    }

    async fn stored_analysis(services: &SqliteServices, file_id: &str) -> Option<Vec<u8>> {
        sqlx::query_scalar::<_, Vec<u8>>(
            "SELECT analysis FROM media_file_analyses WHERE media_file_id = ?",
        )
        .bind(file_id)
        .fetch_optional(services.pool())
        .await
        .unwrap()
    }

    async fn analysis_fixture(name: &str) -> (tempfile::TempDir, SqliteServices, String) {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join(format!("{name}.db")).to_string_lossy())
            .await
            .unwrap();
        let title = make_test_series_title(&format!("{name}-title"));
        title_store(&services).create(title.clone()).await.unwrap();
        let file_id = media_file_store(&services)
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id,
                file_path: format!("/synthetic/{name}/Episode 01.mkv"),
                size_bytes: 1_000,
                ..Default::default()
            })
            .await
            .unwrap();
        (dir, services, file_id)
    }

    #[tokio::test]
    async fn analysis_is_stored_as_a_zstd_frame_and_reads_back() {
        let (_dir, services, file_id) = analysis_fixture("analysis-frame").await;
        let files = media_file_store(&services);
        files
            .update_media_file_analysis(&file_id, stream_analysis("eng"))
            .await
            .unwrap();

        let stored = stored_analysis(&services, &file_id)
            .await
            .expect("blob row");
        assert_eq!(&stored[..4], &[0x28, 0xB5, 0x2F, 0xFD]);
        let file = files.get_media_file_by_id(&file_id).await.unwrap().unwrap();
        assert_eq!(file.audio_languages, vec!["eng".to_string()]);
        assert_eq!(file.audio_streams.len(), 1);
        assert_eq!(file.audio_streams[0].language.as_deref(), Some("eng"));

        // A second analysis replaces the one row in place.
        files
            .update_media_file_analysis(&file_id, stream_analysis("fra"))
            .await
            .unwrap();
        let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_file_analyses")
            .fetch_one(services.pool())
            .await
            .unwrap();
        assert_eq!(rows, 1);
        let file = files.get_media_file_by_id(&file_id).await.unwrap().unwrap();
        assert_eq!(file.audio_languages, vec!["fra".to_string()]);
    }

    #[tokio::test]
    async fn analysis_copied_as_plain_bytes_by_the_migration_reads_back() {
        let (_dir, services, file_id) = analysis_fixture("analysis-legacy").await;
        let legacy = serde_json::json!({
            "audio_languages": ["deu"],
            "audio_streams": [{"codec": "ac3", "channels": 6, "language": "deu"}],
        })
        .to_string();
        sqlx::query("INSERT INTO media_file_analyses (media_file_id, analysis) VALUES (?, ?)")
            .bind(&file_id)
            .bind(legacy.as_bytes())
            .execute(services.pool())
            .await
            .unwrap();

        let file = media_file_store(&services)
            .get_media_file_by_id(&file_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(file.audio_languages, vec!["deu".to_string()]);
        assert_eq!(file.audio_streams[0].codec.as_deref(), Some("ac3"));
        assert_eq!(file.audio_streams[0].channels, Some(6));
    }

    #[tokio::test]
    async fn a_file_without_analysis_has_no_blob_row_and_reads_the_old_default() {
        let (_dir, services, file_id) = analysis_fixture("analysis-absent").await;
        assert!(stored_analysis(&services, &file_id).await.is_none());
        let file = media_file_store(&services)
            .get_media_file_by_id(&file_id)
            .await
            .unwrap()
            .unwrap();
        assert!(file.audio_languages.is_empty());
        assert!(file.audio_streams.is_empty());
        assert!(file.subtitle_streams.is_empty());
    }

    #[tokio::test]
    async fn an_analysis_for_a_missing_file_writes_no_blob_row() {
        let (_dir, services, _file_id) = analysis_fixture("analysis-missing").await;
        let _ = media_file_store(&services)
            .update_media_file_analysis("missing-file", stream_analysis("eng"))
            .await;
        let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_file_analyses")
            .fetch_one(services.pool())
            .await
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[tokio::test]
    async fn path_writes_leave_the_analysis_row_alone_and_delete_takes_it() {
        let (_dir, services, file_id) = analysis_fixture("analysis-owner").await;
        let files = media_file_store(&services);
        let sentinel = b"sentinel-analysis-bytes".to_vec();
        sqlx::query("INSERT INTO media_file_analyses (media_file_id, analysis) VALUES (?, ?)")
            .bind(&file_id)
            .bind(&sentinel)
            .execute(services.pool())
            .await
            .unwrap();

        files
            .update_media_file_path(&file_id, "/synthetic/analysis-owner/Renamed.mkv")
            .await
            .unwrap();
        files
            .update_media_file_paths(&[(
                file_id.clone(),
                "/synthetic/analysis-owner/Moved.mkv".to_string(),
            )])
            .await
            .unwrap();
        assert_eq!(stored_analysis(&services, &file_id).await, Some(sentinel));

        files.delete_media_file(&file_id).await.unwrap();
        assert!(stored_analysis(&services, &file_id).await.is_none());
    }

    /// The row decode as it stood before analysis documents were decoded
    /// once per file and deserialized without an intermediate tree, kept
    /// verbatim as the reference the current decode must match.
    mod reference_decode {
        use super::super::*;

        fn analysis_json_from_row(row: &SqlRow) -> JsonValue {
            let stored = match row.opt_bytes("analysis") {
                Ok(Some(stored)) => stored,
                Ok(None) => return JsonValue::Object(Default::default()),
                Err(_) => return JsonValue::Null,
            };
            match scryer_infrastructure_sql::compressed_blob::decompress_text(
                &stored,
                ANALYSIS_MAX_BYTES,
            ) {
                Ok(json) if json.trim().is_empty() => JsonValue::Object(Default::default()),
                Ok(json) => serde_json::from_str(&json).unwrap_or(JsonValue::Null),
                Err(_) => JsonValue::Null,
            }
        }

        fn array_field<T: DeserializeOwned>(analysis: &JsonValue, field: &str) -> Vec<T> {
            analysis
                .get(field)
                .cloned()
                .and_then(|value| serde_json::from_value(value).ok())
                .unwrap_or_default()
        }

        fn attempt(
            row: &SqlRow,
            analysis: &serde_json::Value,
        ) -> AppResult<Option<scryer_media_types::AnalysisAttempt>> {
            let Some(revision) = row
                .opt_i64("analysis_attempt_revision")?
                .and_then(|value| u32::try_from(value).ok())
            else {
                return Ok(None);
            };
            let Some(attempted_at) = row.opt_text("analysis_attempted_at")? else {
                return Ok(None);
            };
            let status = row.opt_text("analysis_attempt_status")?.unwrap_or_default();
            let succeeded = status == "succeeded";
            let document = if succeeded {
                Some(analysis.clone())
            } else {
                row.opt_text("analysis_attempt_json")?
                    .and_then(|json| serde_json::from_str::<serde_json::Value>(&json).ok())
            };
            let report = document
                .as_ref()
                .and_then(|document| document.get("details")?.get("report"))
                .and_then(|report| serde_json::from_value(report.clone()).ok())
                .unwrap_or_else(|| scryer_media_types::ProbeReport {
                    status: serde_json::from_value(serde_json::Value::String(status))
                        .unwrap_or_default(),
                    ..Default::default()
                });
            Ok(Some(scryer_media_types::AnalysisAttempt {
                revision,
                attempted_at,
                succeeded,
                report,
                disc: document
                    .as_ref()
                    .and_then(|document| document.get("details")?.get("disc"))
                    .and_then(|disc| serde_json::from_value(disc.clone()).ok()),
            }))
        }

        /// The analysis-derived fields of one row, as the old decode built
        /// them, in a comparable form.
        pub(super) fn analysis_view(row: &SqlRow) -> String {
            let analysis = analysis_json_from_row(row);
            let mut audio_streams: Vec<scryer_application::AudioStreamDetail> =
                array_field(&analysis, "audio_streams");
            let mut subtitle_streams: Vec<scryer_application::SubtitleStreamDetail> =
                array_field(&analysis, "subtitle_streams");
            let audio_language_values: Vec<String> = array_field(&analysis, "audio_languages");
            let audio_languages = scryer_application::normalize_detected_audio_languages(
                audio_language_values.iter().map(String::as_str),
            );
            for stream in &mut audio_streams {
                stream.language = stream
                    .language
                    .as_deref()
                    .and_then(scryer_application::normalize_detected_audio_language_code);
            }
            let subtitle_language_values: Vec<String> =
                array_field(&analysis, "subtitle_languages");
            let subtitle_languages = scryer_application::normalize_detected_subtitle_languages(
                subtitle_language_values.iter().map(String::as_str),
            );
            for stream in &mut subtitle_streams {
                stream.language = stream
                    .language
                    .as_deref()
                    .and_then(scryer_application::normalize_detected_subtitle_language_code);
            }
            let details: scryer_media_types::AnalysisDetails = analysis
                .get("details")
                .cloned()
                .and_then(|details| serde_json::from_value(details).ok())
                .unwrap_or_default();
            format!(
                "{:?}",
                (
                    row.text("id").unwrap(),
                    row.opt_text("episode_id").unwrap(),
                    details,
                    attempt(row, &analysis).unwrap(),
                    audio_languages,
                    audio_streams,
                    subtitle_languages,
                    array_field::<String>(&analysis, "subtitle_codecs"),
                    subtitle_streams,
                    analysis_u8_field(&analysis, "dovi_profile"),
                    analysis_u8_field(&analysis, "dovi_bl_compat_id"),
                )
            )
        }
    }

    fn decoded_analysis_view(file: &TitleMediaFile) -> String {
        format!(
            "{:?}",
            (
                &file.id,
                &file.episode_id,
                &file.analysis_details,
                &file.analysis_attempt,
                &file.audio_languages,
                &file.audio_streams,
                &file.subtitle_languages,
                &file.subtitle_codecs,
                &file.subtitle_streams,
                file.dovi_profile,
                file.dovi_bl_compat_id,
            )
        )
    }

    #[tokio::test]
    async fn row_decode_matches_the_reference_decode_over_seeded_analyses() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("decode.db").to_string_lossy())
            .await
            .unwrap();
        let title = make_test_series_title("decode-title");
        title_store(&services).create(title.clone()).await.unwrap();
        let shows = show_store(&services);
        let episode_ids = ["decode-ep-1", "decode-ep-2", "decode-ep-3"];
        for id in episode_ids {
            shows
                .create_episode(Episode {
                    layout: None,
                    id: id.into(),
                    title_id: title.id.clone(),
                    collection_id: None,
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: None,
                    season_number: Some("1".into()),
                    episode_label: None,
                    title: None,
                    air_date: None,
                    duration_seconds: Some(1800),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: false,
                    created_at: Utc::now(),
                })
                .await
                .unwrap();
        }

        let mut full = stream_analysis("en");
        full.dovi_profile = Some(8);
        full.dovi_bl_compat_id = Some(1);
        full.subtitle_languages = vec!["English".into(), "und".into(), "fre".into()];
        full.subtitle_codecs = vec!["subrip".into()];
        full.subtitle_streams = vec![scryer_application::SubtitleStreamDetail {
            codec: Some("subrip".into()),
            language: Some("en".into()),
            name: Some("Synthetic".into()),
            forced: false,
            default: true,
            commentary: false,
            hearing_impaired: false,
        }];
        full.details.revision = 3;
        full.details.duration_seconds = Some(1799.5);
        full.details.report.status = scryer_media_types::ProbeStatus::Complete;
        full.details.report.bytes_read = 4096;
        full.details.disc = Some(scryer_media_types::DiscMetadata::default());
        let full_json = serde_json::to_string(&full).unwrap();
        let mut default_report = stream_analysis("de");
        default_report.details.revision = 2;
        let default_report_json = serde_json::to_string(&default_report).unwrap();

        // (analysis bytes, attempt status, attempt json, linked episodes)
        let compressed = |json: &str| Some(encode_media_analysis(json).unwrap());
        type AnalysisCase<'a> = (
            Option<Vec<u8>>,
            Option<&'a str>,
            Option<&'a str>,
            Vec<&'a str>,
        );
        let cases: Vec<AnalysisCase<'_>> = vec![
            (
                compressed(&full_json),
                Some("succeeded"),
                None,
                episode_ids.to_vec(),
            ),
            (compressed(&full_json), None, None, vec![]),
            (
                compressed(&default_report_json),
                Some("succeeded"),
                None,
                vec![],
            ),
            (
                compressed(r#"{"details":{"revision":1},"audio_languages":["ja"]}"#),
                Some("succeeded"),
                None,
                vec!["decode-ep-1"],
            ),
            (
                compressed(r#"{"details":{"revision":1,"report":{"status":"malformed"}}}"#),
                Some("succeeded"),
                None,
                vec![],
            ),
            (
                compressed(
                    r#"{"audio_streams":"not a list","audio_languages":["fr"],"dovi_profile":5}"#,
                ),
                Some("succeeded"),
                None,
                vec![],
            ),
            (
                compressed(r#"{"details":null,"dovi_profile":300,"dovi_bl_compat_id":2}"#),
                Some("failed"),
                Some(r#"{"details":{"report":{"status":"encrypted"},"disc":{}}}"#),
                vec![],
            ),
            (
                compressed(r#"{"details":{"revision":"bad","report":{"status":"complete"}}}"#),
                Some("succeeded"),
                None,
                vec![],
            ),
            (
                compressed(r#"{"subtitle_streams":[{"codec":"ass"}],"subtitle_codecs":["ass"]}"#),
                None,
                None,
                vec![],
            ),
            (
                compressed(r#"{"audio_languages":["en"],"audio_languages":["de"]}"#),
                None,
                None,
                vec![],
            ),
            (
                compressed(r#"[{"audio_languages":["en"]}]"#),
                Some("succeeded"),
                None,
                vec![],
            ),
            (
                compressed("{\"audio_languages\":[\"en\"]"),
                None,
                None,
                vec![],
            ),
            (compressed("   "), Some("succeeded"), None, vec![]),
            (
                Some(br#"{"audio_languages":["it"],"dovi_profile":7.0}"#.to_vec()),
                None,
                None,
                vec![],
            ),
            // A damaged frame: the magic and then garbage.
            (
                Some([0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x01, 0x02, 0x03].to_vec()),
                Some("succeeded"),
                None,
                vec!["decode-ep-2", "decode-ep-3"],
            ),
            (None, Some("failed"), Some("not json"), vec![]),
            (None, None, None, vec![]),
        ];

        let files = media_file_store(&services);
        for (index, (analysis, status, attempt_json, linked)) in cases.into_iter().enumerate() {
            let id = files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: format!("/synthetic/decode/{index:02}.mkv"),
                    size_bytes: 1_000,
                    ..Default::default()
                })
                .await
                .unwrap();
            if let Some(analysis) = analysis {
                sqlx::query(
                    "INSERT INTO media_file_analyses (media_file_id, analysis) VALUES (?, ?)",
                )
                .bind(&id)
                .bind(analysis)
                .execute(services.pool())
                .await
                .unwrap();
            }
            if let Some(status) = status {
                sqlx::query(
                    "UPDATE media_files SET analysis_attempt_revision = 4,
                            analysis_attempted_at = '2026-01-01T00:00:00Z',
                            analysis_attempt_status = ?, analysis_attempt_json = ?
                      WHERE id = ?",
                )
                .bind(status)
                .bind(attempt_json)
                .bind(&id)
                .execute(services.pool())
                .await
                .unwrap();
            }
            for episode in linked {
                files.link_file_to_episode(&id, episode).await.unwrap();
            }
        }

        // One row per file and episode link, so linked files repeat.
        let sql = format!(
            "SELECT {}
               FROM media_files mf {MEDIA_FILE_SOURCE_JOIN}
               LEFT JOIN file_episode_map fem ON fem.file_id = mf.id
              ORDER BY mf.file_path, fem.episode_id",
            media_file_select_columns(SqlDialect::Sqlite, "fem.episode_id", "mf.role")
        );
        let rows = SqlRuntime::fetch_all(files.datastore.read_exec(), &sql, &[])
            .await
            .unwrap();
        let expected: Vec<String> = rows.iter().map(reference_decode::analysis_view).collect();
        let decoded = fetch_media_files::<TitleMediaFile>(files.datastore.read_exec(), &sql, &[])
            .await
            .unwrap();
        assert_eq!(decoded.len(), 20);
        let actual: Vec<String> = decoded.iter().map(decoded_analysis_view).collect();
        for (expected, actual) in expected.iter().zip(&actual) {
            assert_eq!(expected, actual);
        }
        assert_eq!(expected.len(), actual.len());

        // Each row decoded on its own matches too.
        for (row, expected) in rows.iter().zip(&expected) {
            let single = row_to_title_media_file(row).unwrap();
            assert_eq!(&decoded_analysis_view(&single), expected);
        }

        // The uncached reader returns exactly what the cached one does, field
        // for field and in the same order, repeated file ids included.
        let distinct =
            fetch_distinct_media_files::<TitleMediaFile>(files.datastore.read_exec(), &sql, &[])
                .await
                .unwrap();
        assert_eq!(
            distinct
                .iter()
                .filter(|file| file.file_path == "/synthetic/decode/00.mkv")
                .count(),
            3
        );
        assert_eq!(format!("{distinct:?}"), format!("{decoded:?}"));

        // The repeated file shares one decoded analysis across its rows.
        let mut decoder = MediaFileRowDecoder::default();
        let shared: Vec<_> = rows
            .iter()
            .filter(|row| row.text("file_path").unwrap() == "/synthetic/decode/00.mkv")
            .map(|row| decoder.analysis(row))
            .collect();
        assert_eq!(shared.len(), 3);
        assert!(std::sync::Arc::ptr_eq(&shared[0], &shared[1]));
        assert!(std::sync::Arc::ptr_eq(&shared[0], &shared[2]));
        assert_eq!(shared[0].dovi_profile, Some(8));
    }

    /// A library with the full-hash backfill off contributes nothing to the
    /// queue, including titles with no library of their own, which belong to
    /// their facet's default library.
    #[tokio::test]
    async fn backfill_queue_omits_files_in_libraries_with_the_backfill_off() {
        use crate::media::libraries::store::LibraryStore;
        use scryer_application::LibraryRepository;

        let db = std::env::temp_dir().join(format!(
            "scryer_media_file_backfill_toggle_{}.db",
            chrono::Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("db should initialize");
        sqlx::query(
            "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
             VALUES ('spun-down', 'series', 'Archive', 'archive', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(services.pool())
        .await
        .unwrap();
        let titles = title_store(&services);
        let media_files = media_file_store(&services);
        let libraries = LibraryStore::new(services.datastore());

        let in_default = make_test_series_title("title-in-default");
        let mut in_archive = make_test_series_title("title-in-archive");
        in_archive.library_id = "spun-down".to_string();
        let without_library = make_test_series_title("title-without-library");
        for title in [&in_default, &in_archive, &without_library] {
            titles.create(title.clone()).await.expect("insert title");
        }
        sqlx::query("UPDATE titles SET library_id = NULL WHERE id = 'title-without-library'")
            .execute(services.pool())
            .await
            .unwrap();
        for title in [&in_default, &in_archive, &without_library] {
            media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: format!("/library/{}/file.mkv", title.id),
                    size_bytes: 100,
                    role: MediaFileRole::Primary,
                    ..Default::default()
                })
                .await
                .expect("insert media file");
        }
        let queued_titles = || async {
            let mut queued: Vec<String> = media_files
                .list_media_files_missing_full_hash(None, 10)
                .await
                .expect("read queue")
                .into_iter()
                .map(|row| row.title_id)
                .collect();
            queued.sort();
            queued
        };

        // Every library starts with the job on, existing ones included.
        let ids = vec![
            "series_default_library".to_string(),
            "spun-down".to_string(),
        ];
        let flags = libraries.full_hash_backfill_enabled(&ids).await.unwrap();
        assert_eq!(flags.get("series_default_library"), Some(&true));
        assert_eq!(flags.get("spun-down"), Some(&true));
        assert_eq!(
            queued_titles().await,
            vec![
                "title-in-archive",
                "title-in-default",
                "title-without-library"
            ]
        );

        assert!(
            libraries
                .set_full_hash_backfill_enabled("spun-down", false)
                .await
                .unwrap()
        );
        assert_eq!(
            queued_titles().await,
            vec!["title-in-default", "title-without-library"]
        );

        // A title with no library falls under its facet's default library.
        assert!(
            libraries
                .set_full_hash_backfill_enabled("series_default_library", false)
                .await
                .unwrap()
        );
        assert!(queued_titles().await.is_empty());
        let flags = libraries.full_hash_backfill_enabled(&ids).await.unwrap();
        assert_eq!(flags.get("series_default_library"), Some(&false));
        assert_eq!(flags.get("spun-down"), Some(&false));

        // Turning it back on returns the library's files to the queue, and an
        // unknown library is reported rather than silently accepted.
        assert!(
            libraries
                .set_full_hash_backfill_enabled("spun-down", true)
                .await
                .unwrap()
        );
        assert_eq!(queued_titles().await, vec!["title-in-archive"]);
        assert!(
            !libraries
                .set_full_hash_backfill_enabled("no-such-library", false)
                .await
                .unwrap()
        );
    }

    /// A synthetic series with two titles' files, episode links and stored
    /// timestamps that fix the newest-first order.
    struct NarrowReadFixture {
        _dir: tempfile::TempDir,
        services: SqliteServices,
        newest: String,
        middle: String,
        oldest: String,
        recycled: String,
        other_title: String,
    }

    async fn set_created_at(services: &SqliteServices, file_id: &str, created_at: &str) {
        sqlx::query("UPDATE media_files SET created_at = ? WHERE id = ?")
            .bind(created_at)
            .bind(file_id)
            .execute(services.pool())
            .await
            .unwrap();
    }

    async fn narrow_read_fixture(name: &str) -> NarrowReadFixture {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join(format!("{name}.db")).to_string_lossy())
            .await
            .unwrap();
        for title in ["narrow-a", "narrow-b"] {
            title_store(&services)
                .create(make_test_series_title(title))
                .await
                .unwrap();
        }
        let shows = show_store(&services);
        for id in ["narrow-e1", "narrow-e2"] {
            shows
                .create_episode(Episode {
                    layout: None,
                    id: id.into(),
                    title_id: "narrow-a".into(),
                    collection_id: None,
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: None,
                    season_number: Some("1".into()),
                    episode_label: None,
                    title: None,
                    air_date: None,
                    duration_seconds: Some(1800),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                })
                .await
                .unwrap();
        }
        let files = media_file_store(&services);
        let insert = async |title: &str, path: &str, size: i64, created_at: &str| {
            let id = files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.into(),
                    file_path: path.into(),
                    size_bytes: size,
                    announced_size_bytes: Some(size + 1),
                    quality_label: Some("1080p".into()),
                    scene_name: Some(format!("Synthetic.Scene.{size}")),
                    release_group: Some("SYNTH".into()),
                    source_type: Some("WEB-DL".into()),
                    grabbed_release_title: Some(format!("Synthetic.Grab.{size}")),
                    acquisition_score: Some(42),
                    ..Default::default()
                })
                .await
                .unwrap();
            set_created_at(&services, &id, created_at).await;
            id
        };
        let oldest = insert(
            "narrow-a",
            "/synthetic/narrow/Oldest.mkv",
            100,
            "2026-01-01T00:00:00Z",
        )
        .await;
        let middle = insert(
            "narrow-a",
            "/synthetic/narrow/Middle.mkv",
            200,
            "2026-01-02T00:00:00Z",
        )
        .await;
        let newest = insert(
            "narrow-a",
            "/synthetic/narrow/Newest.mkv",
            300,
            "2026-01-03T00:00:00Z",
        )
        .await;
        let recycled = insert(
            "narrow-a",
            "/synthetic/narrow/.scryer-recycle/Recycled.mkv",
            400,
            "2026-01-04T00:00:00Z",
        )
        .await;
        let other_title = insert(
            "narrow-b",
            "/synthetic/narrow-b/Other.mkv",
            500,
            "2026-01-05T00:00:00Z",
        )
        .await;
        for (file, episode) in [
            (&oldest, "narrow-e1"),
            (&newest, "narrow-e1"),
            (&newest, "narrow-e2"),
            (&recycled, "narrow-e2"),
        ] {
            files.link_file_to_episode(file, episode).await.unwrap();
        }
        // One primary link per episode: the newest file is the first
        // episode's, the recycled one the second's; every other link is
        // additional.
        for (file, episode, role) in [
            (&newest, "narrow-e1", "primary"),
            (&newest, "narrow-e2", "additional"),
            (&oldest, "narrow-e1", "additional"),
            (&recycled, "narrow-e2", "primary"),
        ] {
            sqlx::query(
                "UPDATE file_episode_map SET role = ? WHERE file_id = ? AND episode_id = ?",
            )
            .bind(role)
            .bind(file)
            .bind(episode)
            .execute(services.pool())
            .await
            .unwrap();
        }
        NarrowReadFixture {
            _dir: dir,
            services,
            newest,
            middle,
            oldest,
            recycled,
            other_title,
        }
    }

    fn summary_rows(
        files: &[scryer_application::MediaFileSummary],
    ) -> Vec<(String, Option<String>, MediaFileRole)> {
        files
            .iter()
            .map(|file| (file.id.clone(), file.episode_id.clone(), file.role))
            .collect()
    }

    fn full_rows(files: &[TitleMediaFile]) -> Vec<(String, Option<String>, MediaFileRole)> {
        files
            .iter()
            .map(|file| (file.id.clone(), file.episode_id.clone(), file.role))
            .collect()
    }

    /// Rows of one file that differ only by episode come back in either
    /// order: the reads order by creation time alone.
    fn sorted_within_file(
        mut rows: Vec<(String, Option<String>, MediaFileRole)>,
    ) -> Vec<(String, Option<String>, MediaFileRole)> {
        let mut index = 0;
        while index < rows.len() {
            let end = rows[index..]
                .iter()
                .position(|row| row.0 != rows[index].0)
                .map_or(rows.len(), |offset| index + offset);
            rows[index..end].sort_by(|left, right| left.1.cmp(&right.1));
            index = end;
        }
        rows
    }

    /// The narrow reads return the rows, order, links and roles the full
    /// reads return, and the flat columns as stored, without decoding any
    /// analysis.
    #[tokio::test]
    async fn media_file_summary_reads_return_the_full_reads_rows() {
        let fixture = narrow_read_fixture("narrow-summary").await;
        let files = media_file_store(&fixture.services);
        let (newest, middle, oldest) = (&fixture.newest, &fixture.middle, &fixture.oldest);
        let e = |id: &str| Some(id.to_string());

        // One title: live files newest first, one row per episode link.
        let expected_title = vec![
            (newest.clone(), e("narrow-e1"), MediaFileRole::Primary),
            (newest.clone(), e("narrow-e2"), MediaFileRole::Additional),
            (middle.clone(), None, MediaFileRole::Primary),
            (oldest.clone(), e("narrow-e1"), MediaFileRole::Additional),
        ];
        let summaries = files
            .list_media_file_summaries_for_title("narrow-a")
            .await
            .unwrap();
        assert_eq!(sorted_within_file(summary_rows(&summaries)), expected_title);
        let full = files.list_media_files_for_title("narrow-a").await.unwrap();
        assert_eq!(sorted_within_file(full_rows(&full)), expected_title);

        // Several titles: grouped by title id, newest first within each.
        let mut expected_titles = expected_title.clone();
        expected_titles.push((fixture.other_title.clone(), None, MediaFileRole::Primary));
        let summaries = files
            .list_media_file_summaries_for_titles(&["narrow-b".into(), "narrow-a".into()])
            .await
            .unwrap();
        assert_eq!(
            sorted_within_file(summary_rows(&summaries)),
            expected_titles
        );
        assert!(
            files
                .list_media_file_summaries_for_titles(&[])
                .await
                .unwrap()
                .is_empty()
        );

        // The flat columns, as inserted.
        let newest_summary = summaries.iter().find(|file| file.id == *newest).unwrap();
        assert_eq!(newest_summary.title_id, "narrow-a");
        assert_eq!(newest_summary.file_path, "/synthetic/narrow/Newest.mkv");
        assert_eq!(newest_summary.size_bytes, 300);
        assert_eq!(newest_summary.announced_size_bytes, Some(301));
        assert_eq!(newest_summary.quality_label.as_deref(), Some("1080p"));
        assert_eq!(
            newest_summary.scene_name.as_deref(),
            Some("Synthetic.Scene.300")
        );
        assert_eq!(newest_summary.release_group.as_deref(), Some("SYNTH"));
        assert_eq!(newest_summary.source_type.as_deref(), Some("WEB-DL"));
        assert_eq!(
            newest_summary.grabbed_release_title.as_deref(),
            Some("Synthetic.Grab.300")
        );
        assert_eq!(newest_summary.acquisition_score, Some(42));
        assert_eq!(
            chrono::DateTime::parse_from_rfc3339(&newest_summary.created_at)
                .unwrap()
                .timestamp(),
            chrono::DateTime::parse_from_rfc3339("2026-01-03T00:00:00Z")
                .unwrap()
                .timestamp()
        );

        // Episodes: the live files linked to any asked episode, once each,
        // primary when a primary link is among the asked episodes.
        let scoped = files
            .list_live_media_file_summaries_for_episode_ids("narrow-a", &["narrow-e2".into()])
            .await
            .unwrap();
        assert_eq!(
            scoped
                .iter()
                .map(|file| (
                    file.media_file.id.clone(),
                    file.media_file.role,
                    file.episode_ids.clone(),
                    file.primary_episode_ids.clone()
                ))
                .collect::<Vec<_>>(),
            vec![(
                newest.clone(),
                MediaFileRole::Additional,
                vec!["narrow-e1".to_string(), "narrow-e2".to_string()],
                vec!["narrow-e1".to_string()],
            )]
        );
        let scoped = files
            .list_live_media_file_summaries_for_episode_ids(
                "narrow-a",
                &["narrow-e1".into(), "narrow-e2".into()],
            )
            .await
            .unwrap();
        assert_eq!(
            scoped
                .iter()
                .map(|file| (file.media_file.id.clone(), file.media_file.role))
                .collect::<Vec<_>>(),
            vec![
                (newest.clone(), MediaFileRole::Primary),
                (oldest.clone(), MediaFileRole::Additional),
            ]
        );
        let by_titles = files
            .list_live_media_file_summaries_for_titles_episode_ids(&[(
                "narrow-a".into(),
                vec!["narrow-e2".into()],
            )])
            .await
            .unwrap();
        assert_eq!(by_titles.len(), 1);
        assert_eq!(by_titles[0].0, "narrow-a");
        assert_eq!(
            by_titles[0]
                .1
                .iter()
                .map(|file| file.media_file.id.clone())
                .collect::<Vec<_>>(),
            vec![newest.clone()]
        );

        // By id and by path: any row, recycled ones included, as the full
        // reads.
        let recycled = files
            .get_media_file_summary_by_id(&fixture.recycled)
            .await
            .unwrap()
            .expect("a recycled row is read by id");
        assert_eq!(
            recycled.file_path,
            "/synthetic/narrow/.scryer-recycle/Recycled.mkv"
        );
        assert!(
            files
                .get_media_file_summary_by_id("no-such-file")
                .await
                .unwrap()
                .is_none()
        );
        let mut by_ids = files
            .list_media_file_summaries_by_ids(&[
                oldest.clone(),
                fixture.other_title.clone(),
                "no-such-file".into(),
            ])
            .await
            .unwrap()
            .into_iter()
            .map(|file| file.id)
            .collect::<Vec<_>>();
        by_ids.sort();
        let mut expected_ids = vec![oldest.clone(), fixture.other_title.clone()];
        expected_ids.sort();
        assert_eq!(by_ids, expected_ids);
        assert_eq!(
            files
                .get_media_file_summary_by_path("/synthetic/narrow/Middle.mkv")
                .await
                .unwrap()
                .map(|file| file.id),
            Some(middle.clone())
        );
        let by_paths = files
            .list_media_file_summaries_by_paths(&[
                "/synthetic/narrow/Middle.mkv".into(),
                "/synthetic/narrow/Absent.mkv".into(),
            ])
            .await
            .unwrap();
        assert_eq!(
            by_paths
                .iter()
                .map(|(path, file)| (path.clone(), file.id.clone()))
                .collect::<Vec<_>>(),
            vec![("/synthetic/narrow/Middle.mkv".to_string(), middle.clone())]
        );
    }

    async fn store_raw_analysis(services: &SqliteServices, file_id: &str, stored: &[u8]) {
        sqlx::query("INSERT INTO media_file_analyses (media_file_id, analysis) VALUES (?, ?)")
            .bind(file_id)
            .bind(stored)
            .execute(services.pool())
            .await
            .unwrap();
    }

    fn zstd_frame(json: &str) -> Vec<u8> {
        zstd::encode_all(json.as_bytes(), 3).unwrap()
    }

    /// The subtitle facts read each stored analysis document as the full read
    /// does, written out here for every shape a stored document can take:
    /// current and older documents, compressed and plain, fields of the
    /// wrong type, a non-object document, an empty and a corrupt blob, no
    /// document at all, and a file whose facts come from its Arr evidence.
    #[tokio::test]
    async fn subtitle_facts_read_stored_documents_as_the_full_read() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("subtitle-facts.db").to_string_lossy())
            .await
            .unwrap();
        title_store(&services)
            .create(make_test_series_title("facts-title"))
            .await
            .unwrap();
        let files = media_file_store(&services);
        struct Case {
            name: &'static str,
            stored: Option<Vec<u8>>,
            scan_status: &'static str,
            arr_file_evidence: Option<&'static str>,
            container_format: Option<&'static str>,
            audio: Vec<&'static str>,
            subtitle_languages: Vec<&'static str>,
            subtitle_streams: Vec<(Option<&'static str>, Option<&'static str>, bool)>,
            container: Option<&'static str>,
        }
        let current = r#"{"details":{"revision":3,"report":{"status":"complete"}},
            "audio_languages":["en","ja"],
            "subtitle_languages":["en","und","fr"],
            "subtitle_streams":[{"codec":"subrip","language":"en","name":null,"forced":false,"default":true,"commentary":false,"hearing_impaired":true},
                                {"codec":"ass","language":"und","name":"Signs","forced":true,"default":false}],
            "video_width":1920}"#;
        let cases = vec![
            Case {
                name: "current-zstd",
                stored: Some(zstd_frame(current)),
                scan_status: "scanned",
                arr_file_evidence: None,
                container_format: Some("matroska"),
                audio: vec!["eng", "jpn"],
                subtitle_languages: vec!["eng", "fra"],
                subtitle_streams: vec![
                    (Some("subrip"), Some("eng"), false),
                    (Some("ass"), None, true),
                ],
                container: Some("matroska"),
            },
            Case {
                name: "older-plain-without-streams",
                stored: Some(
                    br#"{"audio_languages":["deu"],"subtitle_languages":["deu"]}"#.to_vec(),
                ),
                scan_status: "scanned",
                arr_file_evidence: None,
                container_format: None,
                audio: vec!["deu"],
                subtitle_languages: vec!["deu"],
                subtitle_streams: vec![],
                container: None,
            },
            Case {
                name: "streams-of-the-wrong-type",
                stored: Some(zstd_frame(
                    r#"{"audio_languages":["spa"],"subtitle_languages":["spa"],"subtitle_streams":"broken"}"#,
                )),
                scan_status: "scanned",
                arr_file_evidence: None,
                container_format: None,
                audio: vec!["spa"],
                subtitle_languages: vec!["spa"],
                subtitle_streams: vec![],
                container: None,
            },
            Case {
                name: "null-fields",
                stored: Some(zstd_frame(
                    r#"{"audio_languages":null,"subtitle_languages":["ita"],"subtitle_streams":null}"#,
                )),
                scan_status: "scanned",
                arr_file_evidence: None,
                container_format: None,
                audio: vec![],
                subtitle_languages: vec!["ita"],
                subtitle_streams: vec![],
                container: None,
            },
            Case {
                name: "non-object-document",
                stored: Some(zstd_frame(r#"["eng"]"#)),
                scan_status: "scanned",
                arr_file_evidence: None,
                container_format: None,
                audio: vec![],
                subtitle_languages: vec![],
                subtitle_streams: vec![],
                container: None,
            },
            Case {
                name: "empty-blob",
                stored: Some(Vec::new()),
                scan_status: "scanned",
                arr_file_evidence: None,
                container_format: None,
                audio: vec![],
                subtitle_languages: vec![],
                subtitle_streams: vec![],
                container: None,
            },
            Case {
                name: "corrupt-frame",
                stored: Some(vec![0x28, 0xB5, 0x2F, 0xFD, 0xFF, 0x00, 0x13]),
                scan_status: "scanned",
                arr_file_evidence: None,
                container_format: None,
                audio: vec![],
                subtitle_languages: vec![],
                subtitle_streams: vec![],
                container: None,
            },
            Case {
                name: "no-document",
                stored: None,
                scan_status: "imported",
                arr_file_evidence: None,
                container_format: Some("mp4"),
                audio: vec![],
                subtitle_languages: vec![],
                subtitle_streams: vec![],
                container: Some("mp4"),
            },
            Case {
                name: "arr-evidence-before-analysis",
                stored: None,
                scan_status: "imported",
                arr_file_evidence: Some(
                    r#"{"origin":"sonarr","media":{"audio_languages":["jpn"],"subtitle_languages":["eng"],
                        "subtitle_streams":[{"codec":"ass","language":"eng","name":null,"forced":false,"default":true}],
                        "container_format":"matroska"}}"#,
                ),
                container_format: Some("avi"),
                audio: vec!["jpn"],
                subtitle_languages: vec!["eng"],
                subtitle_streams: vec![(Some("ass"), Some("eng"), false)],
                container: Some("matroska"),
            },
            Case {
                name: "arr-evidence-after-published-analysis",
                stored: Some(zstd_frame(
                    r#"{"details":{"revision":2},"audio_languages":["kor"],"subtitle_languages":["kor"]}"#,
                )),
                scan_status: "imported",
                arr_file_evidence: Some(
                    r#"{"origin":"radarr","media":{"audio_languages":["jpn"]}}"#,
                ),
                container_format: Some("matroska"),
                audio: vec!["kor"],
                subtitle_languages: vec!["kor"],
                subtitle_streams: vec![],
                container: Some("matroska"),
            },
            Case {
                name: "arr-evidence-on-a-scanned-file",
                stored: Some(zstd_frame(r#"{"audio_languages":["por"]}"#)),
                scan_status: "scanned",
                arr_file_evidence: Some(
                    r#"{"origin":"sonarr","media":{"audio_languages":["jpn"]}}"#,
                ),
                container_format: None,
                audio: vec!["por"],
                subtitle_languages: vec![],
                subtitle_streams: vec![],
                container: None,
            },
        ];
        let mut ids = Vec::new();
        for (index, case) in cases.iter().enumerate() {
            let id = files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: "facts-title".into(),
                    file_path: format!("/synthetic/facts/{}.mkv", case.name),
                    size_bytes: 1_000 + index as i64,
                    ..Default::default()
                })
                .await
                .unwrap();
            set_created_at(
                &services,
                &id,
                &format!("2026-02-{:02}T00:00:00Z", 20 - index),
            )
            .await;
            sqlx::query(
                "UPDATE media_files SET scan_status = ?, arr_file_evidence = ?, container_format = ? WHERE id = ?",
            )
            .bind(case.scan_status)
            .bind(case.arr_file_evidence)
            .bind(case.container_format)
            .bind(&id)
            .execute(services.pool())
            .await
            .unwrap();
            if let Some(stored) = &case.stored {
                store_raw_analysis(&services, &id, stored).await;
            }
            ids.push(id);
        }

        let facts = files
            .list_media_file_subtitle_facts_for_titles(&["facts-title".into()])
            .await
            .unwrap();
        let full = files
            .list_media_files_for_title("facts-title")
            .await
            .unwrap();
        assert_eq!(
            facts.iter().map(|file| file.id.clone()).collect::<Vec<_>>(),
            ids
        );
        // Two files by id read as the title read gives them.
        let picked = files
            .list_media_file_subtitle_facts_for_files(
                &["facts-title".into()],
                &[ids[2].clone(), ids[0].clone(), "gone".into()],
            )
            .await
            .unwrap();
        assert_eq!(
            format!("{picked:?}"),
            format!("{:?}", [&facts[0], &facts[2]])
        );
        assert_eq!(
            full.iter().map(|file| file.id.clone()).collect::<Vec<_>>(),
            ids
        );
        let owned = |values: &[&str]| {
            values
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()
        };
        for ((case, fact), file) in cases.iter().zip(&facts).zip(&full) {
            let streams = |streams: &[scryer_application::SubtitleStreamDetail]| {
                streams
                    .iter()
                    .map(|stream| (stream.codec.clone(), stream.language.clone(), stream.forced))
                    .collect::<Vec<_>>()
            };
            let expected_streams = case
                .subtitle_streams
                .iter()
                .map(|(codec, language, forced)| {
                    (
                        codec.map(str::to_string),
                        language.map(str::to_string),
                        *forced,
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(
                fact.audio_languages,
                owned(&case.audio),
                "{} facts",
                case.name
            );
            assert_eq!(
                file.audio_languages,
                owned(&case.audio),
                "{} full",
                case.name
            );
            assert_eq!(
                fact.subtitle_languages,
                owned(&case.subtitle_languages),
                "{} facts",
                case.name
            );
            assert_eq!(
                file.subtitle_languages,
                owned(&case.subtitle_languages),
                "{} full",
                case.name
            );
            assert_eq!(
                streams(&fact.subtitle_streams),
                expected_streams,
                "{} facts",
                case.name
            );
            assert_eq!(
                streams(&file.subtitle_streams),
                expected_streams,
                "{} full",
                case.name
            );
            assert_eq!(
                fact.container_format.as_deref(),
                case.container,
                "{} facts",
                case.name
            );
            assert_eq!(
                file.container_format.as_deref(),
                case.container,
                "{} full",
                case.name
            );
            assert_eq!(
                fact.file_path,
                format!("/synthetic/facts/{}.mkv", case.name)
            );
        }
        // The commentary and hearing-impaired flags of the current document
        // come through as stored.
        assert!(facts[0].subtitle_streams[0].hearing_impaired);
        assert!(!facts[0].subtitle_streams[1].hearing_impaired);
    }

    /// A stored attempt document gives its report and disc each on its own;
    /// anything that is not the object it should be reads as absent.
    #[test]
    fn stored_attempt_parts_read_each_part_on_its_own() {
        use scryer_media_types::{DiscMetadata, ProbeReport, ProbeStatus};
        let report = |json: &str| stored_attempt_part::<AttemptReportKey, ProbeReport>(json);
        let disc = |json: &str| stored_attempt_part::<AttemptDiscKey, DiscMetadata>(json);

        let both =
            r#"{"revision":1,"details":{"revision":1,"report":{"status":"encrypted"},"disc":{}}}"#;
        assert_eq!(
            report(both).map(|report| report.status),
            Some(ProbeStatus::Encrypted)
        );
        assert!(disc(both).is_some());

        // A report that does not decode leaves the disc readable, and the
        // other way round.
        let bad_report = r#"{"details":{"report":{"status":7},"disc":{}}}"#;
        assert!(report(bad_report).is_none());
        assert!(disc(bad_report).is_some());
        let bad_disc = r#"{"details":{"report":{"status":"incomplete"},"disc":"broken"}}"#;
        assert_eq!(
            report(bad_disc).map(|report| report.status),
            Some(ProbeStatus::Incomplete)
        );
        assert!(disc(bad_disc).is_none());

        // The last of repeated keys wins.
        let repeated =
            r#"{"details":{"report":{"status":"complete"},"report":{"status":"malformed"}}}"#;
        assert_eq!(
            report(repeated).map(|report| report.status),
            Some(ProbeStatus::Malformed)
        );
        // An occurrence that does not decode makes the part absent, even
        // when a later one would decode.
        let undecodable_first =
            r#"{"details":{"report":{"status":7},"report":{"status":"malformed"}}}"#;
        assert!(report(undecodable_first).is_none());

        for absent in [
            "",
            "not json",
            "null",
            "[]",
            r#"[{"details":{"report":{"status":"complete"}}}]"#,
            "7",
            r#""details""#,
            "{}",
            r#"{"details":null}"#,
            r#"{"details":[{"status":"complete"}]}"#,
            r#"{"details":{"report":null,"disc":null}}"#,
            r#"{"details":{"revision":2}}"#,
            r#"{"details":{"report":{"status":"complete"}}} trailing"#,
        ] {
            assert!(report(absent).is_none(), "{absent:?}");
            assert!(disc(absent).is_none(), "{absent:?}");
        }
    }

    /// The title reads find their rows through the title index, the source
    /// through its primary key, and never scan the media file table.
    #[tokio::test]
    async fn narrow_and_joined_reads_use_the_existing_indexes() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("narrow-plan.db").to_string_lossy())
            .await
            .unwrap();
        let live = live_media_file_predicate(SqlDialect::Sqlite, "mf");
        let titles_read = |columns: String, join: &str| {
            format!(
                "SELECT {columns} FROM media_files mf {join}
                 LEFT JOIN file_episode_map fem ON fem.file_id = mf.id
                 WHERE mf.title_id IN ({{}}, {{}}, {{}}) AND {live}
                 ORDER BY mf.title_id, mf.created_at DESC"
            )
        };
        let statements = [
            (
                "full title read",
                titles_read(
                    media_file_select_columns(SqlDialect::Sqlite, "fem.episode_id", "mf.role"),
                    MEDIA_FILE_SOURCE_JOIN,
                ),
                3,
            ),
            (
                "summary title read",
                titles_read(
                    media_file_summary_select_columns(
                        SqlDialect::Sqlite,
                        "fem.episode_id",
                        "mf.role",
                    ),
                    "",
                ),
                3,
            ),
            (
                "subtitle facts read",
                titles_read(
                    "mf.id, mf.scan_status, mf.container_format, mf.arr_file_evidence,
                     (SELECT mfa.analysis FROM media_file_analyses mfa
                       WHERE mfa.media_file_id = mf.id) AS analysis"
                        .to_string(),
                    "",
                ),
                3,
            ),
            (
                "full read by id",
                format!(
                    "SELECT {} FROM media_files mf {MEDIA_FILE_SOURCE_JOIN} WHERE mf.id = {{}}",
                    media_file_select_columns(SqlDialect::Sqlite, "NULL", "mf.role")
                ),
                1,
            ),
        ];
        let probe = "SEARCH mfs USING INDEX sqlite_autoindex_media_file_sources_1 (media_file_id=?) LEFT-JOIN";
        for (name, sql, binds) in statements {
            let args = (0..binds)
                .map(|index| SqlArg::Text(format!("value-{index}")))
                .collect::<Vec<_>>();
            let plan = SqlRuntime::fetch_all(
                services.datastore().read_exec(),
                &format!("EXPLAIN QUERY PLAN {sql}"),
                &args,
            )
            .await
            .unwrap()
            .iter()
            .map(|row| row.text("detail").unwrap())
            .collect::<Vec<_>>();
            println!("{name}:\n  {}", plan.join("\n  "));
            assert!(
                !plan.iter().any(|line| line.starts_with("SCAN mf")),
                "{name}: {plan:?}"
            );
            let probes = plan.iter().filter(|line| line.as_str() == probe).count();
            assert_eq!(
                probes,
                usize::from(sql.contains(MEDIA_FILE_SOURCE_JOIN)),
                "{name}: {plan:?}"
            );
        }
    }

    /// A failed attempt is stored compressed in its own table and clears the
    /// old column; a file the background move has not reached reads its
    /// attempt from the old column; a published analysis clears the attempt.
    #[tokio::test]
    async fn failed_attempts_live_in_their_own_table_until_a_success() {
        let dir = tempfile::tempdir().unwrap();
        let services = SqliteServices::new(dir.path().join("attempts.db").to_string_lossy())
            .await
            .unwrap();
        let title = make_test_series_title("attempt-table");
        title_store(&services).create(title.clone()).await.unwrap();
        let files = media_file_store(&services);
        let id = files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: "/synthetic/attempts/Fixture.mkv".into(),
                size_bytes: 100,
                ..Default::default()
            })
            .await
            .unwrap();
        let stored = |services: &SqliteServices, id: &str| {
            let (pool, id) = (services.pool().clone(), id.to_string());
            async move {
                let row: (Option<Vec<u8>>, Option<String>) = sqlx::query_as(
                    "SELECT (SELECT analysis FROM media_file_analysis_attempts
                              WHERE media_file_id = mf.id),
                            mf.analysis_attempt_json
                       FROM media_files mf WHERE mf.id = ?",
                )
                .bind(&id)
                .fetch_one(&pool)
                .await
                .unwrap();
                row
            }
        };

        let mut failed = MediaFileAnalysis::default();
        failed.details.revision = 3;
        failed.details.report.status = scryer_media_types::ProbeStatus::Malformed;
        failed.details.report.warnings = vec![scryer_media_types::ProbeWarning {
            code: "synthetic_warning".into(),
            ..Default::default()
        }];
        let file = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert!(
            files
                .record_media_analysis_attempt(&file, &failed)
                .await
                .unwrap()
        );
        let (moved, old) = stored(&services, &id).await;
        let moved = moved.expect("the attempt has its own row");
        assert!(scryer_infrastructure_sql::compressed_blob::is_compressed_text(&moved));
        assert_eq!(old, None);
        let attempt = files
            .get_media_file_by_id(&id)
            .await
            .unwrap()
            .unwrap()
            .analysis_attempt
            .unwrap();
        assert_eq!(attempt.revision, 3);
        assert!(!attempt.succeeded);
        assert_eq!(
            attempt.report.status,
            scryer_media_types::ProbeStatus::Malformed
        );
        assert_eq!(attempt.report.warnings[0].code, "synthetic_warning");

        // As a file written before the move: the document in the old column
        // and no attempt row. It reads the same.
        let document =
            scryer_infrastructure_sql::compressed_blob::decompress_text(&moved, ANALYSIS_MAX_BYTES)
                .unwrap();
        sqlx::query("DELETE FROM media_file_analysis_attempts WHERE media_file_id = ?")
            .bind(&id)
            .execute(services.pool())
            .await
            .unwrap();
        sqlx::query("UPDATE media_files SET analysis_attempt_json = ? WHERE id = ?")
            .bind(&document)
            .bind(&id)
            .execute(services.pool())
            .await
            .unwrap();
        let file = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        assert_eq!(file.analysis_attempt.as_ref(), Some(&attempt));

        // A new attempt moves it out of the old column.
        assert!(
            files
                .record_media_analysis_attempt(&file, &failed)
                .await
                .unwrap()
        );
        let (moved, old) = stored(&services, &id).await;
        assert!(moved.is_some());
        assert_eq!(old, None);

        // A published analysis supersedes the attempt.
        let file = files.get_media_file_by_id(&id).await.unwrap().unwrap();
        let mut analysis = MediaFileAnalysis::default();
        analysis.details.revision = 3;
        assert!(
            files
                .update_media_file_analysis_if_unchanged(&file, analysis)
                .await
                .unwrap()
        );
        assert_eq!(stored(&services, &id).await, (None, None));
        let attempt = files
            .get_media_file_by_id(&id)
            .await
            .unwrap()
            .unwrap()
            .analysis_attempt
            .unwrap();
        assert!(attempt.succeeded);

        // Deleting the file takes its attempt row with it.
        assert!(
            files
                .record_media_analysis_attempt(
                    &files.get_media_file_by_id(&id).await.unwrap().unwrap(),
                    &failed
                )
                .await
                .unwrap()
        );
        files.delete_media_file(&id).await.unwrap();
        let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_file_analysis_attempts")
            .fetch_one(services.pool())
            .await
            .unwrap();
        assert_eq!(rows, 0);
    }
}
