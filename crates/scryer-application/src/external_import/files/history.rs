use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};

use crate::release_parser::{ParsedReleaseMetadata, parse_release_metadata};
use scryer_codec::json::lenient::{Str, present};
use scryer_codec::lenient_record;

use super::super::wire::{
    self, Array, Field, OptionalObject, QualityModel, Scalar, Sent, Shaped, owned,
};
use super::super::{ExternalArrClient, SourceBody, unexpected_source_response};
use super::facts::{facts_from_quality, label, name, prefer_named_revision, release_type};
use super::{ArrFileOrigin, ArrSourceFile, FileApi, id_query};
use crate::{AppResult, ArrFileReleaseType};

const HISTORY_OWNERS_PER_REQUEST: usize = 32;
const HISTORY_PAGE_SIZE: usize = 100;
const MAX_HISTORY_PAGES: usize = 20;

enum HistoryRead {
    Complete(Vec<Record>),
    Overflow,
    Failed,
}

/// One page of `GET /api/v3/history`.
#[derive(Debug, Default)]
struct HistoryPage<'a> {
    total_records: Field<'a>,
    records: Option<Array<OptionalObject<HistoryRecord<'a>>>>,
}

lenient_record!(HistoryPage {
    "totalRecords" => total_records,
    "records" => records,
});

/// A history record kept across pages.
type Record = HistoryRecord<'static>;

/// One history record. A row that is not an object reads as an empty
/// record: it counts toward its page and matches nothing.
#[derive(Debug, Default)]
struct HistoryRecord<'a> {
    id: Field<'a>,
    movie_id: Field<'a>,
    series_id: Field<'a>,
    episode_id: Field<'a>,
    event_type: Field<'a>,
    download_id: Field<'a>,
    source_title: Field<'a>,
    date: Field<'a>,
    /// Present (`null` included) or absent, kept as sent.
    quality: Option<Shaped<'a, QualityModel<'a>>>,
    data: Option<OptionalObject<HistoryData<'a>>>,
}

lenient_record!(HistoryRecord {
    "id" => id,
    "movieId" => movie_id,
    "seriesId" => series_id,
    "episodeId" => episode_id,
    "eventType" => event_type,
    "downloadId" => download_id,
    "sourceTitle" => source_title,
    "date" => date,
    "quality" => quality via present,
    "data" => data,
});

impl HistoryRecord<'_> {
    fn into_owned(self) -> Record {
        HistoryRecord {
            id: owned(self.id),
            movie_id: owned(self.movie_id),
            series_id: owned(self.series_id),
            episode_id: owned(self.episode_id),
            event_type: owned(self.event_type),
            download_id: owned(self.download_id),
            source_title: owned(self.source_title),
            date: owned(self.date),
            quality: self
                .quality
                .map(|quality| quality.into_owned(QualityModel::into_owned)),
            data: self
                .data
                .map(|data| OptionalObject(data.0.map(HistoryData::into_owned))),
        }
    }
}

impl<'a> HistoryRecord<'a> {
    /// The id of the movie (Radarr) or series (Sonarr) the record is about.
    fn owner(&self, origin: ArrFileOrigin) -> &Field<'a> {
        match origin {
            ArrFileOrigin::Radarr => &self.movie_id,
            ArrFileOrigin::Sonarr => &self.series_id,
        }
    }

    fn data_value<V>(
        &self,
        pick: for<'r> fn(&'r HistoryData<'a>) -> &'r Option<DataEntry<'a, V>>,
    ) -> Option<&V> {
        let data = self.data.as_ref()?.0.as_ref()?;
        pick(data).as_ref().map(|entry| &entry.value)
    }

    /// `data.fileId`, present (`null` included) or absent.
    fn data_file_id(&self) -> Option<&Field<'a>> {
        self.data_value(|data| &data.file_id)
    }

    /// `data.releaseGroup` as sent, present (`null` included) or absent.
    fn data_release_group(&self) -> Option<&Sent<'a>> {
        self.data_value(|data| &data.release_group)
    }

    fn data_release_type(&self) -> Option<&Scalar<'a>> {
        self.data_value(|data| &data.release_type)?.as_ref()
    }

    fn data_dropped_path(&self) -> Option<&Scalar<'a>> {
        self.data_value(|data| &data.dropped_path)?.as_ref()
    }

    /// The quality model, when it is an object.
    fn quality_model(&self) -> Option<&QualityModel<'a>> {
        self.quality.as_ref()?.object()
    }
}

