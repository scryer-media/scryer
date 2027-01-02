use std::collections::HashMap;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, EffectiveProfileSlot, LibraryProfileSlot, ProfileSlot,
    ProfileSlotPlacement, ProfileSlotRetireScope, ProfileSlotRetirement, QualityProfileSlotCounts,
    QualityProfileSlotReference, QualityProfileSlotRepository, TitleProfileSlotOverride,
    TitleProfileSlotRows, effective_profile_slots,
};

use scryer_domain::LifecycleEvaluationKey;

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

/// Most title ids one resolver statement binds once a list is too long for a
/// single statement.
const TITLES_PER_STATEMENT: usize = 1_000;

#[derive(Clone)]
pub struct QualityProfileSlotStore {
    datastore: StoreDatastore,
}

impl QualityProfileSlotStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }

    fn now_arg(&self) -> AppResult<SqlArg> {
        self.datastore.timestamp_text_arg(&Utc::now().to_rfc3339())
    }
}

fn require_added(profile_slot: &ProfileSlot) -> AppResult<()> {
    if profile_slot.is_main() {
        return Err(AppError::validation_refused(
            scryer_application::error_reasons::profile_slots::ProfileSlotsReason::MainKeyNotAdded,
            "The main quality profile is not stored as an added one.",
        ));
    }
    Ok(())
}

/// A `COUNT` column, which no statement here can make negative.
fn count_column(row: &SqlRow, column: &str) -> AppResult<u64> {
    Ok(u64::try_from(row.i64(column)?).unwrap_or_default())
}

/// The table's one unique index besides its key holds each library to one
/// key per quality profile; the driver's typed unique-violation kind is that
/// index refusing a second one.
fn classify_library_slot_write(error: AppError) -> AppError {
    if matches!(
        error.repository_kind(),
        Some(scryer_application::RepositoryErrorKind::UniqueViolation)
    ) {
        return AppError::validation_refused(
            scryer_application::error_reasons::profile_slots::ProfileSlotsReason::DuplicateProfile,
            "The library already adds that quality profile.",
        );
    }
    error
}

fn row_to_placement(row: &SqlRow) -> AppResult<ProfileSlotPlacement> {
    let raw = row.text("placement")?;
    ProfileSlotPlacement::parse(&raw).ok_or_else(|| {
        AppError::Repository(format!(
            "quality profile slot has invalid placement '{raw}'"
        ))
    })
}

fn row_to_library_profile_slot(row: &SqlRow) -> AppResult<LibraryProfileSlot> {
    Ok(LibraryProfileSlot {
        library_id: row.text("library_id")?,
        profile_slot: ProfileSlot::from_stored(row.text("profile_slot")?),
        quality_profile_id: row.text("quality_profile_id")?,
        position: row.i64("position")?,
        placement: row_to_placement(row)?,
    })
}

fn row_to_title_override(row: &SqlRow) -> AppResult<TitleProfileSlotOverride> {
    Ok(TitleProfileSlotOverride {
        title_id: row.text("title_id")?,
        profile_slot: ProfileSlot::from_stored(row.text("profile_slot")?),
        enabled: row.bool("enabled")?,
        quality_profile_id: row.opt_text("quality_profile_id")?,
    })
}

async fn execute_write(
    datastore: &StoreDatastore,
    op_name: &'static str,
    sql: &'static str,
    args: Vec<SqlArg>,
) -> AppResult<u64> {
    SqlRuntime::run_in_transaction(datastore, op_name, move |tx| {
        let args = args.clone();
        Box::pin(async move { SqlRuntime::execute(SqlExec::Tx(tx), sql, &args).await })
    })
    .await
}

/// The statements that retire what acquisition tracks under one added key for
/// a scope's titles. Each is bounded to the scope's titles and to rows written
/// under the key; coverage is matched on the exact keys the scope's titles,
/// episodes, seasons and linked films take under it, a primary-key lookup
/// each.
#[derive(Clone)]
struct RetireStatements {
    wanted_sql: String,
    pending_sql: String,
    coverage_sql: String,
    slot: String,
    scope_id: String,
    suffix: String,
}

