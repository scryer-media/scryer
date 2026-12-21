use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

use crate::release_parser::{ParsedReleaseMetadata, parse_release_metadata};

use super::super::ExternalArrClient;
use super::facts::{facts_from_quality, label, name, prefer_named_revision, release_type};
use super::{ArrFileOrigin, ArrSourceFile, FileApi, id_query, positive_id};
use crate::ArrFileReleaseType;

const HISTORY_OWNERS_PER_REQUEST: usize = 32;
const HISTORY_PAGE_SIZE: usize = 100;
const MAX_HISTORY_PAGES: usize = 20;

enum HistoryRead {
    Complete(Vec<Value>),
    Overflow,
    Failed,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct HistoryOwner {
    title: i64,
    episode: Option<i64>,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct FileKey {
    owner: HistoryOwner,
    file_id: i64,
}

impl ExternalArrClient {
    pub(super) async fn enrich_file_history<'a>(
        &self,
        files: impl Iterator<Item = (&'a mut ArrSourceFile, Option<i64>)>,
        api: FileApi,
    ) -> Vec<String> {
        let mut by_owner: BTreeMap<i64, Vec<(&mut ArrSourceFile, Option<i64>)>> = BTreeMap::new();
        let mut seen_files = HashSet::new();
        let mut shared_files = HashSet::new();
        for (file, episode_id) in files {
            let key = (file.owner_id, file.id);
            if !seen_files.insert(key) {
                shared_files.insert(key);
            }
            if needs_history(file) {
                by_owner
                    .entry(file.owner_id)
                    .or_default()
                    .push((file, episode_id));
            }
        }
        let owner_ids: Vec<_> = by_owner.keys().copied().collect();
        let mut partial_owners = 0;
        for ids in owner_ids.chunks(HISTORY_OWNERS_PER_REQUEST) {
            let (records, failed_owners) = self.read_history_with_owner_fallback(ids, api, 3).await;
            partial_owners += failed_owners;
            let history = ImportHistory::new(&records, ids, api);
            let mut grab_owners = Vec::new();
            let mut grab_downloads = HashSet::new();
            for id in ids {
                if let Some(files) = by_owner.get_mut(id) {
                    let mut owner_needs_grabs = false;
                    for (file, episode) in files {
                        history.enrich_from_import(file, *episode);
                        if !shared_files.contains(&(file.owner_id, file.id))
                            && needs_history(file)
                            && let Some((_, download)) = history.linked_download(file, *episode)
                        {
                            grab_downloads.insert(download);
                            owner_needs_grabs = true;
                        }
                    }
                    if owner_needs_grabs {
                        grab_owners.push(*id);
                    }
                }
            }
            if grab_owners.is_empty() {
                continue;
            }
            let (records, failed_owners) = self
                .read_history_with_owner_fallback(&grab_owners, api, 1)
                .await;
            partial_owners += failed_owners;
            let grabs = grab_index(&records, &grab_owners, &grab_downloads, api);
            for id in grab_owners {
                if let Some(files) = by_owner.get_mut(&id) {
                    for (file, episode) in files.iter_mut().filter(|(file, _)| needs_history(file))
                    {
                        if !shared_files.contains(&(file.owner_id, file.id)) {
                            history.enrich_from_grab(file, *episode, &grabs);
                        }
                    }
                }
            }
        }
        if partial_owners == 0 {
            Vec::new()
        } else {
            vec![format!(
                "Arr file history was incomplete for {partial_owners} titles."
            )]
        }
    }

    async fn read_history_with_owner_fallback(
        &self,
        owners: &[i64],
        api: FileApi,
        event_type: i64,
    ) -> (Vec<Value>, usize) {
        match self.read_history(owners, api, event_type).await {
            HistoryRead::Complete(records) => return (records, 0),
            HistoryRead::Overflow if owners.len() > 1 => {}
            HistoryRead::Overflow | HistoryRead::Failed => return (Vec::new(), owners.len()),
        }
        let mut output = Vec::new();
        let mut failed_owners = 0;
        for owner in owners {
            if let HistoryRead::Complete(records) = self
                .read_history(std::slice::from_ref(owner), api, event_type)
                .await
            {
                output.extend(
                    records
                        .into_iter()
                        .filter(|record| positive_id(record.get(api.owner_key)) == Some(*owner)),
                );
            } else {
                failed_owners += 1;
            }
        }
        (output, failed_owners)
    }

    async fn read_history(&self, owners: &[i64], api: FileApi, event_type: i64) -> HistoryRead {
        let mut output = Vec::new();
        let mut seen_ids = HashSet::new();
        for page in 1..=MAX_HISTORY_PAGES {
            let mut query = format!(
                "history?page={page}&pageSize={HISTORY_PAGE_SIZE}&sortKey=date&sortDirection=descending&eventType={event_type}"
            );
            id_query(&mut query, api.history_owners_param, owners);
            let Ok(mut response) = self.api_get::<Value>(&query).await else {
                return HistoryRead::Failed;
            };
            let total = response.get("totalRecords").and_then(Value::as_u64);
            let Some(records) = response.get_mut("records").and_then(Value::as_array_mut) else {
                return HistoryRead::Failed;
            };
            let count = records.len();
            if count > HISTORY_PAGE_SIZE {
                return HistoryRead::Failed;
            }
            if total.is_some_and(|total| total > (HISTORY_PAGE_SIZE * MAX_HISTORY_PAGES) as u64) {
                return HistoryRead::Overflow;
            }
            let output_count = output.len();
            output.extend(
                records.drain(..).filter(|event| {
                    positive_id(event.get("id")).is_none_or(|id| seen_ids.insert(id))
                }),
            );
            if total.is_some_and(|total| output.len() as u64 >= total)
                || (total.is_none() && count < HISTORY_PAGE_SIZE)
            {
                return HistoryRead::Complete(output);
            }
            if count == 0
                || output.len() == output_count
                || (page == MAX_HISTORY_PAGES && total.is_some())
            {
                return HistoryRead::Failed;
            }
        }
        HistoryRead::Overflow
    }
}

#[derive(Default)]
struct ImportHistory<'a> {
    imports: HashMap<FileKey, Option<&'a Value>>,
    downloads: HashMap<String, Option<FileKey>>,
    conflicting_files: HashSet<(i64, i64)>,
}

impl<'a> ImportHistory<'a> {
    fn new(records: &'a [Value], owners: &[i64], api: FileApi) -> Self {
        let mut index = Self::default();
        let mut episode_files = HashMap::new();
        for record in records {
            let Some(owner) = history_owner(record, api) else {
                continue;
            };
            if history_event(record) != Some(3) || owners.binary_search(&owner.title).is_err() {
                continue;
            }
            let key = positive_id(history_data(record, "fileId"))
                .map(|file_id| FileKey { owner, file_id });
            if let Some(key) = key {
                insert_unique(&mut index.imports, key, Some(record));
                if owner.episode.is_some() {
                    let identity = (owner.title, key.file_id);
                    let pack = import_is_pack(record, owner.episode);
                    let facts = (
                        import_name(record, pack),
                        history_data(record, "releaseGroup"),
                        record.get("quality"),
                    );
                    match episode_files.entry(identity) {
                        Entry::Vacant(prior) => {
                            prior.insert(facts);
                        }
                        Entry::Occupied(prior) if *prior.get() != facts => {
                            index.conflicting_files.insert(identity);
                        }
                        _ => (),
                    }
                }
            }
            if let Some(download) = label(record.get("downloadId")) {
                insert_unique(&mut index.downloads, download, key);
            }
        }
        index
    }

