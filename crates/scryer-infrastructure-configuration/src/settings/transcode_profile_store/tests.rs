use std::sync::Arc;

use chrono::{TimeZone, Utc};
use scryer_application::transcode_profiles::{
    Rav1eSettings, Rav1eTune, TranscodeAudio, TranscodeAudioAction, TranscodeAudioChannels,
    TranscodeAudioFormat, TranscodeAudioLanguages, TranscodeBitDepth, TranscodeEffort,
    TranscodeExpert, TranscodeHardware, TranscodeHdr, TranscodeLosslessAudio, TranscodeResolution,
    TranscodeVideo, TranscodeVideoFormat, refusal,
};
use sqlx::sqlite::SqlitePoolOptions;

use super::*;

async fn store() -> TranscodeProfileStore {
    store_with_pool().await.0
}

async fn store_with_pool() -> (TranscodeProfileStore, sqlx::SqlitePool) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    for statement in crate::release_migration::transcode_profile_statements() {
        sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
            .execute(&pool)
            .await
            .expect("transcode profile schema should apply");
    }
    let store = TranscodeProfileStore::new(StoreDatastore::sqlite(
        pool.clone(),
        Arc::new(tokio::sync::Mutex::new(())),
    ));
    (store, pool)
}

fn profile(id: &str, name: &str) -> TranscodeProfile {
    let at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    TranscodeProfile {
        id: id.to_string(),
        name: name.to_string(),
        kind: TranscodeProfileKind::Encode,
        encoder: TranscodeEncoder::InScryer,
        level: Some(TranscodeLevel::Expert),
        video: Some(TranscodeVideo {
            format: TranscodeVideoFormat::Av1,
            resolution: TranscodeResolution::P1080,
            quality_preset: None,
            quality_scale: Some(7),
            hdr: TranscodeHdr::KeepDropDolbyVision,
            bit_depth: TranscodeBitDepth::Ten,
            effort: TranscodeEffort::Normal,
            hardware: TranscodeHardware::PreferGpu,
            by_content: false,
            rav1e: Some(Rav1eSettings {
                speed: Some(6),
                tune: Some(Rav1eTune::Psychovisual),
                ..Default::default()
            }),
        }),
        audio: Some(TranscodeAudio {
            action: TranscodeAudioAction::AddStereoTrack,
            format: TranscodeAudioFormat::Opus,
            quality_preset: None,
            bitrate_per_channel_kbps: Some(64),
            channels: TranscodeAudioChannels::Stereo,
            lossless: TranscodeLosslessAudio::Keep,
            languages: TranscodeAudioLanguages::OriginalAndUser,
        }),
        expert: None,
        revision: 1,
        created_at: at,
        updated_at: at,
    }
}

fn choice(quality_profile_id: &str, transcode_profile_id: &str) -> QualityProfileTranscoding {
    QualityProfileTranscoding {
        quality_profile_id: quality_profile_id.to_string(),
        transcode_profile_id: transcode_profile_id.to_string(),
        original: TranscodeOriginal::Delete,
    }
}

