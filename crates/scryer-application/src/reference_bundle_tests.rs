use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use super::*;
use crate::{
    BulkMetadataResult, MetadataSearchItem, MetadataSearchQuery, MovieMetadata,
    MultiMetadataSearchResult, RichMetadataSearchItem,
};

const BUNDLE: &str = r#"{
  "format": 1,
  "scene_numbering": [
    {"tvdb_id": 900001, "follows_tvdb": false,
     "names": [{"name": "Fixture Show"}, {"name": "Fixture Show II", "scene_season": 2}],
     "ranges": [[1, 1, 12, 1, 1, 1], [1, 13, 24, 2, 1, 13], [0, 1, 2, 0, 1, null]]},
    {"tvdb_id": 900002, "follows_tvdb": true, "names": [{"name": "Other Fixture"}]}
  ],
  "release_groups": [
    {"key": "fixturegrp", "display": "FixtureGRP", "tier": "labelled", "place": "after_last_dash", "names": 40},
    {"key": "word", "display": "Word", "tier": "scene", "place": "lead", "names": 7, "word_risk": 0.5, "joint": true}
  ],
  "season_names": [
    {"tvdb_id": 900001, "names": [{"name": "Fixture Show", "season": 1}, {"name": "Fixture Show Second Act", "season": 2}]}
  ]
}"#;

#[test]
fn a_bundle_reads_into_shows_ranges_names_and_groups() {
    let bundle = parse_reference_bundle(BUNDLE.as_bytes()).expect("bundle");
    assert_eq!(bundle.format, REFERENCE_BUNDLE_FORMAT);
    assert_eq!(bundle.scene_numbering.len(), 2);
    let show = &bundle.scene_numbering[0];
    assert_eq!(show.tvdb_id, 900001);
    assert!(!show.follows_tvdb);
    assert_eq!(show.names[1].scene_season, Some(2));
    assert_eq!(show.names[0].scene_season, None);
    assert_eq!(
        show.ranges[1],
        SceneRange {
            tvdb_season: 1,
            tvdb_episode_start: 13,
            tvdb_episode_end: 24,
            scene_season: 2,
            scene_episode_start: 1,
            scene_absolute_start: Some(13),
        }
    );
    assert_eq!(show.ranges[2].scene_absolute_start, None);
    assert!(bundle.scene_numbering[1].ranges.is_empty());

    let group = &bundle.release_groups[0];
    assert_eq!(group.tier, ReleaseGroupTier::Labelled);
    assert_eq!(group.place, ReleaseGroupPlace::AfterLastDash);
    assert_eq!((group.word_risk, group.joint), (None, false));
    let risky = &bundle.release_groups[1];
    assert_eq!((risky.word_risk, risky.joint), (Some(0.5), true));

    assert_eq!(bundle.season_names.len(), 1);
    assert_eq!(bundle.season_names[0].tvdb_id, 900001);
    assert_eq!(
        bundle.season_names[0].names[1],
        SeasonName {
            name: "Fixture Show Second Act".to_string(),
            season: 2,
        }
    );
}

