use std::collections::HashMap;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, EffectiveProfileSlot, LibraryProfileSlot, ProfileSlot,
    ProfileSlotPlacement, QualityProfileSlotRepository, TitleProfileSlotOverride,
    effective_profile_slots,
};

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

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
        return Err(AppError::Repository(
            "the main quality profile is not stored as an added one".into(),
        ));
    }
    Ok(())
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
        .await?;
        Ok(())
    }

    async fn delete_library_profile_slot(
        &self,
        library_id: &str,
        profile_slot: &ProfileSlot,
    ) -> AppResult<bool> {
        let library_id = library_id.to_string();
        let profile_slot = profile_slot.as_str().to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_library_profile_slot", move |tx| {
            let library_id = library_id.clone();
            let profile_slot = profile_slot.clone();
            Box::pin(async move {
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
        let now = self.now_arg()?;
        execute_write(
            &self.datastore,
            "upsert_title_profile_slot_override",
            "INSERT INTO title_quality_profile_slots
             (title_id, profile_slot, enabled, quality_profile_id, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {})
             ON CONFLICT(title_id, profile_slot) DO UPDATE SET
                enabled = excluded.enabled,
                quality_profile_id = excluded.quality_profile_id,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(choice.title_id.clone()),
                SqlArg::Text(choice.profile_slot.as_str().to_string()),
                SqlArg::Bool(choice.enabled),
                SqlArg::OptText(choice.quality_profile_id.clone()),
                now.clone(),
                now,
            ],
        )
        .await?;
        Ok(())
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
        let mut slots_by_title: HashMap<
            String,
            (Vec<LibraryProfileSlot>, Vec<TitleProfileSlotOverride>),
        > = HashMap::new();
        for chunk in statement_ids.chunks(per_statement) {
            if chunk.is_empty() {
                continue;
            }
            let placeholders = vec!["{}"; chunk.len()].join(", ");
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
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
                &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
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
        }
        Ok(title_ids
            .iter()
            .map(|title_id| {
                let slots = match slots_by_title.get(title_id) {
                    Some((library_slots, title_choices)) => {
                        effective_profile_slots(library_slots, title_choices)
                    }
                    None => vec![EffectiveProfileSlot::Main],
                };
                (title_id.clone(), slots)
            })
            .collect())
    }
}

#[cfg(test)]
#[path = "profile_slot_store_tests.rs"]
mod tests;