impl RetireStatements {
    fn new(scope: &ProfileSlotRetireScope, profile_slot: &ProfileSlot) -> AppResult<Self> {
        require_added(profile_slot)?;
        let (title_filter, scope_id) = match scope {
            ProfileSlotRetireScope::Library(library_id) => {
                ("t.library_id = {}", library_id.clone())
            }
            ProfileSlotRetireScope::Title(title_id) => ("t.id = {}", title_id.clone()),
        };
        let slot = profile_slot.as_str().to_string();
        let wanted_sql = format!(
            "DELETE FROM wanted_items
              WHERE profile_slot = {{}}
                AND title_id IN (SELECT t.id FROM titles t WHERE {title_filter})"
        );
        let pending_sql = format!(
            "UPDATE pending_releases SET status = 'dismissed'
              WHERE profile_slot = {{}}
                AND status IN ('waiting', 'standby', 'needs_review')
                AND title_id IN (SELECT t.id FROM titles t WHERE {title_filter})"
        );
        let suffix = format!("#{slot}");
        let coverage_sql = format!(
            "DELETE FROM scope_indexer_coverage
              WHERE scope_key IN (
                    SELECT 'title:' || t.id || {{}} FROM titles t WHERE {title_filter}
                    UNION ALL
                    SELECT 'episode:' || e.id || {{}}
                      FROM episodes e JOIN titles t ON t.id = e.title_id
                     WHERE {title_filter}
                    UNION ALL
                    SELECT 'collection:' || c.id || {{}}
                      FROM collections c JOIN titles t ON t.id = c.title_id
                     WHERE {title_filter}
                    UNION ALL
                    SELECT 'series_movie:' || l.id || {{}}
                      FROM series_movie_links l JOIN titles t ON t.id = l.series_title_id
                     WHERE {title_filter})"
        );
        Ok(Self {
            wanted_sql,
            pending_sql,
            coverage_sql,
            slot,
            scope_id,
            suffix,
        })
    }

    async fn run(&self, tx: &mut SqlTx<'_>) -> AppResult<ProfileSlotRetirement> {
        let slot_and_scope = [
            SqlArg::Text(self.slot.clone()),
            SqlArg::Text(self.scope_id.clone()),
        ];
        let wanted_items =
            SqlRuntime::execute(SqlExec::Tx(tx), &self.wanted_sql, &slot_and_scope).await?;
        let pending_releases =
            SqlRuntime::execute(SqlExec::Tx(tx), &self.pending_sql, &slot_and_scope).await?;
        let coverage_args = (0..4)
            .flat_map(|_| {
                [
                    SqlArg::Text(self.suffix.clone()),
                    SqlArg::Text(self.scope_id.clone()),
                ]
            })
            .collect::<Vec<_>>();
        let coverage_rows =
            SqlRuntime::execute(SqlExec::Tx(tx), &self.coverage_sql, &coverage_args).await?;
        Ok(ProfileSlotRetirement {
            wanted_items,
            pending_releases,
            coverage_rows,
        })
    }
}

