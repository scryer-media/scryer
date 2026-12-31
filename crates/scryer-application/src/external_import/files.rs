use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::wire::{self, Array, Field, FileRecord, OptionalObject};
use super::{
    ArrEpisode, ArrMovie, ExternalArrApiBucket, ExternalArrClient, SourceBody,
    join_arr_relative_path, unexpected_source_response,
};
use crate::{AppResult, ArrFileEvidence, ArrFileOrigin};

mod facts;
mod history;
#[cfg(all(test, unit_test_group = "2"))]
mod tests;

const FILE_IDS_PER_REQUEST: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrSourceFile {
    pub id: i64,
    pub owner_id: i64,
    pub path: Option<String>,
    pub relative_path: Option<String>,
    pub size_bytes: Option<u64>,
    pub facts: ArrFileEvidence,
    pub details_loaded: bool,
    #[serde(default)]
    pub history_enriched: bool,
}

#[derive(Clone, Copy)]
struct FileApi {
    origin: ArrFileOrigin,
    file_route: &'static str,
    file_ids_param: &'static str,
    history_owners_param: &'static str,
}

impl From<ExternalArrApiBucket> for FileApi {
    fn from(bucket: ExternalArrApiBucket) -> Self {
        match bucket {
            ExternalArrApiBucket::RadarrV6 => Self {
                origin: ArrFileOrigin::Radarr,
                file_route: "moviefile",
                file_ids_param: "movieFileIds",
                history_owners_param: "movieIds",
            },
            ExternalArrApiBucket::SonarrV4 => Self {
                origin: ArrFileOrigin::Sonarr,
                file_route: "episodefile",
                file_ids_param: "episodeFileIds",
                history_owners_param: "seriesIds",
            },
        }
    }
}

/// The file a movie or episode record embeds, read from its parent record
/// the way the movie and episode lists read it.
#[cfg(test)]
pub(super) fn embedded_file(
    parent: &serde_json::Value,
    owner_id: i64,
    bucket: ExternalArrApiBucket,
) -> Option<ArrSourceFile> {
    let body = scryer_codec::json::to_string(parent).expect("serializes");
    let (embedded, parent_file_id) = match bucket {
        ExternalArrApiBucket::RadarrV6 => {
            let movie: wire::Movie<'_> = scryer_codec::json::from_str(&body).expect("a movie");
            (movie.movie_file, wire::positive_id(&movie.movie_file_id))
        }
        ExternalArrApiBucket::SonarrV4 => {
            let episode: wire::Episode<'_> =
                scryer_codec::json::from_str(&body).expect("an episode");
            (
                episode.episode_file,
                wire::positive_id(&episode.episode_file_id),
            )
        }
    };
    embedded_file_parts(embedded.as_ref(), parent_file_id, owner_id, bucket)
}

/// The file a movie or episode record embeds: the embedded file record
/// (`movieFile` / `episodeFile`, as sent) and the parent's own file id
/// (`movieFileId` / `episodeFileId`).
pub(super) fn embedded_file_parts(
    embedded: Option<&OptionalObject<FileRecord<'_>>>,
    parent_file_id: Option<i64>,
    owner_id: i64,
    bucket: ExternalArrApiBucket,
) -> Option<ArrSourceFile> {
    let api = FileApi::from(bucket);
    // Only an object has an id; any other value, `null` included, has none.
    let embedded = embedded.and_then(|file| file.0.as_ref());
    let embedded_id = embedded.and_then(|file| wire::positive_id(&file.id));
    let id = parent_file_id.or(embedded_id)?;
    if let Some(file) = embedded
        && embedded_id.is_none_or(|embedded_id| embedded_id == id)
        && wire::positive_id(file.owner(api.origin)).is_none_or(|owner| owner == owner_id)
    {
        let details = decode_file(file, api, id, owner_id);
        if details.details_loaded {
            return Some(details);
        }
    }
    Some(ArrSourceFile {
        id,
        owner_id,
        path: None,
        relative_path: None,
        size_bytes: None,
        facts: ArrFileEvidence {
            origin: api.origin,
            ..Default::default()
        },
        details_loaded: false,
        history_enriched: false,
    })
}

fn decode_file(file: &FileRecord<'_>, api: FileApi, id: i64, owner_id: i64) -> ArrSourceFile {
    let path = wire::trimmed_string(&file.path);
    let relative_path = wire::trimmed_string(&file.relative_path);
    let size_bytes = file
        .size
        .as_ref()
        .and_then(wire::Scalar::as_u64)
        .filter(|size| *size > 0);
    ArrSourceFile {
        id,
        owner_id,
        details_loaded: path.is_some() || relative_path.is_some(),
        path,
        relative_path,
        size_bytes,
        facts: facts::file_facts(file, api.origin),
        history_enriched: false,
    }
}

impl<'a> FileRecord<'a> {
    /// The id of the movie (Radarr) or series (Sonarr) the file belongs to.
    fn owner(&self, origin: ArrFileOrigin) -> &Field<'a> {
        match origin {
            ArrFileOrigin::Radarr => &self.movie_id,
            ArrFileOrigin::Sonarr => &self.series_id,
        }
    }
}

fn id_query(path_and_query: &mut String, key: &str, ids: &[i64]) {
    use std::fmt::Write as _;

    let mut separator = if path_and_query.contains('?') {
        '&'
    } else {
        '?'
    };
    for id in ids {
        let _ = write!(path_and_query, "{separator}{key}={id}");
        separator = '&';
    }
}

