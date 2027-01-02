//! SQL for poster overlays. Writes go only to the `poster_overlay_*` and
//! `plex_collection_*` tables,
//! plus the value of `titles.poster_local_path` so browsers refetch a poster
//! whose presented bytes changed. No existing schema is altered.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::overlays::{
    EpisodeMasterCandidate, EpisodeMasterDueRetry, EpisodeMasterFetch, EpisodeMasterLibraryCounts,
    EpisodeMasterOutcome, EpisodeMasterServed, EpisodeMasterState, EpisodeOverlayCandidate,
    EpisodeOverlayRender, EpisodePreviewMaster, ItemArtworkKind, ItemArtworkState, ItemBadgeCounts,
    LogoChoice, OverlayGenre, OverlayMediaFacts, OverlayName, OverlayRatingCountry,
    OverlayTemplateShape, OverlayTitleFacts, PlexCollectionList, PlexCollectionMember,
    PlexCollectionTitle, PosterCountdownStyle, PosterOverlayInputs, PosterOverlayLibraryConfig,
    PosterOverlayLibraryUpdate, PosterOverlayPreviewPoster, PosterOverlayRepository,
    PosterOverlaySettings, PosterOverlayState, PosterOverlayStatusCounts, PosterOverlayTemplate,
    PosterPushConnection, PosterPushConnectionCounts, PosterPushState, PushImageFormat,
    StoredTemplateDrawing, overlay_code,
};
use scryer_application::{AppResult, TitleImageKind};
use scryer_domain::{ListScope, MediaFacet};

use crate::media::canonical_tags::load_title_metadata_ratings;
use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::media::images::synthesize_local_title_image_url;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

const SETTINGS_ID: &str = "default";
const ITEM_UNSUPPORTED: scryer_application::overlays::reasons::OverlayReason =
    scryer_application::overlays::reasons::OverlayReason::ItemArtworkUnsupported;
const PRESENTED_VARIANT: &str = "w250";
/// Ids per `IN (...)` statement once a list is too long for one.
const ID_CHUNK: usize = 900;
/// Lists per position `UPDATE`; each takes three binds.
const POSITION_CHUNK: usize = 500;

/// One statement of a transaction: SQL and its binds.
type Statement = (String, Vec<SqlArg>);

#[derive(Clone)]
pub struct PosterOverlayStore {
    datastore: StoreDatastore,
}

impl PosterOverlayStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }

    fn read(&self) -> SqlExec<'_, '_> {
        self.datastore.read_exec()
    }

    /// Run `sql`, which holds one `{ids}` list, over `ids` in as few
    /// statements as the engine's bind limit allows. `before` binds come
    /// ahead of the list.
    async fn fetch_by_ids(
        &self,
        sql: &str,
        before: &[SqlArg],
        ids: &[String],
    ) -> AppResult<Vec<SqlRow>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let (ids, per_statement) =
            id_list_statements(ids, 1, before.len(), max_binds(&self.read()), ID_CHUNK);
        let mut rows = Vec::new();
        for chunk in ids.chunks(per_statement) {
            let statement = sql.replace("{ids}", &bind_placeholders(chunk.len()));
            let mut args = before.to_vec();
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            rows.extend(SqlRuntime::fetch_all(self.read(), &statement, &args).await?);
        }
        Ok(rows)
    }

    /// Run every statement in one transaction; nothing when there are none.
    async fn write_all(&self, op_name: &'static str, statements: Vec<Statement>) -> AppResult<()> {
        if statements.is_empty() {
            return Ok(());
        }
        let statements = Arc::new(statements);
        SqlRuntime::run_in_transaction(&self.datastore, op_name, move |tx| {
            let statements = statements.clone();
            Box::pin(async move {
                for (sql, args) in statements.iter() {
                    tx.execute(sql, args).await?;
                }
                Ok(())
            })
        })
        .await
    }

    /// `DELETE` statements for `ids`, each within the bind limit.
    fn delete_by_ids(&self, sql: &str, ids: &[String]) -> Vec<Statement> {
        if ids.is_empty() {
            return Vec::new();
        }
        let (ids, per_statement) = id_list_statements(ids, 1, 0, max_binds(&self.read()), ID_CHUNK);
        ids.chunks(per_statement)
            .map(|chunk| {
                (
                    sql.replace("{ids}", &bind_placeholders(chunk.len())),
                    chunk.iter().cloned().map(SqlArg::Text).collect(),
                )
            })
            .collect()
    }
}

fn bind_placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// A title `t` whose stored facet this build can read.
const READABLE_TITLE_FACET_SQL: &str = "LOWER(t.facet) IN ('anime', 'movie', 'series')";

/// A title `t` whose library's facet this build can read, or that is in no
/// library. The libraries are read once per statement.
const READABLE_LIBRARY_FACET_SQL: &str = "(t.library_id IS NULL OR t.library_id NOT IN (
         SELECT unreadable.id FROM libraries unreadable
          WHERE LOWER(unreadable.facet) NOT IN ('anime', 'movie', 'series')))";

/// Finds one row when a title or a library has a facet this build cannot
/// read. The titles' facet index is entered only in the gaps between the
/// readable facets, so no title of a readable one is visited, and the read
/// stops at the first row. The libraries are few.
pub const UNREADABLE_FACET_EXISTS_SQL: &str = "SELECT 1 AS found FROM titles unreadable_title
      WHERE (unreadable_title.facet < 'anime'
             OR (unreadable_title.facet > 'anime' AND unreadable_title.facet < 'movie')
             OR (unreadable_title.facet > 'movie' AND unreadable_title.facet < 'series')
             OR unreadable_title.facet > 'series')
        AND LOWER(unreadable_title.facet) NOT IN ('anime', 'movie', 'series')
      UNION ALL
     SELECT 1 AS found FROM libraries unreadable_library
      WHERE LOWER(unreadable_library.facet) NOT IN ('anime', 'movie', 'series')
      LIMIT 1";

/// The titles overlays work on: the facet of the title and of its library
/// can be read, and the title's is none of `excluded_facets`.
fn worked_facets(excluded_facets: &[MediaFacet]) -> String {
    let excluded = if excluded_facets.is_empty() {
        String::new()
    } else {
        format!(
            " AND t.facet NOT IN ({})",
            bind_placeholders(excluded_facets.len())
        )
    };
    format!("{READABLE_TITLE_FACET_SQL} AND {READABLE_LIBRARY_FACET_SQL}{excluded}")
}

/// [`worked_facets`] behind an ` AND`.
fn worked_facet_filter(excluded_facets: &[MediaFacet]) -> String {
    format!(" AND {}", worked_facets(excluded_facets))
}

/// The binds of a facet list.
fn facet_args(facets: &[MediaFacet]) -> impl Iterator<Item = SqlArg> + '_ {
    facets
        .iter()
        .map(|facet| SqlArg::Text(facet.as_str().to_string()))
}

/// Whether this build cannot read the facet of a title or of its library.
fn facet_unreadable(row: &SqlRow) -> AppResult<bool> {
    let unreadable =
        |facet: Option<String>| facet.is_some_and(|facet| MediaFacet::from_stored(&facet).is_err());
    Ok(unreadable(row.opt_text("facet")?) || unreadable(row.opt_text("library_facet")?))
}

/// The facet of a title, where this build can read it.
fn title_facet(row: &SqlRow) -> AppResult<Option<MediaFacet>> {
    Ok(row
        .opt_text("facet")?
        .and_then(|facet| MediaFacet::from_stored(&facet).ok()))
}

/// The binds of a countdown walk of one library: the flag, the cursor, the
/// library, the excluded facets and the limit, in that order.
fn countdown_walk_args(
    library_id: &str,
    after_title_id: Option<&str>,
    limit: usize,
    excluded_facets: &[MediaFacet],
) -> Vec<SqlArg> {
    let mut args = vec![
        SqlArg::Bool(true),
        SqlArg::Text(after_title_id.unwrap_or("").to_string()),
        SqlArg::Text(library_id.to_string()),
    ];
    args.extend(facet_args(excluded_facets));
    args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
    args
}

/// A marked poster row of `table` whose library does not have overlays on.
/// Binds `true`.
fn library_off(table: &str) -> String {
    format!(
        "{table}.purge_marked_at IS NOT NULL
         AND NOT EXISTS (SELECT 1 FROM titles t
                           JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                          WHERE t.id = {table}.title_id AND pol.enabled = {{}})"
    )
}

/// A marked row that goes with its master and copies: no countdown is
/// pushed from its master and no media server still waits for the master to
/// be put back. Binds `true`, `false`.
fn removable(table: &str) -> String {
    format!(
        "{} AND {table}.countdown_only = {{}}
         AND NOT EXISTS (SELECT 1 FROM poster_overlay_push_state p
                          WHERE p.title_id = {table}.title_id)",
        library_off(table)
    )
}

/// A marked countdown row that still holds an overlay drawn before its
/// library was turned off: its copies go and its master stays, since the
/// countdown is drawn from it. The countdown copies such a row is served
/// while dated are not that overlay and stay. Binds `true`, `true`, `false`.
fn clearable(table: &str) -> String {
    format!(
        "{} AND {table}.countdown_only = {{}} AND {table}.output_hash IS NOT NULL
         AND {table}.served_countdown = {{}}",
        library_off(table)
    )
}

/// Whether two image addresses name the same image, compared in the form
/// the image store keeps them.
fn same_image_address(left: Option<&str>, right: Option<&str>) -> bool {
    let normalize = |url: &str| {
        crate::media::images::normalize_title_image_source_url(url)
            .unwrap_or_else(|_| url.trim().to_string())
    };
    match (left, right) {
        (Some(left), Some(right)) => normalize(left) == normalize(right),
        _ => false,
    }
}

fn is_remote_url(url: &str) -> bool {
    let url = url.trim();
    url.starts_with("https://") || url.starts_with("http://")
}

/// `items` with one entry per key, the last of each, in the order each key
/// first appears.
fn last_per_key<'a, T>(items: &'a [T], key: impl Fn(&'a T) -> &'a str) -> Vec<&'a T> {
    let mut at: HashMap<&'a str, usize> = HashMap::with_capacity(items.len());
    let mut kept: Vec<&'a T> = Vec::with_capacity(items.len());
    for item in items {
        match at.get(key(item)) {
            Some(&index) => kept[index] = item,
            None => {
                at.insert(key(item), kept.len());
                kept.push(item);
            }
        }
    }
    kept
}

/// The presented poster route a title shows while it carries an overlay
/// copy, built by the owner of title image URLs. `version` is a presented
/// overlay version: hex, at most the route's 16 characters, so it is used as
/// is. Stored without the base path, like every local poster path.
fn overlay_poster_path(title_id: &str, version: &str) -> String {
    synthesize_local_title_image_url(
        "",
        title_id,
        TitleImageKind::Poster,
        PRESENTED_VARIANT,
        version,
    )
}

/// An episode as the preview names it: the series, then `S01E02` where the
/// numbers are known.
fn episode_preview_name(series: &str, season: Option<&str>, episode: Option<&str>) -> String {
    let number = |value: Option<&str>| {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| match value.parse::<u32>() {
                Ok(number) => format!("{number:02}"),
                Err(_) => value.to_string(),
            })
    };
    match (number(season), number(episode)) {
        (Some(season), Some(episode)) => format!("{series} S{season}E{episode}"),
        (None, Some(episode)) => format!("{series} E{episode}"),
        _ => series.to_string(),
    }
}

/// A stored template shape. A value no release writes is an error rather
/// than a guess, so a template is never drawn on the wrong kind of image.
fn template_shape(value: &str) -> AppResult<OverlayTemplateShape> {
    OverlayTemplateShape::parse(value).ok_or_else(|| {
        scryer_application::AppError::Repository(format!(
            "unknown poster_overlay_templates.shape {value}"
        ))
    })
}

/// A stored `poster_overlay_item_state.entity_kind`. A value no release
/// writes is an error rather than counted or badged as some other kind.
fn item_kind(value: &str) -> AppResult<ItemArtworkKind> {
    ItemArtworkKind::parse(value).ok_or_else(|| {
        scryer_application::AppError::Repository(format!(
            "unknown poster overlay item kind {value}"
        ))
    })
}

/// A stored pushed format, or `None` for a value that names no format
/// pushed now, so the next push picks one.
fn stored_push_format(value: Option<String>) -> Option<PushImageFormat> {
    value.as_deref().and_then(PushImageFormat::parse)
}

/// A stored countdown style. An unknown one reads back as the default
/// style: the style only picks a built-in look, so a fallback draws nothing
/// wrong.
fn countdown_style(value: Option<String>) -> PosterCountdownStyle {
    value
        .as_deref()
        .and_then(PosterCountdownStyle::parse)
        .unwrap_or_default()
}