#[async_trait]
impl QualityProfileSlotRepository for QualityProfileSlotStore {
    async fn list_library_profile_slots(
        &self,
        library_id: &str,
    ) -> AppResult<Vec<LibraryProfileSlot>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT library_id, profile_slot, quality_profile_id, position, placement
               FROM library_quality_profile_slots
              WHERE library_id = {}
              ORDER BY position, profile_slot",
            &[SqlArg::Text(library_id.to_string())],
        )
        .await?
        .iter()
        .map(row_to_library_profile_slot)
        .collect()
    }

    async fn upsert_library_profile_slot(&self, slot: &LibraryProfileSlot) -> AppResult<()> {
        require_added(&slot.profile_slot)?;
        let now = self.now_arg()?;
        execute_write(
            &self.datastore,
            "upsert_library_profile_slot",
            "INSERT INTO library_quality_profile_slots
             (library_id, profile_slot, quality_profile_id, position, placement,
              created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {}, {})
             ON CONFLICT(library_id, profile_slot) DO UPDATE SET
                quality_profile_id = excluded.quality_profile_id,
                position = excluded.position,
                placement = excluded.placement,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(slot.library_id.clone()),
                SqlArg::Text(slot.profile_slot.as_str().to_string()),
                SqlArg::Text(slot.quality_profile_id.clone()),
                SqlArg::I64(slot.position),
                SqlArg::Text(slot.placement.as_str().to_string()),
                now.clone(),
                now,
            ],
        )
        .await
        .map_err(classify_library_slot_write)?;
        Ok(())
    }

    async fn delete_library_profile_slot(
        &self,
        library_id: &str,
        profile_slot: &ProfileSlot,
    ) -> AppResult<bool> {
        let retire = RetireStatements::new(
            &ProfileSlotRetireScope::Library(library_id.to_string()),
            profile_slot,
        )?;
        let library_id = library_id.to_string();
        let profile_slot = profile_slot.as_str().to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_library_profile_slot", move |tx| {
            let library_id = library_id.clone();
            let profile_slot = profile_slot.clone();
            let retire = retire.clone();
            Box::pin(async move {
                // What acquisition tracked under the key goes in the same
                // transaction, so no pass sees the key gone with its rows
                // still standing, or the rows gone with the key still added.
                retire.run(tx).await?;
                // The titles' choices for the key go with it, so a key the
                // library adds again later starts from the library's choice.
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM title_quality_profile_slots
                      WHERE profile_slot = {}
                        AND title_id IN (SELECT id FROM titles WHERE library_id = {})",
                    &[
                        SqlArg::Text(profile_slot.clone()),
                        SqlArg::Text(library_id.clone()),
                    ],
                )
                .await?;
                let deleted = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM library_quality_profile_slots
                      WHERE library_id = {} AND profile_slot = {}",
                    &[SqlArg::Text(library_id), SqlArg::Text(profile_slot)],
                )
                .await?;
                Ok(deleted > 0)
            })
        })
        .await
    }

    async fn list_title_profile_slot_overrides(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<TitleProfileSlotOverride>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT title_id, profile_slot, enabled, quality_profile_id
               FROM title_quality_profile_slots
              WHERE title_id = {}
              ORDER BY profile_slot",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?
        .iter()
        .map(row_to_title_override)
        .collect()
    }

    async fn upsert_title_profile_slot_override(
        &self,
        choice: &TitleProfileSlotOverride,
    ) -> AppResult<()> {
        require_added(&choice.profile_slot)?;
        // Switching the key off retires what acquisition tracked under it
        // for the title in the same transaction as the choice.
        let retire = if choice.enabled {
            None
        } else {
            Some(RetireStatements::new(
                &ProfileSlotRetireScope::Title(choice.title_id.clone()),
                &choice.profile_slot,
            )?)
        };
        let now = self.now_arg()?;
        let args = vec![
            SqlArg::Text(choice.title_id.clone()),
            SqlArg::Text(choice.profile_slot.as_str().to_string()),
            SqlArg::Bool(choice.enabled),
            SqlArg::OptText(choice.quality_profile_id.clone()),
            now.clone(),
            now,
        ];
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "upsert_title_profile_slot_override",
            move |tx| {
                let retire = retire.clone();
                let args = args.clone();
                Box::pin(async move {
                    if let Some(retire) = retire.as_ref() {
                        retire.run(tx).await?;
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO title_quality_profile_slots
                         (title_id, profile_slot, enabled, quality_profile_id, created_at, updated_at)
                         VALUES ({}, {}, {}, {}, {}, {})
                         ON CONFLICT(title_id, profile_slot) DO UPDATE SET
                            enabled = excluded.enabled,
                            quality_profile_id = excluded.quality_profile_id,
                            updated_at = excluded.updated_at",
                        &args,
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn delete_title_profile_slot_override(
        &self,
        title_id: &str,
        profile_slot: &ProfileSlot,
    ) -> AppResult<bool> {
        let deleted = execute_write(
            &self.datastore,
            "delete_title_profile_slot_override",
            "DELETE FROM title_quality_profile_slots WHERE title_id = {} AND profile_slot = {}",
            vec![
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(profile_slot.as_str().to_string()),
            ],
        )
        .await?;
        Ok(deleted > 0)
    }

    /// One statement per list of titles. The join to the library's added
    /// quality profiles is a seek on that table's key prefix; for a library
    /// that adds none it finds no row, so such a title costs its own key
    /// lookup and nothing more, and its entry is the main quality profile.
    async fn effective_profile_slots_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<EffectiveProfileSlot>>> {
        let exec = self.datastore.read_exec();
        let max_binds = max_binds(&exec);
        let (statement_ids, per_statement) = id_list_statements(
            title_ids,
            1,
            0,
            max_binds,
            TITLES_PER_STATEMENT.min(max_binds),
        );
        let mut slots_by_title = SlotRowsByTitle::new();
        for chunk in statement_ids.chunks(per_statement) {
            if chunk.is_empty() {
                continue;
            }
            fetch_title_slot_rows(self.datastore.read_exec(), chunk, &mut slots_by_title).await?;
        }
        Ok(title_ids
            .iter()
            .map(|title_id| {
                (
                    title_id.clone(),
                    effective_slots_from_rows(&slots_by_title, title_id),
                )
            })
            .collect())
    }

    /// The same statements as [`Self::effective_profile_slots_for_titles`],
    /// kept unfolded so switched-off choices stay visible.
    async fn title_profile_slot_rows(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, TitleProfileSlotRows>> {
        let exec = self.datastore.read_exec();
        let max_binds = max_binds(&exec);
        let (statement_ids, per_statement) = id_list_statements(
            title_ids,
            1,
            0,
            max_binds,
            TITLES_PER_STATEMENT.min(max_binds),
        );
        let mut slots_by_title = SlotRowsByTitle::new();
        for chunk in statement_ids.chunks(per_statement) {
            if chunk.is_empty() {
                continue;
            }
            fetch_title_slot_rows(self.datastore.read_exec(), chunk, &mut slots_by_title).await?;
        }
        Ok(slots_by_title
            .into_iter()
            .map(|(title_id, (library_slots, title_choices))| {
                (
                    title_id,
                    TitleProfileSlotRows {
                        library_slots,
                        title_choices,
                    },
                )
            })
            .collect())
    }

    async fn list_all_library_profile_slots(&self) -> AppResult<Vec<LibraryProfileSlot>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT library_id, profile_slot, quality_profile_id, position, placement
               FROM library_quality_profile_slots
              ORDER BY library_id, position, profile_slot",
            &[],
        )
        .await?
        .iter()
        .map(row_to_library_profile_slot)
        .collect()
    }

    /// One statement grouping the per-library keys twice.
    async fn libraries_by_added_quality_profile_count(&self) -> AppResult<Vec<(u64, u64)>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT added, COUNT(*) AS libraries
               FROM (SELECT library_id, COUNT(*) AS added
                       FROM library_quality_profile_slots
                      GROUP BY library_id) AS per_library
              GROUP BY added
              ORDER BY added",
            &[],
        )
        .await?
        .iter()
        .map(|row| Ok((count_column(row, "added")?, count_column(row, "libraries")?)))
        .collect()
    }

    /// Three counting statements. Titles are counted through their library
    /// index and switched-off choices through the choice table's key; the
    /// lifecycle statement repeats the active-candidate index's own
    /// predicate, so it reads that partial index rather than every candidate
    /// ever written.
    async fn quality_profile_slot_counts(&self) -> AppResult<QualityProfileSlotCounts> {
        let mut counts = QualityProfileSlotCounts::default();
        if let Some(row) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS titles
               FROM titles
              WHERE library_id IN (SELECT library_id FROM library_quality_profile_slots)",
            &[],
        )
        .await?
        {
            counts.titles_in_libraries_with_added = count_column(&row, "titles")?;
        }
        if let Some(row) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(DISTINCT title_id) AS titles
               FROM title_quality_profile_slots
              WHERE enabled = {}",
            &[SqlArg::Bool(false)],
        )
        .await?
        {
            counts.titles_with_added_switched_off = count_column(&row, "titles")?;
        }
        for row in SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT profile_slot, COUNT(*) AS candidates
               FROM lifecycle_candidates
              WHERE state NOT IN ('succeeded', 'failed', 'canceled', 'excluded')
              GROUP BY profile_slot",
            &[],
        )
        .await?
        {
            let candidates = count_column(&row, "candidates")?;
            match LifecycleEvaluationKey::from_stored(&row.text("profile_slot")?) {
                LifecycleEvaluationKey::WholeTitle => {
                    counts.active_lifecycle_candidates_whole_title += candidates;
                }
                LifecycleEvaluationKey::Profile(slot) if slot.is_main() => {
                    counts.active_lifecycle_candidates_main += candidates;
                }
                LifecycleEvaluationKey::Profile(_) => {
                    counts.active_lifecycle_candidates_added += candidates;
                }
            }
        }
        Ok(counts)
    }

    /// One transaction of three statements; see [`RetireStatements`].
    async fn retire_profile_slot_state(
        &self,
        scope: &ProfileSlotRetireScope,
        profile_slot: &ProfileSlot,
    ) -> AppResult<ProfileSlotRetirement> {
        let retire = RetireStatements::new(scope, profile_slot)?;
        SqlRuntime::run_in_transaction(&self.datastore, "retire_profile_slot_state", move |tx| {
            let retire = retire.clone();
            Box::pin(async move { retire.run(tx).await })
        })
        .await
    }

    /// One transaction. Each chunk of titles takes one upsert (or, switching
    /// on, one update) and, switching off, the three retire statements bound
    /// to the chunk's ids. Only titles whose library adds the key when the
    /// statement runs get a choice written.
    async fn set_titles_profile_slot_enabled(
        &self,
        profile_slot: &ProfileSlot,
        title_ids: &[String],
        enabled: bool,
    ) -> AppResult<u64> {
        require_added(profile_slot)?;
        if title_ids.is_empty() {
            return Ok(0);
        }
        // The coverage statement binds the chunk four times, with the key's
        // suffix once each time.
        let per_statement = TITLES_PER_STATEMENT
            .min(max_binds(&self.datastore.read_exec()).saturating_sub(8) / 4)
            .max(1);
        let chunks = title_ids
            .chunks(per_statement)
            .map(<[String]>::to_vec)
            .collect::<Vec<_>>();
        let slot = profile_slot.as_str().to_string();
        let now = self.now_arg()?;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_titles_profile_slot_enabled",
            move |tx| {
                let chunks = chunks.clone();
                let slot = slot.clone();
                let now = now.clone();
                Box::pin(async move {
                    let mut changed = 0;
                    for chunk in &chunks {
                        changed +=
                            switch_titles_profile_slot_chunk(tx, &slot, chunk, enabled, &now)
                                .await?;
                    }
                    Ok(changed)
                })
            },
        )
        .await
    }

    /// The library side is one row per added key. The title side reads the
    /// distinct profiles titles fill a key with from the index on that
    /// column, so its size follows the quality profiles, not the titles.
    async fn quality_profile_slot_references(&self) -> AppResult<Vec<QualityProfileSlotReference>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT quality_profile_id, library_id
               FROM library_quality_profile_slots
             UNION ALL
             SELECT DISTINCT quality_profile_id, CAST(NULL AS TEXT) AS library_id
               FROM title_quality_profile_slots
              WHERE quality_profile_id IS NOT NULL",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(QualityProfileSlotReference {
                quality_profile_id: row.text("quality_profile_id")?,
                library_id: row.opt_text("library_id")?,
            })
        })
        .collect()
    }
}