/// One `data` entry: the key as written and its value.
#[derive(Debug)]
struct DataEntry<'a, V = Field<'a>> {
    key: Cow<'a, str>,
    value: V,
}

/// The `data` fields a record is read for. Keys match ignoring ASCII case,
/// and the first key that matches is the one read; a later exact repeat of
/// that key replaces its value, as a JSON tree keeps it.
#[derive(Debug, Default)]
struct HistoryData<'a> {
    file_id: Option<DataEntry<'a>>,
    /// Kept as sent: the import history compares it as given.
    release_group: Option<DataEntry<'a, Sent<'a>>>,
    release_type: Option<DataEntry<'a>>,
    dropped_path: Option<DataEntry<'a>>,
}

impl HistoryData<'_> {
    fn into_owned(self) -> HistoryData<'static> {
        fn entry<'a, V, W>(
            entry: Option<DataEntry<'a, V>>,
            owned: fn(V) -> W,
        ) -> Option<DataEntry<'static, W>> {
            entry.map(|entry| DataEntry {
                key: Cow::Owned(entry.key.into_owned()),
                value: owned(entry.value),
            })
        }
        HistoryData {
            file_id: entry(self.file_id, owned),
            release_group: entry(self.release_group, Sent::into_owned),
            release_type: entry(self.release_type, owned),
            dropped_path: entry(self.dropped_path, owned),
        }
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for HistoryData<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct DataVisitor<'a>(PhantomData<HistoryData<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for DataVisitor<'a> {
            type Value = HistoryData<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a history data object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut data = HistoryData::default();
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    let key = key.0;
                    if key.eq_ignore_ascii_case("fileId") {
                        read_entry(&mut map, &mut data.file_id, key)?;
                    } else if key.eq_ignore_ascii_case("releaseGroup") {
                        read_entry(&mut map, &mut data.release_group, key)?;
                    } else if key.eq_ignore_ascii_case("releaseType") {
                        read_entry(&mut map, &mut data.release_type, key)?;
                    } else if key.eq_ignore_ascii_case("droppedPath") {
                        read_entry(&mut map, &mut data.dropped_path, key)?;
                    } else {
                        map.next_value::<IgnoredAny>()?;
                    }
                }
                Ok(data)
            }
        }

        deserializer.deserialize_map(DataVisitor(PhantomData))
    }
}

