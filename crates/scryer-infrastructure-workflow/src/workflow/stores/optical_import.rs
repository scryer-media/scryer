//! Navigation takes the drive in one statement. The same partial index
//! supports the advisory availability check and arbitrates concurrent claims.
use scryer_application::{AppError, AppResult};
use scryer_domain::{
    MAX_OPTICAL_SELECTION_BYTES, OpticalDiscType, OpticalImport, OpticalImportState,
    OpticalReadPhase, OpticalReaderKind, OpticalSelectionPhase,
};

use crate::queries::sql_runtime::{SqlArg, SqlRow, SqlRuntime, StoreDatastore};

const BUSY: &str = "SELECT id FROM optical_imports
    WHERE worker_id = {} AND drive_id = {}
      AND state = 'open' AND read_phase IN ('navigating', 'queued', 'reading')
    LIMIT 1";

const CREATE: &str = "INSERT INTO optical_imports
    (id, created_by, worker_id, drive_id, disc_label, state, read_phase, selection_phase,
     expires_at, created_at, updated_at)
    VALUES ({}, {}, {}, {}, {}, 'open', 'navigating', 'awaiting', {}, {}, {})
    ON CONFLICT (worker_id, drive_id)
        WHERE state = 'open' AND read_phase IN ('navigating', 'queued', 'reading')
    DO NOTHING";

const FINISH: &str = "UPDATE optical_imports
    SET disc_fingerprint = {}, disc_label = {}, disc_type = {}, state = {}, read_phase = {},
        attention_code = {}, total_bytes = {}, selection_json = {}, expires_at = {}, updated_at = {}
    WHERE id = {} AND worker_id = {} AND drive_id = {} AND created_by = {}
      AND state = 'open' AND read_phase = 'navigating' AND import_id IS NULL";

const READ: &str = "SELECT id, import_id, created_by, worker_id, drive_id,
    disc_fingerprint, disc_label, disc_type, state, read_phase, attempt, read_job_id,
    selection_phase, attention_code, reader_kind, readers_tried_json, total_bytes,
    reserved_bytes, received_bytes, expires_at, selection_json, created_at, updated_at
    FROM optical_imports WHERE id = {}";

pub(super) async fn busy(db: &StoreDatastore, worker: &str, drive: &str) -> AppResult<bool> {
    Ok(SqlRuntime::fetch_optional(
        db.read_exec(),
        BUSY,
        &[SqlArg::Text(worker.into()), SqlArg::Text(drive.into())],
    )
    .await?
    .is_some())
}

fn invalid(field: &str) -> AppError {
    AppError::Repository(format!("invalid optical inspection {field}"))
}

pub(super) async fn create(db: &StoreDatastore, row: &OpticalImport) -> AppResult<bool> {
    if row.state != OpticalImportState::Open
        || row.read_phase != OpticalReadPhase::Navigating
        || row.selection_phase != OpticalSelectionPhase::Awaiting
        || row.import_id.is_some()
        || row.selection_json.is_some()
    {
        return Err(invalid("initial state"));
    }
    let inserted = SqlRuntime::execute_write(
        db,
        "create_optical_import",
        CREATE,
        vec![
            SqlArg::Text(row.id.clone()),
            SqlArg::Text(row.created_by.clone()),
            SqlArg::Text(row.worker_id.clone()),
            SqlArg::Text(row.drive_id.clone()),
            SqlArg::OptText(row.disc_label.clone()),
            SqlArg::Timestamp(row.expires_at),
            SqlArg::Timestamp(row.created_at),
            SqlArg::Timestamp(row.updated_at),
        ],
    )
    .await?;
    Ok(inserted == 1)
}