/// Switch the added key `slot` on or off for one chunk of titles, in the
/// caller's transaction; see
/// [`QualityProfileSlotRepository::set_titles_profile_slot_enabled`].
async fn switch_titles_profile_slot_chunk(
    tx: &mut SqlTx<'_>,
    slot: &str,
    title_ids: &[String],
    enabled: bool,
    now: &SqlArg,
) -> AppResult<u64> {
    let placeholders = vec!["{}"; title_ids.len()].join(", ");
    let ids = || title_ids.iter().cloned().map(SqlArg::Text);
    if enabled {
        let args = [
            SqlArg::Bool(true),
            now.clone(),
            SqlArg::Text(slot.to_string()),
            SqlArg::Bool(false),
        ]
        .into_iter()
        .chain(ids())
        .collect::<Vec<_>>();
        return SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "UPDATE title_quality_profile_slots SET enabled = {{}}, updated_at = {{}}
                  WHERE profile_slot = {{}} AND enabled = {{}}
                    AND title_id IN ({placeholders})"
            ),
            &args,
        )
        .await;
    }
    // What acquisition tracked under the key for these titles goes in the
    // same transaction as their choices, as a single title's switch-off does.
    let slot_and_ids = std::iter::once(SqlArg::Text(slot.to_string()))
        .chain(ids())
        .collect::<Vec<_>>();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "DELETE FROM wanted_items
              WHERE profile_slot = {{}} AND title_id IN ({placeholders})"
        ),
        &slot_and_ids,
    )
    .await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "UPDATE pending_releases SET status = 'dismissed'
              WHERE profile_slot = {{}}
                AND status IN ('waiting', 'standby', 'needs_review')
                AND title_id IN ({placeholders})"
        ),
        &slot_and_ids,
    )
    .await?;
    let suffix = format!("#{slot}");
    let coverage_args = (0..4)
        .flat_map(|_| std::iter::once(SqlArg::Text(suffix.clone())).chain(ids()))
        .collect::<Vec<_>>();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "DELETE FROM scope_indexer_coverage
              WHERE scope_key IN (
                    SELECT 'title:' || t.id || {{}} FROM titles t WHERE t.id IN ({placeholders})
                    UNION ALL
                    SELECT 'episode:' || e.id || {{}} FROM episodes e
                     WHERE e.title_id IN ({placeholders})
                    UNION ALL
                    SELECT 'collection:' || c.id || {{}} FROM collections c
                     WHERE c.title_id IN ({placeholders})
                    UNION ALL
                    SELECT 'series_movie:' || l.id || {{}} FROM series_movie_links l
                     WHERE l.series_title_id IN ({placeholders}))"
        ),
        &coverage_args,
    )
    .await?;
    let args = [
        SqlArg::Text(slot.to_string()),
        SqlArg::Bool(false),
        now.clone(),
        now.clone(),
        SqlArg::Text(slot.to_string()),
    ]
    .into_iter()
    .chain(ids())
    .collect::<Vec<_>>();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "INSERT INTO title_quality_profile_slots
             (title_id, profile_slot, enabled, quality_profile_id, created_at, updated_at)
             SELECT t.id, {{}}, {{}}, NULL, {{}}, {{}}
               FROM titles t
               JOIN library_quality_profile_slots ls
                 ON ls.library_id = t.library_id AND ls.profile_slot = {{}}
              WHERE t.id IN ({placeholders})
             ON CONFLICT(title_id, profile_slot) DO UPDATE SET
                enabled = excluded.enabled,
                updated_at = excluded.updated_at"
        ),
        &args,
    )
    .await
}

