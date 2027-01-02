//! Episode suggestions for a series disc, from TheDiscDB and from the text
//! of the disc's menu.
//!
//! TheDiscDB is asked for the disc by its content hash, the same key and the
//! same lookup the film path uses, and only while the operator has the
//! lookup on. The menu's text is what a worker read of the buttons that lead
//! to each title (`menu_text.rs`), matched to the series' episode titles
//! (`menu_match.rs`), in the menu's own language too (`episode_names.rs`).
//! Where the two disagree nothing is suggested. Nothing is applied here: a
//! suggestion is filled in as an edit of the import's picks (`draft.rs`),
//! which keeps what the operator decided.

#[cfg(feature = "runtime-media-analysis")]
use std::collections::HashMap;

use scryer_domain::User;
#[cfg(feature = "runtime-media-analysis")]
use tokio::sync::OnceCell;

use super::access::{DEFAULT_OPTICAL_DISC_TITLES_PAGE, MAX_OPTICAL_DISC_TITLES_PAGE};
#[cfg(feature = "runtime-media-analysis")]
use super::menu::OpticalDiscMenu;
use super::menu_text::OpticalMenuTextStatus;
use super::refusal;
#[cfg(feature = "runtime-media-analysis")]
use super::title_pieces::lead_to_pieces;
use crate::{AppError, AppResult, AppUseCase};

/// Where TheDiscDB's episode suggestions for an import stand.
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

/// What an episode suggestion rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpticalEpisodeSuggestionSource {
    /// TheDiscDB's record of the disc.
    TheDiscDb,
    /// The text of the menu buttons that lead to the title.
    MenuText,
    /// The text of the menu buttons that lead to a page whose buttons play
    /// the title and no other. Such a button plays nothing itself.
    MenuPageLink,
}

/// The series episode suggested for a disc title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalEpisodeSuggestion {
    pub title_id: String,
    pub episode_id: String,
    /// Every source that says so; at least one.
    pub sources: Vec<OpticalEpisodeSuggestionSource>,
}

/// A page of an import's episode suggestions, in disc title order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalEpisodeSuggestionPage {
    /// Where TheDiscDB's suggestions stand. Those from the menu's text come
    /// whatever it says.
    pub status: OpticalEpisodeSuggestionStatus,
    /// Where the menu's text stands.
    pub menu_text: OpticalMenuTextStatus,
    pub suggestions: Vec<OpticalEpisodeSuggestion>,
    pub end_cursor: Option<String>,
    pub has_next_page: bool,
}

/// What each source says of an import's disc, before a page is cut.
struct Suggested {
    status: OpticalEpisodeSuggestionStatus,
    menu_text: OpticalMenuTextStatus,
    /// In disc title order.
    suggestions: Vec<OpticalEpisodeSuggestion>,
}

/// What TheDiscDB says of an import's disc.
#[cfg(feature = "runtime-media-analysis")]
struct FromDiscDb {
    status: OpticalEpisodeSuggestionStatus,
    suggestions: Vec<OpticalEpisodeSuggestion>,
    /// The disc, when it was read for them.
    disc: Option<scryer_media_types::DiscMetadata>,
}

#[cfg(feature = "runtime-media-analysis")]
impl FromDiscDb {
    fn none(status: OpticalEpisodeSuggestionStatus) -> Self {
        Self {
            status,
            suggestions: Vec::new(),
            disc: None,
        }
    }
}

