use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use scryer_application::weaver_link::{
    Secret, WeaverLink, WeaverLinkRepository, WeaverLinkScope, WeaverLinkState,
};
use scryer_application::{AppError, AppResult};

use crate::config_store::{current_encryption_key, decrypt_value, maybe_encrypt_value};
use crate::encryption::EncryptionKey;
use crate::queries::sql_runtime::{SqlArg, SqlRow, SqlRuntime, StoreDatastore};

/// The OAuth links of Weaver download clients. The refresh token is sealed
/// with the same key and functions as the client's own configuration.
#[derive(Clone)]
pub struct WeaverLinkStore {
    datastore: StoreDatastore,
    encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
}

impl WeaverLinkStore {
    pub fn new(
        datastore: StoreDatastore,
        encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
    ) -> Self {
        Self {
            datastore,
            encryption_key,
        }
    }

    fn sealed(&self, refresh_token: &Secret) -> AppResult<SqlArg> {
        let key = current_encryption_key(&self.encryption_key)?;
        Ok(SqlArg::Text(maybe_encrypt_value(
            key.as_ref(),
            refresh_token.expose(),
        )?))
    }

    fn row_to_link(&self, row: &SqlRow) -> AppResult<WeaverLink> {
        let key = current_encryption_key(&self.encryption_key)?;
        let scope = row.text("scope")?;
        let state = row.text("state")?;
        Ok(WeaverLink {
            download_client_id: row.text("download_client_id")?,
            issuer: row.text("issuer")?,
            oauth_client_id: row.text("oauth_client_id")?,
            scope: WeaverLinkScope::from_name(&scope).ok_or_else(|| {
                AppError::Repository(format!("a Weaver link has the unknown scope '{scope}'"))
            })?,
            // A sealed token without its key is an error here: sent as it
            // is, Weaver would refuse it and the link would read as ended.
            refresh_token: Secret::new(decrypt_value(
                key.as_ref(),
                row.text("refresh_token")?,
                "Weaver link refresh token",
                true,
            )?),
            linked_at: row.timestamp("linked_at")?,
            state: WeaverLinkState::from_name(&state).ok_or_else(|| {
                AppError::Repository(format!("a Weaver link has the unknown state '{state}'"))
            })?,
        })
    }
}