/// Reads one `data` value into its slot: the first spelling of the key is
/// the one kept, and a later exact repeat of it replaces its value.
fn read_entry<'de: 'a, 'a, A: MapAccess<'de>, V: Deserialize<'de>>(
    map: &mut A,
    slot: &mut Option<DataEntry<'a, V>>,
    key: Cow<'de, str>,
) -> Result<(), A::Error> {
    match slot {
        Some(entry) if entry.key == key => entry.value = map.next_value()?,
        Some(_) => {
            map.next_value::<IgnoredAny>()?;
        }
        None => {
            let value = map.next_value()?;
            *slot = Some(DataEntry { key, value });
        }
    }
    Ok(())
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
    ) -> (Vec<Record>, usize) {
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
                    records.into_iter().filter(|record| {
                        wire::positive_id(record.owner(api.origin)) == Some(*owner)
                    }),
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
            let Ok(body) = self.api_body(&query).await else {
                return HistoryRead::Failed;
            };
            // Invalid JSON, an answer that is not an object, or one without
            // a `records` list is a failed read.
            let Ok(page_read) = body.read(history_page_from).await else {
                return HistoryRead::Failed;
            };
            let (total, records) = match page_read {
                HistoryPageRead::Records { total, records } => (total, records),
                HistoryPageRead::Overflow => return HistoryRead::Overflow,
            };
            let count = records.len();
            let output_count = output.len();
            output.extend(
                records.into_iter().filter(|event| {
                    wire::positive_id(&event.id).is_none_or(|id| seen_ids.insert(id))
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

/// One history page, owned, so the body it came from can go.
enum HistoryPageRead {
    Records {
        total: Option<u64>,
        records: Vec<Record>,
    },
    /// The source holds more records than the pages read can cover.
    Overflow,
}

fn history_page_from(body: &SourceBody) -> AppResult<HistoryPageRead> {
    let response = body
        .decode::<OptionalObject<HistoryPage<'_>>>()?
        .into_inner()
        .ok_or_else(|| unexpected_source_response("history response was not an object"))?;
    let total = response.total_records.as_ref().and_then(Scalar::as_u64);
    let records = response
        .records
        .and_then(Array::into_items)
        .filter(|records| records.len() <= HISTORY_PAGE_SIZE)
        .ok_or_else(|| unexpected_source_response("history response had no usable records"))?;
    if total.is_some_and(|total| total > (HISTORY_PAGE_SIZE * MAX_HISTORY_PAGES) as u64) {
        return Ok(HistoryPageRead::Overflow);
    }
    Ok(HistoryPageRead::Records {
        total,
        records: records
            .into_iter()
            .map(|event| event.0.unwrap_or_default().into_owned())
            .collect(),
    })
}

#[derive(Default)]
struct ImportHistory<'a> {
    imports: HashMap<FileKey, Option<&'a Record>>,
    downloads: HashMap<String, Option<FileKey>>,
    conflicting_files: HashSet<(i64, i64)>,
}

impl<'a> ImportHistory<'a> {
    fn new(records: &'a [Record], owners: &[i64], api: FileApi) -> Self {
        let mut index = Self::default();
        let mut episode_files = HashMap::new();
        for record in records {
            let Some(owner) = history_owner(record, api) else {
                continue;
            };
            if history_event(record) != Some(3) || owners.binary_search(&owner.title).is_err() {
                continue;
            }
            let key = record
                .data_file_id()
                .and_then(wire::positive_id)
                .map(|file_id| FileKey { owner, file_id });
            if let Some(key) = key {
                insert_unique(&mut index.imports, key, Some(record));
                if owner.episode.is_some() {
                    let identity = (owner.title, key.file_id);
                    let pack = import_is_pack(record, owner.episode);
                    let facts = (
                        import_name(record, pack),
                        record.data_release_group(),
                        record.quality.as_ref(),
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
            if let Some(download) = label(record.download_id.as_ref()) {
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
                imported.release_group = label(import.data_release_group().and_then(Sent::scalar));
            }
            facts_from_quality(&mut imported, import.quality_model());
        }
        apply_history(file, imported);
    }

    fn linked_download(
        &self,
        file: &ArrSourceFile,
        episode: Option<i64>,
    ) -> Option<(&'a Record, String)> {
        if self.conflicting_files.contains(&(file.owner_id, file.id)) {
            return None;
        }
        let key = file_key(file, episode);
        let import = self.imports.get(&key)?.as_ref()?;
        let download = label(import.download_id.as_ref())?;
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
        let grabbed_title = name(grab.source_title.as_ref());
        let release_type = grab.data_release_type().and_then(release_type);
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
            imported.release_group = label(grab.data_release_group().and_then(Sent::scalar));
        }
        facts_from_quality(&mut imported, grab.quality_model());
        apply_history(file, imported);
    }
}

type GrabIndex<'a> = HashMap<String, Option<(HistoryOwner, &'a Record)>>;

fn grab_index<'a>(
    records: &'a [Record],
    owners: &[i64],
    downloads: &HashSet<String>,
    api: FileApi,
) -> GrabIndex<'a> {
    let mut grabs = HashMap::new();
    for record in records {
        if history_event(record) == Some(1)
            && let Some(owner) = history_owner(record, api)
            && owners.binary_search(&owner.title).is_ok()
            && let Some(download) = label(record.download_id.as_ref())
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

fn import_is_pack(import: &Record, episode: Option<i64>) -> bool {
    episode.is_some()
        && matches!(
            import.data_release_type().and_then(release_type),
            Some(
                ArrFileReleaseType::MultiEpisode
                    | ArrFileReleaseType::SeasonPack
                    | ArrFileReleaseType::MultiSeasonPack
            )
        )
}

fn import_name(import: &Record, episode_pack: bool) -> Option<String> {
    let dropped_name = name(import.data_dropped_path());
    if episode_pack {
        dropped_name
    } else {
        name(import.source_title.as_ref()).or(dropped_name)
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

fn history_owner(record: &Record, api: FileApi) -> Option<HistoryOwner> {
    let title = wire::positive_id(record.owner(api.origin))?;
    let episode = match api.origin {
        ArrFileOrigin::Sonarr => Some(wire::positive_id(&record.episode_id)?),
        ArrFileOrigin::Radarr => None,
    };
    Some(HistoryOwner { title, episode })
}

fn history_event(record: &Record) -> Option<i64> {
    let event = record.event_type.as_ref()?;
    event
        .as_i64()
        .or_else(|| match event.as_str()?.to_ascii_lowercase().as_str() {
            "grabbed" => Some(1),
            "downloadfolderimported" => Some(3),
            _ => None,
        })
}

fn grab_precedes_import(grab: &Record, import: &Record) -> bool {
    let timestamp = |record: &Record| {
        chrono::DateTime::parse_from_rfc3339(record.date.as_ref()?.as_str()?).ok()
    };
    match (timestamp(grab), timestamp(import)) {
        (Some(grabbed), Some(imported)) => grabbed <= imported,
        _ => true,
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod conflict_tests {
    use super::super::super::ExternalArrApiBucket;
    use super::*;

    fn import(release_group: &str, quality: &str) -> Record {
        let json = format!(
            r#"{{"eventType": 3, "seriesId": 7, "episodeId": 70,
                "sourceTitle": "Synthetic.Show.S01E01.1080p-GRP",
                "data": {{"fileId": 5, "releaseGroup": {release_group}}},
                "quality": {quality}}}"#
        );
        scryer_codec::json::from_str::<HistoryRecord<'_>>(&json)
            .expect("valid JSON")
            .into_owned()
    }

    fn conflicts(first: (&str, &str), second: (&str, &str)) -> bool {
        let records = [import(first.0, first.1), import(second.0, second.1)];
        let index = ImportHistory::new(
            &records,
            &[7],
            FileApi::from(ExternalArrApiBucket::SonarrV4),
        );
        index.conflicting_files.contains(&(7, 5))
    }

    const QUALITY: &str =
        r#"{"quality": {"id": 7, "name": "HDTV-1080p"}, "revision": {"version": 1, "real": 0}}"#;

    #[test]
    fn imports_of_one_file_conflict_exactly_when_their_values_as_sent_differ() {
        let group = r#""GRP""#;
        // The same content in another key order is the same import.
        let reordered = r#"{"revision": {"real": 0, "version": 1}, "quality": {"name": "HDTV-1080p", "id": 7}}"#;
        assert!(!conflicts((group, QUALITY), (group, reordered)));
        assert!(!conflicts((group, r#""HD""#), (group, r#""HD""#)));
        assert!(!conflicts(
            (r#"{"a": 1, "b": [2]}"#, QUALITY),
            (r#"{"b": [2], "a": 1}"#, QUALITY)
        ));

        // A key the model does not read still counts, at any depth.
        let extra_inner = r#"{"quality": {"id": 7, "name": "HDTV-1080p", "extra": 1},
            "revision": {"version": 1, "real": 0}}"#;
        let extra_outer = r#"{"quality": {"id": 7, "name": "HDTV-1080p"},
            "revision": {"version": 1, "real": 0, "extra": null}, "other": true}"#;
        assert!(conflicts((group, QUALITY), (group, extra_inner)));
        assert!(conflicts((group, QUALITY), (group, extra_outer)));

        // Values of an unexpected shape are compared as sent.
        assert!(conflicts((group, r#""HD""#), (group, "5")));
        assert!(conflicts(
            (r#"{"name": "One"}"#, QUALITY),
            (r#"{"name": "Two"}"#, QUALITY)
        ));
        assert!(conflicts(("[1]", QUALITY), ("[2]", QUALITY)));
        assert!(conflicts(("1", QUALITY), ("1.0", QUALITY)));
        assert!(conflicts((group, QUALITY), ("null", QUALITY)));
        let named_object = r#"{"quality": {"id": 7, "name": {"text": "HDTV-1080p"}},
            "revision": {"version": 1, "real": 0}}"#;
        let other_object = r#"{"quality": {"id": 7, "name": {"text": "WEBDL-1080p"}},
            "revision": {"version": 1, "real": 0}}"#;
        assert!(conflicts((group, named_object), (group, other_object)));
        assert!(!conflicts((group, named_object), (group, named_object)));
        let null_name = r#"{"quality": {"id": 7, "name": null},
            "revision": {"version": 1, "real": 0}}"#;
        let no_name = r#"{"quality": {"id": 7}, "revision": {"version": 1, "real": 0}}"#;
        assert!(conflicts((group, null_name), (group, no_name)));
    }
}
