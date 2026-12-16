use async_trait::async_trait;
use scryer_application::transcode_profiles::{
    QualityProfileTranscoding, TranscodeEncoder, TranscodeLevel, TranscodeOriginal,
    TranscodeProfile, TranscodeProfileKind, TranscodeProfileRepository, in_use, name_taken,
    not_found,
};
use scryer_application::{AppError, AppResult};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore, repo_err};

const TRANSCODE_PROFILE_COLUMNS: &str = "id, name, kind, encoder, level, video_json, audio_json, expert_json, revision, created_at, updated_at";

const NAME_CONFLICT_SQL: &str =
    "SELECT id FROM transcode_profiles WHERE LOWER(name) = LOWER({}) AND id <> {}";

/// Transcode profiles and the quality profiles' choices of them.
#[derive(Clone)]
pub struct TranscodeProfileStore {
    datastore: StoreDatastore,
}

impl TranscodeProfileStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl TranscodeProfileRepository for TranscodeProfileStore {
    async fn list(&self) -> AppResult<Vec<TranscodeProfile>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {TRANSCODE_PROFILE_COLUMNS} FROM transcode_profiles
                 ORDER BY LOWER(name) ASC, id ASC"
            ),
            &[],
        )
        .await?
        .iter()
        .map(row_to_profile)
        .collect()
    }

    async fn get(&self, id: &str) -> AppResult<Option<TranscodeProfile>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {TRANSCODE_PROFILE_COLUMNS} FROM transcode_profiles WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .as_ref()
        .map(row_to_profile)
        .transpose()
    }

    async fn create(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile> {
        let args = profile_args(&profile)?;
        SqlRuntime::run_in_transaction(&self.datastore, "create_transcode_profile", move |tx| {
            let profile = profile.clone();
            let args = args.clone();
            Box::pin(async move {
                ensure_unique_name(SqlExec::Tx(tx), &profile.name, &profile.id).await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO transcode_profiles (
                         id, name, kind, encoder, level, video_json, audio_json,
                         expert_json, revision, created_at, updated_at
                     ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
                    &args,
                )
                .await?;
                Ok(profile)
            })
        })
        .await
    }

    async fn update(&self, profile: TranscodeProfile) -> AppResult<TranscodeProfile> {
        let mut args = profile_args(&profile)?;
        // UPDATE binds every column but the id and created_at, then the id.
        let id = args.remove(0);
        args.remove(args.len() - 2);
        args.push(id);
        SqlRuntime::run_in_transaction(&self.datastore, "update_transcode_profile", move |tx| {
            let profile = profile.clone();
            let args = args.clone();
            Box::pin(async move {
                ensure_unique_name(SqlExec::Tx(tx), &profile.name, &profile.id).await?;
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE transcode_profiles SET
                         name = {}, kind = {}, encoder = {}, level = {}, video_json = {},
                         audio_json = {}, expert_json = {}, revision = {}, updated_at = {}
                     WHERE id = {}",
                    &args,
                )
                .await?;
                if rows == 0 {
                    return Err(not_found(&profile.id));
                }
                Ok(profile)
            })
        })
        .await
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "delete_transcode_profile", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                let users = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT COUNT(*) AS users FROM quality_profile_transcoding
                     WHERE transcode_profile_id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?
                .map(|row| row.i64("users"))
                .transpose()?
                .unwrap_or(0);
                if users > 0 {
                    return Err(in_use(&id, users as usize));
                }
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_profiles WHERE id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                if rows == 0 {
                    return Err(not_found(&id));
                }
                Ok(())
            })
        })
        .await
    }

    async fn list_quality_profile_transcodings(&self) -> AppResult<Vec<QualityProfileTranscoding>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT quality_profile_id, transcode_profile_id, original
             FROM quality_profile_transcoding
             ORDER BY quality_profile_id ASC",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            let original = row.text("original")?;
            Ok(QualityProfileTranscoding {
                quality_profile_id: row.text("quality_profile_id")?,
                transcode_profile_id: row.text("transcode_profile_id")?,
                // Every write stores keep or delete, so anything else is a
                // row no saved choice produced: it is never read as keep.
                original: TranscodeOriginal::from_stored(&original).ok_or_else(|| {
                    AppError::validation_refused(
                        scryer_application::transcode_profiles::refusal::ORIGINAL_NOT_CHOSEN,
                        format!("a quality profile holds no keep or delete choice ({original:?})"),
                    )
                })?,
            })
        })
        .collect()
    }

    async fn set_quality_profile_transcoding(
        &self,
        transcoding: QualityProfileTranscoding,
    ) -> AppResult<()> {
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "set_quality_profile_transcoding",
            move |tx| {
                let transcoding = transcoding.clone();
                Box::pin(async move {
                    let exists = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT id FROM transcode_profiles WHERE id = {}",
                        &[SqlArg::Text(transcoding.transcode_profile_id.clone())],
                    )
                    .await?
                    .is_some();
                    if !exists {
                        return Err(not_found(&transcoding.transcode_profile_id));
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO quality_profile_transcoding
                             (quality_profile_id, transcode_profile_id, original, updated_at)
                         VALUES ({}, {}, {}, {})
                         ON CONFLICT(quality_profile_id) DO UPDATE SET
                             transcode_profile_id = excluded.transcode_profile_id,
                             original = excluded.original,
                             updated_at = excluded.updated_at",
                        &[
                            SqlArg::Text(transcoding.quality_profile_id),
                            SqlArg::Text(transcoding.transcode_profile_id),
                            SqlArg::Text(transcoding.original.as_str().to_string()),
                            SqlArg::Timestamp(chrono::Utc::now()),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn clear_quality_profile_transcoding(&self, quality_profile_id: &str) -> AppResult<()> {
        let quality_profile_id = quality_profile_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "clear_quality_profile_transcoding",
            move |tx| {
                let quality_profile_id = quality_profile_id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM quality_profile_transcoding WHERE quality_profile_id = {}",
                        &[SqlArg::Text(quality_profile_id)],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }
}

/// Names are unique ignoring case. The unique index is the backstop; this
/// check turns a collision into a refusal a client can act on.
async fn ensure_unique_name(exec: SqlExec<'_, '_>, name: &str, id: &str) -> AppResult<()> {
    let conflict = SqlRuntime::fetch_optional(
        exec,
        NAME_CONFLICT_SQL,
        &[SqlArg::Text(name.to_string()), SqlArg::Text(id.to_string())],
    )
    .await?;
    if conflict.is_some() {
        return Err(name_taken(name));
    }
    Ok(())
}

/// Every column in table order: id, name, kind, encoder, level, video,
/// audio, expert, revision, created_at, updated_at.
fn profile_args(profile: &TranscodeProfile) -> AppResult<Vec<SqlArg>> {
    fn json<T: serde::Serialize>(value: Option<&T>) -> AppResult<SqlArg> {
        Ok(SqlArg::OptText(
            value
                .map(serde_json::to_string)
                .transpose()
                .map_err(encode_err)?,
        ))
    }
    Ok(vec![
        SqlArg::Text(profile.id.clone()),
        SqlArg::Text(profile.name.clone()),
        SqlArg::Text(profile.kind.as_str().to_string()),
        SqlArg::Text(profile.encoder.as_str().to_string()),
        SqlArg::OptText(profile.level.map(|level| level.as_str().to_string())),
        json(profile.video.as_ref())?,
        json(profile.audio.as_ref())?,
        json(profile.expert.as_ref())?,
        SqlArg::I64(profile.revision),
        SqlArg::Timestamp(profile.created_at),
        SqlArg::Timestamp(profile.updated_at),
    ])
}

fn encode_err(error: serde_json::Error) -> AppError {
    repo_err(format!(
        "could not encode transcode profile settings: {error}"
    ))
}

fn row_to_profile(row: &SqlRow) -> AppResult<TranscodeProfile> {
    let kind = row.text("kind")?;
    let encoder = row.text("encoder")?;
    let level = row.opt_text("level")?;
    fn decode<T: serde::de::DeserializeOwned>(
        row: &SqlRow,
        column: &str,
        what: &str,
    ) -> AppResult<Option<T>> {
        row.opt_text(column)?
            .map(|json| serde_json::from_str(&json))
            .transpose()
            .map_err(|error| repo_err(format!("invalid stored transcode {what}: {error}")))
    }
    Ok(TranscodeProfile {
        id: row.text("id")?,
        name: row.text("name")?,
        kind: TranscodeProfileKind::from_stored(&kind)
            .ok_or_else(|| repo_err(format!("unknown stored transcode profile kind {kind:?}")))?,
        encoder: TranscodeEncoder::from_stored(&encoder)
            .ok_or_else(|| repo_err(format!("unknown stored transcode encoder {encoder:?}")))?,
        level: level
            .map(|level| {
                TranscodeLevel::from_stored(&level)
                    .ok_or_else(|| repo_err(format!("unknown stored transcode level {level:?}")))
            })
            .transpose()?,
        video: decode(row, "video_json", "video")?,
        audio: decode(row, "audio_json", "audio")?,
        expert: decode(row, "expert_json", "expert arguments")?,
        revision: row.i64("revision")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

#[cfg(test)]
mod tests;