#[tokio::test]
async fn a_profile_round_trips_and_names_are_unique_ignoring_case() {
    let store = store().await;
    let archive = profile("tp-1", "Archive");
    store.create(archive.clone()).await.expect("created");
    assert_eq!(
        store.get("tp-1").await.expect("read"),
        Some(archive.clone())
    );

    let mut audio_only = profile("tp-2", "Audio only");
    audio_only.video = None;
    store.create(audio_only.clone()).await.expect("created");
    let mut expert = profile("tp-4", "Expert");
    expert.encoder = TranscodeEncoder::RemoteWorker;
    expert.video = None;
    expert.audio = None;
    expert.expert = Some(TranscodeExpert {
        video_arguments: Some("-c:v libsvtav1 -crf 28".to_string()),
        audio_arguments: None,
    });
    store.create(expert.clone()).await.expect("created");
    let mut remux = profile("tp-5", "Remux");
    remux.kind = TranscodeProfileKind::Remux;
    remux.encoder = TranscodeEncoder::RemoteWorker;
    remux.level = None;
    remux.video = None;
    remux.audio = None;
    store.create(remux.clone()).await.expect("created");
    assert_eq!(
        store.list().await.expect("listed"),
        vec![
            archive.clone(),
            audio_only.clone(),
            expert.clone(),
            remux.clone()
        ]
    );

    let error = store
        .create(profile("tp-3", "ARCHIVE"))
        .await
        .expect_err("name taken");
    assert_eq!(error.validation_reason(), Some(refusal::NAME_TAKEN));

    let mut renamed = audio_only.clone();
    renamed.name = "archive".to_string();
    let error = store.update(renamed).await.expect_err("name taken");
    assert_eq!(error.validation_reason(), Some(refusal::NAME_TAKEN));

    let mut changed = archive.clone();
    changed.name = "ARCHIVE".to_string();
    changed.revision = 2;
    changed.updated_at = Utc.with_ymd_and_hms(2026, 2, 3, 4, 5, 6).unwrap();
    store
        .update(changed.clone())
        .await
        .expect("own name, new case");
    assert_eq!(store.get("tp-1").await.expect("read"), Some(changed));

    let error = store
        .update(profile("missing", "Missing"))
        .await
        .expect_err("unknown id");
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));
}

#[tokio::test]
async fn a_profile_a_quality_profile_uses_is_not_deleted() {
    let store = store().await;
    store
        .create(profile("tp-1", "Archive"))
        .await
        .expect("created");

    let error = store
        .set_quality_profile_transcoding(choice("qp-a", "missing"))
        .await
        .expect_err("unknown transcode profile");
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));

    store
        .set_quality_profile_transcoding(choice("qp-a", "tp-1"))
        .await
        .expect("set");
    store
        .set_quality_profile_transcoding(choice("qp-b", "tp-1"))
        .await
        .expect("set");
    let mut keep = choice("qp-a", "tp-1");
    keep.original = TranscodeOriginal::Keep;
    store
        .set_quality_profile_transcoding(keep.clone())
        .await
        .expect("replaced");
    assert_eq!(
        store
            .list_quality_profile_transcodings()
            .await
            .expect("listed"),
        vec![keep, choice("qp-b", "tp-1")]
    );

    let error = store.delete("tp-1").await.expect_err("in use");
    assert_eq!(error.validation_reason(), Some(refusal::IN_USE));
    assert!(error.refusal_facts().iter().any(|fact| {
        fact.key == refusal::QUALITY_PROFILE_COUNT_FACT
            && fact.value == scryer_application::RefusalFactValue::Text("2".to_string())
    }));

    store
        .clear_quality_profile_transcoding("qp-a")
        .await
        .expect("cleared");
    store
        .clear_quality_profile_transcoding("qp-b")
        .await
        .expect("cleared");
    store
        .clear_quality_profile_transcoding("qp-never-set")
        .await
        .expect("clearing nothing is fine");
    store.delete("tp-1").await.expect("deleted once unused");
    assert_eq!(store.get("tp-1").await.expect("read"), None);
    let error = store.delete("tp-1").await.expect_err("already gone");
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));
}

#[tokio::test]
async fn a_row_without_a_keep_or_delete_choice_is_refused_never_read_as_keep() {
    let (store, pool) = store_with_pool().await;
    store
        .create(profile("tp-1", "Archive"))
        .await
        .expect("profile created");
    store
        .set_quality_profile_transcoding(choice("qp-a", "tp-1"))
        .await
        .expect("set");
    sqlx::query("UPDATE quality_profile_transcoding SET original = 'unchosen'")
        .execute(&pool)
        .await
        .expect("a row no saved choice produced");

    let error = store
        .list_quality_profile_transcodings()
        .await
        .expect_err("no choice to read");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::ORIGINAL_NOT_CHOSEN)
    );
}