impl AppUseCase {
    /// The episode suggestions for the titles of the import's disc, from
    /// TheDiscDB and from the text of its menu: `first` (default 50, at most
    /// 200) after the title id `after`, in disc title order.
    ///
    /// Asks TheDiscDB nothing while the lookup is off. A record or its
    /// absence is kept for a while by the lookup; an outage is not, so the
    /// next call asks again. A menu whose text was not read yet is given to
    /// a worker, and this answers without waiting for it. Until the import has a library title of its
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
        let lookup = match self.services.integrations.disc_db_lookup.available() {
            Some(lookup) if self.thediscdb_lookup_enabled().await? => Some(lookup),
            _ => None,
        };
        let Suggested {
            status,
            menu_text,
            suggestions,
        } = self
            .optical_suggested(&row, lookup.map(|lookup| lookup.as_ref()))
            .await?;
        let start = match after {
            None => 0,
            Some(after) => {
                suggestions
                    .iter()
                    .position(|each| each.title_id == after)
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            refusal::OpticalReason::CursorInvalid,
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
            menu_text,
            end_cursor: page.last().map(|each| each.title_id.clone()),
            suggestions: page,
            has_next_page,
        })
    }

    #[cfg(feature = "runtime-media-analysis")]
    async fn optical_suggested(
        &self,
        row: &scryer_domain::OpticalImport,
        lookup: Option<&dyn crate::ports::DiscDbLookup>,
    ) -> AppResult<Suggested> {
        use OpticalEpisodeSuggestionStatus as Status;
        let title = match row.title_id.as_deref() {
            Some(title_id) => self.services.catalog.titles.get_by_id(title_id).await?,
            None => None,
        };
        let Some(title) = title.filter(|title| crate::facet_definition(&title.facet).has_episodes)
        else {
            return Ok(Suggested {
                status: lookup.map_or(Status::Off, |_| Status::NotSeries),
                menu_text: OpticalMenuTextStatus::NotSeries,
                suggestions: Vec::new(),
            });
        };
        // Read once, for whichever source needs them first.
        let episodes = OnceCell::new();
        let from_disc_db = match lookup {
            Some(lookup) => {
                self.optical_disc_db_suggestions(row, &title, &episodes, lookup)
                    .await?
            }
            None => FromDiscDb::none(Status::Off),
        };
        let (menu_text, menu) = self.optical_menu_text(row).await;
        let FromDiscDb {
            status,
            suggestions,
            mut disc,
        } = from_disc_db;
        let from_menu = match menu {
            Some(menu) if menu_text == OpticalMenuTextStatus::Read => {
                let probed = match disc.take() {
                    Some(disc) => disc,
                    None => self.optical_probed_disc(row).await?,
                };
                // The buttons of a title that holds several episodes lead to
                // its parts, as the list shows them.
                let mut split = self
                    .optical_title_splits(&title, &episodes, probed, menu, Vec::new(), true)
                    .await?;
                split.splits.add_to(&mut split.disc);
                let mut menu = OpticalDiscMenu::clone(&split.menu);
                lead_to_pieces(&mut menu, &split.splits, &split.named.titles);
                let floor_seconds = self.optical_episode_floor_seconds(&title.id).await?;
                let (probed, found) = tokio::task::spawn_blocking(move || {
                    let several =
                        crate::media::disc_selection::titles_of_several(&split.disc, floor_seconds);
                    let found = super::menu_match::episodes_by_title(&menu, &split.named, &several);
                    (split.disc, found)
                })
                .await
                .map_err(|error| {
                    AppError::Repository(format!("matching a menu's titles: {error}"))
                })?;
                disc = Some(probed);
                found
            }
            _ => HashMap::new(),
        };
        let suggestions = if from_menu.is_empty() {
            suggestions
        } else {
            let disc = match disc {
                Some(disc) => disc,
                None => self.optical_probed_disc(row).await?,
            };
            merge(
                disc.titles.iter().map(|title| title.id.as_str()),
                suggestions,
                from_menu,
            )
        };
        Ok(Suggested {
            status,
            menu_text,
            suggestions,
        })
    }

    /// The series' episodes, read once and held in `episodes`.
    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn series_episodes<'a>(
        &self,
        title_id: &str,
        episodes: &'a OnceCell<std::sync::Arc<Vec<scryer_domain::Episode>>>,
    ) -> AppResult<&'a std::sync::Arc<Vec<scryer_domain::Episode>>> {
        episodes
            .get_or_try_init(|| async {
                self.services
                    .catalog
                    .shows
                    .list_episodes_for_title(title_id)
                    .await
                    .map(std::sync::Arc::new)
            })
            .await
    }

    #[cfg(feature = "runtime-media-analysis")]
    async fn optical_disc_db_suggestions(
        &self,
        row: &scryer_domain::OpticalImport,
        title: &scryer_domain::Title,
        episodes: &OnceCell<std::sync::Arc<Vec<scryer_domain::Episode>>>,
        lookup: &dyn crate::ports::DiscDbLookup,
    ) -> AppResult<FromDiscDb> {
        use crate::import::thediscdb;
        use OpticalEpisodeSuggestionStatus as Status;
        let clips = self.optical_stream_clips(row).await?;
        // TheDiscDB keys Blu-rays by their clips; a DVD's listing has none.
        if clips.is_empty() {
            return Ok(FromDiscDb::none(Status::NoRecord));
        }
        // A record can only be told to be this series by an id both hold.
        let (tmdb_id, imdb_id) = thediscdb::lookup_ids(title);
        if tmdb_id.is_none() && imdb_id.is_none() {
            return Ok(FromDiscDb::none(Status::NoComparableId));
        }
        let record = match lookup.lookup(&thediscdb::content_hash(&clips)).await {
            Err(_) => return Ok(FromDiscDb::none(Status::Unavailable)),
            Ok(None) => return Ok(FromDiscDb::none(Status::NoRecord)),
            Ok(Some(record)) => record,
        };
        // Read only once there is a record to place on the disc's titles.
        let disc = self.optical_probed_disc(row).await?;
        let Some(found) = thediscdb::episode_suggestions(&record, &disc, tmdb_id, imdb_id) else {
            return Ok(FromDiscDb::none(Status::OtherTitle));
        };
        // The record's numbers are read as a release's are: against the
        // series' episodes and the numbering bridge stored for it.
        let episodes = self.series_episodes(&title.id, episodes).await?;
        let shows = &self.services.catalog.shows;
        let bridge = shows.get_anime_numbering_bridge(&title.id).await?;
        Ok(FromDiscDb {
            status: Status::Available,
            suggestions: place_on_episodes(&found, title, episodes, bridge.as_ref()),
            disc: Some(disc),
        })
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
                refusal::OpticalReason::ImportNotReady,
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
    async fn optical_suggested(
        &self,
        _row: &scryer_domain::OpticalImport,
        lookup: Option<&dyn crate::ports::DiscDbLookup>,
    ) -> AppResult<Suggested> {
        if lookup.is_some() {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::Disabled,
                "This build of Scryer does not read discs.",
            ));
        }
        Ok(Suggested {
            status: OpticalEpisodeSuggestionStatus::Off,
            menu_text: OpticalMenuTextStatus::Unavailable,
            suggestions: Vec::new(),
        })
    }
}

