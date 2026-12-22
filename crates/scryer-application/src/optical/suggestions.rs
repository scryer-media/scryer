//! Episode suggestions for a series disc, from TheDiscDB.
//!
//! The disc is asked for by its content hash, the same key and the same
//! lookup the film path uses, and only while the operator has the lookup on.
//! A suggestion is never applied here: the operator links each episode.

use scryer_domain::User;

use super::access::{DEFAULT_OPTICAL_DISC_TITLES_PAGE, MAX_OPTICAL_DISC_TITLES_PAGE};
use super::refusal;
use crate::{AppError, AppResult, AppUseCase};

/// Where an import's episode suggestions stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalEpisodeSuggestionStatus {
    /// The lookup is off, or this build has none; nothing was sent.
    Off,
    /// The import is not for a series, so there is nothing to suggest.
    NotSeries,
    /// TheDiscDB has no record of this disc, or the disc has no key it
    /// knows (a DVD).
    NoRecord,
    /// Scryer holds neither a TMDB nor an IMDb id for this series, so no
    /// record could be matched to it; nothing was sent.
    NoComparableId,
    /// TheDiscDB's record of this disc is for another title.
    OtherTitle,
    /// TheDiscDB could not be reached or did not answer well. Asked again
    /// next time.
    Unavailable,
    /// The record is for this series; its suggestions follow.
    Available,
}

/// The series episode TheDiscDB's record places on a disc title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalEpisodeSuggestion {
    pub title_id: String,
    pub episode_id: String,
}

/// A page of an import's episode suggestions, in disc title order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalEpisodeSuggestionPage {
    pub status: OpticalEpisodeSuggestionStatus,
    pub suggestions: Vec<OpticalEpisodeSuggestion>,
    pub end_cursor: Option<String>,
    pub has_next_page: bool,
}

impl OpticalEpisodeSuggestionPage {
    fn empty(status: OpticalEpisodeSuggestionStatus) -> Self {
        Self {
            status,
            suggestions: Vec::new(),
            end_cursor: None,
            has_next_page: false,
        }
    }
}

