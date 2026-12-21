use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    ArrEpisode, ArrMovie, ExternalArrApiBucket, ExternalArrClient, join_arr_relative_path,
    unexpected_source_response, value_trimmed_string,
};
use crate::{ArrFileEvidence, ArrFileOrigin};

mod facts;
mod history;
#[cfg(test)]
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
    #[cfg(test)]
    embedded_key: &'static str,
    #[cfg(test)]
    embedded_id_key: &'static str,
    file_route: &'static str,
    file_ids_param: &'static str,
    owner_key: &'static str,
    history_owners_param: &'static str,
}

impl From<ExternalArrApiBucket> for FileApi {
    fn from(bucket: ExternalArrApiBucket) -> Self {
        match bucket {
            ExternalArrApiBucket::RadarrV6 => Self {
                origin: ArrFileOrigin::Radarr,
                #[cfg(test)]
                embedded_key: "movieFile",
                #[cfg(test)]
                embedded_id_key: "movieFileId",
                file_route: "moviefile",
                file_ids_param: "movieFileIds",
                owner_key: "movieId",
                history_owners_param: "movieIds",
            },
            ExternalArrApiBucket::SonarrV4 => Self {
                origin: ArrFileOrigin::Sonarr,
                #[cfg(test)]
                embedded_key: "episodeFile",
                #[cfg(test)]
                embedded_id_key: "episodeFileId",
                file_route: "episodefile",
                file_ids_param: "episodeFileIds",
                owner_key: "seriesId",
                history_owners_param: "seriesIds",
            },
        }
    }
}

/// The file a movie or episode record embeds, read from its parent record.
#[cfg(test)]
pub(super) fn embedded_file(
    parent: &Value,
    owner_id: i64,
    bucket: ExternalArrApiBucket,
) -> Option<ArrSourceFile> {
    let api = FileApi::from(bucket);
    embedded_file_parts(
        parent.get(api.embedded_key),
        positive_id(parent.get(api.embedded_id_key)),
        owner_id,
        bucket,
    )
}

/// The file a movie or episode record embeds: the embedded file record
/// (`movieFile` / `episodeFile`) and the parent's own file id
/// (`movieFileId` / `episodeFileId`).
pub(super) fn embedded_file_parts(
    embedded: Option<&Value>,
    parent_file_id: Option<i64>,
    owner_id: i64,
    bucket: ExternalArrApiBucket,
) -> Option<ArrSourceFile> {
    let api = FileApi::from(bucket);
    let embedded_id = embedded.and_then(|file| positive_id(file.get("id")));
    let id = parent_file_id.or(embedded_id)?;
    if let Some(file) = embedded.filter(|file| file.is_object())
        && embedded_id.is_none_or(|embedded_id| embedded_id == id)
        && positive_id(file.get(api.owner_key)).is_none_or(|owner| owner == owner_id)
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

fn decode_file(file: &Value, api: FileApi, id: i64, owner_id: i64) -> ArrSourceFile {
    let path = value_trimmed_string(file.get("path"));
    let relative_path = value_trimmed_string(file.get("relativePath"));
    let size_bytes = file
        .get("size")
        .and_then(Value::as_u64)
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

pub(super) fn positive_id(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::Number(value) => value.as_i64(),
        Value::String(value) => value.parse().ok(),
        _ => None,
    }
    .filter(|id| *id > 0)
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
        let ids: Vec<_> = requested
            .iter()
            .map(|&(id, _)| id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        for ids in ids.chunks(FILE_IDS_PER_REQUEST) {
            let mut query = api.file_route.to_owned();
            id_query(&mut query, api.file_ids_param, ids);
            let Ok(response) = self
                .api_get::<Value>(&query)
                .await
                .and_then(|value| match value {
                    Value::Array(records) => Ok(records),
                    _ => Err(unexpected_source_response(
                        "Arr file response was not an array",
                    )),
                })
            else {
                continue;
            };
            let mut seen = BTreeSet::new();
            for record in &response {
                let Some(id) = positive_id(record.get("id")) else {
                    continue;
                };
                let Some(owner_id) = positive_id(record.get(api.owner_key)) else {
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