pub(super) async fn finish(db: &StoreDatastore, row: &OpticalImport) -> AppResult<bool> {
    if !matches!(
        (row.state, row.read_phase),
        (
            OpticalImportState::Open,
            OpticalReadPhase::None | OpticalReadPhase::NavigationFailed
        ) | (
            OpticalImportState::Failed,
            OpticalReadPhase::NavigationFailed
        )
    ) {
        return Err(invalid("navigation result"));
    }
    if let Some(selection) = &row.selection_json {
        if selection.len() > MAX_OPTICAL_SELECTION_BYTES {
            return Err(AppError::validation_refused(
                scryer_application::optical::refusal::SELECTION_TOO_LARGE,
                "Disc selection exceeds the 1 MiB limit.",
            ));
        }
        serde_json::from_str::<serde::de::IgnoredAny>(selection)
            .map_err(|_| invalid("selection"))?;
    }
    let changed = SqlRuntime::execute_write(
        db,
        "finish_optical_navigation",
        FINISH,
        vec![
            SqlArg::OptText(row.disc_fingerprint.clone()),
            SqlArg::OptText(row.disc_label.clone()),
            SqlArg::OptText(row.disc_type.map(|t| t.as_str().to_owned())),
            SqlArg::Text(row.state.as_str().into()),
            SqlArg::Text(row.read_phase.as_str().into()),
            SqlArg::OptText(row.attention_code.clone()),
            SqlArg::I64(i64::try_from(row.total_bytes).map_err(|_| invalid("size"))?),
            SqlArg::OptText(row.selection_json.clone()),
            SqlArg::Timestamp(row.expires_at),
            SqlArg::Timestamp(row.updated_at),
            SqlArg::Text(row.id.clone()),
            SqlArg::Text(row.worker_id.clone()),
            SqlArg::Text(row.drive_id.clone()),
            SqlArg::Text(row.created_by.clone()),
        ],
    )
    .await?;
    Ok(changed == 1)
}

pub(super) async fn get(db: &StoreDatastore, id: &str) -> AppResult<Option<OpticalImport>> {
    SqlRuntime::fetch_optional(db.read_exec(), READ, &[SqlArg::Text(id.into())])
        .await?
        .map(decode)
        .transpose()
}