#[async_trait]
impl WeaverLinkRepository for WeaverLinkStore {
    async fn get(&self, download_client_id: &str) -> AppResult<Option<WeaverLink>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT download_client_id, issuer, oauth_client_id, scope, refresh_token,
                    state, linked_at
             FROM weaver_links WHERE download_client_id = {}",
            &[SqlArg::Text(download_client_id.to_string())],
        )
        .await?
        .map(|row| self.row_to_link(&row))
        .transpose()
    }

    async fn save(&self, link: &WeaverLink) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "save_weaver_link",
            "INSERT INTO weaver_links (
                 download_client_id, issuer, oauth_client_id, scope, refresh_token,
                 state, linked_at
             ) VALUES ({}, {}, {}, {}, {}, {}, {})
             ON CONFLICT (download_client_id) DO UPDATE SET
                 issuer = excluded.issuer,
                 oauth_client_id = excluded.oauth_client_id,
                 scope = excluded.scope,
                 refresh_token = excluded.refresh_token,
                 state = excluded.state,
                 linked_at = excluded.linked_at",
            vec![
                SqlArg::Text(link.download_client_id.clone()),
                SqlArg::Text(link.issuer.clone()),
                SqlArg::Text(link.oauth_client_id.clone()),
                SqlArg::Text(link.scope.as_str().to_string()),
                self.sealed(&link.refresh_token)?,
                SqlArg::Text(link.state.as_str().to_string()),
                SqlArg::Timestamp(link.linked_at),
            ],
        )
        .await?;
        Ok(())
    }

    async fn rotate(
        &self,
        download_client_id: &str,
        oauth_client_id: &str,
        refresh_token: &Secret,
    ) -> AppResult<bool> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "rotate_weaver_link",
            "UPDATE weaver_links SET refresh_token = {}
             WHERE download_client_id = {} AND oauth_client_id = {}",
            vec![
                self.sealed(refresh_token)?,
                SqlArg::Text(download_client_id.to_string()),
                SqlArg::Text(oauth_client_id.to_string()),
            ],
        )
        .await?;
        Ok(rows > 0)
    }

    async fn set_state(
        &self,
        download_client_id: &str,
        oauth_client_id: &str,
        state: WeaverLinkState,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "set_weaver_link_state",
            "UPDATE weaver_links SET state = {}
             WHERE download_client_id = {} AND oauth_client_id = {}",
            vec![
                SqlArg::Text(state.as_str().to_string()),
                SqlArg::Text(download_client_id.to_string()),
                SqlArg::Text(oauth_client_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn delete(&self, download_client_id: &str) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "delete_weaver_link",
            "DELETE FROM weaver_links WHERE download_client_id = {}",
            vec![SqlArg::Text(download_client_id.to_string())],
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use scryer_application::weaver_link::WeaverLinkBreak;
    use sqlx::Row;
    use sqlx::sqlite::SqlitePoolOptions;

    use super::*;

    async fn store(key: Option<EncryptionKey>) -> (WeaverLinkStore, sqlx::SqlitePool) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("CREATE TABLE download_clients (id TEXT PRIMARY KEY)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::raw_sql(include_str!(
            "../../../scryer/src/db/migrations/0448_weaver_links.sql"
        ))
        .execute(&pool)
        .await
        .expect("the migration should apply");
        sqlx::query("INSERT INTO download_clients (id) VALUES ('w')")
            .execute(&pool)
            .await
            .unwrap();
        let datastore = StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(())));
        (
            WeaverLinkStore::new(datastore, Arc::new(RwLock::new(key))),
            pool,
        )
    }

    fn link() -> WeaverLink {
        WeaverLink {
            download_client_id: "w".into(),
            issuer: "http://weaver:9090".into(),
            oauth_client_id: "app".into(),
            scope: WeaverLinkScope::Control,
            refresh_token: Secret::new("first"),
            linked_at: Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap(),
            state: WeaverLinkState::Linked,
        }
    }

    async fn stored_token(pool: &sqlx::SqlitePool) -> String {
        sqlx::query("SELECT refresh_token FROM weaver_links")
            .fetch_one(pool)
            .await
            .unwrap()
            .get(0)
    }

    #[tokio::test]
    async fn a_link_is_kept_rotated_marked_and_deleted() {
        let (store, _) = store(None).await;
        assert!(store.get("w").await.unwrap().is_none());
        store.save(&link()).await.unwrap();

        assert!(
            !store
                .rotate("w", "another app", &Secret::new("no"))
                .await
                .unwrap()
        );
        assert!(
            store
                .rotate("w", "app", &Secret::new("second"))
                .await
                .unwrap()
        );
        for state in WeaverLinkState::ALL {
            store.set_state("w", "app", state).await.unwrap();
            assert_eq!(store.get("w").await.unwrap().unwrap().state, state);
        }
        let kept = store.get("w").await.unwrap().unwrap();
        assert_eq!(kept.refresh_token.expose(), "second");
        assert_eq!(kept.scope, WeaverLinkScope::Control);
        assert_eq!(kept.linked_at, link().linked_at);

        // Connecting again replaces the row and its state.
        store
            .set_state("w", "app", WeaverLinkState::Broken(WeaverLinkBreak::Ended))
            .await
            .unwrap();
        store
            .save(&WeaverLink {
                oauth_client_id: "again".into(),
                ..link()
            })
            .await
            .unwrap();
        let kept = store.get("w").await.unwrap().unwrap();
        assert_eq!(kept.oauth_client_id, "again");
        assert_eq!(kept.state, WeaverLinkState::Linked);

        store.delete("w").await.unwrap();
        assert!(store.get("w").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn the_refresh_token_is_sealed_and_needs_the_key_again() {
        let (store, pool) = store(Some(EncryptionKey::generate())).await;
        store.save(&link()).await.unwrap();
        assert!(!stored_token(&pool).await.contains("first"));
        store
            .rotate("w", "app", &Secret::new("second"))
            .await
            .unwrap();
        assert!(!stored_token(&pool).await.contains("second"));
        let kept = store.get("w").await.unwrap().unwrap();
        assert_eq!(kept.refresh_token.expose(), "second");

        *store.encryption_key.write().unwrap() = None;
        assert!(store.get("w").await.is_err());
    }

    #[tokio::test]
    async fn deleting_the_download_client_deletes_its_link() {
        let (store, pool) = store(None).await;
        store.save(&link()).await.unwrap();
        sqlx::query("DELETE FROM download_clients")
            .execute(&pool)
            .await
            .unwrap();
        assert!(store.get("w").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn an_unknown_scope_or_state_is_an_error() {
        for column in ["scope", "state"] {
            let (store, pool) = store(None).await;
            store.save(&link()).await.unwrap();
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "UPDATE weaver_links SET {column} = 'newer'"
            )))
            .execute(&pool)
            .await
            .unwrap();
            assert!(store.get("w").await.is_err(), "{column}");
        }
    }
}