impl AppUseCase {
    /// TheDiscDB's episode suggestions for the titles of the import's disc:
    /// `first` (default 50, at most 200) after the title id `after`, in disc
    /// title order. Asks nothing while the lookup is off. A record or its
    /// absence is kept for a while by the lookup; an outage is not, so the
    /// next call asks again. Until the import has a library title of its
    /// own the suggestions are for `title_id`'s, as the disc's titles are.
    /// Refuses as `optical_disc_titles` does.
    pub async fn optical_episode_suggestions(
        &self,
        actor: &User,
        import_id: &str,
        first: Option<usize>,
        after: Option<&str>,
        title_id: Option<&str>,
    ) -> AppResult<OpticalEpisodeSuggestionPage> {
        let mut row = self.optical_import(actor, import_id).await?;
        if row.title_id.is_none()
            && let Some(title_id) = title_id
        {
            self.require_library_of(actor, title_id).await?;
            row.title_id = Some(title_id.to_owned());
        }
        // The port is absent in every assembly that does not wire the
        // production adapter; then the setting is not read either.
        let Some(lookup) = self.services.integrations.disc_db_lookup.available() else {
            return Ok(OpticalEpisodeSuggestionPage::empty(
                OpticalEpisodeSuggestionStatus::Off,
            ));
        };
        if !self.thediscdb_lookup_enabled().await? {
            return Ok(OpticalEpisodeSuggestionPage::empty(
                OpticalEpisodeSuggestionStatus::Off,
            ));
        }
        let (status, suggestions) = self.optical_suggestions(&row, lookup.as_ref()).await?;
        let start = match after {
            None => 0,
            Some(after) => {
                suggestions
                    .iter()
                    .position(|each| each.title_id == after)
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            refusal::CURSOR_INVALID,
                            "The page cursor is not valid.",
                        )
                    })?
                    + 1
            }
        };
        let limit = first
            .unwrap_or(DEFAULT_OPTICAL_DISC_TITLES_PAGE)
            .clamp(1, MAX_OPTICAL_DISC_TITLES_PAGE);
        let mut page: Vec<_> = suggestions
            .into_iter()
            .skip(start)
            .take(limit + 1)
            .collect();
        let has_next_page = page.len() > limit;
        page.truncate(limit);
        Ok(OpticalEpisodeSuggestionPage {
            status,
            end_cursor: page.last().map(|each| each.title_id.clone()),
            suggestions: page,
            has_next_page,
        })
    }

    #[cfg(feature = "runtime-media-analysis")]
    async fn optical_suggestions(
        &self,
        row: &scryer_domain::OpticalImport,
        lookup: &dyn crate::ports::DiscDbLookup,
    ) -> AppResult<(
        OpticalEpisodeSuggestionStatus,
        Vec<OpticalEpisodeSuggestion>,
    )> {
        use crate::import::thediscdb;
        use OpticalEpisodeSuggestionStatus as Status;
        let title = match row.title_id.as_deref() {
            Some(title_id) => self.services.catalog.titles.get_by_id(title_id).await?,
            None => None,
        };
        let Some(title) = title.filter(|title| title.facet != scryer_domain::MediaFacet::Movie)
        else {
            return Ok((Status::NotSeries, Vec::new()));
        };
        let clips = self.optical_stream_clips(row).await?;
        // TheDiscDB keys Blu-rays by their clips; a DVD's listing has none.
        if clips.is_empty() {
            return Ok((Status::NoRecord, Vec::new()));
        }
        // A record can only be told to be this series by an id both hold.
        let (tmdb_id, imdb_id) = thediscdb::lookup_ids(&title);
        if tmdb_id.is_none() && imdb_id.is_none() {
            return Ok((Status::NoComparableId, Vec::new()));
        }
        let record = match lookup.lookup(&thediscdb::content_hash(&clips)).await {
            Err(_) => return Ok((Status::Unavailable, Vec::new())),
            Ok(None) => return Ok((Status::NoRecord, Vec::new())),
            Ok(Some(record)) => record,
        };
        // Read only once there is a record to place on the disc's titles.
        let disc = self.optical_probed_disc(row).await?;
        let Some(found) = thediscdb::episode_suggestions(&record, &disc, tmdb_id, imdb_id) else {
            return Ok((Status::OtherTitle, Vec::new()));
        };
        // The record's numbers are read as a release's are: against the
        // series' episodes and the numbering bridge stored for it.
        let shows = &self.services.catalog.shows;
        let episodes = shows.list_episodes_for_title(&title.id).await?;
        let bridge = shows.get_anime_numbering_bridge(&title.id).await?;
        Ok((
            Status::Available,
            place_on_episodes(&found, &title, &episodes, bridge.as_ref()),
        ))
    }

    /// The `.m2ts` clips directly under the disc's `BDMV/STREAM`, by file
    /// name and length, from the navigation pass's listing. Refuses with
    /// `OPTICAL_IMPORT_NOT_READY` before the disc is inspected.
    #[cfg(feature = "runtime-media-analysis")]
    async fn optical_stream_clips(
        &self,
        row: &scryer_domain::OpticalImport,
    ) -> AppResult<Vec<(String, u64)>> {
        let not_ready = || {
            AppError::validation_refused(
                refusal::IMPORT_NOT_READY,
                "The disc is not inspected yet.",
            )
        };
        if row.disc_fingerprint.is_none()
            || row.read_phase == scryer_domain::OpticalReadPhase::Navigating
        {
            return Err(not_ready());
        }
        let scratch = self
            .transcode_scratch()
            .ok_or_else(not_ready)?
            .to_path_buf();
        let id = row.id.clone();
        let listing = tokio::task::spawn_blocking(move || {
            super::folder::read_listing_blocking(&scratch, &id)
        })
        .await
        .map_err(|error| AppError::Repository(format!("reading a disc's listing: {error}")))?
        .map_err(|reason| {
            AppError::validation_refused(reason, "The disc's listing could not be read.")
        })?;
        Ok(stream_clips(&listing))
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    async fn optical_suggestions(
        &self,
        _row: &scryer_domain::OpticalImport,
        _lookup: &dyn crate::ports::DiscDbLookup,
    ) -> AppResult<(
        OpticalEpisodeSuggestionStatus,
        Vec<OpticalEpisodeSuggestion>,
    )> {
        Err(AppError::validation_refused(
            refusal::DISABLED,
            "This build of Scryer does not read discs.",
        ))
    }
}