    fn enrich_from_import(&self, file: &mut ArrSourceFile, episode: Option<i64>) {
        if self.conflicting_files.contains(&(file.owner_id, file.id)) {
            return;
        }
        let Some(Some(import)) = self.imports.get(&file_key(file, episode)) else {
            return;
        };
        let mut imported = file.facts.clone();
        let episode_pack = import_is_pack(import, episode);
        if imported.scene_name.is_none() && imported.original_file_name.is_none() {
            imported.scene_name = import_name(import, episode_pack);
        }
        if !episode_pack {
            if imported.release_group.is_none() {
                imported.release_group = label(history_data(import, "releaseGroup"));
            }
            facts_from_quality(&mut imported, import.get("quality"));
        }
        apply_history(file, imported);
    }

    fn linked_download(
        &self,
        file: &ArrSourceFile,
        episode: Option<i64>,
    ) -> Option<(&'a Value, String)> {
        if self.conflicting_files.contains(&(file.owner_id, file.id)) {
            return None;
        }
        let key = file_key(file, episode);
        let import = self.imports.get(&key)?.as_ref()?;
        let download = label(import.get("downloadId"))?;
        (!import_is_pack(import, episode) && self.downloads.get(&download) == Some(&Some(key)))
            .then_some((*import, download))
    }

    fn enrich_from_grab(
        &self,
        file: &mut ArrSourceFile,
        episode: Option<i64>,
        grabs: &GrabIndex<'_>,
    ) {
        let Some((import, download)) = self.linked_download(file, episode) else {
            return;
        };
        let Some(Some((owner, grab))) = grabs.get(&download) else {
            return;
        };
        if *owner != file_key(file, episode).owner || !grab_precedes_import(grab, import) {
            return;
        }
        let grabbed_title = name(grab.get("sourceTitle"));
        let release_type = history_data(grab, "releaseType").and_then(release_type);
        let corroborated_episode = release_type == Some(ArrFileReleaseType::SingleEpisode)
            || (matches!(release_type, None | Some(ArrFileReleaseType::Unknown))
                && grabbed_title.is_some()
                && grabbed_title == import_name(import, false));
        if episode.is_some() && !corroborated_episode {
            return;
        }

        let mut imported = file.facts.clone();
        if imported.grabbed_release_title.is_none()
            && direct_release_names(&imported).all(|title| usable_release_name(title).is_none())
            && grabbed_title
                .as_deref()
                .and_then(usable_release_name)
                .is_some()
        {
            imported.grabbed_release_title = grabbed_title;
        }
        if imported.release_group.is_none() {
            imported.release_group = label(history_data(grab, "releaseGroup"));
        }
        facts_from_quality(&mut imported, grab.get("quality"));
        apply_history(file, imported);
    }
}

type GrabIndex<'a> = HashMap<String, Option<(HistoryOwner, &'a Value)>>;

