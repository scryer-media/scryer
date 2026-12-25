use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use scryer_application::disk::network_shares::{
    NETWORK_SHARE_LIMIT, NetworkShareRecord, NetworkShareRepository,
};
use scryer_application::{AppError, AppResult};

use crate::encryption::EncryptionKey;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};
use scryer_infrastructure_crypto::config::{current_encryption_key, decrypt_value, encrypt_value};

const COLUMNS: &str = "id, host, port, share, username_encrypted, password_encrypted, domain,
    require_encryption, created_at, updated_at";

/// Label the at-rest encryption helpers name a failure with.
const ACCOUNT_LABEL: &str = "network share account";

/// The network shares the operator added. The account name and password are
/// encrypted at rest.
#[derive(Clone)]
pub struct NetworkShareStore {
    datastore: StoreDatastore,
    encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
}

impl NetworkShareStore {
    pub fn new(
        datastore: StoreDatastore,
        encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
    ) -> Self {
        Self {
            datastore,
            encryption_key,
        }
    }

    /// One statement in its own transaction; whether it wrote a row.
    async fn write(&self, label: &'static str, sql: String, args: Vec<SqlArg>) -> AppResult<bool> {
        SqlRuntime::run_in_transaction(&self.datastore, label, move |tx| {
            let sql = sql.clone();
            let args = args.clone();
            Box::pin(
                async move { Ok(SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await? > 0) },
            )
        })
        .await
    }

    fn sealed(&self, value: &str) -> AppResult<String> {
        let key = current_encryption_key(&self.encryption_key)?;
        encrypt_value(key.as_ref(), value, ACCOUNT_LABEL, true)
    }

    fn record(&self, row: &SqlRow) -> AppResult<NetworkShareRecord> {
        let key = current_encryption_key(&self.encryption_key)?;
        let opened = |column: &str| -> AppResult<String> {
            decrypt_value(key.as_ref(), row.text(column)?, ACCOUNT_LABEL, true)
        };
        let port = row.i64("port")?;
        Ok(NetworkShareRecord {
            id: row.text("id")?,
            host: row.text("host")?,
            port: u16::try_from(port)
                .map_err(|_| AppError::Repository(format!("network share port {port}")))?,
            share: row.text("share")?,
            username: opened("username_encrypted")?,
            password: opened("password_encrypted")?,
            domain: row.text("domain")?,
            require_encryption: row.bool("require_encryption")?,
            created_at: row.timestamp("created_at")?,
            updated_at: row.timestamp("updated_at")?,
        })
    }
}

