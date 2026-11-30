//! Which numbering a title's files were named in, judged on its first scan.
//!
//! The judgement reads only the file names the scan already listed and the
//! catalog rows it already loaded: no filesystem probe and no remote call.

use std::collections::HashMap;

use scryer_domain::{
    AnimeNumberingBridge, Episode, LibraryLayoutEvidence, LibraryNumbering, NumberingBridgeSource,
    Title,
};
use tracing::{debug, warn};

use crate::domain_events::DomainEventActor;
use crate::library_scan::LibraryFile;
use crate::{AppResult, AppUseCase};

/// The (season, episode) pairs one file name names, or none for a name that
/// is not one or a few episodes of one regular season: packs, specials and
/// absolute-only names say nothing about the season numbering.
pub(super) fn file_episode_pairs(display_name: &str) -> Vec<(u32, u32)> {
    let parsed = crate::parse_release_metadata(display_name);
    let Some(identity) = parsed.episode.as_ref() else {
        return Vec::new();
    };
    if identity.full_season
        || identity.is_partial_season
        || identity.is_multi_season
        || identity.is_series_pack
        || identity.is_season_extra
        || identity.special_kind.is_some()
        || identity.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
    {
        return Vec::new();
    }
    let Some(season) = identity.season.filter(|season| *season > 0) else {
        return Vec::new();
    };
    identity
        .episode_numbers
        .iter()
        .map(|number| (season, *number))
        .collect()
}

fn layout_pair(layout: &scryer_domain::EpisodeLayout) -> Option<(u32, u32)> {
    let season = u32::try_from(layout.season_number)
        .ok()
        .filter(|value| *value > 0)?;
    let number = u32::try_from(layout.episode_number)
        .ok()
        .filter(|value| *value > 0)?;
    Some((season, number))
}

impl AppUseCase {
    /// Judge which numbering `files` were named in, for a title whose first
    /// scan is about to link them.
    ///
    /// A Community title reads the layout stored on its episodes. An Official
    /// title plans the layout its stored community bridge would give, with one
    /// read of the frozen community seasons, and only when that bridge exists;
    /// without one there is no layout to tell apart and nothing is read. A
    /// failed read leaves the scan as it was.
    pub(super) async fn judge_first_scan_library_layout(
        &self,
        title: &Title,
        episodes: &[Episode],
        bridge: Option<&AnimeNumberingBridge>,
        files: &[LibraryFile],
    ) -> LibraryLayoutEvidence {
        // Each episode's layout, by episode id; `None` keeps it on its
        // official numbers under the community numbering too.
        let layouts: HashMap<&str, Option<scryer_domain::EpisodeLayout>> =
            if LibraryNumbering::from_title_tags(&title.tags) == LibraryNumbering::Community {
                episodes
                    .iter()
                    .map(|episode| (episode.id.as_str(), episode.layout.clone()))
                    .collect()
            } else {
                let Some(bridge) = bridge.filter(|bridge| {
                    bridge.source == NumberingBridgeSource::AnimeCommunity
                        && bridge.has_community_layout()
                }) else {
                    return LibraryLayoutEvidence::Unchanged;
                };
                let frozen = match self
                    .services
                    .catalog
                    .shows
                    .list_layout_season_assignments(&title.id, LibraryNumbering::Community.as_str())
                    .await
                {
                    Ok(frozen) => frozen,
                    Err(error) => {
                        warn!(
                            title_id = %title.id,
                            error = %error,
                            "could not read the frozen community seasons; the first scan links files as it would without a layout"
                        );
                        return LibraryLayoutEvidence::Unchanged;
                    }
                };
                let planned = episodes
                    .iter()
                    .map(|episode| scryer_domain::CommunityLayoutEpisode {
                        id: &episode.id,
                        season_number: episode.season_number.as_deref(),
                        episode_number: episode.episode_number.as_deref(),
                    })
                    .collect::<Vec<_>>();
                let mut planned_layouts =
                    scryer_domain::plan_community_layout(Some(bridge), &planned, &frozen).layouts;
                episodes
                    .iter()
                    .map(|episode| {
                        (
                            episode.id.as_str(),
                            planned_layouts.remove(&episode.id).flatten(),
                        )
                    })
                    .collect()
            };
        let mut official = HashMap::new();
        let mut community = HashMap::new();
        for episode in episodes {
            let official_pair = scryer_domain::official_episode_pair(episode);
            if let Some(pair) = official_pair {
                official.insert(pair, episode.id.clone());
            }
            let community_pair = match layouts.get(episode.id.as_str()) {
                Some(Some(layout)) => layout_pair(layout),
                _ => official_pair,
            };
            // A pair two episodes share under the community numbering names
            // neither, so it can only collide.
            if let Some(pair) = community_pair {
                community
                    .entry(pair)
                    .and_modify(|held: &mut String| {
                        if *held != episode.id {
                            held.clear();
                        }
                    })
                    .or_insert_with(|| episode.id.clone());
            }
        }
        if !layouts.values().any(Option::is_some) {
            return LibraryLayoutEvidence::Unchanged;
        }
        let pairs = files
            .iter()
            .map(|file| file_episode_pairs(&file.display_name))
            .collect::<Vec<_>>();
        let evidence = scryer_domain::judge_library_layout_evidence(&official, &community, &pairs);
        debug!(
            title_id = %title.id,
            files = files.len(),
            ?evidence,
            "judged the library numbering of a title's first scan"
        );
        evidence
    }

