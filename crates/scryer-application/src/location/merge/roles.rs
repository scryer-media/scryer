//! Media-role resolution across a merge (T086, FR-068–FR-070).
//!
//! The role of a media file is a property of a **logical slot**, not of a
//! filename. For episodic content that slot is a mapped destination episode and
//! the enforcement point is real: `idx_file_episode_map_one_primary_per_episode`
//! is a partial unique index on `(episode_id, profile_slot) WHERE role =
//! 'primary'`, present and identically defined on both engines (migration
//! 0376; first added on `(episode_id)` by 0158). A source row arriving as `primary` for an episode the
//! destination already covers *violates that index*, so resolution is not a
//! nicety — an unresolved plan fails the transaction.
//!
//! The three rules, and where each falls out:
//!
//! | Rule | Behavior here |
//! |---|---|
//! | FR-068 | A destination primary keeps `primary`; the incoming primary is demoted to `additional`. An incoming primary for a slot with no destination primary stays `primary`. |
//! | FR-069 | Nothing special is needed: the index is per-episode, so one `file_id` can hold `primary` for an uncovered episode and `additional` for a covered one in the same plan. |
//! | FR-070 | No destination row is ever rewritten — [`resolve_media_roles`] only ever emits rows for source files — and every source role change is recorded in [`MergedRolePlan::role_changes`] for the preview. |
//!
//! # The collapse case
//!
//! Two source episodes can map onto one destination episode only when the
//! identity map allowed it, which [`super::map`] does not: it blocks an
//! ambiguous source identity. The collapse handling here is therefore a
//! belt-and-braces path, and it is still deterministic — the lowest source
//! episode id wins the primary claim — because the `(file_id, episode_id)`
//! primary key would otherwise reject the second row.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::location::merge::MergedMediaRole;
use crate::location::merge::map::MergeIdentityMap;

/// One `file_episode_map` row, from either side.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FileEpisodeRoleRow {
    pub file_id: String,
    pub episode_id: String,
    pub role: MergedMediaRole,
    pub is_filler: bool,
    /// The quality profile the file is filed under. Each quality profile keeps
    /// its own primary per episode. Plans persisted before quality profiles
    /// read back as main.
    #[serde(default, skip_serializing_if = "scryer_domain::ProfileSlot::is_main")]
    pub profile_slot: scryer_domain::ProfileSlot,
}

/// Why a source file's role changed. Every variant is a preview line item
/// (FR-070).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoleChangeReason {
    /// The destination already had a primary for this slot, and FR-070 forbids
    /// demoting it, so the incoming file becomes an additional.
    DestinationPrimaryRetained,
    /// Two source rows claimed primary for the same destination episode; the
    /// first by source episode id kept it.
    SourcePrimaryAlreadyClaimed,
    /// Two source episodes collapsed onto one destination episode for the same
    /// file, so their two rows became one.
    CollapsedSourceEpisodes,
}

impl RoleChangeReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DestinationPrimaryRetained => "destination_primary_retained",
            Self::SourcePrimaryAlreadyClaimed => "source_primary_already_claimed",
            Self::CollapsedSourceEpisodes => "collapsed_source_episodes",
        }
    }
}

/// One media file whose role belongs to the *title's* slot rather than to an
/// episode's — a movie's file, or a title-level extra with no episode mapping.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TitleSlotFileRow {
    pub file_id: String,
    pub role: MergedMediaRole,
    /// The quality profile the file is filed under. Each quality profile keeps
    /// its own primary for the title. Plans persisted before quality profiles
    /// read back as main.
    #[serde(default, skip_serializing_if = "scryer_domain::ProfileSlot::is_main")]
    pub profile_slot: scryer_domain::ProfileSlot,
}

/// One role change, as the FR-071 preview renders it.
///
/// The episode ids are `None` for a title-slot file: a movie has one slot and
/// it is the title.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MediaRoleChange {
    pub file_id: String,
    #[serde(default)]
    pub source_episode_id: Option<String>,
    #[serde(default)]
    pub destination_episode_id: Option<String>,
    pub previous_role: MergedMediaRole,
    pub new_role: MergedMediaRole,
    pub reason: RoleChangeReason,
    /// The file's name on disk, filled by the planner from the catalog so the
    /// change can be stated about a file a person recognises. `None` when the
    /// row could not name it; the id stands in.
    #[serde(default)]
    pub file_name: Option<String>,
    /// The destination episode as a person would say it (`S01E03`, `#12`).
    /// `None` for a title-slot file or an episode without a usable number.
    #[serde(default)]
    pub episode_label: Option<String>,
}