#[async_trait]
impl NetworkShareRepository for NetworkShareStore {
    async fn list(&self) -> AppResult<Vec<NetworkShareRecord>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {COLUMNS} FROM network_shares
                 ORDER BY created_at ASC, id ASC LIMIT {NETWORK_SHARE_LIMIT}"
            ),
            &[],
        )
        .await?
        .iter()
        .map(|row| self.record(row))
        .collect()
    }

    async fn get(&self, id: &str) -> AppResult<Option<NetworkShareRecord>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {COLUMNS} FROM network_shares WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .as_ref()
        .map(|row| self.record(row))
        .transpose()
    }

    async fn create(&self, record: &NetworkShareRecord) -> AppResult<bool> {
        let args = vec![
            SqlArg::Text(record.id.clone()),
            SqlArg::Text(record.host.clone()),
            SqlArg::I64(i64::from(record.port)),
            SqlArg::Text(record.share.clone()),
            SqlArg::Text(self.sealed(&record.username)?),
            SqlArg::Text(self.sealed(&record.password)?),
            SqlArg::Text(record.domain.clone()),
            SqlArg::Bool(record.require_encryption),
            SqlArg::Timestamp(record.created_at),
            SqlArg::Timestamp(record.updated_at),
        ];
        // The server, port and share are the table's natural key: a second
        // row for the same share writes nothing.
        let sql = format!(
            "INSERT INTO network_shares ({COLUMNS})
             VALUES ({{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}})
             ON CONFLICT (host, port, share) DO NOTHING"
        );
        self.write("create_network_share", sql, args).await
    }

    async fn update_account(&self, record: &NetworkShareRecord) -> AppResult<bool> {
        let args = vec![
            SqlArg::Text(self.sealed(&record.username)?),
            SqlArg::Text(self.sealed(&record.password)?),
            SqlArg::Text(record.domain.clone()),
            SqlArg::Bool(record.require_encryption),
            SqlArg::Timestamp(record.updated_at),
            SqlArg::Text(record.id.clone()),
        ];
        let sql = "UPDATE network_shares
             SET username_encrypted = {}, password_encrypted = {}, domain = {},
                 require_encryption = {}, updated_at = {}
             WHERE id = {}";
        self.write("update_network_share", sql.to_string(), args)
            .await
    }

    async fn delete(&self, id: &str) -> AppResult<bool> {
        self.write(
            "delete_network_share",
            "DELETE FROM network_shares WHERE id = {}".to_string(),
            vec![SqlArg::Text(id.to_string())],
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use sqlx::Row;
    use sqlx::sqlite::SqlitePoolOptions;

    use super::*;

    const SCHEMA: &str = include_str!("../../../scryer/src/db/migrations/0447_network_shares.sql");

    async fn store() -> (NetworkShareStore, sqlx::SqlitePool) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        // Comment lines go first: their prose may hold a semicolon.
        let schema = SCHEMA
            .lines()
            .filter(|line| !line.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        for statement in schema.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
                .execute(&pool)
                .await
                .expect("network share schema should apply");
        }
        let datastore = StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(())));
        let key = Arc::new(RwLock::new(Some(EncryptionKey::from_bytes([7; 32]))));
        (NetworkShareStore::new(datastore, key), pool)
    }

    fn share(id: &str, host: &str, name: &str, minute: u32) -> NetworkShareRecord {
        let at = Utc.with_ymd_and_hms(2026, 1, 2, 3, minute, 5).unwrap();
        NetworkShareRecord {
            id: id.to_string(),
            host: host.to_string(),
            port: 445,
            share: name.to_string(),
            username: "synthetic-user".to_string(),
            password: "synthetic-password".to_string(),
            domain: "WORKGROUP".to_string(),
            require_encryption: true,
            created_at: at,
            updated_at: at,
        }
    }

    #[tokio::test]
    async fn a_share_is_kept_once_with_its_account_sealed() {
        let (store, pool) = store().await;
        let first = share("s1", "nas.test", "Media", 1);
        assert!(store.create(&first).await.unwrap());
        // The same server, port and share under another id writes nothing.
        assert!(
            !store
                .create(&share("s2", "nas.test", "Media", 2))
                .await
                .unwrap()
        );
        assert!(
            store
                .create(&share("s3", "nas.test", "Other", 3))
                .await
                .unwrap()
        );

        assert_eq!(store.get("s1").await.unwrap(), Some(first.clone()));
        assert_eq!(store.get("s2").await.unwrap(), None);
        let ids: Vec<String> = store
            .list()
            .await
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(ids, ["s1", "s3"]);

        let row = sqlx::query(
            "SELECT username_encrypted, password_encrypted FROM network_shares WHERE id = 's1'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        for column in ["username_encrypted", "password_encrypted"] {
            let stored: String = row.get(column);
            assert!(crate::encryption::is_encrypted(&stored), "{column}");
            assert!(!stored.contains("synthetic"), "{column}");
        }
    }

    #[tokio::test]
    async fn the_account_changes_and_a_share_is_forgotten() {
        let (store, _pool) = store().await;
        let mut record = share("s1", "nas.test", "Media", 1);
        assert!(!store.update_account(&record).await.unwrap());
        assert!(store.create(&record).await.unwrap());

        record.username = "another-user".to_string();
        record.password = "another-password".to_string();
        record.domain = String::new();
        record.require_encryption = false;
        record.updated_at = Utc.with_ymd_and_hms(2026, 1, 2, 4, 0, 0).unwrap();
        assert!(store.update_account(&record).await.unwrap());
        assert_eq!(store.get("s1").await.unwrap(), Some(record));

        assert!(store.delete("s1").await.unwrap());
        assert!(!store.delete("s1").await.unwrap());
        assert!(store.list().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_share_is_not_written_without_the_instance_key() {
        let (store, _pool) = store().await;
        *store.encryption_key.write().unwrap() = None;
        assert!(
            store
                .create(&share("s1", "nas.test", "Media", 1))
                .await
                .is_err()
        );
    }
}
