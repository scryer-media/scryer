//! Subtitle language profiles, their assignments, and the stored list of
//! media files missing a wanted subtitle.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::subtitles::missing::{
    SubtitleMissingCursor, SubtitleMissingOcrFilter, SubtitleMissingPageCursor,
    SubtitleMissingPageRow, SubtitleMissingPosition, SubtitleMissingRebuild, SubtitleMissingRow,
    SubtitleOcrState, rebuild_scope,
};
use scryer_application::subtitles::profiles::{
    DEFAULT_SUBTITLE_PROFILE_ID, LibrarySubtitleProfile, SubtitleLanguageProfile,
    SubtitleProfileCutoff, SubtitleProfileItem,
};
use scryer_application::subtitles::upgrade::SubtitleUpgradeRow;
use scryer_application::subtitles::wanted::SubtitleLanguagePref;
use scryer_application::{AppError, AppResult, SubtitleWantedRepository};

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

/// Ids one `IN (...)` statement binds when the whole list does not fit.
const ID_CHUNK: usize = 900;
/// The rows whose stored facet this build can read. The few others are found
/// once, by the gaps between the known facets in the due index, so a count of
/// a library still reads only its own index.
const READABLE_FACET_SQL: &str = "media_file_id NOT IN (SELECT unreadable.media_file_id \
     FROM subtitle_missing unreadable \
     WHERE unreadable.monitored = TRUE \
       AND (unreadable.facet < 'anime' \
        OR (unreadable.facet > 'anime' AND unreadable.facet < 'movie') \
        OR (unreadable.facet > 'movie' AND unreadable.facet < 'series') \
        OR unreadable.facet > 'series') \
       AND LOWER(unreadable.facet) NOT IN ('anime', 'movie', 'series'))";
/// The same condition for the OCR reads, which read each row they consider.
const READABLE_OCR_FACET_SQL: &str = "LOWER(facet) IN ('anime', 'movie', 'series')";
/// Marks one `DELETE` clears: two binds each.
const MARK_CHUNK: usize = 400;

#[derive(Clone)]
pub struct SubtitleWantedStore {
    datastore: StoreDatastore,
}

impl SubtitleWantedStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

/// One missing row as the upsert binds it.
#[derive(Clone)]
struct MissingWrite {
    media_file_id: String,
    title_id: String,
    library_id: String,
    facet: String,
    monitored: bool,
    sort_title: String,
    season_number: i64,
    episode_number: i64,
    missing: String,
    due_at: String,
    ocr_state: Option<&'static str>,
    ocr_failure_reason: Option<String>,
}