fn decode(row: SqlRow) -> AppResult<OpticalImport> {
    let bytes = |name| u64::try_from(row.i64(name)?).map_err(|_| invalid(name));
    Ok(OpticalImport {
        id: row.text("id")?,
        import_id: row.opt_text("import_id")?,
        created_by: row.text("created_by")?,
        worker_id: row.text("worker_id")?,
        drive_id: row.text("drive_id")?,
        disc_fingerprint: row.opt_text("disc_fingerprint")?,
        disc_label: row.opt_text("disc_label")?,
        disc_type: row
            .opt_text("disc_type")?
            .map(|v| OpticalDiscType::parse(&v).ok_or_else(|| invalid("disc type")))
            .transpose()?,
        state: OpticalImportState::parse(&row.text("state")?).ok_or_else(|| invalid("state"))?,
        read_phase: OpticalReadPhase::parse(&row.text("read_phase")?)
            .ok_or_else(|| invalid("read phase"))?,
        attempt: u32::try_from(row.i64("attempt")?).map_err(|_| invalid("attempt"))?,
        read_job_id: row.opt_text("read_job_id")?,
        selection_phase: OpticalSelectionPhase::parse(&row.text("selection_phase")?)
            .ok_or_else(|| invalid("selection phase"))?,
        attention_code: row.opt_text("attention_code")?,
        reader_kind: row
            .opt_text("reader_kind")?
            .map(|v| OpticalReaderKind::parse(&v).ok_or_else(|| invalid("reader kind")))
            .transpose()?,
        readers_tried_json: row.text("readers_tried_json")?,
        total_bytes: bytes("total_bytes")?,
        reserved_bytes: bytes("reserved_bytes")?,
        received_bytes: bytes("received_bytes")?,
        expires_at: row.timestamp("expires_at")?,
        selection_json: row.opt_text("selection_json")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::stores::ImportStore;
    use scryer_application::ImportRepository;
    use sqlx::sqlite::SqlitePoolOptions;

    const SQLITE: &str =
        include_str!("../../../../scryer/src/db/migrations/0392_optical_imports.sql");
    const POSTGRES: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0392_optical_imports.sql");

    #[test]
    fn optical_import_schema_preserves_the_same_constraints_and_indexes() {
        let translated = POSTGRES
            .replace("timestamp with time zone", "TEXT")
            .replace("bigint", "INTEGER")
            .replace("text", "TEXT")
            .replace(
                "octet_length(selection_json)",
                "length(CAST(selection_json AS BLOB))",
            );
        assert_eq!(translated, SQLITE);
    }

    #[tokio::test]
    async fn optical_import_exclusive_navigation_and_late_results() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
            sqlx::query("CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)").execute(&pool).await.unwrap();
            sqlx::raw_sql(SQLITE).execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let inspection = |id: &str, drive: &str| OpticalImport::navigating(
                id.into(), "operator".into(), "worker".into(), drive.into(), now,
            );
            let mut row = inspection("first", "drive");
            let second = inspection("second", "drive");
            assert!(!store.optical_drive_busy("worker", "drive").await.unwrap());
            assert!(store.create_optical_import(&row).await.unwrap());
            assert!(store.optical_drive_busy("worker", "drive").await.unwrap());
            assert!(!store.create_optical_import(&second).await.unwrap());
            assert!(store.create_optical_import(&inspection("third", "other")).await.unwrap());
            assert_eq!(store.optical_import("first").await.unwrap().as_ref(), Some(&row));
            assert!(store.optical_import("second").await.unwrap().is_none());

            row.read_phase = OpticalReadPhase::None;
            row.disc_type = Some(OpticalDiscType::Uhd);
            row.disc_fingerprint = Some("ab".repeat(32));
            row.total_bytes = 85_000_000_000;
            row.selection_json = Some(format!("\"{}\"", "é".repeat(MAX_OPTICAL_SELECTION_BYTES / 2)));
            let error = store.finish_optical_navigation(&row).await.unwrap_err();
            assert_eq!(error.validation_reason(), Some(scryer_application::optical::refusal::SELECTION_TOO_LARGE));
            assert!(store.optical_drive_busy("worker", "drive").await.unwrap());

            row.selection_json = Some("{}".into());
            assert!(store.finish_optical_navigation(&row).await.unwrap());
            assert_eq!(store.optical_import("first").await.unwrap().as_ref(), Some(&row));
            assert!(store.create_optical_import(&second).await.unwrap());
            row.read_phase = OpticalReadPhase::NavigationFailed;
            assert!(!store.finish_optical_navigation(&row).await.unwrap());
            assert!(store.optical_drive_busy("worker", "drive").await.unwrap());
            assert!(store.optical_drive_busy("worker", "other").await.unwrap());

            for (sql, index) in [
                (BUSY, "idx_optical_imports_active_drive"),
                ("SELECT id FROM optical_imports WHERE state = 'open' AND worker_id = {} AND read_phase = {} ORDER BY id LIMIT 1", "idx_optical_imports_open_worker"),
                ("SELECT id FROM optical_imports WHERE state = 'open' AND expires_at < {} ORDER BY expires_at, id LIMIT 1", "idx_optical_imports_expires"),
                ("SELECT id FROM optical_imports WHERE state <> 'open' AND import_id IS NULL AND updated_at < {} LIMIT 1", "idx_optical_imports_history"),
            ] {
                let plan = SqlRuntime::fetch_optional(
                    store.datastore.read_exec(),
                    &format!("EXPLAIN QUERY PLAN {sql}"),
                    &vec![SqlArg::Text("value".into()); sql.matches("{}").count()],
                ).await.unwrap().unwrap().text("detail").unwrap();
                assert!(plan.contains(index), "{plan}");
            }
        }).await.expect("bounded optical import fixture");
    }
}