/// Each title's library quality profiles and its own choices, as read.
type SlotRowsByTitle = HashMap<String, (Vec<LibraryProfileSlot>, Vec<TitleProfileSlotOverride>)>;

/// One statement of the effective quality profile read, for `title_ids`.
async fn fetch_title_slot_rows(
    exec: SqlExec<'_, '_>,
    title_ids: &[String],
    slots_by_title: &mut SlotRowsByTitle,
) -> AppResult<()> {
    let placeholders = vec!["{}"; title_ids.len()].join(", ");
    let rows = SqlRuntime::fetch_all(
        exec,
        &format!(
            "SELECT t.id AS title_id, ls.library_id, ls.profile_slot,
                    ls.quality_profile_id, ls.position, ls.placement,
                    ts.enabled AS title_enabled,
                    ts.quality_profile_id AS title_quality_profile_id
               FROM titles t
               JOIN library_quality_profile_slots ls ON ls.library_id = t.library_id
               LEFT JOIN title_quality_profile_slots ts
                      ON ts.title_id = t.id AND ts.profile_slot = ls.profile_slot
              WHERE t.id IN ({placeholders})"
        ),
        &title_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>(),
    )
    .await?;
    for row in &rows {
        let title_id = row.text("title_id")?;
        let library_slot = row_to_library_profile_slot(row)?;
        let title_choice = match row.opt_bool("title_enabled")? {
            Some(enabled) => Some(TitleProfileSlotOverride {
                title_id: title_id.clone(),
                profile_slot: library_slot.profile_slot.clone(),
                enabled,
                quality_profile_id: row.opt_text("title_quality_profile_id")?,
            }),
            None => None,
        };
        let (library_slots, title_choices) = slots_by_title.entry(title_id).or_default();
        library_slots.push(library_slot);
        title_choices.extend(title_choice);
    }
    Ok(())
}