/// A number held as text, `"03"`, as a number; `None` when it is not one.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn whole_number(text: Option<&str>) -> Option<u32> {
    let text = text?.trim();
    (!text.is_empty() && text.len() <= 6 && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// The series episode each of `found` is placed on, in `found`'s order.
///
/// Each record (season, episode) is read as a release's numbers are, by the
/// one numbering resolver, against `episodes` and the title's stored
/// `bridge` when the title's numbering setting admits it; the record's name
/// for the episode is the text that may corroborate a reading other than
/// the literal one. A doubt between two readings places nothing. The
/// episode a reading lands on is kept only when the record's name for it
/// agrees with the episode's title. Then, across the disc: an episode two
/// titles land on goes to neither, and a record that numbers one season
/// whose titles land in two places nothing. Runtimes and episode counts are
/// never read.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn place_on_episodes(
    found: &[crate::import::thediscdb::EpisodeSuggestion],
    title: &scryer_domain::Title,
    episodes: &[scryer_domain::Episode],
    bridge: Option<&scryer_domain::AnimeNumberingBridge>,
) -> Vec<OpticalEpisodeSuggestion> {
    use crate::anime_numbering::{title_admits_bridge, title_forces_alternate_numbering};
    use std::collections::{HashMap, HashSet};
    let bridge = bridge.filter(|bridge| title_admits_bridge(title, bridge));
    let forced = title_forces_alternate_numbering(title);
    let mut placed: Vec<(&str, &scryer_domain::Episode)> = found
        .iter()
        .filter_map(|each| {
            place_one(each, title, episodes, bridge, forced)
                .map(|episode| (each.title_id.as_str(), episode))
        })
        .collect();
    // Episode id -> how many disc titles landed on it; one is usable.
    let mut claims: HashMap<&str, usize> = HashMap::new();
    for (_, episode) in &placed {
        *claims.entry(episode.id.as_str()).or_default() += 1;
    }
    placed.retain(|(_, episode)| claims.get(episode.id.as_str()) == Some(&1));
    let record_seasons: HashSet<u32> = found.iter().map(|each| each.season).collect();
    let placed_seasons: HashSet<Option<u32>> = placed
        .iter()
        .map(|(_, episode)| whole_number(episode.season_number.as_deref()))
        .collect();
    if record_seasons.len() == 1 && placed_seasons.len() > 1 {
        return Vec::new();
    }
    placed
        .into_iter()
        .map(|(title_id, episode)| OpticalEpisodeSuggestion {
            title_id: title_id.to_owned(),
            episode_id: episode.id.clone(),
        })
        .collect()
}

/// The one episode the record's (season, episode) for a disc title lands
/// on, or `None` when it lands on none, on several, on two by different
/// readings with nothing to tell them apart, or on one whose title the
/// record's name does not agree with.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn place_one<'a>(
    each: &crate::import::thediscdb::EpisodeSuggestion,
    title: &scryer_domain::Title,
    episodes: &'a [scryer_domain::Episode],
    bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    forced_alternate_numbering: bool,
) -> Option<&'a scryer_domain::Episode> {
    use crate::anime_numbering::{
        EpisodeNameEvidence, NumberingInput, NumberingResolution, episode_name_evidence,
        resolve_numbering,
    };
    let parsed = crate::ParsedEpisodeMetadata {
        season: Some(each.season),
        episode_numbers: vec![each.episode],
        raw: each.name.clone(),
        ..Default::default()
    };
    let resolution = match bridge {
        Some(bridge) => resolve_numbering(&NumberingInput {
            bridge,
            title,
            episodes,
            parsed: &parsed,
            parsed_title_variants: &[],
            reference_date: None,
            forced_alternate_numbering,
            uncorroborated_is_ambiguous: true,
        }),
        None => NumberingResolution::Unchanged,
    };
    let episode = match resolution {
        NumberingResolution::Unchanged => {
            let mut literal = episodes.iter().filter(|episode| {
                whole_number(episode.season_number.as_deref()) == Some(each.season)
                    && whole_number(episode.episode_number.as_deref()) == Some(each.episode)
            });
            let one = literal.next()?;
            literal.next().is_none().then_some(one)?
        }
        NumberingResolution::Resolved(candidate) => {
            let [episode_id] = candidate.episode_ids.as_slice() else {
                return None;
            };
            episodes.iter().find(|episode| &episode.id == episode_id)?
        }
        NumberingResolution::Ambiguous(_) | NumberingResolution::UnresolvedPack => return None,
    };
    (episode_name_evidence(each.name.as_deref(), episode.title.as_deref())
        == EpisodeNameEvidence::Agrees)
        .then_some(episode)
}

/// The listing's `.m2ts` files directly under `BDMV/STREAM`, whatever the
/// letter case of the folder names, by file name and length.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
fn stream_clips(listing: &super::folder::Listing) -> Vec<(String, u64)> {
    listing
        .files
        .iter()
        .filter_map(|file| {
            let mut parts = file.path.split('/');
            let (Some(bdmv), Some(stream), Some(name), None) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return None;
            };
            (bdmv.eq_ignore_ascii_case("BDMV")
                && stream.eq_ignore_ascii_case("STREAM")
                && name
                    .rsplit_once('.')
                    .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("m2ts")))
            .then(|| (name.to_owned(), file.length))
        })
        .collect()
}

#[cfg(test)]
#[path = "suggestions_tests.rs"]
mod tests;