impl ExternalArrClient {
    /// Complete the Radarr records for one snapshot batch. Partial lookups leave a warning.
    pub async fn enrich_movie_files(&self, movies: &mut [ArrMovie]) -> Vec<String> {
        let api = FileApi::from(ExternalArrApiBucket::RadarrV6);
        let (details, mut warnings) = self
            .load_missing_files(
                movies
                    .iter()
                    .filter_map(|movie| movie.file_evidence.as_ref()),
                api,
            )
            .await;
        for movie in movies.iter_mut() {
            if let Some(file) = update_details(&mut movie.file_evidence, &details) {
                movie.file_path = file.path.clone().or_else(|| {
                    Some(join_arr_relative_path(
                        movie.path.as_deref()?,
                        file.relative_path.as_deref()?,
                    ))
                });
            }
        }
        warnings.extend(
            self.enrich_file_history(
                movies
                    .iter_mut()
                    .filter_map(|movie| movie.file_evidence.as_mut().map(|file| (file, None))),
                api,
            )
            .await,
        );
        warnings
    }

    /// Complete the Sonarr records for one snapshot batch, sharing lookups for multi-episode files.
    pub async fn enrich_episode_files(
        &self,
        episodes: &mut [ArrEpisode],
        anime_series_ids: &HashSet<i64>,
    ) -> Vec<String> {
        let api = FileApi::from(ExternalArrApiBucket::SonarrV4);
        let (details, mut warnings) = self
            .load_missing_files(
                episodes
                    .iter()
                    .filter_map(|episode| episode.file_evidence.as_ref()),
                api,
            )
            .await;
        for episode in episodes.iter_mut() {
            if let Some(file) = update_details(&mut episode.file_evidence, &details)
                && let Some(path) = file.path.as_ref()
            {
                episode.file_path = Some(path.clone());
            }
        }
        warnings.extend(
            self.enrich_file_history(
                episodes.iter_mut().filter_map(|episode| {
                    episode
                        .file_evidence
                        .as_mut()
                        .map(|file| (file, Some(episode.id)))
                }),
                api,
            )
            .await,
        );
        for episode in episodes {
            if !anime_series_ids.contains(&episode.series_id)
                && let Some(file) = episode.file_evidence.as_mut()
            {
                facts::apply_reported_proper_revision(&mut file.facts);
            }
        }
        warnings
    }

    async fn load_missing_files<'a>(
        &self,
        files: impl Iterator<Item = &'a ArrSourceFile>,
        api: FileApi,
    ) -> (HashMap<(i64, i64), ArrSourceFile>, Vec<String>) {
        let mut requested = BTreeSet::new();
        let mut embedded = HashMap::new();
        let mut details = HashMap::new();
        for file in files {
            if file.details_loaded {
                embedded.insert((file.id, file.owner_id), file);
            } else {
                requested.insert((file.id, file.owner_id));
            }
        }
        requested.retain(|key| {
            if let Some(file) = embedded.get(key) {
                details.insert(*key, (*file).clone());
                false
            } else {
                true
            }
        });
        let requested = Arc::new(requested);
        let ids: Vec<_> = requested
            .iter()
            .map(|&(id, _)| id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        for ids in ids.chunks(FILE_IDS_PER_REQUEST) {
            let mut query = api.file_route.to_owned();
            id_query(&mut query, api.file_ids_param, ids);
            // A failed read, invalid JSON or an answer that is not a list
            // leaves this batch's files missing.
            let Ok(body) = self.api_body(&query).await else {
                continue;
            };
            let ids = ids.to_vec();
            let requested = Arc::clone(&requested);
            let Ok(batch) = body
                .read(move |body| file_batch_from(body, &ids, &requested, api))
                .await
            else {
                continue;
            };
            details.extend(batch);
        }

        let missing_count = requested
            .iter()
            .filter(|key| !details.contains_key(key))
            .count();
        let warnings = if missing_count == 0 {
            Vec::new()
        } else {
            vec![format!(
                "Could not read Arr file details for {missing_count} file records."
            )]
        };
        (details, warnings)
    }
}

/// The requested files one batch answer describes. A file the answer names
/// twice is left out.
fn file_batch_from(
    body: &SourceBody,
    ids: &[i64],
    requested: &BTreeSet<(i64, i64)>,
    api: FileApi,
) -> AppResult<HashMap<(i64, i64), ArrSourceFile>> {
    let response = body
        .decode::<Array<OptionalObject<FileRecord<'_>>>>()?
        .into_items()
        .ok_or_else(|| unexpected_source_response("file response was not an array"))?;
    let mut details = HashMap::new();
    let mut seen = BTreeSet::new();
    for record in response.iter().filter_map(|record| record.0.as_ref()) {
        let Some(id) = wire::positive_id(&record.id) else {
            continue;
        };
        let Some(owner_id) = wire::positive_id(record.owner(api.origin)) else {
            continue;
        };
        let key = (id, owner_id);
        if ids.binary_search(&id).is_err() || !requested.contains(&key) {
            continue;
        }
        if !seen.insert(key) {
            details.remove(&key);
            continue;
        }
        let file = decode_file(record, api, id, owner_id);
        if file.details_loaded {
            details.insert(key, file);
        }
    }
    Ok(details)
}

fn update_details<'a>(
    target: &'a mut Option<ArrSourceFile>,
    details: &HashMap<(i64, i64), ArrSourceFile>,
) -> Option<&'a ArrSourceFile> {
    let target = target.as_mut()?;
    if target.details_loaded {
        return None;
    }
    *target = details.get(&(target.id, target.owner_id))?.clone();
    Some(target)
}