fn effective_slots_from_rows(
    slots_by_title: &SlotRowsByTitle,
    title_id: &str,
) -> Vec<EffectiveProfileSlot> {
    match slots_by_title.get(title_id) {
        Some((library_slots, title_choices)) => {
            effective_profile_slots(library_slots, title_choices)
        }
        None => vec![EffectiveProfileSlot::Main],
    }
}

/// One title's effective quality profiles, read through `exec`, for a caller
/// that holds its own executor.
pub(crate) async fn load_effective_profile_slots_for_title(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<Vec<EffectiveProfileSlot>> {
    let mut slots_by_title = SlotRowsByTitle::new();
    fetch_title_slot_rows(exec, &[title_id.to_string()], &mut slots_by_title).await?;
    Ok(effective_slots_from_rows(&slots_by_title, title_id))
}

/// Switch `keys` off for the new title `title_id` in `library_id`, in the
/// caller's transaction. Only keys the library adds when the statement runs
/// are written, so a profile removed from the library since the keys were
/// checked leaves no choice behind. One statement, and none for no keys.
pub(crate) async fn insert_switched_off_profiles_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    library_id: &str,
    keys: &[ProfileSlot],
) -> AppResult<()> {
    let mut unique: Vec<&ProfileSlot> = Vec::with_capacity(keys.len());
    for key in keys {
        require_added(key)?;
        if !unique.contains(&key) {
            unique.push(key);
        }
    }
    if unique.is_empty() {
        return Ok(());
    }
    let now = tx.timestamp_text_arg(&Utc::now().to_rfc3339())?;
    let mut sql = String::from(
        "INSERT INTO title_quality_profile_slots
         (title_id, profile_slot, enabled, quality_profile_id, created_at, updated_at)
         SELECT {}, profile_slot, {}, NULL, {}, {}
           FROM library_quality_profile_slots
          WHERE library_id = {} AND profile_slot IN (",
    );
    let mut args = Vec::with_capacity(unique.len() + 5);
    args.extend([
        SqlArg::Text(title_id.to_string()),
        SqlArg::Bool(false),
        now.clone(),
        now,
        SqlArg::Text(library_id.to_string()),
    ]);
    for (index, key) in unique.iter().enumerate() {
        if index > 0 {
            sql.push_str(", ");
        }
        sql.push_str("{}");
        args.push(SqlArg::Text(key.as_str().to_string()));
    }
    sql.push_str(
        ")
         ON CONFLICT(title_id, profile_slot) DO UPDATE SET
            enabled = excluded.enabled,
            quality_profile_id = excluded.quality_profile_id,
            updated_at = excluded.updated_at",
    );
    SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
    Ok(())
}

#[cfg(test)]
#[path = "profile_slot_store_tests.rs"]
mod tests;