fn grab_index<'a>(
    records: &'a [Value],
    owners: &[i64],
    downloads: &HashSet<String>,
    api: FileApi,
) -> GrabIndex<'a> {
    let mut grabs = HashMap::new();
    for record in records {
        if history_event(record) == Some(1)
            && let Some(owner) = history_owner(record, api)
            && owners.binary_search(&owner.title).is_ok()
            && let Some(download) = label(record.get("downloadId"))
            && downloads.contains(&download)
        {
            insert_unique(&mut grabs, download, Some((owner, record)));
        }
    }
    grabs
}

fn file_key(file: &ArrSourceFile, episode: Option<i64>) -> FileKey {
    FileKey {
        owner: HistoryOwner {
            title: file.owner_id,
            episode,
        },
        file_id: file.id,
    }
}

fn needs_history(file: &ArrSourceFile) -> bool {
    let facts = &file.facts;
    file.details_loaded
        && !direct_release_names(facts)
            .chain(facts.grabbed_release_title.as_deref())
            .filter_map(usable_release_name)
            .any(|parsed| facts.release_group.is_some() || parsed.release_group.is_some())
}

fn direct_release_names(facts: &crate::ArrFileEvidence) -> impl Iterator<Item = &str> {
    facts.direct_release_names()
}

fn usable_release_name(name: &str) -> Option<ParsedReleaseMetadata> {
    let parsed = parse_release_metadata(name);
    crate::ArrFileEvidence::usable_release_parse(&parsed).then_some(parsed)
}

fn import_is_pack(import: &Value, episode: Option<i64>) -> bool {
    episode.is_some()
        && matches!(
            history_data(import, "releaseType").and_then(release_type),
            Some(
                ArrFileReleaseType::MultiEpisode
                    | ArrFileReleaseType::SeasonPack
                    | ArrFileReleaseType::MultiSeasonPack
            )
        )
}

fn import_name(import: &Value, episode_pack: bool) -> Option<String> {
    let dropped_name = name(history_data(import, "droppedPath"));
    if episode_pack {
        dropped_name
    } else {
        name(import.get("sourceTitle")).or(dropped_name)
    }
}

fn apply_history(file: &mut ArrSourceFile, mut imported: crate::ArrFileEvidence) {
    prefer_named_revision(&mut imported);
    file.history_enriched |= file.facts.scene_name != imported.scene_name
        || file.facts.grabbed_release_title != imported.grabbed_release_title
        || file.facts.release_group != imported.release_group
        || file.facts.quality != imported.quality
        || file.facts.source != imported.source
        || file.facts.is_remux != imported.is_remux
        || file.facts.revision != imported.revision;
    file.facts = imported;
}

fn insert_unique<K: Eq + std::hash::Hash, V>(
    map: &mut HashMap<K, Option<V>>,
    key: K,
    value: Option<V>,
) {
    match map.entry(key) {
        Entry::Vacant(entry) => {
            entry.insert(value);
        }
        Entry::Occupied(mut entry) => {
            entry.insert(None);
        }
    }
}

fn history_owner(record: &Value, api: FileApi) -> Option<HistoryOwner> {
    let title = positive_id(record.get(api.owner_key))?;
    let episode = match api.origin {
        ArrFileOrigin::Sonarr => Some(positive_id(record.get("episodeId"))?),
        ArrFileOrigin::Radarr => None,
    };
    Some(HistoryOwner { title, episode })
}

fn history_event(record: &Value) -> Option<i64> {
    let event = record.get("eventType")?;
    event
        .as_i64()
        .or_else(|| match event.as_str()?.to_ascii_lowercase().as_str() {
            "grabbed" => Some(1),
            "downloadfolderimported" => Some(3),
            _ => None,
        })
}

fn history_data<'a>(record: &'a Value, field: &str) -> Option<&'a Value> {
    record
        .get("data")?
        .as_object()?
        .iter()
        .find_map(|(key, value)| key.eq_ignore_ascii_case(field).then_some(value))
}

fn grab_precedes_import(grab: &Value, import: &Value) -> bool {
    let timestamp =
        |record: &Value| chrono::DateTime::parse_from_rfc3339(record.get("date")?.as_str()?).ok();
    match (timestamp(grab), timestamp(import)) {
        (Some(grabbed), Some(imported)) => grabbed <= imported,
        _ => true,
    }
}