fn placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// A due time as fixed-width UTC text, so that SQLite's text order is time
/// order. Postgres parses it into a timestamptz.
fn due_text(value: DateTime<Utc>) -> String {
    value.format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

fn now_text() -> String {
    due_text(Utc::now())
}

fn json_err(error: scryer_codec::json::JsonError) -> AppError {
    AppError::Repository(format!("subtitle profile JSON: {error}"))
}

fn profile_from_row(row: &SqlRow) -> AppResult<SubtitleLanguageProfile> {
    let items: Vec<SubtitleProfileItem> =
        scryer_codec::json::from_str(&row.text("items_json")?).map_err(json_err)?;
    Ok(SubtitleLanguageProfile {
        id: row.text("id")?,
        name: row.text("name")?,
        items,
        cutoff: SubtitleProfileCutoff::from_stored(
            &row.text("cutoff_kind")?,
            row.opt_i64("cutoff_position")?,
        ),
    })
}

fn missing_from_row(row: &SqlRow) -> AppResult<SubtitleMissingRow> {
    let missing: Vec<SubtitleLanguagePref> =
        scryer_codec::json::from_str(&row.text("missing_json")?).map_err(json_err)?;
    Ok(SubtitleMissingRow {
        media_file_id: row.text("media_file_id")?,
        title_id: row.text("title_id")?,
        library_id: row.text("library_id")?,
        facet: row.text("facet")?,
        monitored: row.bool("monitored")?,
        sort_title: row.text("sort_title")?,
        position: SubtitleMissingPosition {
            season: row.i64("season_number")?,
            episode: row.i64("episode_number")?,
        },
        missing,
        due_at: row.timestamp("due_at")?,
        // A state this build does not know reads as none: providers are
        // searched for the file as before.
        ocr_state: row
            .opt_text("ocr_state")?
            .as_deref()
            .and_then(SubtitleOcrState::parse),
        ocr_failure_reason: row.opt_text("ocr_failure_reason")?,
    })
}

/// The condition that keeps the rows `filter` keeps, on `column`. The state
/// is written into the statement, so a fixed value serves the index seek on
/// both stores.
fn ocr_filter_sql(filter: SubtitleMissingOcrFilter, column: &str) -> String {
    match filter {
        SubtitleMissingOcrFilter::Any => String::new(),
        SubtitleMissingOcrFilter::State(state) => {
            format!("AND {column} = '{}'", state.as_str())
        }
        SubtitleMissingOcrFilter::None => format!("AND {column} IS NULL"),
    }
}

const MISSING_COLUMNS: &str = "media_file_id, title_id, library_id, facet, monitored, sort_title,
     season_number, episode_number, missing_json, due_at, ocr_state, ocr_failure_reason";

/// [`MISSING_COLUMNS`] qualified by the `m` alias, for joined reads.
const MISSING_COLUMNS_M: &str = "m.media_file_id, m.title_id, m.library_id, m.facet, m.monitored,
     m.sort_title, m.season_number, m.episode_number, m.missing_json, m.due_at, m.ocr_state, m.ocr_failure_reason";

#[async_trait]
impl SubtitleWantedRepository for SubtitleWantedStore {
    async fn list_subtitle_profiles(&self) -> AppResult<Vec<SubtitleLanguageProfile>> {
        let mut profiles = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, name, items_json, cutoff_kind, cutoff_position
               FROM subtitle_language_profiles
              ORDER BY name",
            &[],
        )
        .await?
        .iter()
        .map(profile_from_row)
        .collect::<AppResult<Vec<_>>>()?;
        if !profiles.iter().any(SubtitleLanguageProfile::is_default) {
            profiles.push(SubtitleLanguageProfile::empty_default());
        }
        profiles.sort_by_key(|profile| !profile.is_default());
        Ok(profiles)
    }

    async fn list_subtitle_profiles_page(
        &self,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<SubtitleLanguageProfile>> {
        // The default is read by its key and the others in name order, so
        // the name index serves the page. The default is position zero.
        let mut profiles = Vec::new();
        if offset == 0 && limit > 0 {
            profiles.push(
                self.get_subtitle_profile(DEFAULT_SUBTITLE_PROFILE_ID)
                    .await?
                    .unwrap_or_else(SubtitleLanguageProfile::empty_default),
            );
        }
        let others = limit - profiles.len();
        if others == 0 {
            return Ok(profiles);
        }
        for row in &SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, name, items_json, cutoff_kind, cutoff_position
               FROM subtitle_language_profiles
              WHERE id <> {}
              ORDER BY name
              LIMIT {} OFFSET {}",
            &[
                SqlArg::Text(DEFAULT_SUBTITLE_PROFILE_ID.to_string()),
                SqlArg::I64(i64::try_from(others).unwrap_or(i64::MAX)),
                SqlArg::I64(i64::try_from(offset.saturating_sub(1)).unwrap_or(i64::MAX)),
            ],
        )
        .await?
        {
            profiles.push(profile_from_row(row)?);
        }
        Ok(profiles)
    }

    async fn count_subtitle_profiles(&self) -> AppResult<i64> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS others FROM subtitle_language_profiles WHERE id <> {}",
            &[SqlArg::Text(DEFAULT_SUBTITLE_PROFILE_ID.to_string())],
        )
        .await?;
        // The default counts whether or not its row was written.
        Ok(row
            .map_or(Ok(0), |row| row.i64("others"))?
            .saturating_add(1))
    }

    async fn list_libraries_of_subtitle_profiles(
        &self,
        profile_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let mut rows = fetch_in(&self.datastore, profile_ids, |list| {
            format!(
                "SELECT library_id, profile_id FROM library_subtitle_profiles
                  WHERE profile_id IN ({list})"
            )
        })
        .await?
        .iter()
        .map(|row| Ok((row.text("library_id")?, row.text("profile_id")?)))
        .collect::<AppResult<Vec<_>>>()?;
        rows.sort();
        Ok(rows)
    }

    async fn list_named_library_subtitle_profiles(&self) -> AppResult<Vec<LibrarySubtitleProfile>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT l.library_id, l.profile_id, p.name AS profile_name
               FROM library_subtitle_profiles l
               JOIN subtitle_language_profiles p ON p.id = l.profile_id
              ORDER BY l.library_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(LibrarySubtitleProfile {
                library_id: row.text("library_id")?,
                profile_id: row.text("profile_id")?,
                profile_name: row.text("profile_name")?,
            })
        })
        .collect()
    }

    async fn get_subtitle_profile(
        &self,
        profile_id: &str,
    ) -> AppResult<Option<SubtitleLanguageProfile>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, name, items_json, cutoff_kind, cutoff_position
               FROM subtitle_language_profiles
              WHERE id = {}",
            &[SqlArg::Text(profile_id.to_string())],
        )
        .await?
        .first()
        .map(profile_from_row)
        .transpose()
    }

    async fn save_subtitle_profile(&self, profile: &SubtitleLanguageProfile) -> AppResult<()> {
        let items_json = scryer_codec::json::to_string(&profile.items).map_err(json_err)?;
        let profile = profile.clone();
        let now = now_text();
        SqlRuntime::run_in_transaction(&self.datastore, "save_subtitle_profile", move |tx| {
            let profile = profile.clone();
            let items_json = items_json.clone();
            let now = now.clone();
            Box::pin(async move {
                let taken = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT id FROM subtitle_language_profiles WHERE name = {} AND id <> {}",
                    &[
                        SqlArg::Text(profile.name.clone()),
                        SqlArg::Text(profile.id.clone()),
                    ],
                )
                .await?;
                if taken.is_some() {
                    return Err(AppError::validation_refused(
                        scryer_application::SubtitleReason::ProfileNameTaken,
                        "another subtitle language profile has this name",
                    ));
                }
                let now_arg = tx.timestamp_text_arg(&now)?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO subtitle_language_profiles
                         (id, name, items_json, cutoff_kind, cutoff_position, created_at, updated_at)
                     VALUES ({}, {}, {}, {}, {}, {}, {})
                     ON CONFLICT (id) DO UPDATE SET
                         name = excluded.name,
                         items_json = excluded.items_json,
                         cutoff_kind = excluded.cutoff_kind,
                         cutoff_position = excluded.cutoff_position,
                         updated_at = excluded.updated_at",
                    &[
                        SqlArg::Text(profile.id.clone()),
                        SqlArg::Text(profile.name.clone()),
                        SqlArg::Text(items_json),
                        SqlArg::Text(profile.cutoff.kind().to_string()),
                        SqlArg::OptI64(profile.cutoff.position()),
                        now_arg.clone(),
                        now_arg,
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn delete_subtitle_profile(&self, profile_id: &str) -> AppResult<bool> {
        let deleted = SqlRuntime::execute_write(
            &self.datastore,
            "delete_subtitle_profile",
            "DELETE FROM subtitle_language_profiles
              WHERE id = {}
                AND NOT EXISTS (SELECT 1 FROM library_subtitle_profiles WHERE profile_id = {})
                AND NOT EXISTS (SELECT 1 FROM title_subtitle_profiles WHERE profile_id = {})",
            vec![
                SqlArg::Text(profile_id.to_string()),
                SqlArg::Text(profile_id.to_string()),
                SqlArg::Text(profile_id.to_string()),
            ],
        )
        .await?;
        Ok(deleted > 0)
    }

    async fn count_subtitle_profile_users(&self, profile_id: &str) -> AppResult<i64> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT (SELECT COUNT(*) FROM library_subtitle_profiles WHERE profile_id = {})
                  + (SELECT COUNT(*) FROM title_subtitle_profiles WHERE profile_id = {}) AS users",
            &[
                SqlArg::Text(profile_id.to_string()),
                SqlArg::Text(profile_id.to_string()),
            ],
        )
        .await?;
        row.map_or(Ok(0), |row| row.i64("users"))
    }

    async fn list_library_subtitle_profiles(&self) -> AppResult<Vec<(String, String)>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT library_id, profile_id FROM library_subtitle_profiles",
            &[],
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("library_id")?, row.text("profile_id")?)))
        .collect()
    }

    async fn set_library_subtitle_profile(
        &self,
        library_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<()> {
        set_assignment(
            &self.datastore,
            "set_library_subtitle_profile",
            "library_subtitle_profiles",
            "library_id",
            library_id,
            profile_id,
        )
        .await
    }

    async fn list_title_subtitle_profiles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let rows = fetch_in(&self.datastore, title_ids, |list| {
            format!(
                "SELECT title_id, profile_id FROM title_subtitle_profiles
                      WHERE title_id IN ({list})"
            )
        })
        .await?;
        rows.iter()
            .map(|row| Ok((row.text("title_id")?, row.text("profile_id")?)))
            .collect()
    }

    async fn set_title_subtitle_profile(
        &self,
        title_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<()> {
        set_assignment(
            &self.datastore,
            "set_title_subtitle_profile",
            "title_subtitle_profiles",
            "title_id",
            title_id,
            profile_id,
        )
        .await
    }

    async fn list_subtitle_missing_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        let rows = fetch_in(&self.datastore, title_ids, |list| {
            format!("SELECT {MISSING_COLUMNS} FROM subtitle_missing WHERE title_id IN ({list})")
        })
        .await?;
        rows.iter().map(missing_from_row).collect()
    }

    async fn list_subtitle_missing_title_ids_after(
        &self,
        after: &str,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        let args = vec![
            SqlArg::Text(after.to_string()),
            SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
        ];
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT DISTINCT title_id FROM subtitle_missing
              WHERE title_id > {}
              ORDER BY title_id
              LIMIT {}",
            &args,
        )
        .await?
        .iter()
        .map(|row| row.text("title_id"))
        .collect()
    }

    async fn apply_subtitle_missing_changes(
        &self,
        upserts: &[SubtitleMissingRow],
        removed: &[String],
    ) -> AppResult<()> {
        if upserts.is_empty() && removed.is_empty() {
            return Ok(());
        }
        let now = now_text();
        let mut rows = Vec::with_capacity(upserts.len());
        for row in upserts {
            rows.push(MissingWrite {
                media_file_id: row.media_file_id.clone(),
                title_id: row.title_id.clone(),
                library_id: row.library_id.clone(),
                facet: row.facet.clone(),
                monitored: row.monitored,
                sort_title: row.sort_title.clone(),
                season_number: row.position.season,
                episode_number: row.position.episode,
                missing: scryer_codec::json::to_string(&row.missing).map_err(json_err)?,
                due_at: due_text(row.due_at),
                ocr_state: row.ocr_state.map(SubtitleOcrState::as_str),
                ocr_failure_reason: row.ocr_failure_reason.clone(),
            });
        }
        let removed = removed.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "apply_subtitle_missing_changes",
            move |tx| {
                let rows = rows.clone();
                let removed = removed.clone();
                let now = now.clone();
                Box::pin(async move {
                    let limit = max_binds(&SqlExec::Tx(tx));
                    let (removed, per_statement) =
                        id_list_statements(&removed, 1, 0, limit, ID_CHUNK);
                    for chunk in removed.chunks(per_statement) {
                        if chunk.is_empty() {
                            continue;
                        }
                        let sql = format!(
                            "DELETE FROM subtitle_missing WHERE media_file_id IN ({})",
                            placeholders(chunk.len())
                        );
                        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
                        tx.execute(&sql, &args).await?;
                    }
                    let mut values = Vec::with_capacity(rows.len());
                    for row in rows {
                        values.push(vec![
                            SqlArg::Text(row.media_file_id),
                            SqlArg::Text(row.title_id),
                            SqlArg::Text(row.library_id),
                            SqlArg::Text(row.facet),
                            SqlArg::Bool(row.monitored),
                            SqlArg::Text(row.sort_title),
                            SqlArg::I64(row.season_number),
                            SqlArg::I64(row.episode_number),
                            SqlArg::Text(row.missing),
                            tx.timestamp_text_arg(&row.due_at)?,
                            tx.timestamp_text_arg(&now)?,
                            SqlArg::OptText(row.ocr_state.map(str::to_string)),
                            SqlArg::OptText(row.ocr_failure_reason),
                        ]);
                    }
                    SqlRuntime::execute_batch_insert(
                        tx,
                        "INSERT INTO subtitle_missing
                             (media_file_id, title_id, library_id, facet, monitored, sort_title,
                              season_number, episode_number, missing_json, due_at, updated_at,
                              ocr_state, ocr_failure_reason)",
                        13,
                        values,
                        "ON CONFLICT (media_file_id) DO UPDATE SET
                             title_id = excluded.title_id,
                             library_id = excluded.library_id,
                             facet = excluded.facet,
                             monitored = excluded.monitored,
                             sort_title = excluded.sort_title,
                             season_number = excluded.season_number,
                             episode_number = excluded.episode_number,
                             missing_json = excluded.missing_json,
                             due_at = excluded.due_at,
                             updated_at = excluded.updated_at,
                             ocr_state = excluded.ocr_state,
                             ocr_failure_reason = excluded.ocr_failure_reason",
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_due_subtitle_missing(
        &self,
        facet: &str,
        now: DateTime<Utc>,
        after: Option<&SubtitleMissingCursor>,
        limit: usize,
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        let mut args = vec![
            SqlArg::Bool(true),
            SqlArg::Text(facet.to_string()),
            self.datastore.timestamp_text_arg(&due_text(now))?,
        ];
        let keyset = match after {
            Some(after) => {
                let due = self.datastore.timestamp_text_arg(&due_text(after.due_at))?;
                args.push(due.clone());
                args.push(due);
                args.push(SqlArg::Text(after.media_file_id.clone()));
                "AND (due_at > {} OR (due_at = {} AND media_file_id > {}))"
            }
            None => "",
        };
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        let sql = format!(
            "SELECT {MISSING_COLUMNS}
               FROM subtitle_missing
              WHERE monitored = {{}} AND facet = {{}} AND due_at <= {{}} {keyset}
              ORDER BY due_at, media_file_id
              LIMIT {{}}"
        );
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(missing_from_row)
            .collect()
    }

    async fn list_subtitle_missing_page(
        &self,
        library_ids: &[String],
        ocr: SubtitleMissingOcrFilter,
        after: Option<&SubtitleMissingPageCursor>,
        limit: usize,
    ) -> AppResult<Vec<SubtitleMissingPageRow>> {
        let ocr = ocr_filter_sql(ocr, "m.ocr_state");
        let mut libraries = library_ids.to_vec();
        libraries.sort();
        libraries.dedup();
        // One library at a time, in id order, so each read walks the page
        // index in its own order on both stores; a page that ends a library
        // goes on with the next. Libraries before the cursor's are done.
        let mut out = Vec::new();
        for library_id in libraries {
            if out.len() >= limit {
                break;
            }
            let resume = match after {
                Some(after) if library_id < after.library_id => continue,
                Some(after) if library_id == after.library_id => Some(after),
                _ => None,
            };
            let mut args = vec![SqlArg::Text(library_id), SqlArg::Bool(true)];
            let keyset = match resume {
                Some(after) => {
                    args.push(SqlArg::Text(after.sort_title.clone()));
                    args.push(SqlArg::Text(after.title_id.clone()));
                    args.push(SqlArg::I64(after.position.season));
                    args.push(SqlArg::I64(after.position.episode));
                    args.push(SqlArg::Text(after.media_file_id.clone()));
                    "AND (m.sort_title, m.title_id, m.season_number, m.episode_number,
                          m.media_file_id) > ({}, {}, {}, {}, {})"
                }
                None => "",
            };
            let remaining = limit - out.len();
            args.push(SqlArg::I64(i64::try_from(remaining).unwrap_or(i64::MAX)));
            // The title and the file are read by key for the page's rows.
            let sql = format!(
                "SELECT {MISSING_COLUMNS_M},
                        COALESCE(t.name, '') AS title_name,
                        COALESCE(f.file_path, '') AS file_path
                   FROM subtitle_missing m
                   LEFT JOIN titles t ON t.id = m.title_id
                   LEFT JOIN media_files f ON f.id = m.media_file_id
                  WHERE m.library_id = {{}} AND m.monitored = {{}} {ocr} {keyset}
                    AND m.{READABLE_FACET_SQL}
                  ORDER BY m.sort_title, m.title_id, m.season_number, m.episode_number,
                           m.media_file_id
                  LIMIT {{}}"
            );
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                out.push(SubtitleMissingPageRow {
                    row: missing_from_row(&row)?,
                    title_name: row.text("title_name")?,
                    file_path: row.text("file_path")?,
                });
            }
        }
        Ok(out)
    }

    async fn list_subtitle_missing_for_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        fetch_in(&self.datastore, media_file_ids, |list| {
            format!(
                "SELECT {MISSING_COLUMNS} FROM subtitle_missing WHERE media_file_id IN ({list})"
            )
        })
        .await?
        .iter()
        .map(missing_from_row)
        .collect()
    }

    async fn count_subtitle_missing(
        &self,
        library_ids: &[String],
        ocr: SubtitleMissingOcrFilter,
    ) -> AppResult<i64> {
        if library_ids.is_empty() {
            return Ok(0);
        }
        let ocr = ocr_filter_sql(ocr, "ocr_state");
        let exec = self.datastore.read_exec();
        let limit = max_binds(&exec);
        // A list too long for one statement is deduplicated and counted in
        // parts, so the parts add up to the whole.
        let (ids, per_statement) = id_list_statements(library_ids, 1, 1, limit, ID_CHUNK);
        let mut total = 0;
        for chunk in ids.chunks(per_statement) {
            let mut args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            args.push(SqlArg::Bool(true));
            let sql = format!(
                "SELECT COUNT(*) AS total FROM subtitle_missing
                  WHERE library_id IN ({}) AND monitored = {{}} {ocr}
                    AND {READABLE_FACET_SQL}",
                placeholders(chunk.len())
            );
            total += SqlRuntime::fetch_optional(self.datastore.read_exec(), &sql, &args)
                .await?
                .map_or(Ok(0), |row| row.i64("total"))?;
        }
        Ok(total)
    }

    async fn set_subtitle_missing_due_at(
        &self,
        media_file_id: &str,
        due_at: DateTime<Utc>,
    ) -> AppResult<()> {
        let due = self.datastore.timestamp_text_arg(&due_text(due_at))?;
        SqlRuntime::execute_write(
            &self.datastore,
            "set_subtitle_missing_due_at",
            "UPDATE subtitle_missing SET due_at = {} WHERE media_file_id = {} AND due_at <> {}",
            vec![due.clone(), SqlArg::Text(media_file_id.to_string()), due],
        )
        .await?;
        Ok(())
    }

    async fn list_subtitle_missing_by_ocr_state(
        &self,
        state: SubtitleOcrState,
        skip_facets: &[String],
        after: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<SubtitleMissingRow>> {
        // The state is written into the statement, so the partial index on
        // OCR rows serves the read on both stores.
        let state = state.as_str();
        let mut args = vec![SqlArg::Bool(true)];
        let skip = if skip_facets.is_empty() {
            String::new()
        } else {
            args.extend(skip_facets.iter().cloned().map(SqlArg::Text));
            format!("AND facet NOT IN ({})", placeholders(skip_facets.len()))
        };
        let keyset = match after {
            Some(after) => {
                args.push(SqlArg::Text(after.to_string()));
                "AND media_file_id > {}"
            }
            None => "",
        };
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        let sql = format!(
            "SELECT {MISSING_COLUMNS}
               FROM subtitle_missing
              WHERE ocr_state = '{state}' AND monitored = {{}} {skip} {keyset}
                AND {READABLE_OCR_FACET_SQL}
              ORDER BY ocr_state, media_file_id
              LIMIT {{}}"
        );
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(missing_from_row)
            .collect()
    }

    async fn count_subtitle_missing_by_ocr_state(&self, state: SubtitleOcrState) -> AppResult<i64> {
        let state = state.as_str();
        let sql = format!(
            "SELECT COUNT(*) AS total FROM subtitle_missing
              WHERE ocr_state = '{state}' AND monitored = {{}}
                AND {READABLE_OCR_FACET_SQL}"
        );
        SqlRuntime::fetch_optional(self.datastore.read_exec(), &sql, &[SqlArg::Bool(true)])
            .await?
            .map_or(Ok(0), |row| row.i64("total"))
    }

    async fn set_subtitle_missing_ocr_state(
        &self,
        media_file_id: &str,
        state: Option<SubtitleOcrState>,
        failure_reason: Option<&str>,
    ) -> AppResult<()> {
        let state = SqlArg::OptText(state.map(|state| state.as_str().to_string()));
        let reason = SqlArg::OptText(failure_reason.map(str::to_string));
        SqlRuntime::execute_write(
            &self.datastore,
            "set_subtitle_missing_ocr_state",
            "UPDATE subtitle_missing SET ocr_state = {}, ocr_failure_reason = {}
              WHERE media_file_id = {}
                AND (COALESCE(ocr_state, '') <> COALESCE({}, '')
                     OR COALESCE(ocr_failure_reason, '') <> COALESCE({}, ''))",
            vec![
                state.clone(),
                reason.clone(),
                SqlArg::Text(media_file_id.to_string()),
                state,
                reason,
            ],
        )
        .await?;
        Ok(())
    }

    async fn mark_subtitle_missing_titles(
        &self,
        title_ids: &[String],
        version: i64,
    ) -> AppResult<()> {
        let mut ids = title_ids.to_vec();
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            return Ok(());
        }
        SqlRuntime::run_in_transaction(&self.datastore, "mark_subtitle_missing_titles", move |tx| {
            let ids = ids.clone();
            Box::pin(async move {
                let rows = ids
                    .into_iter()
                    .map(|id| vec![SqlArg::Text(id), SqlArg::I64(version)])
                    .collect();
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO subtitle_missing_marks (title_id, version)",
                    2,
                    rows,
                    "ON CONFLICT (title_id) DO UPDATE SET version = excluded.version",
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn list_marked_subtitle_missing_titles(
        &self,
        limit: usize,
    ) -> AppResult<Vec<(String, i64)>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT title_id, version FROM subtitle_missing_marks ORDER BY title_id LIMIT {}",
            &[SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX))],
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("title_id")?, row.i64("version")?)))
        .collect()
    }

    async fn clear_subtitle_missing_marks(&self, marks: &[(String, i64)]) -> AppResult<()> {
        if marks.is_empty() {
            return Ok(());
        }
        let marks = marks.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "clear_subtitle_missing_marks", move |tx| {
            let marks = marks.clone();
            Box::pin(async move {
                for chunk in marks.chunks(MARK_CHUNK) {
                    let sql = format!(
                        "DELETE FROM subtitle_missing_marks WHERE {}",
                        std::iter::repeat_n("(title_id = {} AND version = {})", chunk.len())
                            .collect::<Vec<_>>()
                            .join(" OR ")
                    );
                    let args = chunk
                        .iter()
                        .flat_map(|(id, version)| [SqlArg::Text(id.clone()), SqlArg::I64(*version)])
                        .collect::<Vec<_>>();
                    tx.execute(&sql, &args).await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn request_subtitle_missing_rebuild(
        &self,
        library_id: Option<&str>,
        version: i64,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "request_subtitle_missing_rebuild",
            "INSERT INTO subtitle_missing_rebuilds (scope, library_id, after_title_id, version)
             VALUES ({}, {}, NULL, {})
             ON CONFLICT (scope) DO UPDATE SET
                 after_title_id = NULL,
                 version = excluded.version",
            vec![
                SqlArg::Text(rebuild_scope(library_id)),
                SqlArg::OptText(library_id.map(str::to_string)),
                SqlArg::I64(version),
            ],
        )
        .await?;
        Ok(())
    }

    async fn list_subtitle_missing_rebuilds(&self) -> AppResult<Vec<SubtitleMissingRebuild>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT library_id, after_title_id, version FROM subtitle_missing_rebuilds
              ORDER BY scope",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(SubtitleMissingRebuild {
                library_id: row.opt_text("library_id")?,
                after_title_id: row.opt_text("after_title_id")?,
                version: row.i64("version")?,
            })
        })
        .collect()
    }

    async fn advance_subtitle_missing_rebuild(
        &self,
        rebuild: &SubtitleMissingRebuild,
        after_title_id: Option<&str>,
    ) -> AppResult<()> {
        let scope = rebuild_scope(rebuild.library_id.as_deref());
        let (sql, args) = match after_title_id {
            Some(after) => (
                "UPDATE subtitle_missing_rebuilds SET after_title_id = {}
                  WHERE scope = {} AND version = {}",
                vec![
                    SqlArg::Text(after.to_string()),
                    SqlArg::Text(scope),
                    SqlArg::I64(rebuild.version),
                ],
            ),
            None => (
                "DELETE FROM subtitle_missing_rebuilds WHERE scope = {} AND version = {}",
                vec![SqlArg::Text(scope), SqlArg::I64(rebuild.version)],
            ),
        };
        SqlRuntime::execute_write(
            &self.datastore,
            "advance_subtitle_missing_rebuild",
            sql,
            args,
        )
        .await?;
        Ok(())
    }
    async fn save_subtitle_upgrade(&self, row: &SubtitleUpgradeRow) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "save_subtitle_upgrade",
            "INSERT INTO subtitle_upgrades (subtitle_download_id, media_file_id, title_id,
                    score, content_hash, attempts, due_at, expires_at)
             VALUES ({}, {}, {}, {}, {}, {}, {}, {})
             ON CONFLICT (subtitle_download_id) DO UPDATE SET
                 media_file_id = excluded.media_file_id,
                 title_id = excluded.title_id,
                 score = excluded.score,
                 content_hash = excluded.content_hash,
                 attempts = excluded.attempts,
                 due_at = excluded.due_at,
                 expires_at = excluded.expires_at",
            vec![
                SqlArg::Text(row.subtitle_download_id.clone()),
                SqlArg::Text(row.media_file_id.clone()),
                SqlArg::Text(row.title_id.clone()),
                SqlArg::I64(i64::from(row.score)),
                SqlArg::Text(row.content_hash.clone()),
                SqlArg::I64(i64::from(row.attempts)),
                self.datastore.timestamp_text_arg(&due_text(row.due_at))?,
                self.datastore
                    .timestamp_text_arg(&due_text(row.expires_at))?,
            ],
        )
        .await?;
        Ok(())
    }

    async fn list_due_subtitle_upgrades(
        &self,
        now: DateTime<Utc>,
        skip_facets: &[scryer_domain::MediaFacet],
        limit: usize,
    ) -> AppResult<Vec<SubtitleUpgradeRow>> {
        let mut args = vec![self.datastore.timestamp_text_arg(&due_text(now))?];
        // A row whose title is gone stays in, so the pass can drop it.
        let skip = if skip_facets.is_empty() {
            String::new()
        } else {
            args.extend(
                skip_facets
                    .iter()
                    .map(|facet| SqlArg::Text(facet.as_str().to_string())),
            );
            format!(
                "AND NOT EXISTS (SELECT 1 FROM titles t
                      WHERE t.id = subtitle_upgrades.title_id AND t.facet IN ({}))",
                placeholders(skip_facets.len())
            )
        };
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        let sql = format!(
            "SELECT subtitle_download_id, media_file_id, title_id, score, content_hash,
                    attempts, due_at, expires_at
               FROM subtitle_upgrades
              WHERE due_at <= {{}} {skip}
              ORDER BY due_at, subtitle_download_id
              LIMIT {{}}"
        );
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(|row| {
                Ok(SubtitleUpgradeRow {
                    subtitle_download_id: row.text("subtitle_download_id")?,
                    media_file_id: row.text("media_file_id")?,
                    title_id: row.text("title_id")?,
                    score: i32::try_from(row.i64("score")?).unwrap_or(i32::MAX),
                    content_hash: row.text("content_hash")?,
                    attempts: i32::try_from(row.i64("attempts")?).unwrap_or(i32::MAX),
                    due_at: row.timestamp("due_at")?,
                    expires_at: row.timestamp("expires_at")?,
                })
            })
            .collect()
    }

    async fn reschedule_subtitle_upgrades(
        &self,
        subtitle_download_ids: &[String],
        due_at: DateTime<Utc>,
    ) -> AppResult<()> {
        let mut ids = subtitle_download_ids.to_vec();
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            return Ok(());
        }
        let due_at = due_text(due_at);
        SqlRuntime::run_in_transaction(&self.datastore, "reschedule_subtitle_upgrades", move |tx| {
            let ids = ids.clone();
            let due_at = due_at.clone();
            Box::pin(async move {
                let limit = max_binds(&SqlExec::Tx(tx));
                let (ids, per_statement) = id_list_statements(&ids, 1, 1, limit, ID_CHUNK);
                for chunk in ids.chunks(per_statement) {
                    if chunk.is_empty() {
                        continue;
                    }
                    let sql = format!(
                        "UPDATE subtitle_upgrades SET due_at = {{}}, attempts = attempts + 1
                          WHERE subtitle_download_id IN ({})",
                        placeholders(chunk.len())
                    );
                    let mut args = vec![tx.timestamp_text_arg(&due_at)?];
                    args.extend(chunk.iter().cloned().map(SqlArg::Text));
                    tx.execute(&sql, &args).await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn delete_subtitle_upgrades(&self, subtitle_download_ids: &[String]) -> AppResult<()> {
        let mut ids = subtitle_download_ids.to_vec();
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            return Ok(());
        }
        SqlRuntime::run_in_transaction(&self.datastore, "delete_subtitle_upgrades", move |tx| {
            let ids = ids.clone();
            Box::pin(async move {
                let limit = max_binds(&SqlExec::Tx(tx));
                let (ids, per_statement) = id_list_statements(&ids, 1, 0, limit, ID_CHUNK);
                for chunk in ids.chunks(per_statement) {
                    if chunk.is_empty() {
                        continue;
                    }
                    let sql = format!(
                        "DELETE FROM subtitle_upgrades WHERE subtitle_download_id IN ({})",
                        placeholders(chunk.len())
                    );
                    let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
                    tx.execute(&sql, &args).await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn clear_subtitle_upgrades(&self) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "clear_subtitle_upgrades",
            "DELETE FROM subtitle_upgrades",
            Vec::new(),
        )
        .await?;
        Ok(())
    }
}

/// Name a profile for one library or title, or remove the row to inherit.
async fn set_assignment(
    datastore: &StoreDatastore,
    op_name: &'static str,
    table: &'static str,
    key_column: &'static str,
    key: &str,
    profile_id: Option<&str>,
) -> AppResult<()> {
    let (sql, args) = match profile_id {
        Some(profile_id) => (
            format!(
                "INSERT INTO {table} ({key_column}, profile_id) VALUES ({{}}, {{}})
                 ON CONFLICT ({key_column}) DO UPDATE SET profile_id = excluded.profile_id"
            ),
            vec![
                SqlArg::Text(key.to_string()),
                SqlArg::Text(profile_id.to_string()),
            ],
        ),
        None => (
            format!("DELETE FROM {table} WHERE {key_column} = {{}}"),
            vec![SqlArg::Text(key.to_string())],
        ),
    };
    SqlRuntime::execute_write(datastore, op_name, &sql, args).await?;
    Ok(())
}

/// Rows of a read keyed by an id list, one statement when the list fits.
async fn fetch_in(
    datastore: &StoreDatastore,
    ids: &[String],
    sql_for: impl Fn(&str) -> String,
) -> AppResult<Vec<SqlRow>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let exec = datastore.read_exec();
    let limit = max_binds(&exec);
    let (ids, per_statement) = id_list_statements(ids, 1, 0, limit, ID_CHUNK);
    let mut rows = Vec::new();
    for chunk in ids.chunks(per_statement) {
        let sql = sql_for(&placeholders(chunk.len()));
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        rows.extend(SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?);
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "subtitle_wanted_store_ocr_tests.rs"]
mod ocr_tests;