fn template_from_row(row: &SqlRow) -> AppResult<PosterOverlayTemplate> {
    Ok(PosterOverlayTemplate {
        id: row.text("id")?,
        name: row.text("name")?,
        svg: row.text("svg")?,
        content_hash: row.text("content_hash")?,
        shape: template_shape(&row.text("shape")?)?,
        countdown_style: countdown_style(row.opt_text("countdown_style")?),
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

/// Whether the copies Scryer serves for `state` show a deletion countdown:
/// it has copies, and their change key carries one. A title of a library
/// with overlays off has copies only while it is dated, and they always do.
fn serves_countdown(state: &PosterOverlayState) -> bool {
    state.output_hash.is_some()
        && state
            .input_hash
            .as_deref()
            .is_some_and(|key| scryer_application::overlays::change_key_countdown(key).is_some())
}

fn state_from_row(row: &SqlRow) -> AppResult<PosterOverlayState> {
    Ok(PosterOverlayState {
        title_id: row.text("title_id")?,
        original_path: row.opt_text("original_path")?,
        original_hash: row.opt_text("original_hash")?,
        source_identity: row.opt_text("source_identity")?,
        input_hash: row.opt_text("input_hash")?,
        output_hash: row.opt_text("output_hash")?,
        template_version: row.opt_text("template_version")?,
        fields_json: row.opt_text("fields_json")?,
        rendered_at: row.opt_timestamp("rendered_at")?,
        last_error: row.opt_text("last_error")?,
        countdown_only: row.bool("countdown_only")?,
    })
}

const STATE_COLUMNS: &str = "title_id, original_path, original_hash, source_identity, input_hash,
                    output_hash, template_version, fields_json, rendered_at, last_error,
                    countdown_only";

fn push_state_from_row(row: &SqlRow) -> AppResult<PosterPushState> {
    Ok(PosterPushState {
        connection_id: row.text("connection_id")?,
        title_id: row.text("title_id")?,
        provider_item_id: row.text("provider_item_id")?,
        pushed_input_hash: row.opt_text("pushed_input_hash")?,
        pushed_countdown: row.bool("pushed_countdown")?,
        pushed_format: stored_push_format(row.opt_text("pushed_format")?),
        pushed_bytes_hash: row.opt_text("pushed_bytes_hash")?,
        pushed_thumb: row.opt_text("pushed_thumb")?,
        pushed_at: row.opt_timestamp("pushed_at")?,
        changed_on_server: row.bool("changed_on_server")?,
        last_error: row.opt_text("last_error")?,
    })
}

const PUSH_STATE_COLUMNS: &str = "p.connection_id, p.title_id, p.provider_item_id,
                    p.pushed_input_hash, p.pushed_countdown, p.pushed_format,
                    p.pushed_bytes_hash, p.pushed_thumb, p.pushed_at, p.changed_on_server,
                    p.last_error";

fn logo_choice(value: &str) -> AppResult<LogoChoice> {
    LogoChoice::parse(value).ok_or_else(|| {
        scryer_application::AppError::Repository(format!(
            "unknown collection poster logo choice {value}"
        ))
    })
}

fn item_state_from_row(row: &SqlRow) -> AppResult<ItemArtworkState> {
    let kind = row.text("entity_kind")?;
    Ok(ItemArtworkState {
        connection_id: row.text("connection_id")?,
        entity_kind: item_kind(&kind)?,
        entity_id: row.text("entity_id")?,
        title_id: row.text("title_id")?,
        provider_item_id: row.opt_text("provider_item_id")?,
        original_tag: row.opt_text("original_tag")?,
        original_digest: row.opt_text("original_digest")?,
        original_format: row.opt_text("original_format")?,
        state_key: row.opt_text("state_key")?,
        pushed_format: stored_push_format(row.opt_text("pushed_format")?),
        pushed_bytes_digest: row.opt_text("pushed_bytes_digest")?,
        pushed_tag: row.opt_text("pushed_tag")?,
        skip_reason: row.opt_text("skip_reason")?,
        changed_on_server: row.bool("changed_on_server")?,
        last_error: row.opt_text("last_error")?,
        captured_at: row.opt_timestamp("captured_at")?,
        pushed_at: row.opt_timestamp("pushed_at")?,
        master_base: row.bool("master_base")?,
    })
}

const ITEM_STATE_COLUMNS: &str = "connection_id, entity_kind, entity_id, title_id,
                    provider_item_id, original_tag, original_digest, original_format, state_key,
                    pushed_format, pushed_bytes_digest, pushed_tag, skip_reason,
                    changed_on_server, last_error, captured_at, pushed_at, master_base";

/// A subquery finding an item row that still owes a restore to the plain
/// episode master of `episode_column`: drawn on that master, bytes sent, on
/// a connection whose push switch is on. Binds `true` twice. Served by
/// `idx_poster_overlay_item_state_entity` and the switch row's primary key.
fn pending_master_restore(episode_column: &str) -> String {
    format!(
        "SELECT 1 FROM poster_overlay_item_state i
           JOIN poster_overlay_push_connections pc ON pc.connection_id = i.connection_id
          WHERE i.entity_id = {episode_column} AND i.entity_kind = 'episode'
            AND i.master_base = {{}} AND i.pushed_bytes_digest IS NOT NULL
            AND pc.enabled = {{}}"
    )
}

fn media_facts_from_row(row: &SqlRow) -> AppResult<OverlayMediaFacts> {
    Ok(OverlayMediaFacts {
        video_width: row.opt_i64("video_width")?,
        video_height: row.opt_i64("video_height")?,
        parsed_resolution: row.opt_text("resolution")?,
        video_hdr_format: row.opt_text("video_hdr_format")?,
        audio_codec: row.opt_text("audio_codec")?,
        audio_profile: row.opt_text("audio_profile")?,
        audio_channels: row.opt_i64("audio_channels")?,
        edition: row.opt_text("edition")?,
        file_path: row.opt_text("file_path")?,
        video_codec: row.opt_text("video_codec")?,
        video_codec_parsed: row.opt_text("video_codec_parsed")?,
        source_type: row.opt_text("source_type")?,
        video_bit_depth: row.opt_i64("video_bit_depth")?,
        video_frame_rate: row.opt_text("video_frame_rate")?,
    })
}

fn non_negative(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

impl PosterOverlayStore {
    /// Marked rows matching `filter` (over alias `s`, binding `flags`), a
    /// page at a time in id order. Walks idx_poster_overlay_state_purge_marked;
    /// the rest are lookups by key per marked row.
    async fn list_marked(
        &self,
        filter: String,
        flags: &[bool],
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        let mut args = vec![SqlArg::Text(after_title_id.unwrap_or("").to_string())];
        args.extend(flags.iter().copied().map(SqlArg::Bool));
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(
            self.read(),
            &format!(
                "SELECT s.title_id FROM poster_overlay_state s
                  WHERE s.purge_marked_at IS NOT NULL AND s.title_id > {{}} AND {filter}
                  ORDER BY s.title_id LIMIT {{}}"
            ),
            &args,
        )
        .await?
        .iter()
        .map(|row| row.text("title_id"))
        .collect()
    }

    /// Run `sql` over `title_ids` in bind-safe chunks inside one
    /// transaction and collect the ids its `RETURNING title_id` gives back.
    /// `sql` holds `{ids}` and `{filter}`; `leading` binds come before the
    /// ids and `flags` after them.
    async fn returning_ids(
        &self,
        label: &'static str,
        title_ids: &[String],
        leading: &[SqlArg],
        sql: &str,
        filter: String,
        flags: &[bool],
    ) -> AppResult<Vec<String>> {
        if title_ids.is_empty() {
            return Ok(Vec::new());
        }
        let (ids, per_statement) = id_list_statements(
            title_ids,
            1,
            leading.len() + flags.len(),
            max_binds(&self.read()),
            ID_CHUNK,
        );
        let statements = ids
            .chunks(per_statement)
            .map(|chunk| {
                let mut args = leading.to_vec();
                args.extend(chunk.iter().cloned().map(SqlArg::Text));
                args.extend(flags.iter().copied().map(SqlArg::Bool));
                let sql = sql
                    .replace("{ids}", &bind_placeholders(chunk.len()))
                    .replace("{filter}", &filter);
                (sql, args)
            })
            .collect::<Vec<_>>();
        let statements = Arc::new(statements);
        SqlRuntime::run_in_transaction(&self.datastore, label, move |tx| {
            let statements = statements.clone();
            Box::pin(async move {
                let mut returned = Vec::new();
                for (sql, args) in statements.iter() {
                    for row in SqlRuntime::fetch_all(SqlExec::Tx(&mut *tx), sql, args).await? {
                        returned.push(row.text("title_id")?);
                    }
                }
                Ok(returned)
            })
        })
        .await
    }
}

#[async_trait]
impl PosterOverlayRepository for PosterOverlayStore {
    async fn get_settings(&self) -> AppResult<PosterOverlaySettings> {
        let row = SqlRuntime::fetch_optional(
            self.read(),
            "SELECT reconcile_interval_seconds, show_deletion_dates
               FROM poster_overlay_settings WHERE id = {}",
            &[SqlArg::Text(SETTINGS_ID.into())],
        )
        .await?;
        let Some(row) = row else {
            return Ok(PosterOverlaySettings::default());
        };
        let defaults = PosterOverlaySettings::default();
        Ok(PosterOverlaySettings {
            reconcile_interval_seconds: match non_negative(row.i64("reconcile_interval_seconds")?) {
                0 => defaults.reconcile_interval_seconds,
                seconds => seconds,
            },
            show_deletion_dates: row.bool("show_deletion_dates")?,
        })
    }

    async fn save_settings(&self, settings: &PosterOverlaySettings) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "save_poster_overlay_settings",
            "INSERT INTO poster_overlay_settings
                (id, reconcile_interval_seconds, show_deletion_dates, updated_at)
             VALUES ({}, {}, {}, {})
             ON CONFLICT (id) DO UPDATE SET
                reconcile_interval_seconds = excluded.reconcile_interval_seconds,
                show_deletion_dates = excluded.show_deletion_dates,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(SETTINGS_ID.into()),
                SqlArg::I64(i64::try_from(settings.reconcile_interval_seconds).unwrap_or(i64::MAX)),
                SqlArg::Bool(settings.show_deletion_dates),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn list_library_configs(&self) -> AppResult<Vec<PosterOverlayLibraryConfig>> {
        let rows = SqlRuntime::fetch_all(
            self.read(),
            "SELECT l.id, l.name, l.facet, pol.enabled, pol.episodes_enabled, pol.template_id,
                    pol.episode_template_id
               FROM libraries l
               LEFT JOIN poster_overlay_libraries pol ON pol.library_id = l.id
              ORDER BY l.facet, l.name, l.id",
            &[],
        )
        .await?;
        rows.iter()
            .map(|row| {
                Ok(PosterOverlayLibraryConfig {
                    library_id: row.text("id")?,
                    library_name: row.text("name")?,
                    facet: MediaFacet::from_stored(&row.text("facet")?),
                    enabled: row.opt_bool("enabled")?.unwrap_or(false),
                    episodes_enabled: row.opt_bool("episodes_enabled")?.unwrap_or(false),
                    template_id: row.opt_text("template_id")?,
                    episode_template_id: row.opt_text("episode_template_id")?,
                })
            })
            .collect()
    }

    async fn set_library_config(&self, update: &PosterOverlayLibraryUpdate<'_>) -> AppResult<()> {
        let PosterOverlayLibraryUpdate {
            library_id,
            enabled,
            episodes_enabled,
            template_id,
            episode_template_id,
        } = *update;
        let now = Utc::now();
        // In the same transaction, the library's poster rows are marked for
        // housekeeping when overlays go off, and unmarked when they come
        // back on, so the files are reused.
        let mark = if enabled {
            (
                "UPDATE poster_overlay_state SET purge_marked_at = NULL
                  WHERE purge_marked_at IS NOT NULL
                    AND title_id IN (SELECT id FROM titles WHERE library_id = {})"
                    .to_string(),
                vec![SqlArg::Text(library_id.to_string())],
            )
        } else {
            (
                "UPDATE poster_overlay_state SET purge_marked_at = {}
                  WHERE purge_marked_at IS NULL
                    AND title_id IN (SELECT id FROM titles WHERE library_id = {})"
                    .to_string(),
                vec![SqlArg::Timestamp(now), SqlArg::Text(library_id.to_string())],
            )
        };
        // The same for the library's episode masters and their copies, by
        // the episode switch: the library's titles through a
        // `titles(library_id, ...)` index, their episodes through
        // `idx_episodes_title`, and each master by its primary key.
        let library_episodes = "episode_id IN (
                SELECT e.id FROM titles t JOIN episodes e ON e.title_id = t.id
                 WHERE t.library_id = {})";
        let episode_mark = if episodes_enabled {
            (
                format!(
                    "UPDATE poster_overlay_episode_masters SET purge_marked_at = NULL
                      WHERE purge_marked_at IS NOT NULL AND {library_episodes}"
                ),
                vec![SqlArg::Text(library_id.to_string())],
            )
        } else {
            (
                format!(
                    "UPDATE poster_overlay_episode_masters SET purge_marked_at = {{}}
                      WHERE purge_marked_at IS NULL AND {library_episodes}"
                ),
                vec![SqlArg::Timestamp(now), SqlArg::Text(library_id.to_string())],
            )
        };
        // The episode template is written only when one is chosen; a new
        // row otherwise starts on the default one.
        let keeps_episode_template = episode_template_id.is_none();
        let upsert = format!(
            "INSERT INTO poster_overlay_libraries
                (library_id, enabled, episodes_enabled, template_id, episode_template_id,
                 updated_at)
             VALUES ({{}}, {{}}, {{}}, {{}}, {{}}, {{}})
             ON CONFLICT (library_id) DO UPDATE SET
                enabled = excluded.enabled,
                episodes_enabled = excluded.episodes_enabled,
                template_id = excluded.template_id,{episode_template}
                updated_at = excluded.updated_at",
            episode_template = if keeps_episode_template {
                ""
            } else {
                "\n                episode_template_id = excluded.episode_template_id,"
            },
        );
        self.write_all(
            "set_poster_overlay_library",
            vec![
                (
                    upsert,
                    vec![
                        SqlArg::Text(library_id.to_string()),
                        SqlArg::Bool(enabled),
                        SqlArg::Bool(episodes_enabled),
                        SqlArg::OptText(template_id.map(str::to_string)),
                        SqlArg::OptText(episode_template_id.flatten().map(str::to_string)),
                        SqlArg::Timestamp(now),
                    ],
                ),
                mark,
                episode_mark,
            ],
        )
        .await
    }

    async fn list_templates(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        let rows = SqlRuntime::fetch_all(
            self.read(),
            "SELECT id, name, svg, content_hash, shape, countdown_style, created_at, updated_at
               FROM poster_overlay_templates ORDER BY name, id",
            &[],
        )
        .await?;
        rows.iter().map(template_from_row).collect()
    }

    async fn list_template_summaries(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        let rows = SqlRuntime::fetch_all(
            self.read(),
            "SELECT id, name, '' AS svg, content_hash, shape, countdown_style, created_at,
                    updated_at
               FROM poster_overlay_templates ORDER BY name, id",
            &[],
        )
        .await?;
        rows.iter().map(template_from_row).collect()
    }

    async fn get_template_svgs(
        &self,
        template_ids: &[String],
    ) -> AppResult<HashMap<String, String>> {
        self.fetch_by_ids(
            "SELECT id, svg FROM poster_overlay_templates WHERE id IN ({ids})",
            &[],
            template_ids,
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("id")?, row.text("svg")?)))
        .collect()
    }

    async fn get_template_drawings(
        &self,
        template_ids: &[String],
    ) -> AppResult<HashMap<String, StoredTemplateDrawing>> {
        self.fetch_by_ids(
            "SELECT id, svg, countdown_style FROM poster_overlay_templates WHERE id IN ({ids})",
            &[],
            template_ids,
        )
        .await?
        .iter()
        .map(|row| {
            Ok((
                row.text("id")?,
                StoredTemplateDrawing {
                    svg: row.text("svg")?,
                    countdown_style: countdown_style(row.opt_text("countdown_style")?),
                },
            ))
        })
        .collect()
    }

    async fn list_template_countdown_styles(
        &self,
    ) -> AppResult<Vec<(String, OverlayTemplateShape, PosterCountdownStyle)>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT id, shape, countdown_style FROM poster_overlay_templates",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok((
                row.text("id")?,
                template_shape(&row.text("shape")?)?,
                countdown_style(row.opt_text("countdown_style")?),
            ))
        })
        .collect()
    }

    async fn get_template(&self, template_id: &str) -> AppResult<Option<PosterOverlayTemplate>> {
        SqlRuntime::fetch_optional(
            self.read(),
            "SELECT id, name, svg, content_hash, shape, countdown_style, created_at, updated_at
               FROM poster_overlay_templates WHERE id = {}",
            &[SqlArg::Text(template_id.to_string())],
        )
        .await?
        .as_ref()
        .map(template_from_row)
        .transpose()
    }

    async fn save_template(&self, template: &PosterOverlayTemplate) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "save_poster_overlay_template",
            "INSERT INTO poster_overlay_templates
                (id, name, svg, content_hash, shape, countdown_style, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {}, {}, {})
             ON CONFLICT (id) DO UPDATE SET
                name = excluded.name,
                svg = excluded.svg,
                content_hash = excluded.content_hash,
                countdown_style = excluded.countdown_style,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(template.id.clone()),
                SqlArg::Text(template.name.clone()),
                SqlArg::Text(template.svg.clone()),
                SqlArg::Text(template.content_hash.clone()),
                SqlArg::Text(template.shape.as_str().to_string()),
                SqlArg::Text(template.countdown_style.as_str().to_string()),
                SqlArg::Timestamp(template.created_at),
                SqlArg::Timestamp(template.updated_at),
            ],
        )
        .await?;
        Ok(())
    }

    async fn delete_template(&self, template_id: &str) -> AppResult<bool> {
        // Libraries using it fall back to the default template of its
        // shape by foreign key (`ON DELETE SET NULL`).
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "delete_poster_overlay_template",
            "DELETE FROM poster_overlay_templates WHERE id = {}",
            vec![SqlArg::Text(template_id.to_string())],
        )
        .await?;
        Ok(rows > 0)
    }

    async fn load_inputs_many(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayInputs>> {
        // `(x.source || '')` keeps the source off any index: without
        // statistics SQLite otherwise walks every id of that source through
        // the source index for each title instead of the title's few rows.
        let titles = self
            .fetch_by_ids(
                "SELECT t.id, t.name, t.library_id, t.facet, t.content_status, t.poster_url,
                        (SELECT l.facet FROM libraries l WHERE l.id = t.library_id)
                            AS library_facet,
                        t.network, t.studio, t.language, t.country,
                        (SELECT labels FROM title_label_lists WHERE title_id = t.id) AS tags,
                        (SELECT MIN(x.external_id) FROM title_external_ids x
                          WHERE x.title_id = t.id AND (x.source || '') = 'tmdb') AS tmdb_id,
                        (SELECT MIN(x.external_id) FROM title_external_ids x
                          WHERE x.title_id = t.id AND (x.source || '') = 'tvdb') AS tvdb_id,
                        (SELECT MIN(x.external_id) FROM title_external_ids x
                          WHERE x.title_id = t.id AND (x.source || '') = 'imdb') AS imdb_id,
                        pol.enabled, pol.template_id, pol.episode_template_id, ti.source_url,
                        ti.source_etag
                   FROM titles t
                   LEFT JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                   LEFT JOIN title_images ti ON ti.title_id = t.id AND ti.kind = 'poster'
                  WHERE t.id IN ({ids})",
                &[],
                title_ids,
            )
            .await?;
        if titles.is_empty() {
            return Ok(Vec::new());
        }
        let found = titles
            .iter()
            .map(|row| row.text("id"))
            .collect::<AppResult<Vec<_>>>()?;
        let mut files: HashMap<String, Vec<OverlayMediaFacts>> = HashMap::new();
        for row in self
            .fetch_by_ids(
                "SELECT title_id, video_width, video_height, resolution, video_hdr_format,
                        audio_codec, audio_profile, audio_channels, edition, file_path,
                        video_codec, video_codec_parsed, source_type, video_bit_depth,
                        video_frame_rate
                   FROM media_files
                  WHERE title_id IN ({ids})
                  ORDER BY title_id, id",
                &[],
                &found,
            )
            .await?
        {
            files
                .entry(row.text("title_id")?)
                .or_default()
                .push(media_facts_from_row(&row)?);
        }
        let mut ratings = load_title_metadata_ratings(self.read(), &found).await?;
        // Genres only: the key and name, primary first. The tags' primary key
        // leads with `title_id`, so each title reads its own few rows.
        let mut genres: HashMap<String, Vec<OverlayGenre>> = HashMap::new();
        for row in self
            .fetch_by_ids(
                "SELECT title_id, tag_key, name
                   FROM title_metadata_tags
                  WHERE LOWER(tag_key) LIKE {} AND title_id IN ({ids})
                  ORDER BY title_id, sort_index, tag_key",
                &[SqlArg::Text("canonical:genre:%".to_string())],
                &found,
            )
            .await?
        {
            if let Some(genre) = OverlayGenre::from_tag(&row.text("tag_key")?, &row.text("name")?) {
                let known = genres.entry(row.text("title_id")?).or_default();
                if !known.iter().any(|existing| existing.token == genre.token) {
                    known.push(genre);
                }
            }
        }
        let mut title_facts = HashMap::new();
        for title in &titles {
            let mut facts = OverlayTitleFacts {
                network: title
                    .opt_text("network")?
                    .as_deref()
                    .and_then(OverlayName::from_name),
                studio: title
                    .opt_text("studio")?
                    .as_deref()
                    .and_then(OverlayName::from_name),
                original_language: title
                    .opt_text("language")?
                    .as_deref()
                    .and_then(overlay_code),
                country: title.opt_text("country")?.as_deref().and_then(overlay_code),
                ..OverlayTitleFacts::default()
            };
            // A series' network, then a movie's studio; its other production
            // companies follow below.
            for maker in [title.opt_text("network")?, title.opt_text("studio")?]
                .into_iter()
                .flatten()
            {
                facts.add_maker(&maker);
            }
            for label in title.json_as::<Vec<String>>("tags")?.unwrap_or_default() {
                facts.add_user_tag(&label);
            }
            title_facts.insert(title.text("id")?, facts);
        }
        // Certifications of the countries a template can name, in SMG's
        // order; the key leads with `title_id`.
        let mut countries = OverlayRatingCountry::ALL
            .into_iter()
            .map(|country| SqlArg::Text(country.code().to_string()))
            .collect::<Vec<_>>();
        countries.push(SqlArg::Text("UK".to_string()));
        let country_binds = vec!["{}"; countries.len()].join(", ");
        let mut last_rating: Option<(String, i64)> = None;
        for row in self
            .fetch_by_ids(
                &format!(
                    "SELECT title_id, sort_index, country, value
                       FROM title_content_certifications
                      WHERE country IN ({country_binds}) AND title_id IN ({{ids}})
                      ORDER BY title_id, sort_index, position"
                ),
                &countries,
                &found,
            )
            .await?
        {
            let certification = row.text("value")?;
            if certification.trim().is_empty() {
                continue;
            }
            // A rating shows its first certification that says something.
            let rating = (row.text("title_id")?, row.i64("sort_index")?);
            if last_rating.as_ref() == Some(&rating) {
                continue;
            }
            if let Some(facts) = title_facts.get_mut(&rating.0) {
                facts.add_certification(&row.text("country")?, &certification);
            }
            last_rating = Some(rating);
        }
        // A movie's production companies, in SMG's order; the key leads with
        // `title_id`.
        for (title_id, companies) in
            crate::media::title_production_companies::load_title_production_companies(
                self.read(),
                &found,
            )
            .await?
        {
            if let Some(facts) = title_facts.get_mut(&title_id) {
                for company in &companies {
                    facts.add_maker(company);
                }
            }
        }
        // Public lists the title is on now. A personal list is one member's
        // and stays off posters everyone sees.
        for row in self
            .fetch_by_ids(
                "SELECT m.title_id, s.name
                   FROM list_memberships m
                   JOIN list_subscriptions s ON s.id = m.subscription_id
                  WHERE s.scope = {} AND s.enabled = {} AND m.left_at IS NULL
                    AND m.title_id IN ({ids})
                  ORDER BY m.title_id, s.name, s.id",
                &[
                    SqlArg::Text(ListScope::Public.as_str().to_string()),
                    SqlArg::Bool(true),
                ],
                &found,
            )
            .await?
        {
            if let Some(facts) = title_facts.get_mut(&row.text("title_id")?) {
                facts.add_list(&row.text("name")?);
            }
        }
        // Keep the caller's order.
        let mut by_id = titles
            .into_iter()
            .map(|row| Ok((row.text("id")?, row)))
            .collect::<AppResult<HashMap<_, _>>>()?;
        title_ids
            .iter()
            .filter_map(|title_id| by_id.remove(title_id))
            .map(|title| {
                let title_id = title.text("id")?;
                Ok(PosterOverlayInputs {
                    title_facts: title_facts.remove(&title_id).unwrap_or_default(),
                    countdown: None,
                    library_id: title.opt_text("library_id")?,
                    overlay_enabled: title.opt_bool("enabled")?.unwrap_or(false),
                    template_id: title.opt_text("template_id")?,
                    episode_template_id: title.opt_text("episode_template_id")?,
                    poster_source_url: match title.opt_text("source_url")? {
                        Some(url) => Some(url),
                        // The image cache is empty after a restore until
                        // metadata refreshes it, and for titles whose artwork
                        // has not been cached yet; the title row still
                        // carries the upstream URL.
                        None => title
                            .opt_text("poster_url")?
                            .filter(|url| is_remote_url(url)),
                    },
                    poster_source_etag: title.opt_text("source_etag")?,
                    facet: title_facet(&title)?,
                    facet_unreadable: facet_unreadable(&title)?,
                    content_status: title.opt_text("content_status")?,
                    ratings: ratings
                        .remove(&title_id)
                        .map(|summary| summary.external_ratings)
                        .unwrap_or_default(),
                    genres: genres.remove(&title_id).unwrap_or_default(),
                    title_name: title.opt_text("name")?,
                    tmdb_id: title.opt_text("tmdb_id")?,
                    tvdb_id: title.opt_text("tvdb_id")?,
                    imdb_id: title.opt_text("imdb_id")?,
                    files: files.remove(&title_id).unwrap_or_default(),
                    title_id,
                })
            })
            .collect()
    }

    async fn load_inputs(&self, title_id: &str) -> AppResult<Option<PosterOverlayInputs>> {
        Ok(self
            .load_inputs_many(&[title_id.to_string()])
            .await?
            .into_iter()
            .next())
    }

    async fn load_badge_inputs_many(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PosterOverlayInputs>> {
        // The source stays off any index, as in `load_inputs_many`.
        let titles = self
            .fetch_by_ids(
                "SELECT t.id, t.library_id, t.facet,
                        (SELECT l.facet FROM libraries l WHERE l.id = t.library_id)
                            AS library_facet,
                        (SELECT MIN(x.external_id) FROM title_external_ids x
                          WHERE x.title_id = t.id AND (x.source || '') = 'tmdb') AS tmdb_id,
                        (SELECT MIN(x.external_id) FROM title_external_ids x
                          WHERE x.title_id = t.id AND (x.source || '') = 'tvdb') AS tvdb_id,
                        (SELECT MIN(x.external_id) FROM title_external_ids x
                          WHERE x.title_id = t.id AND (x.source || '') = 'imdb') AS imdb_id,
                        pol.enabled, pol.episode_template_id
                   FROM titles t
                   LEFT JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                  WHERE t.id IN ({ids})",
                &[],
                title_ids,
            )
            .await?;
        // Keep the caller's order.
        let mut by_id = titles
            .into_iter()
            .map(|row| Ok((row.text("id")?, row)))
            .collect::<AppResult<HashMap<_, _>>>()?;
        title_ids
            .iter()
            .filter_map(|title_id| by_id.remove(title_id))
            .map(|title| {
                Ok(PosterOverlayInputs {
                    title_id: title.text("id")?,
                    library_id: title.opt_text("library_id")?,
                    overlay_enabled: title.opt_bool("enabled")?.unwrap_or(false),
                    episode_template_id: title.opt_text("episode_template_id")?,
                    facet: title_facet(&title)?,
                    facet_unreadable: facet_unreadable(&title)?,
                    tmdb_id: title.opt_text("tmdb_id")?,
                    tvdb_id: title.opt_text("tvdb_id")?,
                    imdb_id: title.opt_text("imdb_id")?,
                    ..PosterOverlayInputs::default()
                })
            })
            .collect()
    }

    async fn has_unreadable_facets(&self) -> AppResult<bool> {
        Ok(
            SqlRuntime::fetch_optional(self.read(), UNREADABLE_FACET_EXISTS_SQL, &[])
                .await?
                .is_some(),
        )
    }

    async fn list_enabled_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        let facet_filter = worked_facet_filter(excluded_facets);
        // The CROSS JOIN keeps SQLite walking the titles' primary key in id
        // order, checking each title's library by its primary key, so a page
        // stops after `limit` rows. Joined the other way it reads every title
        // of the enabled libraries and sorts them for each page. Postgres
        // plans an explicit CROSS JOIN like any inner join.
        let sql = format!(
            "SELECT t.id
               FROM titles t
              CROSS JOIN poster_overlay_libraries pol
              WHERE pol.library_id = t.library_id
                AND pol.enabled = {{}} AND t.id > {{}}{facet_filter}
              ORDER BY t.id
              LIMIT {{}}"
        );
        let mut args = vec![
            SqlArg::Bool(true),
            SqlArg::Text(after_title_id.unwrap_or("").to_string()),
        ];
        args.extend(facet_args(excluded_facets));
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("id"))
            .collect()
    }

    async fn list_states(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayState>> {
        SqlRuntime::fetch_all(
            self.read(),
            &format!(
                "SELECT {STATE_COLUMNS} FROM poster_overlay_state
                  WHERE title_id > {{}} ORDER BY title_id LIMIT {{}}"
            ),
            &[
                SqlArg::Text(after_title_id.unwrap_or("").to_string()),
                SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
            ],
        )
        .await?
        .iter()
        .map(state_from_row)
        .collect()
    }

    async fn list_titles_to_unpresent(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT s.title_id, s.output_hash
               FROM poster_overlay_state s
               JOIN titles t ON t.id = s.title_id
               LEFT JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
              WHERE s.title_id > {}
                AND s.output_hash IS NOT NULL
                AND (pol.enabled IS NULL OR pol.enabled = {})
                AND NOT (s.countdown_only = {} AND s.served_countdown = {})
                AND t.poster_local_path = '/images/titles/' || s.title_id
                        || '/poster/w250?v=' || substr(s.output_hash, 1, 16)
              ORDER BY s.title_id
              LIMIT {}",
            &[
                SqlArg::Text(after_title_id.unwrap_or("").to_string()),
                SqlArg::Bool(false),
                SqlArg::Bool(true),
                SqlArg::Bool(true),
                SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
            ],
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("title_id")?, row.text("output_hash")?)))
        .collect()
    }

    async fn list_countdown_only_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        // Walks idx_poster_overlay_state_countdown_only (countdown_only,
        // title_id); the library check is a primary-key lookup per row.
        let (join, filter) = if library_id.is_some() {
            (
                " JOIN titles t ON t.id = s.title_id",
                " AND t.library_id = {}",
            )
        } else {
            ("", "")
        };
        let sql = format!(
            "SELECT s.title_id
               FROM poster_overlay_state s{join}
              WHERE s.countdown_only = {{}} AND s.title_id > {{}}{filter}
              ORDER BY s.title_id
              LIMIT {{}}"
        );
        let mut args = vec![
            SqlArg::Bool(true),
            SqlArg::Text(after_title_id.unwrap_or("").to_string()),
        ];
        if let Some(library_id) = library_id {
            args.push(SqlArg::Text(library_id.to_string()));
        }
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("title_id"))
            .collect()
    }

    async fn list_countdown_served_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        // Walks idx_poster_overlay_state_served_countdown (served_countdown,
        // title_id); the library and facet checks are a primary-key lookup
        // per row. The CROSS JOIN keeps SQLite on that index, as for pushed
        // copies.
        let sql = format!(
            "SELECT s.title_id
               FROM poster_overlay_state s
              CROSS JOIN titles t
              WHERE t.id = s.title_id
                AND s.served_countdown = {{}}
                AND s.title_id > {{}}
                AND t.library_id = {{}}{}
              ORDER BY s.title_id
              LIMIT {{}}",
            worked_facet_filter(excluded_facets)
        );
        let args = countdown_walk_args(library_id, after_title_id, limit, excluded_facets);
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("title_id"))
            .collect()
    }

    async fn list_countdown_episode_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        // Walks idx_poster_overlay_episode_masters_render_countdown
        // (render_countdown, title_id); the GROUP BY folds a title's episodes
        // on that order without a sort, and the library and facet checks are
        // a primary-key lookup per row, as for pushed copies.
        let sql = format!(
            "SELECT m.title_id
               FROM poster_overlay_episode_masters m
              CROSS JOIN titles t
              WHERE t.id = m.title_id
                AND m.render_countdown = {{}}
                AND m.title_id > {{}}
                AND t.library_id = {{}}{}
              GROUP BY m.title_id
              ORDER BY m.title_id
              LIMIT {{}}",
            worked_facet_filter(excluded_facets)
        );
        let args = countdown_walk_args(library_id, after_title_id, limit, excluded_facets);
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("title_id"))
            .collect()
    }

    async fn list_frozen_countdown_title_ids(
        &self,
        frozen_facets: &[MediaFacet],
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        if frozen_facets.is_empty() {
            return Ok(Vec::new());
        }
        // Three walks, each on its flag's index in title order from the
        // keyset and stopped after `limit` titles, with the facet checked by
        // the title's primary key: the stored copies showing a countdown,
        // the countdown-only states, and the episode overlays showing one.
        // Only titles still carrying a countdown have a flag set, so a facet
        // already brought back reads nothing of its own.
        let facets = bind_placeholders(frozen_facets.len());
        let walk = |table: &str, alias: &str, flag: &str, group: &str| {
            format!(
                "SELECT {alias}.title_id
                   FROM {table} {alias}
                  CROSS JOIN titles t
                  WHERE t.id = {alias}.title_id
                    AND {alias}.{flag} = {{}}
                    AND {alias}.title_id > {{}}
                    AND t.facet IN ({facets}){group}
                  ORDER BY {alias}.title_id
                  LIMIT {{}}"
            )
        };
        let sql = format!(
            "SELECT title_id FROM ({served}) served
             UNION SELECT title_id FROM ({alone}) alone
             UNION SELECT title_id FROM ({episodes}) episodes
             ORDER BY title_id
             LIMIT {{}}",
            served = walk("poster_overlay_state", "s", "served_countdown", ""),
            alone = walk("poster_overlay_state", "s", "countdown_only", ""),
            episodes = walk(
                "poster_overlay_episode_masters",
                "m",
                "render_countdown",
                "\n                  GROUP BY m.title_id"
            ),
        );
        let limit = SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX));
        let mut args = Vec::new();
        for _ in 0..3 {
            args.push(SqlArg::Bool(true));
            args.push(SqlArg::Text(after_title_id.unwrap_or("").to_string()));
            args.extend(facet_args(frozen_facets));
            args.push(limit.clone());
        }
        args.push(limit);
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("title_id"))
            .collect()
    }

    async fn list_countdown_pushed_title_ids(
        &self,
        library_id: &str,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        // Walks idx_poster_overlay_push_state_countdown (pushed_countdown,
        // title_id): the rows whose last upload carried a countdown, in
        // title order from the keyset. The CROSS JOIN keeps SQLite on that
        // index, checking each title's library by its primary key, and the
        // GROUP BY folds a title's connections on that order without a sort,
        // so a page stops after `limit` titles. Joined the other way it reads
        // every title of the library and sorts them for each page. Postgres
        // plans an explicit CROSS JOIN like any inner join.
        let sql = "SELECT p.title_id
                     FROM poster_overlay_push_state p
                    CROSS JOIN titles t
                    WHERE t.id = p.title_id
                      AND p.pushed_countdown = {}
                      AND p.title_id > {}
                      AND t.library_id = {}
                    GROUP BY p.title_id
                    ORDER BY p.title_id
                    LIMIT {}";
        let args = [
            SqlArg::Bool(true),
            SqlArg::Text(after_title_id.unwrap_or("").to_string()),
            SqlArg::Text(library_id.to_string()),
            SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
        ];
        SqlRuntime::fetch_all(self.read(), sql, &args)
            .await?
            .iter()
            .map(|row| row.text("title_id"))
            .collect()
    }

    async fn preview_posters(
        &self,
        facet: Option<&str>,
        title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>> {
        let decode = |rows: Vec<SqlRow>| {
            rows.iter()
                .map(|row| {
                    Ok(PosterOverlayPreviewPoster {
                        title_id: row.text("id")?,
                        name: row.text("name")?,
                        poster_url: None,
                    })
                })
                .collect::<AppResult<Vec<_>>>()
        };
        if let Some(title_id) = title_id {
            let pinned = decode(
                SqlRuntime::fetch_all(
                    self.read(),
                    &format!(
                        "SELECT t.id, t.name
                           FROM titles t
                           JOIN poster_overlay_state s ON s.title_id = t.id
                          WHERE t.id = {{}} AND s.original_path IS NOT NULL
                            AND {READABLE_TITLE_FACET_SQL}"
                    ),
                    &[SqlArg::Text(title_id.to_string())],
                )
                .await?,
            )?;
            if !pinned.is_empty() {
                return Ok(pinned);
            }
        }
        // A random point in the id space, then the next titles from there
        // along the primary key, wrapping round to the start: each pick
        // reads about `limit` rows however many titles there are. Title ids
        // are random UUIDs, so every title is about as likely to be picked.
        let facet = facet.unwrap_or("").to_string();
        let pivot = uuid::Uuid::new_v4().to_string();
        let mut picked = Vec::new();
        for side in [">=", "<"] {
            let wanted = limit.saturating_sub(picked.len());
            if wanted == 0 {
                break;
            }
            let sql = format!(
                "SELECT t.id, t.name
                   FROM poster_overlay_state s
                   JOIN titles t ON t.id = s.title_id
                  WHERE s.title_id {side} {{}}
                    AND s.original_path IS NOT NULL
                    AND ({{}} = '' OR t.facet = {{}})
                    AND {READABLE_TITLE_FACET_SQL}
                  ORDER BY s.title_id
                  LIMIT {{}}"
            );
            picked.extend(decode(
                SqlRuntime::fetch_all(
                    self.read(),
                    &sql,
                    &[
                        SqlArg::Text(pivot.clone()),
                        SqlArg::Text(facet.clone()),
                        SqlArg::Text(facet.clone()),
                        SqlArg::I64(i64::try_from(wanted).unwrap_or(i64::MAX)),
                    ],
                )
                .await?,
            )?);
        }
        Ok(picked)
    }

    async fn preview_episode_masters(
        &self,
        facet: Option<&str>,
        episode_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<EpisodePreviewMaster>> {
        let decode = |rows: Vec<SqlRow>| {
            rows.iter()
                .map(|row| {
                    Ok(EpisodePreviewMaster {
                        episode_id: row.text("episode_id")?,
                        title_id: row.text("title_id")?,
                        name: episode_preview_name(
                            &row.text("name")?,
                            row.opt_text("season_number")?.as_deref(),
                            row.opt_text("episode_number")?.as_deref(),
                        ),
                    })
                })
                .collect::<AppResult<Vec<_>>>()
        };
        // Each master by its primary key, its episode and title by theirs.
        let columns = "em.episode_id, em.title_id, t.name, e.season_number, e.episode_number";
        let joins = "FROM poster_overlay_episode_masters em
                     JOIN episodes e ON e.id = em.episode_id
                     JOIN titles t ON t.id = em.title_id";
        let ready = "em.master_state = 'ready' AND em.master_digest IS NOT NULL
                     AND em.purge_marked_at IS NULL";
        if let Some(episode_id) = episode_id {
            let pinned = decode(
                SqlRuntime::fetch_all(
                    self.read(),
                    &format!(
                        "SELECT {columns} {joins} WHERE em.episode_id = {{}} AND {ready}
                                AND {READABLE_TITLE_FACET_SQL}"
                    ),
                    &[SqlArg::Text(episode_id.to_string())],
                )
                .await?,
            )?;
            if !pinned.is_empty() {
                return Ok(pinned);
            }
        }
        // The same random walk along the primary key as `preview_posters`.
        let facet = facet.unwrap_or("").to_string();
        let pivot = uuid::Uuid::new_v4().to_string();
        let mut picked = Vec::new();
        for side in [">=", "<"] {
            let wanted = limit.saturating_sub(picked.len());
            if wanted == 0 {
                break;
            }
            let sql = format!(
                "SELECT {columns} {joins}
                  WHERE em.episode_id {side} {{}} AND {ready}
                    AND ({{}} = '' OR t.facet = {{}})
                    AND {READABLE_TITLE_FACET_SQL}
                  ORDER BY em.episode_id
                  LIMIT {{}}"
            );
            picked.extend(decode(
                SqlRuntime::fetch_all(
                    self.read(),
                    &sql,
                    &[
                        SqlArg::Text(pivot.clone()),
                        SqlArg::Text(facet.clone()),
                        SqlArg::Text(facet.clone()),
                        SqlArg::I64(i64::try_from(wanted).unwrap_or(i64::MAX)),
                    ],
                )
                .await?,
            )?);
        }
        Ok(picked)
    }

    async fn preview_library_posters(
        &self,
        facet: Option<&str>,
        title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>> {
        let base_path = crate::title_images::normalized_base_path();
        let decode = |rows: Vec<SqlRow>| {
            rows.iter()
                .map(|row| {
                    // Scryer's own copy when it has one, else the upstream
                    // poster, as titles are shown everywhere else.
                    let poster_url = match row.opt_text("poster_local_path")? {
                        Some(local_path) => format!("{base_path}{local_path}"),
                        None => row.text("poster_url")?,
                    };
                    Ok(PosterOverlayPreviewPoster {
                        title_id: row.text("id")?,
                        name: row.text("name")?,
                        poster_url: Some(poster_url),
                    })
                })
                .collect::<AppResult<Vec<_>>>()
        };
        let facet = facet.unwrap_or("").to_string();
        if let Some(title_id) = title_id {
            let pinned = decode(
                SqlRuntime::fetch_all(
                    self.read(),
                    &format!(
                        "SELECT t.id, t.name, t.poster_local_path, t.poster_url
                           FROM titles t
                          WHERE t.id = {{}}
                            AND (t.poster_local_path IS NOT NULL
                                 OR COALESCE(t.poster_url, '') <> '')
                            AND {READABLE_TITLE_FACET_SQL}"
                    ),
                    &[SqlArg::Text(title_id.to_string())],
                )
                .await?,
            )?;
            if !pinned.is_empty() {
                return Ok(pinned);
            }
        }
        // The same random walk along the primary key as `preview_posters`.
        let pivot = uuid::Uuid::new_v4().to_string();
        let mut picked = Vec::new();
        for side in [">=", "<"] {
            let wanted = limit.saturating_sub(picked.len());
            if wanted == 0 {
                break;
            }
            let sql = format!(
                "SELECT t.id, t.name, t.poster_local_path, t.poster_url
                   FROM titles t
                  WHERE t.id {side} {{}}
                    AND (t.poster_local_path IS NOT NULL
                         OR COALESCE(t.poster_url, '') <> '')
                    AND ({{}} = '' OR t.facet = {{}})
                    AND {READABLE_TITLE_FACET_SQL}
                  ORDER BY t.id
                  LIMIT {{}}"
            );
            picked.extend(decode(
                SqlRuntime::fetch_all(
                    self.read(),
                    &sql,
                    &[
                        SqlArg::Text(pivot.clone()),
                        SqlArg::Text(facet.clone()),
                        SqlArg::Text(facet.clone()),
                        SqlArg::I64(i64::try_from(wanted).unwrap_or(i64::MAX)),
                    ],
                )
                .await?,
            )?);
        }
        Ok(picked)
    }

    async fn get_states(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayState>> {
        self.fetch_by_ids(
            &format!(
                "SELECT {STATE_COLUMNS} FROM poster_overlay_state WHERE title_id IN ({{ids}})"
            ),
            &[],
            title_ids,
        )
        .await?
        .iter()
        .map(state_from_row)
        .collect()
    }

    async fn save_states(
        &self,
        states: &[PosterOverlayState],
        presented: &[(String, String)],
    ) -> AppResult<()> {
        if states.is_empty() && presented.is_empty() {
            return Ok(());
        }
        let now = Utc::now();
        // A title saved twice is written once, as its last state, as one
        // statement each in order would leave it; one statement may not
        // touch a row twice.
        let states = last_per_key(states, |state| state.title_id.as_str());
        let presented = last_per_key(presented, |(title_id, _)| title_id.as_str());
        let state_rows: Vec<Vec<SqlArg>> = states
            .iter()
            .map(|state| {
                vec![
                    SqlArg::Text(state.title_id.clone()),
                    SqlArg::OptText(state.original_path.clone()),
                    SqlArg::OptText(state.original_hash.clone()),
                    SqlArg::OptText(state.source_identity.clone()),
                    SqlArg::OptText(state.input_hash.clone()),
                    SqlArg::OptText(state.output_hash.clone()),
                    SqlArg::OptText(state.template_version.clone()),
                    SqlArg::OptText(state.fields_json.clone()),
                    SqlArg::OptTimestamp(state.rendered_at),
                    SqlArg::OptText(state.last_error.clone()),
                    SqlArg::Bool(state.countdown_only),
                    SqlArg::Bool(serves_countdown(state)),
                    SqlArg::Timestamp(now),
                ]
            })
            .collect();
        let presented_rows: Vec<Vec<SqlArg>> = presented
            .iter()
            .map(|(title_id, version)| {
                vec![
                    SqlArg::Text(title_id.clone()),
                    SqlArg::Text(overlay_poster_path(title_id, version)),
                ]
            })
            .collect();
        let rows = Arc::new((state_rows, presented_rows));
        SqlRuntime::run_in_transaction(&self.datastore, "save_poster_overlay_states", move |tx| {
            let rows = rows.clone();
            Box::pin(async move {
                let (state_rows, presented_rows) = rows.as_ref();
                // A title deleted in the meantime is skipped. A row first
                // written while its library has overlays off is marked for
                // housekeeping; an existing row keeps its mark, which only the
                // library switch changes.
                SqlRuntime::execute_batch_insert(
                    &mut *tx,
                    "WITH v (title_id, original_path, original_hash, source_identity, input_hash,
                             output_hash, template_version, fields_json, rendered_at, last_error,
                             countdown_only, served_countdown, updated_at) AS (",
                    13,
                    state_rows.clone(),
                    ") INSERT INTO poster_overlay_state
                        (title_id, original_path, original_hash, source_identity, input_hash,
                         output_hash, template_version, fields_json, rendered_at, last_error,
                         countdown_only, served_countdown, updated_at, purge_marked_at)
                     SELECT v.title_id, v.original_path, v.original_hash, v.source_identity,
                            v.input_hash, v.output_hash, v.template_version, v.fields_json,
                            v.rendered_at, v.last_error, v.countdown_only, v.served_countdown,
                            v.updated_at,
                            CASE WHEN EXISTS (
                                SELECT 1 FROM titles t
                                  JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                                 WHERE t.id = v.title_id AND pol.enabled = TRUE)
                                 THEN NULL ELSE v.updated_at END
                       FROM v
                      WHERE EXISTS (SELECT 1 FROM titles WHERE id = v.title_id)
                     ON CONFLICT (title_id) DO UPDATE SET
                        original_path = excluded.original_path,
                        original_hash = excluded.original_hash,
                        source_identity = excluded.source_identity,
                        input_hash = excluded.input_hash,
                        output_hash = excluded.output_hash,
                        template_version = excluded.template_version,
                        fields_json = excluded.fields_json,
                        rendered_at = excluded.rendered_at,
                        last_error = excluded.last_error,
                        countdown_only = excluded.countdown_only,
                        served_countdown = excluded.served_countdown,
                        updated_at = excluded.updated_at",
                )
                .await?;
                SqlRuntime::execute_batch_insert(
                    tx,
                    "WITH p (id, poster_local_path) AS (",
                    2,
                    presented_rows.clone(),
                    ") UPDATE titles SET poster_local_path = p.poster_local_path
                       FROM p WHERE titles.id = p.id",
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn delete_states(&self, title_ids: &[String]) -> AppResult<()> {
        let statements = self.delete_by_ids(
            "DELETE FROM poster_overlay_state WHERE title_id IN ({ids})",
            title_ids,
        );
        self.write_all("delete_poster_overlay_states", statements)
            .await
    }

    async fn list_purgeable_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        self.list_marked(removable("s"), &[true, false], after_title_id, limit)
            .await
    }

    async fn purge_marked_states(&self, title_ids: &[String]) -> AppResult<Vec<String>> {
        // The conditions are checked again as each row goes, so a library
        // turned back on, a countdown or a push recorded since the read
        // keeps it.
        self.returning_ids(
            "purge_poster_overlay_states",
            title_ids,
            &[],
            "DELETE FROM poster_overlay_state WHERE title_id IN ({ids}) AND {filter}
             RETURNING title_id",
            removable("poster_overlay_state"),
            &[true, false],
        )
        .await
    }

    async fn list_marked_countdown_overlays(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        self.list_marked(clearable("s"), &[true, true, false], after_title_id, limit)
            .await
    }

    async fn clear_marked_countdown_overlays(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        self.returning_ids(
            "clear_marked_countdown_overlays",
            title_ids,
            &[SqlArg::Bool(false), SqlArg::Timestamp(Utc::now())],
            "UPDATE poster_overlay_state
                SET input_hash = NULL, output_hash = NULL, template_version = NULL,
                    fields_json = NULL, rendered_at = NULL, served_countdown = {},
                    updated_at = {}
              WHERE title_id IN ({ids}) AND {filter}
              RETURNING title_id",
            clearable("poster_overlay_state"),
            &[true, true, false],
        )
        .await
    }

    async fn status_counts(&self) -> AppResult<PosterOverlayStatusCounts> {
        let row = SqlRuntime::fetch_optional(
            self.read(),
            "SELECT COUNT(t.id) AS enabled_titles,
                    COUNT(s.output_hash) AS rendered,
                    COUNT(s.last_error) AS failed,
                    COALESCE(SUM(CASE
                        WHEN NOT EXISTS (
                            SELECT 1 FROM title_images ti
                             WHERE ti.title_id = t.id AND ti.kind = 'poster'
                               AND ti.source_url IS NOT NULL
                        )
                        AND (t.poster_url IS NULL
                             OR (t.poster_url NOT LIKE 'https://%' AND t.poster_url NOT LIKE 'http://%'))
                        THEN 1 ELSE 0 END), 0) AS no_artwork
               FROM titles t
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
               LEFT JOIN poster_overlay_state s ON s.title_id = t.id
              WHERE pol.enabled = {}",
            &[SqlArg::Bool(true)],
        )
        .await?;
        let Some(row) = row else {
            return Ok(PosterOverlayStatusCounts::default());
        };
        Ok(PosterOverlayStatusCounts {
            enabled_titles: row.i64("enabled_titles")?,
            rendered: row.i64("rendered")?,
            failed: row.i64("failed")?,
            no_artwork: row.i64("no_artwork")?,
        })
    }

    async fn count_library_titles(&self, library_id: &str) -> AppResult<u64> {
        // Served by the `titles(library_id, ...)` indexes.
        let row = SqlRuntime::fetch_optional(
            self.read(),
            "SELECT COUNT(*) AS items FROM titles WHERE library_id = {}",
            &[SqlArg::Text(library_id.to_string())],
        )
        .await?;
        Ok(match row {
            Some(row) => non_negative(row.i64("items")?),
            None => 0,
        })
    }

    async fn count_library_episodes_with_file(&self, library_id: &str) -> AppResult<u64> {
        // Titles through a `titles(library_id, ...)` index, their episodes
        // through `idx_episodes_title`, and the file check through
        // `idx_file_episode_map_episode`. An episode with several files
        // counts once.
        let row = SqlRuntime::fetch_optional(
            self.read(),
            "SELECT COUNT(*) AS items
               FROM titles t
               JOIN episodes e ON e.title_id = t.id
              WHERE t.library_id = {}
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
                )",
            &[SqlArg::Text(library_id.to_string())],
        )
        .await?;
        Ok(match row {
            Some(row) => non_negative(row.i64("items")?),
            None => 0,
        })
    }

    async fn list_episode_master_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
        library_id: Option<&str>,
    ) -> AppResult<Vec<String>> {
        // The library is compared as an expression so the walk stays on the
        // primary key: a `titles(library_id, ...)` index would read the
        // library in name order and sort it again for every page.
        let library_filter = if library_id.is_some() {
            " AND COALESCE(t.library_id, '') = {}"
        } else {
            ""
        };
        let facet_filter = worked_facet_filter(excluded_facets);
        // Planned like `list_enabled_title_ids`: the titles' primary key in
        // id order, each title's library checked by its primary key. One
        // library's titles are found on the same walk; no sort either way.
        let sql = format!(
            "SELECT t.id
               FROM titles t
              CROSS JOIN poster_overlay_libraries pol
              WHERE pol.library_id = t.library_id
                AND pol.episodes_enabled = {{}} AND t.id > {{}}{library_filter}{facet_filter}
              ORDER BY t.id
              LIMIT {{}}"
        );
        let mut args = vec![
            SqlArg::Bool(true),
            SqlArg::Text(after_title_id.unwrap_or("").to_string()),
        ];
        args.extend(library_id.map(|id| SqlArg::Text(id.to_string())));
        args.extend(facet_args(excluded_facets));
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("id"))
            .collect()
    }

    async fn list_episode_master_candidates(
        &self,
        title_ids: &[String],
        excluded_facets: &[MediaFacet],
        now: chrono::DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<EpisodeMasterCandidate>> {
        let facet_filter = worked_facet_filter(excluded_facets);
        // Each title and its library row by primary key, the titles'
        // episodes through `idx_episodes_title`, each one's master row by
        // its primary key, and the file check through
        // `idx_file_episode_map_episode`. The sort covers the episodes of one
        // page of titles only.
        let mut candidates = Vec::new();
        for chunk in title_ids.chunks(ID_CHUNK) {
            if candidates.len() >= limit {
                break;
            }
            let remaining = limit - candidates.len();
            let sql = format!(
                "SELECT e.id AS episode_id, e.title_id, e.image_url, em.failure_count
                   FROM titles t
                   JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                   JOIN episodes e ON e.title_id = t.id
                   LEFT JOIN poster_overlay_episode_masters em ON em.episode_id = e.id
                  WHERE t.id IN ({})
                    AND pol.episodes_enabled = {{}}{facet_filter}
                    AND e.image_url IS NOT NULL AND e.image_url <> ''
                    AND (em.episode_id IS NULL
                         OR (em.master_state = 'failed' AND em.retry_after <= {{}}))
                    AND EXISTS (
                        SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
                    )
                  ORDER BY e.title_id, e.id
                  LIMIT {{}}",
                bind_placeholders(chunk.len())
            );
            let mut args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
            args.push(SqlArg::Bool(true));
            args.extend(facet_args(excluded_facets));
            args.push(SqlArg::Timestamp(now));
            args.push(SqlArg::I64(i64::try_from(remaining).unwrap_or(i64::MAX)));
            for row in SqlRuntime::fetch_all(self.read(), &sql, &args).await? {
                candidates.push(EpisodeMasterCandidate {
                    episode_id: row.text("episode_id")?,
                    title_id: row.text("title_id")?,
                    image_url: row.text("image_url")?,
                    failure_count: row
                        .opt_i64("failure_count")?
                        .map(non_negative)
                        .map(|count| u32::try_from(count).unwrap_or(u32::MAX))
                        .unwrap_or(0),
                });
            }
        }
        Ok(candidates)
    }

    async fn list_due_episode_master_retries(
        &self,
        after: Option<&(chrono::DateTime<Utc>, String)>,
        excluded_facets: &[MediaFacet],
        now: chrono::DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<EpisodeMasterDueRetry>> {
        let facet_filter = worked_facet_filter(excluded_facets);
        let after_filter = if after.is_some() {
            " AND (em.retry_after, em.episode_id) > ({}, {})"
        } else {
            ""
        };
        // Failed rows that are due, in `idx_poster_overlay_episode_masters_retry`
        // order, so no sort; each one's episode, title and library row by
        // primary key and the file check through
        // `idx_file_episode_map_episode`. With nothing due the range is
        // empty and no row is read.
        let sql = format!(
            "SELECT em.episode_id, e.title_id, e.image_url, em.failure_count, em.retry_after
               FROM poster_overlay_episode_masters em
               JOIN episodes e ON e.id = em.episode_id
               JOIN titles t ON t.id = e.title_id
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
              WHERE em.master_state = 'failed' AND em.retry_after <= {{}}{after_filter}
                AND pol.episodes_enabled = {{}}{facet_filter}
                AND e.image_url IS NOT NULL AND e.image_url <> ''
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
                )
              ORDER BY em.retry_after, em.episode_id
              LIMIT {{}}"
        );
        let mut args = vec![SqlArg::Timestamp(now)];
        if let Some((retry_after, episode_id)) = after {
            args.push(SqlArg::Timestamp(*retry_after));
            args.push(SqlArg::Text(episode_id.clone()));
        }
        args.push(SqlArg::Bool(true));
        args.extend(facet_args(excluded_facets));
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(EpisodeMasterDueRetry {
                    candidate: EpisodeMasterCandidate {
                        episode_id: row.text("episode_id")?,
                        title_id: row.text("title_id")?,
                        image_url: row.text("image_url")?,
                        failure_count: u32::try_from(non_negative(row.i64("failure_count")?))
                            .unwrap_or(u32::MAX),
                    },
                    retry_after: row.timestamp("retry_after")?,
                })
            })
            .collect()
    }

    async fn save_episode_master_fetches(&self, fetches: &[EpisodeMasterFetch]) -> AppResult<()> {
        let statements = fetches
            .iter()
            .map(|fetch| {
                let (state, master, small, fetched_at, reason, failures, retry_after) =
                    match &fetch.outcome {
                        EpisodeMasterOutcome::Ready { master, small } => (
                            EpisodeMasterState::Ready,
                            Some(master),
                            Some(small),
                            Some(fetch.at),
                            None,
                            0,
                            None,
                        ),
                        EpisodeMasterOutcome::Failed {
                            reason,
                            retry_after,
                        } => (
                            EpisodeMasterState::Failed,
                            None,
                            None,
                            None,
                            Some(reason.clone()),
                            1,
                            Some(*retry_after),
                        ),
                    };
                (
                    // An episode deleted in the meantime is skipped. A
                    // failure never replaces a ready master; a failure after
                    // a failure counts up. A new master drops the overlay
                    // drawn on the old one, so the plain master is served
                    // until the overlay is drawn again. A row written while
                    // the library's episode switch is off is marked for
                    // housekeeping, the same as the rows the switch-off
                    // marked; the title and its library row are read by
                    // primary key.
                    "INSERT INTO poster_overlay_episode_masters
                        (episode_id, title_id, master_state, source_identity,
                         master_width, master_height, master_digest,
                         small_width, small_height, small_digest,
                         fetched_at, failure_reason, failure_count, retry_after, updated_at,
                         purge_marked_at)
                     SELECT {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {},
                            CASE WHEN EXISTS (
                                SELECT 1 FROM titles t
                                  JOIN poster_overlay_libraries pol
                                    ON pol.library_id = t.library_id
                                 WHERE t.id = {} AND pol.episodes_enabled = {}
                            ) THEN NULL ELSE {} END
                      WHERE EXISTS (SELECT 1 FROM episodes WHERE id = {})
                     ON CONFLICT (episode_id) DO UPDATE SET
                        render_input_hash = CASE
                            WHEN poster_overlay_episode_masters.master_digest
                                 = excluded.master_digest
                            THEN poster_overlay_episode_masters.render_input_hash END,
                        render_output_digest = CASE
                            WHEN poster_overlay_episode_masters.master_digest
                                 = excluded.master_digest
                            THEN poster_overlay_episode_masters.render_output_digest END,
                        rendered_at = CASE
                            WHEN poster_overlay_episode_masters.master_digest
                                 = excluded.master_digest
                            THEN poster_overlay_episode_masters.rendered_at END,
                        render_countdown = CASE
                            WHEN poster_overlay_episode_masters.master_digest
                                 = excluded.master_digest
                            THEN poster_overlay_episode_masters.render_countdown
                            ELSE {} END,
                        purge_marked_at = CASE
                            WHEN excluded.purge_marked_at IS NULL THEN NULL
                            ELSE COALESCE(poster_overlay_episode_masters.purge_marked_at,
                                          excluded.purge_marked_at) END,
                        title_id = excluded.title_id,
                        master_state = excluded.master_state,
                        source_identity = excluded.source_identity,
                        master_width = excluded.master_width,
                        master_height = excluded.master_height,
                        master_digest = excluded.master_digest,
                        small_width = excluded.small_width,
                        small_height = excluded.small_height,
                        small_digest = excluded.small_digest,
                        fetched_at = excluded.fetched_at,
                        failure_reason = excluded.failure_reason,
                        failure_count = CASE
                            WHEN excluded.master_state = 'failed'
                            THEN poster_overlay_episode_masters.failure_count + 1
                            ELSE 0 END,
                        retry_after = excluded.retry_after,
                        updated_at = excluded.updated_at
                      WHERE poster_overlay_episode_masters.master_state <> 'ready'
                         OR excluded.master_state = 'ready'"
                        .to_string(),
                    vec![
                        SqlArg::Text(fetch.episode_id.clone()),
                        SqlArg::Text(fetch.title_id.clone()),
                        SqlArg::Text(state.as_str().to_string()),
                        SqlArg::Text(fetch.source_identity.clone()),
                        SqlArg::OptI64(master.map(|image| i64::from(image.width))),
                        SqlArg::OptI64(master.map(|image| i64::from(image.height))),
                        SqlArg::OptText(master.map(|image| image.digest.clone())),
                        SqlArg::OptI64(small.map(|image| i64::from(image.width))),
                        SqlArg::OptI64(small.map(|image| i64::from(image.height))),
                        SqlArg::OptText(small.map(|image| image.digest.clone())),
                        SqlArg::OptTimestamp(fetched_at),
                        SqlArg::OptText(reason),
                        SqlArg::I64(failures),
                        SqlArg::OptTimestamp(retry_after),
                        SqlArg::Timestamp(fetch.at),
                        SqlArg::Text(fetch.title_id.clone()),
                        SqlArg::Bool(true),
                        SqlArg::Timestamp(fetch.at),
                        SqlArg::Text(fetch.episode_id.clone()),
                        SqlArg::Bool(false),
                    ],
                )
            })
            .collect();
        self.write_all("save_episode_master_fetches", statements)
            .await
    }

    async fn list_episode_overlay_candidates(
        &self,
        title_ids: &[String],
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<EpisodeOverlayCandidate>> {
        let facet_filter = worked_facet_filter(excluded_facets);
        // Each title and its library row by primary key, the titles'
        // episodes through `idx_episodes_title`, each one's master row by its
        // primary key and the file check through
        // `idx_file_episode_map_episode`. Callers pass one small page of
        // titles, so the statement grows with that page only.
        let sql = format!(
            "SELECT em.episode_id, em.title_id, em.master_digest, em.render_input_hash,
                    em.render_output_digest, pol.episode_template_id
               FROM titles t
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
               JOIN episodes e ON e.title_id = t.id
               JOIN poster_overlay_episode_masters em ON em.episode_id = e.id
              WHERE pol.episodes_enabled = {{}}{facet_filter}
                AND t.id IN ({{ids}})
                AND em.master_state = 'ready' AND em.master_digest IS NOT NULL
                AND em.purge_marked_at IS NULL
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
                )"
        );
        let mut before = vec![SqlArg::Bool(true)];
        before.extend(facet_args(excluded_facets));
        self.fetch_by_ids(&sql, &before, title_ids)
            .await?
            .iter()
            .map(|row| {
                Ok(EpisodeOverlayCandidate {
                    episode_id: row.text("episode_id")?,
                    title_id: row.text("title_id")?,
                    master_digest: row.text("master_digest")?,
                    render_input_hash: row.opt_text("render_input_hash")?,
                    render_output_digest: row.opt_text("render_output_digest")?,
                    template_id: row.opt_text("episode_template_id")?,
                })
            })
            .collect()
    }

    async fn list_episode_overlay_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        // Walks `idx_poster_overlay_episode_masters_title_rendered` in title
        // order from the keyset; the GROUP BY folds a title's episodes on
        // that order without a sort, and each title and its library row are
        // checked by primary key. The CROSS JOINs keep SQLite on that walk.
        let library_filter = if library_id.is_some() {
            " AND t.library_id = {}"
        } else {
            ""
        };
        let sql = format!(
            "SELECT em.title_id
               FROM poster_overlay_episode_masters em
              CROSS JOIN titles t
              CROSS JOIN poster_overlay_libraries pol
              WHERE em.render_output_digest IS NOT NULL AND em.title_id > {{}}
                AND t.id = em.title_id AND pol.library_id = t.library_id
                AND pol.episodes_enabled = {{}} AND pol.enabled = {{}}{library_filter}
              GROUP BY em.title_id
              ORDER BY em.title_id
              LIMIT {{}}"
        );
        let mut args = vec![
            SqlArg::Text(after_title_id.unwrap_or_default().to_string()),
            SqlArg::Bool(true),
            SqlArg::Bool(false),
        ];
        if let Some(library_id) = library_id {
            args.push(SqlArg::Text(library_id.to_string()));
        }
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("title_id"))
            .collect()
    }

    async fn load_episode_media_facts_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<OverlayMediaFacts>>> {
        // The series' episodes through `idx_episodes_title`, each one's
        // linked files through `idx_file_episode_map_episode` and each file
        // by its primary key. Every file linked to an episode counts for it,
        // in file id order.
        let rows = self
            .fetch_by_ids(
                "SELECT e.id AS episode_id, f.video_width, f.video_height,
                        f.resolution, f.video_hdr_format, f.audio_codec, f.audio_profile,
                        f.audio_channels, f.edition, f.file_path, f.video_codec,
                        f.video_codec_parsed, f.source_type, f.video_bit_depth,
                        f.video_frame_rate
                   FROM episodes e
                   JOIN file_episode_map m ON m.episode_id = e.id
                   JOIN media_files f ON f.id = m.file_id
                  WHERE e.title_id IN ({ids})
                  ORDER BY e.id, f.id",
                &[],
                title_ids,
            )
            .await?;
        let mut episodes: HashMap<String, Vec<OverlayMediaFacts>> = HashMap::new();
        for row in rows {
            episodes
                .entry(row.text("episode_id")?)
                .or_default()
                .push(media_facts_from_row(&row)?);
        }
        Ok(episodes)
    }

    async fn save_episode_overlay_renders(
        &self,
        renders: &[EpisodeOverlayRender],
    ) -> AppResult<()> {
        // Each row by its primary key. A master replaced or failed since the
        // overlay was drawn keeps its own state; the next pass draws again.
        let statements = renders
            .iter()
            .map(|render| {
                (
                    "UPDATE poster_overlay_episode_masters
                        SET render_input_hash = {}, render_output_digest = {},
                            render_countdown = {}, rendered_at = {}, updated_at = {}
                      WHERE episode_id = {} AND master_state = 'ready'
                        AND master_digest = {}"
                        .to_string(),
                    vec![
                        SqlArg::Text(render.input_hash.clone()),
                        SqlArg::OptText(render.output_digest.clone()),
                        // An overlay drawn with a countdown; a plain master
                        // shows none.
                        SqlArg::Bool(
                            render.output_digest.is_some()
                                && scryer_application::overlays::change_key_countdown(
                                    &render.input_hash,
                                )
                                .is_some(),
                        ),
                        SqlArg::Timestamp(render.at),
                        SqlArg::Timestamp(render.at),
                        SqlArg::Text(render.episode_id.clone()),
                        SqlArg::Text(render.master_digest.clone()),
                    ],
                )
            })
            .collect();
        self.write_all("save_episode_overlay_renders", statements)
            .await
    }

    async fn list_purgeable_episode_masters(
        &self,
        after_episode_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        // Marked rows through `idx_poster_overlay_episode_masters_purge_marked`
        // in episode id order, so no sort; each one's title and library row
        // by primary key, and its item rows through
        // `idx_poster_overlay_item_state_entity`. With nothing marked the
        // index is empty and no row is read.
        SqlRuntime::fetch_all(
            self.read(),
            &format!(
                "SELECT em.episode_id
                   FROM poster_overlay_episode_masters em
                  WHERE em.purge_marked_at IS NOT NULL AND em.episode_id > {{}}
                    AND NOT EXISTS (
                        SELECT 1 FROM titles t
                          JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                         WHERE t.id = em.title_id AND pol.episodes_enabled = {{}}
                    )
                    AND NOT EXISTS ({})
                  ORDER BY em.episode_id
                  LIMIT {{}}",
                pending_master_restore("em.episode_id")
            ),
            &[
                SqlArg::Text(after_episode_id.unwrap_or("").to_string()),
                SqlArg::Bool(true),
                SqlArg::Bool(true),
                SqlArg::Bool(true),
                SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
            ],
        )
        .await?
        .iter()
        .map(|row| row.text("episode_id"))
        .collect()
    }

    async fn purge_marked_episode_masters(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        if episode_ids.is_empty() {
            return Ok(Vec::new());
        }
        // Rows by primary key, in one transaction. A row unmarked since the
        // read, whose library's switch came back on, or with a restore to
        // the plain master still due since, stays.
        let (ids, per_statement) =
            id_list_statements(episode_ids, 1, 3, max_binds(&self.read()), ID_CHUNK);
        let pending = pending_master_restore("poster_overlay_episode_masters.episode_id");
        let statements = ids
            .chunks(per_statement)
            .map(|chunk| {
                let sql = format!(
                    "DELETE FROM poster_overlay_episode_masters
                      WHERE episode_id IN ({})
                        AND purge_marked_at IS NOT NULL
                        AND NOT EXISTS (
                            SELECT 1 FROM titles t
                              JOIN poster_overlay_libraries pol
                                ON pol.library_id = t.library_id
                             WHERE t.id = poster_overlay_episode_masters.title_id
                               AND pol.episodes_enabled = {{}}
                        )
                        AND NOT EXISTS ({pending})
                      RETURNING episode_id, title_id",
                    bind_placeholders(chunk.len())
                );
                let mut args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
                args.extend([SqlArg::Bool(true), SqlArg::Bool(true), SqlArg::Bool(true)]);
                (sql, args)
            })
            .collect::<Vec<_>>();
        let statements = Arc::new(statements);
        SqlRuntime::run_in_transaction(&self.datastore, "purge_marked_episode_masters", move |tx| {
            let statements = statements.clone();
            Box::pin(async move {
                let mut removed = Vec::new();
                for (sql, args) in statements.iter() {
                    for row in SqlRuntime::fetch_all(SqlExec::Tx(&mut *tx), sql, args).await? {
                        removed.push((row.text("episode_id")?, row.text("title_id")?));
                    }
                }
                Ok(removed)
            })
        })
        .await
    }

    async fn ready_episode_masters(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeMasterServed>> {
        // Each id by the primary key, then its title and library row by
        // theirs. Only a library with the episode switch on serves its
        // masters. A ready row always carries both digests; the check keeps
        // a row without them from being served.
        let rows = self
            .fetch_by_ids(
                "SELECT em.episode_id, em.title_id, em.master_digest, em.small_digest,
                        em.render_output_digest
                   FROM poster_overlay_episode_masters em
                   JOIN titles t ON t.id = em.title_id
                   JOIN poster_overlay_libraries pol
                     ON pol.library_id = t.library_id AND pol.episodes_enabled = {}
                  WHERE em.episode_id IN ({ids}) AND em.master_state = 'ready'
                    AND em.master_digest IS NOT NULL AND em.small_digest IS NOT NULL",
                &[SqlArg::Bool(true)],
                episode_ids,
            )
            .await?;
        rows.iter()
            .map(|row| {
                Ok(EpisodeMasterServed {
                    episode_id: row.text("episode_id")?,
                    title_id: row.text("title_id")?,
                    master_digest: row.text("master_digest")?,
                    small_digest: row.text("small_digest")?,
                    render_output_digest: row.opt_text("render_output_digest")?,
                })
            })
            .collect()
    }

    async fn episode_master_counts(&self) -> AppResult<Vec<EpisodeMasterLibraryCounts>> {
        // The switched-on libraries, their titles through a
        // `titles(library_id, ...)` index, the episodes through
        // `idx_episodes_title`, the file check through
        // `idx_file_episode_map_episode` and the master row by its primary
        // key. An episode with several files counts once.
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT pol.library_id,
                    COUNT(*) AS with_file,
                    COUNT(CASE WHEN em.master_state = 'ready' THEN 1 END) AS ready,
                    COUNT(CASE WHEN em.episode_id IS NULL
                                AND e.image_url IS NOT NULL AND e.image_url <> ''
                               THEN 1 END) AS pending
               FROM poster_overlay_libraries pol
               JOIN titles t ON t.library_id = pol.library_id
               JOIN episodes e ON e.title_id = t.id
               LEFT JOIN poster_overlay_episode_masters em ON em.episode_id = e.id
              WHERE pol.episodes_enabled = {}
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
                )
              GROUP BY pol.library_id",
            &[SqlArg::Bool(true)],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(EpisodeMasterLibraryCounts {
                library_id: row.text("library_id")?,
                with_file: row.i64("with_file")?,
                ready: row.i64("ready")?,
                // Read from the failure statement instead.
                failed: 0,
                pending: row.i64("pending")?,
                top_failure_reason: None,
            })
        })
        .collect()
    }

    async fn episode_master_failure_reasons(&self) -> AppResult<Vec<(String, String, i64)>> {
        // Failed rows through the `master_state` prefix of
        // `idx_poster_overlay_episode_masters_retry`, each one's title and
        // library row by primary key, the file check through
        // `idx_file_episode_map_episode`. Every failed row carries a reason,
        // so the counts per reason add up to the failed episodes with a file
        // in each switched-on library. The statement grows with failed rows,
        // never with library size.
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT pol.library_id, em.failure_reason, COUNT(*) AS failures
               FROM poster_overlay_episode_masters em
               JOIN titles t ON t.id = em.title_id
               JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
              WHERE em.master_state = 'failed' AND em.failure_reason IS NOT NULL
                AND pol.episodes_enabled = {}
                AND EXISTS (
                    SELECT 1 FROM file_episode_map m WHERE m.episode_id = em.episode_id
                )
              GROUP BY pol.library_id, em.failure_reason",
            &[SqlArg::Bool(true)],
        )
        .await?
        .iter()
        .map(|row| {
            Ok((
                row.text("library_id")?,
                row.text("failure_reason")?,
                row.i64("failures")?,
            ))
        })
        .collect()
    }

    async fn remove_episode_masters_without_file(
        &self,
        title_ids: &[String],
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<(String, String)>> {
        let worked = worked_facets(excluded_facets);
        // The titles' episodes through `idx_episodes_title`, each one's
        // master row by its primary key, its title row by primary key, and
        // the file check through `idx_file_episode_map_episode`. Whether an
        // episode lost its files is read from the catalog, never from an
        // event.
        let sql = format!(
            "SELECT em.episode_id, em.title_id
               FROM episodes e
               JOIN poster_overlay_episode_masters em ON em.episode_id = e.id
               JOIN titles t ON t.id = e.title_id
              WHERE {worked} AND e.title_id IN ({{ids}})
                AND NOT EXISTS (
                    SELECT 1 FROM file_episode_map m WHERE m.episode_id = e.id
                )"
        );
        let facets: Vec<SqlArg> = facet_args(excluded_facets).collect();
        let found = self
            .fetch_by_ids(&sql, &facets, title_ids)
            .await?
            .iter()
            .map(|row| Ok((row.text("episode_id")?, row.text("title_id")?)))
            .collect::<AppResult<Vec<(String, String)>>>()?;
        if found.is_empty() {
            return Ok(found);
        }
        // Rows by primary key. An episode given a file since the read keeps
        // its row.
        let ids = found
            .iter()
            .map(|(episode_id, _)| episode_id.clone())
            .collect::<Vec<_>>();
        let statements = self.delete_by_ids(
            "DELETE FROM poster_overlay_episode_masters
              WHERE episode_id IN ({ids})
                AND NOT EXISTS (
                    SELECT 1 FROM file_episode_map m
                     WHERE m.episode_id = poster_overlay_episode_masters.episode_id
                )",
            &ids,
        );
        self.write_all("remove_episode_masters_without_file", statements)
            .await?;
        Ok(found)
    }

    async fn episode_master_titles_ignoring_case(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        // Through `idx_poster_overlay_episode_masters_id_case`, an index on
        // `lower(episode_id)`. Ids of a master path are ASCII, and `lower`
        // folds ASCII letters the same on SQLite and Postgres.
        let mut lowered = episode_ids
            .iter()
            .map(|id| id.to_ascii_lowercase())
            .collect::<Vec<_>>();
        lowered.sort_unstable();
        lowered.dedup();
        self.fetch_by_ids(
            "SELECT episode_id, title_id FROM poster_overlay_episode_masters
              WHERE lower(episode_id) IN ({ids})",
            &[],
            &lowered,
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("episode_id")?, row.text("title_id")?)))
        .collect()
    }

    async fn list_push_connections(&self) -> AppResult<Vec<PosterPushConnection>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT connection_id, enabled, push_format FROM poster_overlay_push_connections
              ORDER BY connection_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(PosterPushConnection {
                connection_id: row.text("connection_id")?,
                enabled: row.bool("enabled")?,
                format: stored_push_format(row.opt_text("push_format")?),
            })
        })
        .collect()
    }

    async fn set_push_connection(&self, connection_id: &str, enabled: bool) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "set_poster_push_connection",
            "INSERT INTO poster_overlay_push_connections (connection_id, enabled, updated_at)
             VALUES ({}, {}, {})
             ON CONFLICT (connection_id) DO UPDATE SET
                enabled = excluded.enabled,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Bool(enabled),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn set_push_format(&self, connection_id: &str, format: PushImageFormat) -> AppResult<()> {
        // A connection without a switch row gets one, switched off, so a
        // server that only receives collection posters remembers it too.
        SqlRuntime::execute_write(
            &self.datastore,
            "set_poster_push_format",
            "INSERT INTO poster_overlay_push_connections
                (connection_id, enabled, push_format, updated_at)
             SELECT {}, {}, {}, {}
              WHERE EXISTS (SELECT 1 FROM media_server_connections WHERE id = {})
             ON CONFLICT (connection_id) DO UPDATE SET
                push_format = excluded.push_format,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Bool(false),
                SqlArg::Text(format.as_str().to_string()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(connection_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn push_counts(&self) -> AppResult<Vec<PosterPushConnectionCounts>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT connection_id,
                    COALESCE(SUM(CASE WHEN pushed_input_hash IS NOT NULL
                                       AND last_error IS NULL AND changed_on_server = {}
                                      THEN 1 ELSE 0 END), 0) AS pushed,
                    COALESCE(SUM(CASE WHEN changed_on_server = {} THEN 1 ELSE 0 END), 0)
                        AS changed,
                    COALESCE(SUM(CASE WHEN last_error IS NOT NULL THEN 1 ELSE 0 END), 0)
                        AS failed
               FROM poster_overlay_push_state
              GROUP BY connection_id
              ORDER BY connection_id",
            &[SqlArg::Bool(false), SqlArg::Bool(true)],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(PosterPushConnectionCounts {
                connection_id: row.text("connection_id")?,
                pushed: row.i64("pushed")?,
                changed: row.i64("changed")?,
                failed: row.i64("failed")?,
            })
        })
        .collect()
    }

    async fn list_push_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PosterPushState>> {
        self.fetch_by_ids(
            &format!(
                "SELECT {PUSH_STATE_COLUMNS} FROM poster_overlay_push_state p
                  WHERE p.title_id IN ({{ids}})"
            ),
            &[],
            title_ids,
        )
        .await?
        .iter()
        .map(push_state_from_row)
        .collect()
    }

    async fn write_push_states(
        &self,
        saved: &[PosterPushState],
        deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        let now = Utc::now();
        let mut statements = deleted
            .iter()
            .map(|(connection_id, title_id, item_id)| {
                (
                    "DELETE FROM poster_overlay_push_state
                      WHERE connection_id = {} AND title_id = {} AND provider_item_id = {}"
                        .to_string(),
                    vec![
                        SqlArg::Text(connection_id.clone()),
                        SqlArg::Text(title_id.clone()),
                        SqlArg::Text(item_id.clone()),
                    ],
                )
            })
            .collect::<Vec<_>>();
        statements.extend(saved.iter().map(|state| {
            (
                // A connection deleted in the meantime is skipped. A title
                // deleted in the meantime keeps its record, so the poster
                // Scryer uploaded for it is still put back.
                "INSERT INTO poster_overlay_push_state
                    (connection_id, title_id, provider_item_id, pushed_input_hash,
                     pushed_countdown, pushed_format, pushed_bytes_hash, pushed_thumb, pushed_at,
                     changed_on_server, last_error, updated_at)
                 SELECT {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}
                  WHERE EXISTS (SELECT 1 FROM media_server_connections WHERE id = {})
                 ON CONFLICT (connection_id, title_id, provider_item_id) DO UPDATE SET
                    pushed_input_hash = excluded.pushed_input_hash,
                    pushed_countdown = excluded.pushed_countdown,
                    pushed_format = excluded.pushed_format,
                    pushed_bytes_hash = excluded.pushed_bytes_hash,
                    pushed_thumb = excluded.pushed_thumb,
                    pushed_at = excluded.pushed_at,
                    changed_on_server = excluded.changed_on_server,
                    last_error = excluded.last_error,
                    updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    SqlArg::Text(state.connection_id.clone()),
                    SqlArg::Text(state.title_id.clone()),
                    SqlArg::Text(state.provider_item_id.clone()),
                    SqlArg::OptText(state.pushed_input_hash.clone()),
                    SqlArg::Bool(state.pushed_countdown),
                    SqlArg::OptText(
                        state
                            .pushed_format
                            .map(|format| format.as_str().to_string()),
                    ),
                    SqlArg::OptText(state.pushed_bytes_hash.clone()),
                    SqlArg::OptText(state.pushed_thumb.clone()),
                    SqlArg::OptTimestamp(state.pushed_at),
                    SqlArg::Bool(state.changed_on_server),
                    SqlArg::OptText(state.last_error.clone()),
                    SqlArg::Timestamp(now),
                    SqlArg::Text(state.connection_id.clone()),
                ],
            )
        }));
        self.write_all("write_poster_push_states", statements).await
    }

    async fn list_push_states_for_connection(
        &self,
        connection_id: &str,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<PosterPushState>> {
        let (after_title, after_item) = after.unwrap_or(("", ""));
        SqlRuntime::fetch_all(
            self.read(),
            &format!(
                "SELECT {PUSH_STATE_COLUMNS} FROM poster_overlay_push_state p
                  WHERE p.connection_id = {{}}
                    AND (p.title_id > {{}} OR (p.title_id = {{}} AND p.provider_item_id > {{}}))
                  ORDER BY p.title_id, p.provider_item_id
                  LIMIT {{}}"
            ),
            &[
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Text(after_title.to_string()),
                SqlArg::Text(after_title.to_string()),
                SqlArg::Text(after_item.to_string()),
                SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
            ],
        )
        .await?
        .iter()
        .map(push_state_from_row)
        .collect()
    }

    async fn list_inactive_push_states(
        &self,
        after: Option<(&str, &str, &str)>,
        limit: usize,
        frozen_facets: &[MediaFacet],
    ) -> AppResult<Vec<PosterPushState>> {
        let (after_connection, after_title, after_item) = after.unwrap_or(("", "", ""));
        // A title of a facet turned off gets its original back; the facet is
        // read from the title already joined by its primary key.
        let frozen = if frozen_facets.is_empty() {
            String::new()
        } else {
            format!(
                "\n                         OR t.facet IN ({})",
                bind_placeholders(frozen_facets.len())
            )
        };
        // The row-value keyset seeks the primary key past the last row on
        // both engines; spelled as ORs, SQLite scans it from the start for
        // every page.
        let mut args = vec![
            SqlArg::Text(after_connection.to_string()),
            SqlArg::Text(after_title.to_string()),
            SqlArg::Text(after_item.to_string()),
            SqlArg::Bool(false),
            SqlArg::Bool(false),
            SqlArg::Bool(false),
        ];
        args.extend(facet_args(frozen_facets));
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(
            self.read(),
            &format!(
                "SELECT {PUSH_STATE_COLUMNS}
                   FROM poster_overlay_push_state p
                   LEFT JOIN titles t ON t.id = p.title_id
                   LEFT JOIN poster_overlay_push_connections pc
                          ON pc.connection_id = p.connection_id
                   LEFT JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
                   LEFT JOIN poster_overlay_state s ON s.title_id = p.title_id
                  WHERE (p.connection_id, p.title_id, p.provider_item_id) > ({{}}, {{}}, {{}})
                    AND (t.id IS NULL
                         OR pc.enabled IS NULL OR pc.enabled = {{}}
                         OR s.title_id IS NULL
                         OR (s.countdown_only = {{}}
                             AND (s.output_hash IS NULL
                                  OR pol.enabled IS NULL OR pol.enabled = {{}})){frozen})
                  ORDER BY p.connection_id, p.title_id, p.provider_item_id
                  LIMIT {{}}"
            ),
            &args,
        )
        .await?
        .iter()
        .map(push_state_from_row)
        .collect()
    }

    async fn list_item_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<ItemArtworkState>> {
        self.fetch_by_ids(
            &format!(
                "SELECT {ITEM_STATE_COLUMNS} FROM poster_overlay_item_state
                  WHERE title_id IN ({{ids}})"
            ),
            &[],
            title_ids,
        )
        .await?
        .iter()
        .map(item_state_from_row)
        .collect()
    }

    async fn write_item_states(
        &self,
        saved: &[ItemArtworkState],
        deleted: &[(String, ItemArtworkKind, String)],
    ) -> AppResult<()> {
        let now = Utc::now();
        let mut statements = deleted
            .iter()
            .map(|(connection_id, kind, entity_id)| {
                (
                    "DELETE FROM poster_overlay_item_state
                      WHERE connection_id = {} AND entity_kind = {} AND entity_id = {}"
                        .to_string(),
                    vec![
                        SqlArg::Text(connection_id.clone()),
                        SqlArg::Text(kind.as_str().to_string()),
                        SqlArg::Text(entity_id.clone()),
                    ],
                )
            })
            .collect::<Vec<_>>();
        statements.extend(saved.iter().map(|state| {
            (
                // A connection deleted in the meantime is skipped.
                "INSERT INTO poster_overlay_item_state
                    (connection_id, entity_kind, entity_id, title_id, provider_item_id,
                     original_tag, original_digest, original_format, state_key, pushed_format,
                     pushed_bytes_digest, pushed_tag, skip_reason, changed_on_server,
                     last_error, captured_at, pushed_at, master_base, updated_at)
                 SELECT {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}
                  WHERE EXISTS (SELECT 1 FROM media_server_connections WHERE id = {})
                 ON CONFLICT (connection_id, entity_kind, entity_id) DO UPDATE SET
                    title_id = excluded.title_id,
                    provider_item_id = excluded.provider_item_id,
                    original_tag = excluded.original_tag,
                    original_digest = excluded.original_digest,
                    original_format = excluded.original_format,
                    state_key = excluded.state_key,
                    pushed_format = excluded.pushed_format,
                    pushed_bytes_digest = excluded.pushed_bytes_digest,
                    pushed_tag = excluded.pushed_tag,
                    skip_reason = excluded.skip_reason,
                    changed_on_server = excluded.changed_on_server,
                    last_error = excluded.last_error,
                    captured_at = excluded.captured_at,
                    pushed_at = excluded.pushed_at,
                    master_base = excluded.master_base,
                    updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    SqlArg::Text(state.connection_id.clone()),
                    SqlArg::Text(state.entity_kind.as_str().to_string()),
                    SqlArg::Text(state.entity_id.clone()),
                    SqlArg::Text(state.title_id.clone()),
                    SqlArg::OptText(state.provider_item_id.clone()),
                    SqlArg::OptText(state.original_tag.clone()),
                    SqlArg::OptText(state.original_digest.clone()),
                    SqlArg::OptText(state.original_format.clone()),
                    SqlArg::OptText(state.state_key.clone()),
                    SqlArg::OptText(
                        state
                            .pushed_format
                            .map(|format| format.as_str().to_string()),
                    ),
                    SqlArg::OptText(state.pushed_bytes_digest.clone()),
                    SqlArg::OptText(state.pushed_tag.clone()),
                    SqlArg::OptText(state.skip_reason.clone()),
                    SqlArg::Bool(state.changed_on_server),
                    SqlArg::OptText(state.last_error.clone()),
                    SqlArg::OptTimestamp(state.captured_at),
                    SqlArg::OptTimestamp(state.pushed_at),
                    SqlArg::Bool(state.master_base),
                    SqlArg::Timestamp(now),
                    SqlArg::Text(state.connection_id.clone()),
                ],
            )
        }));
        self.write_all("write_poster_overlay_item_states", statements)
            .await
    }

    async fn list_item_state_title_ids(
        &self,
        library_id: Option<&str>,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        // Walks idx_poster_overlay_item_state_title in title order from the
        // keyset; the GROUP BY folds a title's items on that order without a
        // sort, so a page stops after `limit` titles. The CROSS JOIN keeps
        // SQLite on that walk, checking each title's library by its primary
        // key; joined the other way it reads every title of the library and
        // sorts them for each page. Postgres plans an explicit CROSS JOIN like
        // any inner join.
        let (join, filter) = if library_id.is_some() {
            (
                " CROSS JOIN titles t",
                " AND t.id = i.title_id AND t.library_id = {}",
            )
        } else {
            ("", "")
        };
        let sql = format!(
            "SELECT i.title_id FROM poster_overlay_item_state i{join}
              WHERE i.title_id > {{}}{filter}
              GROUP BY i.title_id
              ORDER BY i.title_id
              LIMIT {{}}"
        );
        let mut args = vec![SqlArg::Text(after_title_id.unwrap_or_default().to_string())];
        if let Some(library_id) = library_id {
            args.push(SqlArg::Text(library_id.to_string()));
        }
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(self.read(), &sql, &args)
            .await?
            .iter()
            .map(|row| row.text("title_id"))
            .collect()
    }

    async fn list_item_states_for_connection(
        &self,
        connection_id: &str,
        after: Option<(ItemArtworkKind, &str)>,
        limit: usize,
    ) -> AppResult<Vec<ItemArtworkState>> {
        let (after_kind, after_entity) = after
            .map(|(kind, entity)| (kind.as_str(), entity))
            .unwrap_or(("", ""));
        SqlRuntime::fetch_all(
            self.read(),
            &format!(
                "SELECT {ITEM_STATE_COLUMNS} FROM poster_overlay_item_state
                  WHERE connection_id = {{}}
                    AND (entity_kind > {{}} OR (entity_kind = {{}} AND entity_id > {{}}))
                  ORDER BY entity_kind, entity_id
                  LIMIT {{}}"
            ),
            &[
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Text(after_kind.to_string()),
                SqlArg::Text(after_kind.to_string()),
                SqlArg::Text(after_entity.to_string()),
                SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
            ],
        )
        .await?
        .iter()
        .map(item_state_from_row)
        .collect()
    }

    async fn item_badge_counts(&self) -> AppResult<Vec<ItemBadgeCounts>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT connection_id, entity_kind,
                    COALESCE(SUM(CASE WHEN pushed_at IS NOT NULL AND last_error IS NULL
                                       AND changed_on_server = {}
                                      THEN 1 ELSE 0 END), 0) AS badged,
                    COALESCE(SUM(CASE WHEN skip_reason = {} AND last_error IS NULL
                                      THEN 1 ELSE 0 END), 0) AS unsupported,
                    COALESCE(SUM(CASE WHEN skip_reason IS NOT NULL AND skip_reason <> {}
                                       AND last_error IS NULL
                                      THEN 1 ELSE 0 END), 0) AS skipped,
                    COALESCE(SUM(CASE WHEN changed_on_server = {} THEN 1 ELSE 0 END), 0)
                        AS changed,
                    COALESCE(SUM(CASE WHEN last_error IS NOT NULL THEN 1 ELSE 0 END), 0)
                        AS failed
               FROM poster_overlay_item_state
              GROUP BY connection_id, entity_kind
              ORDER BY connection_id, entity_kind",
            &[
                SqlArg::Bool(false),
                SqlArg::Text(ITEM_UNSUPPORTED.code().to_string()),
                SqlArg::Text(ITEM_UNSUPPORTED.code().to_string()),
                SqlArg::Bool(true),
            ],
        )
        .await?
        .iter()
        .map(|row| {
            let kind = row.text("entity_kind")?;
            Ok(ItemBadgeCounts {
                connection_id: row.text("connection_id")?,
                kind: item_kind(&kind)?,
                badged: row.i64("badged")?,
                unsupported: row.i64("unsupported")?,
                skipped: row.i64("skipped")?,
                changed: row.i64("changed")?,
                failed: row.i64("failed")?,
            })
        })
        .collect()
    }

    async fn active_output_hash(
        &self,
        title_id: &str,
        presented_url: Option<&str>,
    ) -> AppResult<Option<String>> {
        let Some(row) = SqlRuntime::fetch_optional(
            self.read(),
            "SELECT s.output_hash, s.source_identity, t.poster_url, ti.source_url
               FROM poster_overlay_state s
               JOIN titles t ON t.id = s.title_id
               LEFT JOIN poster_overlay_libraries pol ON pol.library_id = t.library_id
               LEFT JOIN title_images ti ON ti.title_id = s.title_id AND ti.kind = 'poster'
              WHERE s.title_id = {} AND s.output_hash IS NOT NULL
                AND (pol.enabled = {}
                     OR (s.countdown_only = {} AND s.served_countdown = {}))",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Bool(true),
                SqlArg::Bool(true),
                SqlArg::Bool(true),
            ],
        )
        .await?
        else {
            return Ok(None);
        };
        let poster_url = row.opt_text("poster_url")?;
        if let Some(presented_url) = presented_url
            && !same_image_address(Some(presented_url), poster_url.as_deref())
        {
            return Ok(None);
        }
        // The overlay must be drawn on the image the renderer draws on (see
        // `load_inputs_many`): the stored image's address, else, before any
        // image is stored, the remote poster address. A poster address the
        // artwork job has not adopted yet keeps the last overlay of the
        // stored image until adoption redraws it. With no image at all, no
        // other poster has replaced the one it was drawn on, so the last good
        // overlay keeps being served.
        let current_url = match row.opt_text("source_url")? {
            Some(url) => Some(url),
            None => poster_url.filter(|url| is_remote_url(url)),
        };
        let drawn_on = row.opt_text("source_identity")?;
        let current = match (current_url.as_deref(), drawn_on.as_deref()) {
            (None, _) => true,
            (Some(url), Some(identity)) => {
                let is_of = scryer_application::overlays::poster_source_identity_is_of;
                is_of(identity, url.trim())
                    || crate::media::images::normalize_title_image_source_url(url)
                        .is_ok_and(|normalized| is_of(identity, &normalized))
            }
            _ => false,
        };
        if !current {
            return Ok(None);
        }
        Ok(Some(row.text("output_hash")?))
    }

    async fn restore_presented_poster_versions(
        &self,
        titles: &[(String, String)],
    ) -> AppResult<()> {
        if titles.is_empty() {
            return Ok(());
        }
        let title_ids = titles
            .iter()
            .map(|(title_id, _)| title_id.clone())
            .collect::<Vec<_>>();
        let mut digests = HashMap::new();
        for row in self
            .fetch_by_ids(
                "SELECT ti.title_id, tiv.blob_digest
                   FROM title_image_variants tiv
                   JOIN title_images ti ON ti.id = tiv.title_image_id
                  WHERE ti.kind = 'poster' AND tiv.variant_key = {}
                    AND ti.title_id IN ({ids})",
                &[SqlArg::Text(PRESENTED_VARIANT.into())],
                &title_ids,
            )
            .await?
        {
            digests.insert(row.text("title_id")?, row.text("blob_digest")?);
        }
        let statements = titles
            .iter()
            .map(|(title_id, overlay_version)| {
                let restored = digests.get(title_id).map(|digest| {
                    synthesize_local_title_image_url(
                        "",
                        title_id,
                        TitleImageKind::Poster,
                        PRESENTED_VARIANT,
                        digest,
                    )
                });
                (
                    // Only while it still carries this overlay version: an
                    // image refresh that rewrote it is left alone.
                    "UPDATE titles SET poster_local_path = {}
                      WHERE id = {} AND poster_local_path = {}"
                        .to_string(),
                    vec![
                        SqlArg::OptText(restored),
                        SqlArg::Text(title_id.clone()),
                        SqlArg::Text(overlay_poster_path(title_id, overlay_version)),
                    ],
                )
            })
            .collect();
        self.write_all("restore_poster_overlay_presented_versions", statements)
            .await
    }

    async fn list_plex_collection_lists(&self) -> AppResult<Vec<PlexCollectionList>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT subscription_id, enabled, position, poster_enabled, poster_background,
                    poster_text, poster_logo_choice
               FROM plex_collection_lists
              ORDER BY subscription_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(PlexCollectionList {
                subscription_id: row.text("subscription_id")?,
                enabled: row.bool("enabled")?,
                position: row.opt_i64("position")?,
                poster_enabled: row.bool("poster_enabled")?,
                poster_background: row.opt_text("poster_background")?,
                poster_text: row.opt_text("poster_text")?,
                poster_logo_source: logo_choice(&row.text("poster_logo_choice")?)?,
            })
        })
        .collect()
    }

    async fn set_plex_collection_list(
        &self,
        subscription_id: &str,
        enabled: bool,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "set_plex_collection_list",
            "INSERT INTO plex_collection_lists (subscription_id, enabled, updated_at)
             VALUES ({}, {}, {})
             ON CONFLICT (subscription_id) DO UPDATE SET
                enabled = excluded.enabled,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(subscription_id.to_string()),
                SqlArg::Bool(enabled),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await?;
        Ok(())
    }

    /// Served by the primary key's `connection_id` prefix.
    async fn list_plex_collection_members_for_connections(
        &self,
        connection_ids: &[String],
    ) -> AppResult<Vec<PlexCollectionMember>> {
        let mut connection_ids = connection_ids.to_vec();
        connection_ids.sort();
        connection_ids.dedup();
        self.fetch_by_ids(
            "SELECT connection_id, subscription_id, provider_item_id, title_id, collection_name,
                    pushed_at, last_error
               FROM plex_collection_members
              WHERE connection_id IN ({ids})
              ORDER BY connection_id, subscription_id, provider_item_id",
            &[],
            &connection_ids,
        )
        .await?
        .iter()
        .map(|row| {
            Ok(PlexCollectionMember {
                connection_id: row.text("connection_id")?,
                subscription_id: row.text("subscription_id")?,
                provider_item_id: row.text("provider_item_id")?,
                title_id: row.text("title_id")?,
                collection_name: row.text("collection_name")?,
                pushed_at: row.opt_timestamp("pushed_at")?,
                last_error: row.opt_text("last_error")?,
            })
        })
        .collect()
    }

    /// Served by `idx_plex_collection_members_subscription`: one grouped
    /// count, and only the first failed row of each list.
    async fn plex_collection_member_summaries(
        &self,
        subscription_ids: &[String],
    ) -> AppResult<HashMap<String, scryer_application::overlays::PlexCollectionMemberSummary>> {
        let mut summaries: HashMap<
            String,
            scryer_application::overlays::PlexCollectionMemberSummary,
        > = HashMap::new();
        let counts = self
            .fetch_by_ids(
                "SELECT subscription_id,
                        SUM(CASE WHEN pushed_at IS NOT NULL AND last_error IS NULL
                                 THEN 1 ELSE 0 END) AS pushed_items,
                        SUM(CASE WHEN last_error IS NOT NULL THEN 1 ELSE 0 END) AS failed_items
                   FROM plex_collection_members
                  WHERE subscription_id IN ({ids})
                  GROUP BY subscription_id",
                &[],
                subscription_ids,
            )
            .await?;
        for row in &counts {
            summaries.insert(
                row.text("subscription_id")?,
                scryer_application::overlays::PlexCollectionMemberSummary {
                    pushed_items: usize::try_from(row.i64("pushed_items")?).unwrap_or_default(),
                    failed_items: usize::try_from(row.i64("failed_items")?).unwrap_or_default(),
                    last_error: None,
                },
            );
        }
        // The first error in the order the full member read gives.
        let errors = self
            .fetch_by_ids(
                "SELECT subscription_id, last_error
                   FROM (SELECT subscription_id, last_error,
                                ROW_NUMBER() OVER (PARTITION BY subscription_id
                                                   ORDER BY connection_id, provider_item_id)
                                    AS position
                           FROM plex_collection_members
                          WHERE subscription_id IN ({ids})
                            AND last_error IS NOT NULL) failed
                  WHERE position = 1",
                &[],
                subscription_ids,
            )
            .await?;
        for row in &errors {
            if let Some(summary) = summaries.get_mut(&row.text("subscription_id")?) {
                summary.last_error = row.opt_text("last_error")?;
            }
        }
        Ok(summaries)
    }

    async fn write_plex_collection_members(
        &self,
        saved: &[PlexCollectionMember],
        deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        let now = Utc::now();
        let mut statements = deleted
            .iter()
            .map(|(connection_id, subscription_id, item_id)| {
                (
                    "DELETE FROM plex_collection_members
                      WHERE connection_id = {} AND subscription_id = {} AND provider_item_id = {}"
                        .to_string(),
                    vec![
                        SqlArg::Text(connection_id.clone()),
                        SqlArg::Text(subscription_id.clone()),
                        SqlArg::Text(item_id.clone()),
                    ],
                )
            })
            .collect::<Vec<_>>();
        statements.extend(saved.iter().map(|member| {
            (
                "INSERT INTO plex_collection_members
                    (connection_id, subscription_id, provider_item_id, title_id, collection_name,
                     pushed_at, last_error, updated_at)
                 VALUES ({}, {}, {}, {}, {}, {}, {}, {})
                 ON CONFLICT (connection_id, subscription_id, provider_item_id) DO UPDATE SET
                    title_id = excluded.title_id,
                    collection_name = excluded.collection_name,
                    pushed_at = excluded.pushed_at,
                    last_error = excluded.last_error,
                    updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    SqlArg::Text(member.connection_id.clone()),
                    SqlArg::Text(member.subscription_id.clone()),
                    SqlArg::Text(member.provider_item_id.clone()),
                    SqlArg::Text(member.title_id.clone()),
                    SqlArg::Text(member.collection_name.clone()),
                    SqlArg::OptTimestamp(member.pushed_at),
                    SqlArg::OptText(member.last_error.clone()),
                    SqlArg::Timestamp(now),
                ],
            )
        }));
        self.write_all("write_plex_collection_members", statements)
            .await
    }

    async fn set_plex_collection_poster(
        &self,
        subscription_id: &str,
        enabled: bool,
        background: Option<&str>,
        text: Option<&str>,
        logo: LogoChoice,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "set_plex_collection_poster",
            "UPDATE plex_collection_lists
                SET poster_enabled = {}, poster_background = {}, poster_text = {},
                    poster_logo_choice = {}, updated_at = {}
              WHERE subscription_id = {}",
            vec![
                SqlArg::Bool(enabled),
                SqlArg::OptText(background.map(str::to_string)),
                SqlArg::OptText(text.map(str::to_string)),
                SqlArg::Text(logo.as_str().to_string()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(subscription_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn set_plex_collection_list_position(
        &self,
        subscription_id: &str,
        position: Option<i64>,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "set_plex_collection_list_position",
            "UPDATE plex_collection_lists SET position = {}, updated_at = {}
              WHERE subscription_id = {}",
            vec![
                SqlArg::OptI64(position),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(subscription_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn set_plex_collection_list_positions(
        &self,
        positions: &[(String, i64)],
    ) -> AppResult<()> {
        let now = Utc::now();
        let statements = positions
            .chunks(POSITION_CHUNK)
            .map(|chunk| {
                let cases = std::iter::repeat_n("WHEN {} THEN {}", chunk.len())
                    .collect::<Vec<_>>()
                    .join(" ");
                let mut args = Vec::with_capacity(chunk.len() * 3 + 1);
                for (subscription_id, position) in chunk {
                    args.push(SqlArg::Text(subscription_id.clone()));
                    args.push(SqlArg::I64(*position));
                }
                args.push(SqlArg::Timestamp(now));
                args.extend(
                    chunk
                        .iter()
                        .map(|(subscription_id, _)| SqlArg::Text(subscription_id.clone())),
                );
                (
                    format!(
                        "UPDATE plex_collection_lists
                            SET position = CASE subscription_id {cases} END, updated_at = {{}}
                          WHERE subscription_id IN ({})",
                        bind_placeholders(chunk.len())
                    ),
                    args,
                )
            })
            .collect();
        self.write_all("set_plex_collection_list_positions", statements)
            .await
    }

    async fn list_plex_collection_slots(&self) -> AppResult<Vec<(String, i64)>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT provider, slot FROM plex_collection_providers ORDER BY slot",
            &[],
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("provider")?, row.i64("slot")?)))
        .collect()
    }

    async fn replace_plex_collection_slots(&self, slots: &[(String, i64)]) -> AppResult<()> {
        let now = Utc::now();
        let mut statements = vec![("DELETE FROM plex_collection_providers".to_string(), vec![])];
        statements.extend(slots.iter().map(|(provider, slot)| {
            (
                "INSERT INTO plex_collection_providers (provider, slot, updated_at)
                 VALUES ({}, {}, {})"
                    .to_string(),
                vec![
                    SqlArg::Text(provider.clone()),
                    SqlArg::I64(*slot),
                    SqlArg::Timestamp(now),
                ],
            )
        }));
        self.write_all("replace_plex_collection_slots", statements)
            .await
    }

    async fn list_plex_collection_titles(&self) -> AppResult<Vec<PlexCollectionTitle>> {
        SqlRuntime::fetch_all(
            self.read(),
            "SELECT connection_id, subscription_id, section_id, collection_key, sort_title,
                    poster_hash, poster_thumb
               FROM plex_collection_titles
              ORDER BY connection_id, subscription_id, section_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(PlexCollectionTitle {
                connection_id: row.text("connection_id")?,
                subscription_id: row.text("subscription_id")?,
                section_id: row.text("section_id")?,
                collection_key: row.text("collection_key")?,
                sort_title: row.text("sort_title")?,
                poster_hash: row.opt_text("poster_hash")?,
                poster_thumb: row.opt_text("poster_thumb")?,
            })
        })
        .collect()
    }

    async fn write_plex_collection_titles(
        &self,
        saved: &[PlexCollectionTitle],
        deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        let now = Utc::now();
        let mut statements = deleted
            .iter()
            .map(|(connection_id, subscription_id, section_id)| {
                (
                    "DELETE FROM plex_collection_titles
                      WHERE connection_id = {} AND subscription_id = {} AND section_id = {}"
                        .to_string(),
                    vec![
                        SqlArg::Text(connection_id.clone()),
                        SqlArg::Text(subscription_id.clone()),
                        SqlArg::Text(section_id.clone()),
                    ],
                )
            })
            .collect::<Vec<_>>();
        statements.extend(saved.iter().map(|title| {
            (
                "INSERT INTO plex_collection_titles
                    (connection_id, subscription_id, section_id, collection_key, sort_title,
                     poster_hash, poster_thumb, updated_at)
                 VALUES ({}, {}, {}, {}, {}, {}, {}, {})
                 ON CONFLICT (connection_id, subscription_id, section_id) DO UPDATE SET
                    collection_key = excluded.collection_key,
                    sort_title = excluded.sort_title,
                    poster_hash = excluded.poster_hash,
                    poster_thumb = excluded.poster_thumb,
                    updated_at = excluded.updated_at"
                    .to_string(),
                vec![
                    SqlArg::Text(title.connection_id.clone()),
                    SqlArg::Text(title.subscription_id.clone()),
                    SqlArg::Text(title.section_id.clone()),
                    SqlArg::Text(title.collection_key.clone()),
                    SqlArg::Text(title.sort_title.clone()),
                    SqlArg::OptText(title.poster_hash.clone()),
                    SqlArg::OptText(title.poster_thumb.clone()),
                    SqlArg::Timestamp(now),
                ],
            )
        }));
        self.write_all("write_plex_collection_titles", statements)
            .await
    }
}

#[cfg(test)]
mod decode_tests {
    use super::*;

    #[test]
    fn the_overlay_poster_route_is_the_presented_poster_route() {
        assert_eq!(
            overlay_poster_path("title-1", "0123456789abcdef"),
            "/images/titles/title-1/poster/w250?v=0123456789abcdef"
        );
    }

    /// The column's CHECK keeps other values out of a migrated database, so
    /// the decode is tested directly.
    #[test]
    fn an_unknown_stored_template_shape_is_an_error() {
        assert_eq!(
            template_shape("poster").unwrap(),
            OverlayTemplateShape::Poster
        );
        assert_eq!(
            template_shape("episode").unwrap(),
            OverlayTemplateShape::Episode
        );
        for stored in ["landscape", "", "Episode"] {
            assert!(
                matches!(
                    template_shape(stored),
                    Err(scryer_application::AppError::Repository(_))
                ),
                "{stored}"
            );
        }
    }

    #[test]
    fn a_retired_stored_push_format_reads_as_none() {
        for retired in ["avif", "webp_lossless", "jpeg"] {
            assert_eq!(stored_push_format(Some(retired.into())), None, "{retired}");
        }
        assert_eq!(stored_push_format(None), None);
        for format in [PushImageFormat::Webp, PushImageFormat::Png] {
            assert_eq!(
                stored_push_format(Some(format.as_str().into())),
                Some(format)
            );
        }
    }
}
