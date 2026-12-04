//! Storage for the reference bundle: scene numbering per TVDB series, the
//! known release-group list and the names that mean one season of a series.
//!
//! The tables hold exactly one bundle. A new bundle replaces all of them in one
//! transaction; nothing is written while the gateway keeps serving the same one.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::reference_bundle::{
    AppliedReferenceBundle, KnownReleaseGroup, ReferenceBundle, ReferenceBundleRepository,
    ReleaseGroupPlace, ReleaseGroupTier, SceneName, SceneNumberingShow, SceneRange, SeasonName,
};
use scryer_application::{AppError, AppResult};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

#[derive(Clone)]
pub struct ReferenceBundleStore {
    datastore: StoreDatastore,
}

impl ReferenceBundleStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

const REFERENCE_TABLES: [&str; 5] = [
    "scene_numbering_ranges",
    "scene_numbering_names",
    "scene_numbering_shows",
    "known_release_groups",
    "season_names",
];

#[async_trait]
impl ReferenceBundleRepository for ReferenceBundleStore {
    async fn applied_reference_bundle(&self) -> AppResult<Option<AppliedReferenceBundle>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT blake3, format FROM reference_bundle_state WHERE id = 'current'",
            &[],
        )
        .await?;
        row.map(|row| {
            Ok(AppliedReferenceBundle {
                blake3: row.text("blake3")?,
                format: row.i64("format")?,
            })
        })
        .transpose()
    }

    async fn replace_reference_bundle(
        &self,
        blake3: &str,
        bundle: &ReferenceBundle,
    ) -> AppResult<()> {
        let mut shows = Vec::with_capacity(bundle.scene_numbering.len());
        let mut ranges = Vec::new();
        let mut names = Vec::new();
        for show in &bundle.scene_numbering {
            shows.push(vec![
                SqlArg::I64(show.tvdb_id),
                SqlArg::Bool(show.follows_tvdb),
            ]);
            for range in &show.ranges {
                ranges.push(vec![
                    SqlArg::I64(show.tvdb_id),
                    SqlArg::I32(range.tvdb_season),
                    SqlArg::I32(range.tvdb_episode_start),
                    SqlArg::I32(range.tvdb_episode_end),
                    SqlArg::I32(range.scene_season),
                    SqlArg::I32(range.scene_episode_start),
                    SqlArg::OptI32(range.scene_absolute_start),
                ]);
            }
            for (ordinal, name) in show.names.iter().enumerate() {
                names.push(vec![
                    SqlArg::I64(show.tvdb_id),
                    SqlArg::I64(ordinal as i64),
                    SqlArg::Text(name.name.clone()),
                    SqlArg::OptI32(name.scene_season),
                ]);
            }
        }
        let groups = bundle
            .release_groups
            .iter()
            .map(|group| {
                vec![
                    SqlArg::Text(group.key.clone()),
                    SqlArg::Text(group.display.clone()),
                    SqlArg::Text(group.tier.as_str().to_string()),
                    SqlArg::Text(group.place.as_str().to_string()),
                    SqlArg::I64(group.names),
                    SqlArg::OptF64(group.word_risk),
                    SqlArg::Bool(group.joint),
                ]
            })
            .collect::<Vec<_>>();
        let season_names = bundle
            .season_names
            .iter()
            .flat_map(|show| {
                show.names.iter().map(|name| {
                    vec![
                        SqlArg::I64(show.tvdb_id),
                        SqlArg::Text(name.name.clone()),
                        SqlArg::I32(name.season),
                    ]
                })
            })
            .collect::<Vec<_>>();
        // The transaction body may run more than once, so it clones from these.
        let rows = Arc::new((shows, ranges, names, groups, season_names));
        let state = vec![
            SqlArg::Text(blake3.to_string()),
            SqlArg::I64(bundle.format),
            SqlArg::Timestamp(Utc::now()),
        ];

        SqlRuntime::run_in_transaction(&self.datastore, "replace_reference_bundle", move |tx| {
            let rows = rows.clone();
            let state = state.clone();
            Box::pin(async move {
                for table in REFERENCE_TABLES {
                    SqlRuntime::execute(SqlExec::Tx(tx), &format!("DELETE FROM {table}"), &[])
                        .await?;
                }
                let (shows, ranges, names, groups, season_names) = &*rows;
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO scene_numbering_shows (tvdb_id, follows_tvdb)",
                    2,
                    shows.clone(),
                    "",
                )
                .await?;
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO scene_numbering_ranges (tvdb_id, tvdb_season, tvdb_episode_start,
                        tvdb_episode_end, scene_season, scene_episode_start, scene_absolute_start)",
                    7,
                    ranges.clone(),
                    "",
                )
                .await?;
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO scene_numbering_names (tvdb_id, ordinal, name, scene_season)",
                    4,
                    names.clone(),
                    "",
                )
                .await?;
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO known_release_groups (group_key, display, tier, place, names,
                        word_risk, joint)",
                    7,
                    groups.clone(),
                    "",
                )
                .await?;
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO season_names (tvdb_id, name, season)",
                    3,
                    season_names.clone(),
                    "",
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO reference_bundle_state (id, blake3, format, applied_at)
                     VALUES ('current', {}, {}, {})
                     ON CONFLICT (id) DO UPDATE SET blake3 = excluded.blake3,
                        format = excluded.format, applied_at = excluded.applied_at",
                    &state,
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn known_release_groups(&self) -> AppResult<Vec<KnownReleaseGroup>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT group_key, display, tier, place, names, word_risk, joint
               FROM known_release_groups ORDER BY group_key",
            &[],
        )
        .await?;
        rows.iter().map(row_to_group).collect()
    }

    async fn scene_numbering(&self, tvdb_id: i64) -> AppResult<Option<SceneNumberingShow>> {
        let Some(show) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT follows_tvdb FROM scene_numbering_shows WHERE tvdb_id = {}",
            &[SqlArg::I64(tvdb_id)],
        )
        .await?
        else {
            return Ok(None);
        };
        let names = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT name, scene_season FROM scene_numbering_names
              WHERE tvdb_id = {} ORDER BY ordinal",
            &[SqlArg::I64(tvdb_id)],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(SceneName {
                name: row.text("name")?,
                scene_season: row.opt_i32("scene_season")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
        let ranges = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT tvdb_season, tvdb_episode_start, tvdb_episode_end, scene_season,
                    scene_episode_start, scene_absolute_start
               FROM scene_numbering_ranges
              WHERE tvdb_id = {} ORDER BY tvdb_season, tvdb_episode_start",
            &[SqlArg::I64(tvdb_id)],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(SceneRange {
                tvdb_season: row.i32("tvdb_season")?,
                tvdb_episode_start: row.i32("tvdb_episode_start")?,
                tvdb_episode_end: row.i32("tvdb_episode_end")?,
                scene_season: row.i32("scene_season")?,
                scene_episode_start: row.i32("scene_episode_start")?,
                scene_absolute_start: row.opt_i32("scene_absolute_start")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
        Ok(Some(SceneNumberingShow {
            tvdb_id,
            follows_tvdb: show.bool("follows_tvdb")?,
            names,
            ranges,
        }))
    }

    async fn season_names(&self, tvdb_id: i64) -> AppResult<Vec<SeasonName>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT name, season FROM season_names WHERE tvdb_id = {} ORDER BY season, name",
            &[SqlArg::I64(tvdb_id)],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(SeasonName {
                name: row.text("name")?,
                season: row.i32("season")?,
            })
        })
        .collect()
    }
}

fn row_to_group(row: &SqlRow) -> AppResult<KnownReleaseGroup> {
    let stored = |column: &str, value: &str| {
        AppError::Repository(format!(
            "known_release_groups.{column} holds an unknown value: {value}"
        ))
    };
    let tier = row.text("tier")?;
    let place = row.text("place")?;
    Ok(KnownReleaseGroup {
        key: row.text("group_key")?,
        display: row.text("display")?,
        tier: ReleaseGroupTier::parse(&tier).ok_or_else(|| stored("tier", &tier))?,
        place: ReleaseGroupPlace::parse(&place).ok_or_else(|| stored("place", &place))?,
        names: row.i64("names")?,
        word_risk: row.opt_f64("word_risk")?,
        joint: row.bool("joint")?,
    })
}

#[cfg(test)]
#[path = "reference_bundle_tests.rs"]
mod tests;