#[test]
fn season_names_out_of_shape_refuse_the_bundle() {
    for section in [
        r#"[{"tvdb_id": 0, "names": []}]"#,
        r#"[{"tvdb_id": 5, "names": []}, {"tvdb_id": 5, "names": []}]"#,
        r#"[{"tvdb_id": 5, "names": [{"name": " ", "season": 2}]}]"#,
        r#"[{"tvdb_id": 5, "names": [{"name": "Fixture", "season": 0}]}]"#,
        r#"[{"tvdb_id": 5, "names": [{"name": "Fixture", "season": 1}, {"name": "Fixture", "season": 2}]}]"#,
    ] {
        let json = format!(r#"{{"format": 1, "season_names": {section}}}"#);
        assert!(
            parse_reference_bundle(json.as_bytes()).is_err(),
            "{section}"
        );
    }
    let absent = parse_reference_bundle(br#"{"format": 1}"#).expect("bundle");
    assert!(absent.season_names.is_empty());
}

#[test]
fn a_range_maps_each_tvdb_episode_it_covers_and_no_other() {
    let range = SceneRange::from((1, 13, 24, 2, 1, Some(13)));
    assert_eq!(range.scene_for(1, 13), Some((2, 1, Some(13))));
    assert_eq!(range.scene_for(1, 24), Some((2, 12, Some(24))));
    assert_eq!(range.scene_for(1, 12), None);
    assert_eq!(range.scene_for(1, 25), None);
    assert_eq!(range.scene_for(2, 13), None);
    let no_absolute = SceneRange::from((0, 1, 2, 0, 1, None));
    assert_eq!(no_absolute.scene_for(0, 2), Some((0, 2, None)));
}

#[test]
fn tier_and_place_names_round_trip() {
    for tier in [ReleaseGroupTier::Labelled, ReleaseGroupTier::Scene] {
        assert_eq!(ReleaseGroupTier::parse(tier.as_str()), Some(tier));
    }
    for place in [
        ReleaseGroupPlace::Lead,
        ReleaseGroupPlace::AfterLastDash,
        ReleaseGroupPlace::Tail,
        ReleaseGroupPlace::Inside,
    ] {
        assert_eq!(ReleaseGroupPlace::parse(place.as_str()), Some(place));
    }
    assert_eq!(ReleaseGroupTier::parse("other"), None);
    assert_eq!(ReleaseGroupPlace::parse("other"), None);
}

#[test]
fn a_bundle_out_of_shape_is_refused_whole() {
    let refused = |document: &str| {
        assert!(
            parse_reference_bundle(document.as_bytes()).is_err(),
            "accepted: {document}"
        );
    };
    refused("not json");
    refused(r#"{"scene_numbering": []}"#);
    refused(r#"{"format": 2, "scene_numbering": [], "release_groups": []}"#);
    // Series ids: missing, zero, repeated.
    refused(r#"{"format": 1, "scene_numbering": [{"follows_tvdb": true}]}"#);
    refused(r#"{"format": 1, "scene_numbering": [{"tvdb_id": 0, "follows_tvdb": true}]}"#);
    refused(
        r#"{"format": 1, "scene_numbering": [{"tvdb_id": 5, "follows_tvdb": true}, {"tvdb_id": 5, "follows_tvdb": false}]}"#,
    );
    // Ranges: wrong width, end before start, negative, zero absolute, repeated start.
    let show = |ranges: &str| {
        format!(
            r#"{{"format": 1, "scene_numbering": [{{"tvdb_id": 5, "follows_tvdb": false, "ranges": {ranges}}}]}}"#
        )
    };
    refused(&show("[[1, 1, 12, 1, 1]]"));
    refused(&show("[[1, 5, 4, 1, 1, null]]"));
    refused(&show("[[-1, 1, 2, 1, 1, null]]"));
    refused(&show("[[1, 1, 2, 1, 1, 0]]"));
    refused(&show("[[1, 1, 2, 1, 1, null], [1, 1, 3, 2, 1, null]]"));
    // Names: empty, negative season.
    refused(
        r#"{"format": 1, "scene_numbering": [{"tvdb_id": 5, "follows_tvdb": false, "names": [{"name": " "}]}]}"#,
    );
    refused(
        r#"{"format": 1, "scene_numbering": [{"tvdb_id": 5, "follows_tvdb": false, "names": [{"name": "Fixture", "scene_season": -1}]}]}"#,
    );
    // Groups: unknown tier, unknown place, empty key, repeated key, risk out of range.
    let group = |fields: &str| format!(r#"{{"format": 1, "release_groups": [{fields}]}}"#);
    refused(&group(
        r#"{"key": "a", "display": "A", "tier": "other", "place": "lead", "names": 1}"#,
    ));
    refused(&group(
        r#"{"key": "a", "display": "A", "tier": "scene", "place": "other", "names": 1}"#,
    ));
    refused(&group(
        r#"{"key": "", "display": "A", "tier": "scene", "place": "lead", "names": 1}"#,
    ));
    refused(&group(
        r#"{"key": "a", "display": "A", "tier": "scene", "place": "lead", "names": 1, "word_risk": 1.5}"#,
    ));
    refused(&group(
        r#"{"key": "a", "display": "A", "tier": "scene", "place": "lead", "names": 1}, {"key": "a", "display": "A", "tier": "scene", "place": "lead", "names": 2}"#,
    ));
}

#[derive(Default)]
struct MemoryStore {
    applied: Mutex<Option<(String, ReferenceBundle)>>,
    writes: Mutex<u32>,
}

#[async_trait]
impl ReferenceBundleRepository for MemoryStore {
    async fn applied_reference_bundle(&self) -> AppResult<Option<AppliedReferenceBundle>> {
        Ok(self
            .applied
            .lock()
            .unwrap()
            .as_ref()
            .map(|(blake3, bundle)| AppliedReferenceBundle {
                blake3: blake3.clone(),
                format: bundle.format,
            }))
    }

    async fn replace_reference_bundle(
        &self,
        blake3: &str,
        bundle: &ReferenceBundle,
    ) -> AppResult<()> {
        *self.applied.lock().unwrap() = Some((blake3.to_string(), bundle.clone()));
        *self.writes.lock().unwrap() += 1;
        Ok(())
    }

    async fn known_release_groups(&self) -> AppResult<Vec<KnownReleaseGroup>> {
        Ok(Vec::new())
    }

    async fn scene_numbering(&self, _tvdb_id: i64) -> AppResult<Option<SceneNumberingShow>> {
        Ok(None)
    }

    async fn season_names(&self, _tvdb_id: i64) -> AppResult<Vec<SeasonName>> {
        Ok(Vec::new())
    }
}

/// Serves one bundle and records the hash each check sent.
struct Gateway {
    current: Mutex<(String, String)>,
    asked: Mutex<Vec<Option<String>>>,
}

impl Gateway {
    fn serving(blake3: &str, json: &str) -> Self {
        Self {
            current: Mutex::new((blake3.to_string(), json.to_string())),
            asked: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl MetadataGateway for Gateway {
    async fn reference_bundle(&self, known: Option<&str>) -> AppResult<ReferenceBundleFetch> {
        self.asked.lock().unwrap().push(known.map(str::to_owned));
        let (blake3, json) = self.current.lock().unwrap().clone();
        if known == Some(blake3.as_str()) {
            return Ok(ReferenceBundleFetch::Unchanged);
        }
        Ok(ReferenceBundleFetch::Bundle {
            blake3,
            json: json.into_bytes(),
        })
    }

    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        unimplemented!("reference bundle fixture")
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        unimplemented!("reference bundle fixture")
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        unimplemented!("reference bundle fixture")
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        unimplemented!("reference bundle fixture")
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        unimplemented!("reference bundle fixture")
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        unimplemented!("reference bundle fixture")
    }
}

#[tokio::test]
async fn a_new_bundle_is_applied_once_and_an_unchanged_one_writes_nothing() {
    let store = MemoryStore::default();
    let gateway = Gateway::serving("hash-one", BUNDLE);

    let first = refresh_reference_bundle(&store, &gateway).await.unwrap();
    assert_eq!(
        first,
        ReferenceBundleRefresh::Applied {
            blake3: "hash-one".into(),
            shows: 2,
            release_groups: 2,
        }
    );
    assert_eq!(*store.writes.lock().unwrap(), 1);

    let second = refresh_reference_bundle(&store, &gateway).await.unwrap();
    assert_eq!(second, ReferenceBundleRefresh::Unchanged);
    assert_eq!(
        *store.writes.lock().unwrap(),
        1,
        "an unchanged bundle wrote"
    );
    assert_eq!(
        *gateway.asked.lock().unwrap(),
        vec![None, Some("hash-one".to_string())]
    );

    *gateway.current.lock().unwrap() = (
        "hash-two".into(),
        r#"{"format": 1, "release_groups": [{"key": "only", "display": "Only", "tier": "scene", "place": "tail", "names": 3}]}"#.into(),
    );
    let third = refresh_reference_bundle(&store, &gateway).await.unwrap();
    assert_eq!(
        third,
        ReferenceBundleRefresh::Applied {
            blake3: "hash-two".into(),
            shows: 0,
            release_groups: 1,
        }
    );
    assert_eq!(*store.writes.lock().unwrap(), 2);
}

#[tokio::test]
async fn a_bundle_that_fails_validation_leaves_the_applied_one_in_place() {
    let store = MemoryStore::default();
    let gateway = Gateway::serving("hash-one", BUNDLE);
    refresh_reference_bundle(&store, &gateway).await.unwrap();

    *gateway.current.lock().unwrap() = (
        "hash-bad".into(),
        r#"{"format": 1, "scene_numbering": [{"tvdb_id": -4, "follows_tvdb": true}]}"#.into(),
    );
    assert!(refresh_reference_bundle(&store, &gateway).await.is_err());
    assert_eq!(*store.writes.lock().unwrap(), 1);
    assert_eq!(
        store.applied.lock().unwrap().as_ref().unwrap().0,
        "hash-one"
    );
}

#[tokio::test]
async fn a_bundle_applied_under_another_format_is_fetched_again() {
    let store = MemoryStore::default();
    let mut old = parse_reference_bundle(BUNDLE.as_bytes()).unwrap();
    old.format = 0;
    *store.applied.lock().unwrap() = Some(("hash-one".into(), old));
    let gateway = Gateway::serving("hash-one", BUNDLE);

    let outcome = refresh_reference_bundle(&store, &gateway).await.unwrap();
    assert!(matches!(outcome, ReferenceBundleRefresh::Applied { .. }));
    assert_eq!(*gateway.asked.lock().unwrap(), vec![None]);
}
