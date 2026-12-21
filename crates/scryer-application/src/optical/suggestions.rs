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
    /// Scryer does not number this series by TMDB, whose numbering
    /// TheDiscDB uses: the series is TVDB-backed, or its source is not
    /// known. Nothing was sent, and nothing is suggested rather than a
    /// possibly wrong episode.
    NumberingUnconfirmed,
    /// The record is for this series; its suggestions follow.
    Available,
}

/// One episode TheDiscDB suggests for a disc title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalEpisodeSuggestion {
    pub title_id: String,
    pub season_number: u32,
    pub episode_number: u32,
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
    /// next call asks again. Refuses as `optical_disc_titles` does.
    pub async fn optical_episode_suggestions(
        &self,
        actor: &User,
        import_id: &str,
        first: Option<usize>,
        after: Option<&str>,
    ) -> AppResult<OpticalEpisodeSuggestionPage> {
        let row = self.optical_import(actor, import_id).await?;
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
        // TheDiscDB numbers a series as TMDB does; only a series Scryer
        // numbers by TMDB can take its (season, episode) as its own.
        if !numbered_by_tmdb(&title) {
            return Ok((Status::NumberingUnconfirmed, Vec::new()));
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
        let episodes = self
            .services
            .catalog
            .shows
            .list_episode_numbers(&title.id)
            .await?;
        let found = found
            .into_iter()
            .map(|each| OpticalEpisodeSuggestion {
                title_id: each.title_id,
                season_number: each.season,
                episode_number: each.episode,
            })
            .collect();
        Ok((
            Status::Available,
            suggestions_in_series_numbering(found, &episodes),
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
fn whole_number(text: Option<&str>) -> Option<u32> {
    let text = text?.trim();
    (!text.is_empty() && text.len() <= 6 && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// Whether the series' season and episode numbers are TMDB's.
///
/// SMG keys a series by its TVDB id whenever it has one and serves that
/// series' episodes under TVDB's official order; TMDB only adds ids and
/// stills to those episodes. A series with no TVDB id is TMDB-primary and its
/// episodes carry TMDB's own numbers. Scryer records that identity in the
/// title's ids, so a series counts as TMDB-numbered only when it holds a
/// series TMDB id and no TVDB id of any kind. An episode's TMDB id proves
/// nothing: TVDB-backed episodes carry one too.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
fn numbered_by_tmdb(title: &scryer_domain::Title) -> bool {
    crate::SeriesTitleRef::from_title(title).is_some_and(|reference| reference.tmdb_id.is_some())
        && !title
            .external_ids
            .iter()
            .any(|id| id.source.trim().eq_ignore_ascii_case("tvdb"))
}

/// The suggestions of `found` whose season and episode name exactly one of
/// the series' `episodes`, under the numbers Scryer holds for them; a pair
/// naming none or several is dropped. Only called for a series numbered by
/// TMDB, as TheDiscDB numbers it. Episode counts are never used to map one
/// numbering onto another.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
fn suggestions_in_series_numbering(
    found: Vec<OpticalEpisodeSuggestion>,
    episodes: &[crate::ports::EpisodeNumbers],
) -> Vec<OpticalEpisodeSuggestion> {
    use std::collections::HashMap;
    // (season, episode) -> how many episodes are numbered so; one is usable.
    let mut by_numbers: HashMap<(u32, u32), usize> = HashMap::new();
    for episode in episodes {
        let (Some(season), Some(number)) = (
            whole_number(episode.season_number.as_deref()),
            whole_number(episode.episode_number.as_deref()),
        ) else {
            continue;
        };
        *by_numbers.entry((season, number)).or_default() += 1;
    }
    found
        .into_iter()
        .filter(|suggestion| {
            by_numbers.get(&(suggestion.season_number, suggestion.episode_number)) == Some(&1)
        })
        .collect()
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