impl MediaRoleChange {
    /// The sentence FR-070 asks the preview to show for this change. Phrased
    /// once, here, so the plan item, the GraphQL payload, and any log line
    /// cannot describe the same demotion three different ways.
    ///
    /// Written for the person reading the preview: the file by name, the
    /// episode by number, and what happens to it, in one sentence.
    pub fn describe(&self) -> String {
        let file = match self.file_name.as_deref() {
            Some(name) => format!("\"{name}\""),
            None => format!("file {}", self.file_id),
        };
        let episode = match (
            self.episode_label.as_deref(),
            self.destination_episode_id.as_deref(),
        ) {
            (Some(label), _) => label.to_string(),
            (None, Some(id)) => format!("episode {id}"),
            (None, None) => String::new(),
        };
        let demoted = self.previous_role == MergedMediaRole::Primary
            && self.new_role != MergedMediaRole::Primary;
        match self.reason {
            RoleChangeReason::DestinationPrimaryRetained if episode.is_empty() => format!(
                "The destination already has a primary file, so {file} is kept as an extra copy. Nothing already there is replaced."
            ),
            RoleChangeReason::DestinationPrimaryRetained => format!(
                "The destination already has a primary file for {episode}, so {file} is kept as an extra copy. Nothing already there is replaced."
            ),
            RoleChangeReason::SourcePrimaryAlreadyClaimed if episode.is_empty() => format!(
                "Another file in this move is already the primary, so {file} is kept as an extra copy."
            ),
            RoleChangeReason::SourcePrimaryAlreadyClaimed => format!(
                "Another file in this move is already the primary for {episode}, so {file} is kept as an extra copy."
            ),
            RoleChangeReason::CollapsedSourceEpisodes if demoted => format!(
                "{file} is listed under two episodes here that are one episode at the destination ({episode}). It is listed once there, as an extra copy."
            ),
            RoleChangeReason::CollapsedSourceEpisodes => format!(
                "{file} is listed under two episodes here that are one episode at the destination ({episode}). It is listed once there."
            ),
        }
    }
}

/// The rows Group 1 writes, plus everything the preview has to show.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergedRolePlan {
    /// The post-merge `file_episode_map` rows for the **source** files, keyed
    /// on destination episode ids. Destination rows are untouched and are not
    /// listed.
    pub rows: Vec<FileEpisodeRoleRow>,
    /// The post-merge `media_files.role` values for source files that hang off
    /// the title itself rather than off an episode.
    pub title_slot_rows: Vec<TitleSlotFileRow>,
    pub role_changes: Vec<MediaRoleChange>,
    /// Destination episodes that had no primary and gained one from the source
    /// (FR-068's "stays or becomes primary where none exists").
    pub newly_covered_episodes: BTreeSet<String>,
    /// Source rows whose episode id is not in the map. Non-empty only if the
    /// caller ran resolution against a map that never should have passed
    /// Group 0; the executor treats it as a hard error.
    pub unmapped_rows: Vec<FileEpisodeRoleRow>,
}

impl MergedRolePlan {
    pub fn demotion_count(&self) -> usize {
        self.role_changes
            .iter()
            .filter(|change| {
                change.previous_role == MergedMediaRole::Primary
                    && change.new_role == MergedMediaRole::Additional
            })
            .count()
    }
}

