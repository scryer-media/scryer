//! The operator's own disc key files: their names, sizes and digests. The
//! bytes are kept outside the database, in Scryer's key folder.

use scryer_application::{AppError, AppResult};
use scryer_domain::{MAX_OPTICAL_KEY_FILES, OpticalKeyFile};

use crate::queries::sql_runtime::{SqlArg, SqlRow, SqlRuntime, StoreDatastore};

const LIST: &str = "SELECT id, name, size_bytes, blake3, created_by, created_at
    FROM optical_key_files ORDER BY created_at, id LIMIT 64";

/// One more file, unless as many as Scryer keeps are there already. The
/// count and the insert are one statement, so two adds cannot both pass.
fn insert_sql() -> String {
    format!(
        "INSERT INTO optical_key_files (id, name, size_bytes, blake3, created_by, created_at)
         SELECT {{}}, {{}}, {{}}, {{}}, {{}}, {{}}
         WHERE (SELECT COUNT(*) FROM optical_key_files) < {MAX_OPTICAL_KEY_FILES}"
    )
}

const DELETE: &str = "DELETE FROM optical_key_files WHERE id = {}";

fn invalid(what: &str) -> AppError {
    AppError::Repository(format!("invalid optical key file {what}"))
}

pub(super) async fn list(db: &StoreDatastore) -> AppResult<Vec<OpticalKeyFile>> {
    SqlRuntime::fetch_all(db.read_exec(), LIST, &[])
        .await?
        .into_iter()
        .map(decode)
        .collect()
}

/// Returns whether the file was added: `false` when Scryer already keeps
/// as many as it may.
pub(super) async fn insert(db: &StoreDatastore, file: &OpticalKeyFile) -> AppResult<bool> {
    let inserted = SqlRuntime::execute_write(
        db,
        "insert_optical_key_file",
        &insert_sql(),
        vec![
            SqlArg::Text(file.id.clone()),
            SqlArg::Text(file.name.clone()),
            SqlArg::I64(i64::try_from(file.size_bytes).map_err(|_| invalid("size"))?),
            SqlArg::Text(file.blake3.clone()),
            SqlArg::Text(file.created_by.clone()),
            SqlArg::Timestamp(file.created_at),
        ],
    )
    .await?;
    Ok(inserted == 1)
}

/// Returns whether a row was removed.
pub(super) async fn delete(db: &StoreDatastore, id: &str) -> AppResult<bool> {
    let deleted = SqlRuntime::execute_write(
        db,
        "delete_optical_key_file",
        DELETE,
        vec![SqlArg::Text(id.into())],
    )
    .await?;
    Ok(deleted == 1)
}

fn decode(row: SqlRow) -> AppResult<OpticalKeyFile> {
    Ok(OpticalKeyFile {
        id: row.text("id")?,
        name: row.text("name")?,
        size_bytes: u64::try_from(row.i64("size_bytes")?).map_err(|_| invalid("size"))?,
        blake3: row.text("blake3")?,
        created_by: row.text("created_by")?,
        created_at: row.timestamp("created_at")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::stores::ImportStore;
    use scryer_application::ImportRepository;
    use sqlx::sqlite::SqlitePoolOptions;

    const SQLITE: &str =
        include_str!("../../../../scryer/src/db/migrations/0418_optical_key_files.sql");
    const POSTGRES: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0418_optical_key_files.sql");

    #[test]
    fn key_file_schema_preserves_the_same_constraints_and_indexes() {
        let translated = POSTGRES
            .replace("timestamp with time zone", "TEXT")
            .replace("bigint", "INTEGER")
            .replace("text", "TEXT");
        assert_eq!(translated, SQLITE);
    }

    #[tokio::test]
    async fn key_files_are_kept_up_to_the_limit_and_removed_by_id() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            sqlx::raw_sql(SQLITE).execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let base = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();
            let file = |at: usize| OpticalKeyFile {
                id: format!("key-{at:02}"),
                name: format!("keys-{at}.cfg"),
                size_bytes: 10,
                blake3: "ab".repeat(32),
                created_by: "admin".into(),
                created_at: base + chrono::Duration::seconds(at as i64),
            };
            for at in 0..MAX_OPTICAL_KEY_FILES {
                assert!(store.insert_optical_key_file(&file(at)).await.unwrap());
            }
            assert!(!store.insert_optical_key_file(&file(99)).await.unwrap());
            let listed = store.optical_key_files().await.unwrap();
            assert_eq!(listed.len(), MAX_OPTICAL_KEY_FILES);
            assert_eq!(listed[0], file(0));
            assert!(store.delete_optical_key_file("key-03").await.unwrap());
            assert!(!store.delete_optical_key_file("key-03").await.unwrap());
            let listed = store.optical_key_files().await.unwrap();
            assert_eq!(listed.len(), MAX_OPTICAL_KEY_FILES - 1);
            assert!(listed.iter().all(|kept| kept.id != "key-03"));
            assert!(store.insert_optical_key_file(&file(99)).await.unwrap());

            let plan = SqlRuntime::fetch_optional(
                store.datastore.read_exec(),
                &format!("EXPLAIN QUERY PLAN {LIST}"),
                &[],
            )
            .await
            .unwrap()
            .unwrap()
            .text("detail")
            .unwrap();
            assert!(plan.contains("idx_optical_key_files_created"), "{plan}");
        })
        .await
        .expect("bounded optical key file fixture");
    }
}