/// Both sources' suggestions as one list, in the order of `titles`. A disc
/// title the sources place on different episodes gets none, and so do two
/// titles that either source places on the same episode.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn merge<'a>(
    titles: impl Iterator<Item = &'a str>,
    from_disc_db: Vec<OpticalEpisodeSuggestion>,
    mut from_menu: std::collections::HashMap<String, super::menu_match::MenuEpisode>,
) -> Vec<OpticalEpisodeSuggestion> {
    use std::collections::{HashMap, HashSet};
    // Episode id -> the disc titles any source places on it.
    let mut claims: HashMap<String, HashSet<String>> = HashMap::new();
    let placed = from_disc_db
        .iter()
        .map(|each| (&each.title_id, &each.episode_id))
        .chain(
            from_menu
                .iter()
                .map(|(title_id, named)| (title_id, &named.episode_id)),
        );
    for (title_id, episode_id) in placed {
        claims
            .entry(episode_id.clone())
            .or_default()
            .insert(title_id.clone());
    }
    let mut merged: HashMap<String, OpticalEpisodeSuggestion> = HashMap::new();
    for mut each in from_disc_db {
        match from_menu.remove(&each.title_id) {
            Some(named) if named.episode_id != each.episode_id => continue,
            Some(named) => each.sources.extend(named.sources),
            None => {}
        }
        merged.insert(each.title_id.clone(), each);
    }
    for (title_id, named) in from_menu {
        merged.insert(
            title_id.clone(),
            OpticalEpisodeSuggestion {
                title_id,
                episode_id: named.episode_id,
                sources: named.sources,
            },
        );
    }
    titles
        .filter_map(|title| merged.remove(title))
        .filter(|each| {
            claims
                .get(&each.episode_id)
                .is_some_and(|titles| titles.len() == 1)
        })
        .collect()
}

/// A number held as text, `"03"`, as a number; `None` when it is not one.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) fn whole_number(text: Option<&str>) -> Option<u32> {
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
            sources: vec![OpticalEpisodeSuggestionSource::TheDiscDb],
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
pub(super) mod tests;