/// Resolve post-merge roles for every source `file_episode_map` row.
///
/// `destination_rows` is read only to learn which destination episodes already
/// have a primary; it is never rewritten, which is the mechanical form of
/// FR-070.
pub fn resolve_media_roles(
    map: &MergeIdentityMap,
    source_rows: &[FileEpisodeRoleRow],
    destination_rows: &[FileEpisodeRoleRow],
    source_title_slot_files: &[TitleSlotFileRow],
    destination_title_slot_primaries: &BTreeSet<scryer_domain::ProfileSlot>,
) -> MergedRolePlan {
    // Each quality profile keeps its own primary per episode, so a claim is
    // on the (episode, quality profile) pair.
    let destination_primaries: BTreeSet<(&str, &scryer_domain::ProfileSlot)> = destination_rows
        .iter()
        .filter(|row| row.role == MergedMediaRole::Primary)
        .map(|row| (row.episode_id.as_str(), &row.profile_slot))
        .collect();

    // Deterministic order: the same catalog always produces the same plan, so a
    // preview and its execution agree and a resumed operation repeats itself.
    let mut ordered: Vec<&FileEpisodeRoleRow> = source_rows.iter().collect();
    ordered.sort();

    let mut plan = MergedRolePlan::default();
    // (destination episode, quality profile) → the source row index already
    // holding primary.
    let mut claimed_primary: BTreeMap<(String, scryer_domain::ProfileSlot), usize> =
        BTreeMap::new();
    // (file_id, destination episode) → index into `plan.rows`, so a collapse
    // merges into the row that is already there instead of violating the PK.
    let mut placed: BTreeMap<(String, String), usize> = BTreeMap::new();

    for row in ordered {
        let Some(destination_episode_id) = map.episode(&row.episode_id) else {
            plan.unmapped_rows.push(row.clone());
            continue;
        };
        let destination_episode_id = destination_episode_id.to_string();
        let key = (row.file_id.clone(), destination_episode_id.clone());
        let claim = (destination_episode_id.clone(), row.profile_slot.clone());
        let destination_has_primary =
            destination_primaries.contains(&(destination_episode_id.as_str(), &row.profile_slot));

        if let Some(&existing) = placed.get(&key) {
            // Same file, two source episodes, one destination episode. Keep the
            // stronger role and record the collapse.
            let existing_role = plan.rows[existing].role;
            let promoted = row.role == MergedMediaRole::Primary
                && existing_role == MergedMediaRole::Additional
                && !destination_has_primary
                && !claimed_primary.contains_key(&claim);
            if promoted {
                plan.rows[existing].role = MergedMediaRole::Primary;
                claimed_primary.insert(claim, existing);
                plan.newly_covered_episodes
                    .insert(destination_episode_id.clone());
            }
            plan.rows[existing].is_filler |= row.is_filler;
            plan.role_changes.push(MediaRoleChange {
                file_id: row.file_id.clone(),
                source_episode_id: Some(row.episode_id.clone()),
                destination_episode_id: Some(destination_episode_id),
                previous_role: row.role,
                new_role: plan.rows[existing].role,
                reason: RoleChangeReason::CollapsedSourceEpisodes,
                file_name: None,
                episode_label: None,
            });
            continue;
        }

        let resolved_role = if row.role == MergedMediaRole::Additional {
            // FR-068: incoming and existing additionals stay additional.
            MergedMediaRole::Additional
        } else if destination_has_primary {
            // FR-068/FR-070: the destination primary stands.
            plan.role_changes.push(MediaRoleChange {
                file_id: row.file_id.clone(),
                source_episode_id: Some(row.episode_id.clone()),
                destination_episode_id: Some(destination_episode_id.clone()),
                previous_role: MergedMediaRole::Primary,
                new_role: MergedMediaRole::Additional,
                reason: RoleChangeReason::DestinationPrimaryRetained,
                file_name: None,
                episode_label: None,
            });
            MergedMediaRole::Additional
        } else if let std::collections::btree_map::Entry::Vacant(e) = claimed_primary.entry(claim) {
            // FR-068's uncovered slot: the incoming primary fills it.
            e.insert(plan.rows.len());
            plan.newly_covered_episodes
                .insert(destination_episode_id.clone());
            MergedMediaRole::Primary
        } else {
            plan.role_changes.push(MediaRoleChange {
                file_id: row.file_id.clone(),
                source_episode_id: Some(row.episode_id.clone()),
                destination_episode_id: Some(destination_episode_id.clone()),
                previous_role: MergedMediaRole::Primary,
                new_role: MergedMediaRole::Additional,
                reason: RoleChangeReason::SourcePrimaryAlreadyClaimed,
                file_name: None,
                episode_label: None,
            });
            MergedMediaRole::Additional
        };

        placed.insert(key, plan.rows.len());
        plan.rows.push(FileEpisodeRoleRow {
            file_id: row.file_id.clone(),
            episode_id: destination_episode_id,
            role: resolved_role,
            is_filler: row.is_filler,
            profile_slot: row.profile_slot.clone(),
        });
    }

    resolve_title_slot_roles(
        source_title_slot_files,
        destination_title_slot_primaries,
        &mut plan,
    );

    plan
}

