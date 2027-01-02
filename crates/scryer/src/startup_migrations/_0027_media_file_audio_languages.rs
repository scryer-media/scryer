//! Records the audio languages of files analyzed before schema migration 0399
//! gave `media_files.audio_languages` its column, from their stored analyses.
//!
//! It runs in the background after startup, one bounded batch at a time, in
//! file id order from a cursor. Only a file whose languages were never
//! recorded is written, so an analysis stored in the meantime keeps its own,
//! and a pass that was interrupted continues on the next start.

use scryer_infrastructure_sql::compressed_blob::{MEDIA_ANALYSIS_MAX_BYTES, decompress_text};
use scryer_infrastructure_sql::runtime::{SqlArg, SqlRuntime, StoreDatastore};

use super::_0020_payload_blob_compression::{BatchLimits, DEFAULT_LIMITS};

pub(crate) const ID: &str = "0027_media_file_audio_languages";
pub(crate) const DESCRIPTION: &str = "record the audio languages of analyzed media files";

const CANDIDATES_SQL: &str = "SELECT a.media_file_id AS file_id, length(a.analysis) AS size
   FROM media_file_analyses a JOIN media_files mf ON mf.id = a.media_file_id
  WHERE a.media_file_id > {} AND mf.audio_languages IS NULL
  ORDER BY a.media_file_id LIMIT {}";

const ANALYSES_SQL: &str = "SELECT a.media_file_id AS file_id, a.analysis AS analysis
   FROM media_file_analyses a JOIN media_files mf ON mf.id = a.media_file_id
  WHERE a.media_file_id > {} AND a.media_file_id <= {} AND mf.audio_languages IS NULL
  ORDER BY a.media_file_id";

pub(crate) async fn migrate(datastore: &StoreDatastore) -> Result<(), String> {
    run(datastore, DEFAULT_LIMITS)
        .await
        .map_err(|error| error.to_string())
}

async fn run(datastore: &StoreDatastore, limits: BatchLimits) -> scryer_application::AppResult<()> {
    let mut cursor = String::new();
    loop {
        let candidates = SqlRuntime::fetch_all(
            datastore.read_exec(),
            CANDIDATES_SQL,
            &[
                SqlArg::Text(cursor.clone()),
                SqlArg::I64(limits.rows.max(1)),
            ],
        )
        .await?;
        let mut last = None;
        let mut batch_bytes = 0_i64;
        for row in &candidates {
            let size = row.opt_i64("size")?.unwrap_or_default();
            if last.is_some() && batch_bytes.saturating_add(size) > limits.bytes {
                break;
            }
            batch_bytes = batch_bytes.saturating_add(size);
            last = Some(row.text("file_id")?);
        }
        let Some(last) = last else {
            return Ok(());
        };
        let analyses = SqlRuntime::fetch_all(
            datastore.read_exec(),
            ANALYSES_SQL,
            &[SqlArg::Text(cursor), SqlArg::Text(last.clone())],
        )
        .await?
        .into_iter()
        .map(|row| Ok((row.text("file_id")?, row.opt_bytes("analysis")?)))
        .collect::<scryer_application::AppResult<Vec<_>>>()?;
        cursor = last;

        let languages = tokio::task::spawn_blocking(move || {
            analyses
                .into_iter()
                .map(|(file_id, analysis)| (file_id, audio_languages(analysis.as_deref())))
                .collect::<Vec<_>>()
        })
        .await
        .map_err(|error| scryer_application::AppError::Repository(error.to_string()))?;
        if !languages.is_empty() {
            let mut sql = String::from("UPDATE media_files SET audio_languages = CASE id");
            let mut args = Vec::with_capacity(languages.len() * 3);
            for (file_id, languages) in &languages {
                sql.push_str(" WHEN {} THEN {}");
                args.push(SqlArg::Text(file_id.clone()));
                args.push(SqlArg::Text(languages.clone()));
            }
            sql.push_str(" ELSE audio_languages END WHERE audio_languages IS NULL AND id IN (");
            for (index, (file_id, _)) in languages.into_iter().enumerate() {
                sql.push_str(if index == 0 { "{}" } else { ", {}" });
                args.push(SqlArg::Text(file_id));
            }
            sql.push(')');
            SqlRuntime::execute_write(datastore, "record_media_file_audio_languages", &sql, args)
                .await?;
        }
        // Let the writers queued behind this batch go first.
        tokio::task::yield_now().await;
    }
}

/// The languages a stored analysis names, as the column holds them. An
/// analysis that cannot be read names none, as its other readers take it.
fn audio_languages(analysis: Option<&[u8]>) -> String {
    #[derive(Default, serde::Deserialize)]
    #[serde(default)]
    struct Languages {
        audio_languages: Vec<String>,
    }
    let languages = analysis
        .and_then(|stored| decompress_text(stored, MEDIA_ANALYSIS_MAX_BYTES).ok())
        .and_then(|json| scryer_codec::json::from_str::<Languages>(&json).ok())
        .unwrap_or_default();
    scryer_application::stored_audio_languages(&languages.audio_languages)
}

#[cfg(test)]
mod tests {
    use super::super::_0020_payload_blob_compression::tests as payloads;
    use super::*;

    #[tokio::test]
    async fn every_analyzed_file_gets_its_languages_and_a_recorded_value_is_kept() {
        let (_temp, services, _) = payloads::seeded().await;
        let pool = services.pool().clone();
        let ids: Vec<String> =
            sqlx::query_scalar("SELECT media_file_id FROM media_file_analyses ORDER BY 1")
                .fetch_all(&pool)
                .await
                .expect("analysis ids");
        assert!(ids.len() >= 4);
        for (id, analysis) in [
            (&ids[0], r#"{"audio_languages":["eng","jpn","eng"]}"#),
            (&ids[1], r#"{"audio_languages":[]}"#),
            (&ids[2], "not json"),
            (&ids[3], r#"{"audio_languages":["eng"]}"#),
        ] {
            sqlx::query("UPDATE media_file_analyses SET analysis = ?1 WHERE media_file_id = ?2")
                .bind(analysis.as_bytes())
                .bind(id)
                .execute(&pool)
                .await
                .expect("analysis fixture");
        }
        // Stored since: the pass must not take it back to an older analysis.
        sqlx::query("UPDATE media_files SET audio_languages = 'fra' WHERE id = ?1")
            .bind(&ids[3])
            .execute(&pool)
            .await
            .expect("recorded languages");

        // Two rows a batch, so the pass crosses batch boundaries.
        let limits = BatchLimits {
            rows: 2,
            bytes: 1024,
        };
        run(&services.datastore(), limits).await.expect("pass");

        let stored: Vec<Option<String>> = sqlx::query_scalar(
            "SELECT mf.audio_languages FROM media_files mf
               JOIN media_file_analyses a ON a.media_file_id = mf.id ORDER BY mf.id",
        )
        .fetch_all(&pool)
        .await
        .expect("languages");
        assert_eq!(stored[0].as_deref(), Some("eng,jpn"));
        assert_eq!(stored[1].as_deref(), Some(""));
        assert_eq!(stored[2].as_deref(), Some(""));
        assert_eq!(stored[3].as_deref(), Some("fra"));
        assert!(stored.iter().all(Option::is_some));
    }
}