    /// Save `numbering` on a title whose first scan found its files named in
    /// it, and record that the files follow it. Nothing on disk changes: the
    /// files already carry these names. Returns the title and, when the
    /// numbering changed, its re-read episodes, so the scan links the files
    /// against the layout just written.
    pub(super) async fn adopt_first_scan_library_numbering(
        &self,
        actor: DomainEventActor,
        title: &Title,
        numbering: LibraryNumbering,
    ) -> AppResult<(Title, Option<Vec<Episode>>)> {
        let titles = &self.services.catalog.titles;
        let changes = LibraryNumbering::from_title_tags(&title.tags) != numbering;
        if changes {
            let tags = crate::library::rename::tags_with_library_numbering(&title.tags, numbering);
            let layout_writes = crate::catalog::workflow::library_layout_write_lock()
                .lock()
                .await;
            let updated = titles
                .update_metadata(&title.id, None, None, Some(tags), None)
                .await?;
            drop(layout_writes);
            self.invalidate_monitored_title_matcher().await;
            self.reconcile_library_layout_after_setting_change(&updated, false)
                .await
                .map_err(|error| {
                    crate::catalog::workflow::library_layout_not_written(&updated, &error)
                })?;
        }
        titles.set_library_layout_applied(&title.id).await?;
        self.clear_library_layout_choice(&title.id).await;
        let adopted = titles
            .get_by_id(&title.id)
            .await?
            .unwrap_or_else(|| title.clone());
        let episodes = if changes {
            Some(
                self.services
                    .catalog
                    .shows
                    .list_episodes_for_title(&title.id)
                    .await?,
            )
        } else {
            None
        };
        self.emit_title_updated_activity(actor, &adopted).await;
        debug!(
            title_id = %title.id,
            numbering = numbering.as_str(),
            changed = changes,
            "the first scan adopted the library numbering its files follow"
        );
        Ok((adopted, episodes))
    }

    /// Remove the title's "choose the layout" pending row once its numbering
    /// is settled some other way: a first scan adopted one, or the switch set
    /// it. Only the catalog row goes; no file is touched. A failure leaves the
    /// row in place and is logged.
    pub(crate) async fn clear_library_layout_choice(&self, title_id: &str) {
        if let Err(error) = self
            .services
            .library
            .library_scan_unmatched_items
            .delete_pending_for_title_with_reason(
                title_id,
                crate::library_scan_unmatched::LIBRARY_SCAN_LIBRARY_LAYOUT_CHOICE_REQUIRED,
            )
            .await
        {
            warn!(title_id, %error, "could not clear the title's library numbering choice");
        }
    }
}