/// FR-068 for the slot a movie has: the title itself.
///
/// A movie's file hangs off no episode, so `file_episode_map` says nothing about
/// it and `media_files.role` is the whole story. The rule is the same one the
/// episode pass applies — the destination's primary is never demoted, and an
/// incoming primary fills a slot that has none. Each quality profile keeps its
/// own primary: `destination_primaries` are the quality profiles whose
/// primary the destination already holds.
fn resolve_title_slot_roles(
    source_files: &[TitleSlotFileRow],
    destination_primaries: &BTreeSet<scryer_domain::ProfileSlot>,
    plan: &mut MergedRolePlan,
) {
    let mut ordered: Vec<&TitleSlotFileRow> = source_files.iter().collect();
    ordered.sort();

    let mut primary_claimed = destination_primaries.clone();
    for file in ordered {
        let destination_has_primary = destination_primaries.contains(&file.profile_slot);
        let resolved = if file.role == MergedMediaRole::Additional {
            MergedMediaRole::Additional
        } else if primary_claimed.contains(&file.profile_slot) {
            plan.role_changes.push(MediaRoleChange {
                file_id: file.file_id.clone(),
                source_episode_id: None,
                destination_episode_id: None,
                previous_role: MergedMediaRole::Primary,
                new_role: MergedMediaRole::Additional,
                reason: if destination_has_primary {
                    RoleChangeReason::DestinationPrimaryRetained
                } else {
                    RoleChangeReason::SourcePrimaryAlreadyClaimed
                },
                file_name: None,
                episode_label: None,
            });
            MergedMediaRole::Additional
        } else {
            primary_claimed.insert(file.profile_slot.clone());
            MergedMediaRole::Primary
        };
        plan.title_slot_rows.push(TitleSlotFileRow {
            file_id: file.file_id.clone(),
            role: resolved,
            profile_slot: file.profile_slot.clone(),
        });
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> MergeIdentityMap {
        MergeIdentityMap {
            source_title_id: "source".to_string(),
            destination_title_id: "destination".to_string(),
            episodes: pairs
                .iter()
                .map(|(source, destination)| (source.to_string(), destination.to_string()))
                .collect(),
            ..MergeIdentityMap::default()
        }
    }

    fn row(file_id: &str, episode_id: &str, role: MergedMediaRole) -> FileEpisodeRoleRow {
        FileEpisodeRoleRow {
            file_id: file_id.to_string(),
            episode_id: episode_id.to_string(),
            role,
            is_filler: false,
            profile_slot: Default::default(),
        }
    }

    #[test]
    fn an_incoming_primary_fills_a_slot_with_no_destination_primary() {
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1")]),
            &[row("file-in", "s-e1", MergedMediaRole::Primary)],
            &[],
            &[],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.rows,
            vec![row("file-in", "d-e1", MergedMediaRole::Primary)]
        );
        assert!(plan.role_changes.is_empty());
        assert_eq!(
            plan.newly_covered_episodes,
            BTreeSet::from(["d-e1".to_string()])
        );
    }

    #[test]
    fn a_destination_primary_is_never_demoted_and_the_incoming_one_becomes_additional() {
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1")]),
            &[row("file-in", "s-e1", MergedMediaRole::Primary)],
            &[row("file-dest", "d-e1", MergedMediaRole::Primary)],
            &[],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.rows,
            vec![row("file-in", "d-e1", MergedMediaRole::Additional)]
        );
        assert_eq!(plan.role_changes.len(), 1);
        let change = &plan.role_changes[0];
        assert_eq!(change.file_id, "file-in");
        assert_eq!(change.previous_role, MergedMediaRole::Primary);
        assert_eq!(change.new_role, MergedMediaRole::Additional);
        assert_eq!(change.reason, RoleChangeReason::DestinationPrimaryRetained);
        assert_eq!(plan.demotion_count(), 1);
        // FR-070: nothing in the plan touches the destination row.
        assert!(plan.rows.iter().all(|row| row.file_id != "file-dest"));
    }

    #[test]
    fn one_multi_episode_file_is_primary_where_uncovered_and_additional_where_covered() {
        // FR-069, and the reason it needs no special case: the partial unique
        // index is per-episode.
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1"), ("s-e2", "d-e2")]),
            &[
                row("file-in", "s-e1", MergedMediaRole::Primary),
                row("file-in", "s-e2", MergedMediaRole::Primary),
            ],
            &[row("file-dest", "d-e1", MergedMediaRole::Primary)],
            &[],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.rows,
            vec![
                row("file-in", "d-e1", MergedMediaRole::Additional),
                row("file-in", "d-e2", MergedMediaRole::Primary),
            ]
        );
        assert_eq!(plan.role_changes.len(), 1);
        assert_eq!(
            plan.role_changes[0].destination_episode_id.as_deref(),
            Some("d-e1")
        );
    }

    #[test]
    fn an_incoming_additional_stays_additional() {
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1")]),
            &[row("file-in", "s-e1", MergedMediaRole::Additional)],
            &[],
            &[],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.rows,
            vec![row("file-in", "d-e1", MergedMediaRole::Additional)]
        );
        assert!(plan.role_changes.is_empty());
        // An additional never covers a slot.
        assert!(plan.newly_covered_episodes.is_empty());
    }

    #[test]
    fn two_source_files_claiming_one_uncovered_slot_resolve_deterministically() {
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1"), ("s-e2", "d-e1")]),
            &[
                row("file-b", "s-e2", MergedMediaRole::Primary),
                row("file-a", "s-e1", MergedMediaRole::Primary),
            ],
            &[],
            &[],
            &BTreeSet::new(),
        );
        // Sorted by (file_id, episode_id): file-a wins the primary claim.
        assert_eq!(
            plan.rows,
            vec![
                row("file-a", "d-e1", MergedMediaRole::Primary),
                row("file-b", "d-e1", MergedMediaRole::Additional),
            ]
        );
        assert_eq!(
            plan.role_changes[0].reason,
            RoleChangeReason::SourcePrimaryAlreadyClaimed
        );
    }

    #[test]
    fn two_source_episodes_collapsing_onto_one_slot_merge_into_a_single_row() {
        let mut filler = row("file-in", "s-e2", MergedMediaRole::Primary);
        filler.is_filler = true;
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1"), ("s-e2", "d-e1")]),
            &[row("file-in", "s-e1", MergedMediaRole::Additional), filler],
            &[],
            &[],
            &BTreeSet::new(),
        );
        assert_eq!(plan.rows.len(), 1);
        assert_eq!(plan.rows[0].role, MergedMediaRole::Primary);
        assert!(plan.rows[0].is_filler);
        assert_eq!(
            plan.role_changes[0].reason,
            RoleChangeReason::CollapsedSourceEpisodes
        );
    }

    #[test]
    fn a_movie_file_becomes_additional_when_the_destination_already_has_a_primary() {
        let plan = resolve_media_roles(
            &map(&[]),
            &[],
            &[],
            &[TitleSlotFileRow {
                file_id: "movie-in".to_string(),
                role: MergedMediaRole::Primary,
                profile_slot: Default::default(),
            }],
            &BTreeSet::from([scryer_domain::ProfileSlot::main()]),
        );
        assert_eq!(
            plan.title_slot_rows,
            vec![TitleSlotFileRow {
                file_id: "movie-in".to_string(),
                role: MergedMediaRole::Additional,
                profile_slot: Default::default(),
            }]
        );
        assert_eq!(plan.demotion_count(), 1);
        assert_eq!(plan.role_changes[0].destination_episode_id, None);
        assert_eq!(
            plan.role_changes[0].reason,
            RoleChangeReason::DestinationPrimaryRetained
        );
    }

    #[test]
    fn a_movie_file_stays_primary_when_the_destination_has_none() {
        let plan = resolve_media_roles(
            &map(&[]),
            &[],
            &[],
            &[TitleSlotFileRow {
                file_id: "movie-in".to_string(),
                role: MergedMediaRole::Primary,
                profile_slot: Default::default(),
            }],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.title_slot_rows,
            vec![TitleSlotFileRow {
                file_id: "movie-in".to_string(),
                role: MergedMediaRole::Primary,
                profile_slot: Default::default(),
            }]
        );
        assert!(plan.role_changes.is_empty());
    }

    #[test]
    fn only_one_incoming_movie_file_can_claim_the_empty_title_slot() {
        let plan = resolve_media_roles(
            &map(&[]),
            &[],
            &[],
            &[
                TitleSlotFileRow {
                    file_id: "movie-b".to_string(),
                    role: MergedMediaRole::Primary,
                    profile_slot: Default::default(),
                },
                TitleSlotFileRow {
                    file_id: "movie-a".to_string(),
                    role: MergedMediaRole::Primary,
                    profile_slot: Default::default(),
                },
            ],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.title_slot_rows,
            vec![
                TitleSlotFileRow {
                    file_id: "movie-a".to_string(),
                    role: MergedMediaRole::Primary,
                    profile_slot: Default::default(),
                },
                TitleSlotFileRow {
                    file_id: "movie-b".to_string(),
                    role: MergedMediaRole::Additional,
                    profile_slot: Default::default(),
                },
            ]
        );
        assert_eq!(
            plan.role_changes[0].reason,
            RoleChangeReason::SourcePrimaryAlreadyClaimed
        );
    }

    #[test]
    fn a_row_outside_the_map_is_reported_rather_than_silently_dropped() {
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1")]),
            &[row("file-in", "s-e9", MergedMediaRole::Primary)],
            &[],
            &[],
            &BTreeSet::new(),
        );
        assert!(plan.rows.is_empty());
        assert_eq!(plan.unmapped_rows.len(), 1);
        assert_eq!(plan.unmapped_rows[0].episode_id, "s-e9");
    }

    fn row_in(
        file_id: &str,
        episode_id: &str,
        role: MergedMediaRole,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> FileEpisodeRoleRow {
        FileEpisodeRoleRow {
            profile_slot: profile_slot.clone(),
            ..row(file_id, episode_id, role)
        }
    }

    #[test]
    fn each_quality_profile_keeps_its_own_episode_primary_across_a_merge() {
        let added = scryer_domain::ProfileSlot::new_added();
        let main = scryer_domain::ProfileSlot::main();
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1"), ("s-e2", "d-e2")]),
            &[
                row_in("in-added-e1", "s-e1", MergedMediaRole::Primary, &added),
                row_in("in-main-e2", "s-e2", MergedMediaRole::Primary, &main),
            ],
            &[
                row_in("dest-main-e1", "d-e1", MergedMediaRole::Primary, &main),
                row_in("dest-added-e2", "d-e2", MergedMediaRole::Primary, &added),
            ],
            &[],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.rows,
            vec![
                row_in("in-added-e1", "d-e1", MergedMediaRole::Primary, &added),
                row_in("in-main-e2", "d-e2", MergedMediaRole::Primary, &main),
            ],
            "another quality profile's destination primary neither demotes nor blocks"
        );
        assert!(plan.role_changes.is_empty());
    }

    #[test]
    fn a_destination_primary_still_wins_inside_its_own_quality_profile() {
        let added = scryer_domain::ProfileSlot::new_added();
        let plan = resolve_media_roles(
            &map(&[("s-e1", "d-e1")]),
            &[row_in("in-added", "s-e1", MergedMediaRole::Primary, &added)],
            &[row_in(
                "dest-added",
                "d-e1",
                MergedMediaRole::Primary,
                &added,
            )],
            &[],
            &BTreeSet::new(),
        );
        assert_eq!(
            plan.rows,
            vec![row_in(
                "in-added",
                "d-e1",
                MergedMediaRole::Additional,
                &added
            )]
        );
        assert_eq!(
            plan.role_changes[0].reason,
            RoleChangeReason::DestinationPrimaryRetained
        );
    }

    #[test]
    fn each_quality_profile_keeps_its_own_movie_primary_across_a_merge() {
        let added = scryer_domain::ProfileSlot::new_added();
        let plan = resolve_media_roles(
            &map(&[]),
            &[],
            &[],
            &[
                TitleSlotFileRow {
                    file_id: "movie-added".to_string(),
                    role: MergedMediaRole::Primary,
                    profile_slot: added.clone(),
                },
                TitleSlotFileRow {
                    file_id: "movie-main".to_string(),
                    role: MergedMediaRole::Primary,
                    profile_slot: Default::default(),
                },
            ],
            &BTreeSet::from([scryer_domain::ProfileSlot::main()]),
        );
        assert_eq!(
            plan.title_slot_rows,
            vec![
                TitleSlotFileRow {
                    file_id: "movie-added".to_string(),
                    role: MergedMediaRole::Primary,
                    profile_slot: added,
                },
                TitleSlotFileRow {
                    file_id: "movie-main".to_string(),
                    role: MergedMediaRole::Additional,
                    profile_slot: Default::default(),
                },
            ]
        );
        assert_eq!(plan.demotion_count(), 1);
    }

    #[test]
    fn role_rows_store_main_as_before_and_read_old_plans_as_main() {
        let encoded = serde_json::to_value(row("file", "episode", MergedMediaRole::Primary))
            .expect("encode a main row");
        assert!(encoded.get("profile_slot").is_none());
        let decoded: FileEpisodeRoleRow = serde_json::from_value(encoded).expect("decode");
        assert!(decoded.profile_slot.is_main());
    }
}
