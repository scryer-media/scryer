use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use scryer_application::{AppError, AppResult, MediaServerConnectionRepository};
use scryer_domain::{
    AppPermissionMask, LibraryPermissionMask, MediaServerConnection,
    MediaServerDefaultLibraryGrant, MediaServerPathMapping, MediaServerPlaybackEntityKind,
    MediaServerPlaybackItem, MediaServerProvider,
};

use crate::config_store::{current_encryption_key, decrypt_value, maybe_encrypt_value};
use crate::encryption::EncryptionKey;
use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

const CONNECTION_COLUMNS: &str =
    "id, provider, display_name, base_url, external_url, enabled, login_enabled,
    linking_enabled, auto_add_enabled, default_app_permissions, created_at, updated_at";

#[derive(Clone)]
pub struct MediaServerConnectionStore {
    datastore: StoreDatastore,
    encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
}

impl MediaServerConnectionStore {
    pub fn new(
        datastore: StoreDatastore,
        encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
    ) -> Self {
        Self {
            datastore,
            encryption_key,
        }
    }

    fn encryption_key(&self) -> AppResult<Option<EncryptionKey>> {
        current_encryption_key(&self.encryption_key)
    }

    /// One entity's mappings, ordered by connection: the oracle the batched
    /// read is checked against.
    #[cfg(test)]
    async fn list_playback_items_for_entity(
        &self,
        entity_kind: MediaServerPlaybackEntityKind,
        entity_id: &str,
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT connection_id, entity_kind, entity_id, provider_item_id, last_seen_at
               FROM media_server_playback_items
              WHERE entity_kind = {}
                AND entity_id = {}
              ORDER BY connection_id",
            &[
                SqlArg::Text(entity_kind.as_str().to_string()),
                SqlArg::Text(entity_id.to_string()),
            ],
        )
        .await?;
        rows.iter().map(row_to_playback_item).collect()
    }

    /// Mappings for `(kind, id)` pairs, on one connection when
    /// `connection_id` is given, ordered by kind, id and connection.
    async fn playback_items_for_entities(
        &self,
        connection_id: Option<&str>,
        entities: &[(MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        if entities.is_empty() {
            return Ok(Vec::new());
        }
        // One `entity_id IN (...)` list per kind, kinds in byte order.
        let mut ids_by_kind: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
        for (entity_kind, entity_id) in entities {
            ids_by_kind
                .entry(entity_kind.as_str())
                .or_default()
                .push(entity_id.clone());
        }
        let exec = self.datastore.read_exec();
        let connection_binds = usize::from(connection_id.is_some());
        let limit = max_binds(&exec);
        let connection_arg = connection_id.map(|id| SqlArg::Text(id.to_string()));

        // Everything fits: one statement, ordered by the database.
        if entities.len() + ids_by_kind.len() + connection_binds <= limit {
            let mut predicates = Vec::with_capacity(ids_by_kind.len());
            let mut args = Vec::with_capacity(entities.len() + ids_by_kind.len() + 1);
            args.extend(connection_arg.clone());
            for (entity_kind, ids) in &ids_by_kind {
                predicates.push(playback_kind_predicate(ids.len()));
                args.push(SqlArg::Text((*entity_kind).to_string()));
                args.extend(ids.iter().cloned().map(SqlArg::Text));
            }
            let sql = playback_items_sql(connection_id.is_some(), &predicates.join(" OR "));
            let rows = SqlRuntime::fetch_all(exec, &sql, &args).await?;
            return rows.iter().map(row_to_playback_item).collect();
        }

        // Past the bind limit each kind's ids are distinct, in byte order and
        // split into consecutive chunks, so reading the kinds in order and each
        // kind's chunks in order keeps `entity_kind, entity_id, connection_id`
        // across the whole result.
        let mut items = Vec::new();
        for (entity_kind, ids) in &ids_by_kind {
            let (ids, per_statement) = id_list_statements(
                ids,
                1,
                1 + connection_binds,
                limit,
                PLAYBACK_ENTITY_ID_CHUNK,
            );
            for chunk in ids.chunks(per_statement) {
                let sql = playback_items_sql(
                    connection_id.is_some(),
                    &playback_kind_predicate(chunk.len()),
                );
                let mut args = Vec::with_capacity(chunk.len() + 2);
                args.extend(connection_arg.clone());
                args.push(SqlArg::Text((*entity_kind).to_string()));
                args.extend(chunk.iter().cloned().map(SqlArg::Text));
                let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
                for row in &rows {
                    items.push(row_to_playback_item(row)?);
                }
            }
        }
        Ok(items)
    }
}

#[async_trait]
impl MediaServerConnectionRepository for MediaServerConnectionStore {
    async fn list(
        &self,
        provider: Option<MediaServerProvider>,
    ) -> AppResult<Vec<MediaServerConnection>> {
        let encryption_key = self.encryption_key()?;
        let (sql, args) = match provider {
            Some(provider) => (
                format!(
                    "SELECT {CONNECTION_COLUMNS} FROM media_server_connections WHERE provider = {{}} ORDER BY display_name"
                ),
                vec![SqlArg::Text(provider.as_str().to_string())],
            ),
            None => (
                format!(
                    "SELECT {CONNECTION_COLUMNS} FROM media_server_connections ORDER BY provider, display_name"
                ),
                Vec::new(),
            ),
        };
        fetch_connections(&self.datastore, &sql, &args, encryption_key.as_ref()).await
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<MediaServerConnection>> {
        let encryption_key = self.encryption_key()?;
        fetch_optional_connection(
            &self.datastore,
            &format!("SELECT {CONNECTION_COLUMNS} FROM media_server_connections WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
            encryption_key.as_ref(),
        )
        .await
    }

    async fn create(&self, connection: MediaServerConnection) -> AppResult<MediaServerConnection> {
        let encryption_key = self.encryption_key()?;
        let insert_args = connection_insert_args(&connection);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_media_server_connection",
            move |tx| {
                let connection = connection.clone();
                let insert_args = insert_args.clone();
                let encryption_key = encryption_key.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO media_server_connections (
                             id, provider, display_name, base_url, external_url, enabled, login_enabled,
                             linking_enabled, auto_add_enabled, default_app_permissions,
                             created_at, updated_at
                         ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
                        &insert_args,
                    )
                    .await?;
                    replace_connection_details(tx, &connection, encryption_key.as_ref()).await?;
                    Ok(connection)
                })
            },
        )
        .await
    }

    async fn update(&self, connection: MediaServerConnection) -> AppResult<MediaServerConnection> {
        let encryption_key = self.encryption_key()?;
        let args = vec![
            SqlArg::Text(connection.provider.as_str().to_string()),
            SqlArg::Text(connection.display_name.clone()),
            SqlArg::Text(connection.base_url.clone()),
            SqlArg::OptText(connection.external_url.clone()),
            SqlArg::Bool(connection.enabled),
            SqlArg::Bool(connection.login_enabled),
            SqlArg::Bool(connection.linking_enabled),
            SqlArg::Bool(connection.auto_add_enabled),
            SqlArg::I64(connection.default_app_permissions.bits() as i64),
            SqlArg::Timestamp(connection.updated_at),
            SqlArg::Text(connection.id.clone()),
        ];
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_media_server_connection",
            move |tx| {
                let connection = connection.clone();
                let args = args.clone();
                let encryption_key = encryption_key.clone();
                Box::pin(async move {
                    let rows = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE media_server_connections
                            SET provider = {},
                                display_name = {},
                                base_url = {},
                                external_url = {},
                                enabled = {},
                                login_enabled = {},
                                linking_enabled = {},
                                auto_add_enabled = {},
                                default_app_permissions = {},
                                updated_at = {}
                          WHERE id = {}",
                        &args,
                    )
                    .await?;
                    if rows == 0 {
                        return Err(AppError::not_found_reason(
                            crate::error_reasons::MEDIA_SERVER_CONNECTION_NOT_FOUND,
                            format!("media server connection {}", connection.id),
                        ));
                    }
                    replace_connection_details(tx, &connection, encryption_key.as_ref()).await?;
                    Ok(connection)
                })
            },
        )
        .await
    }

    async fn list_playback_items_for_entities(
        &self,
        entities: &[(MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        self.playback_items_for_entities(None, entities).await
    }

    async fn list_playback_items_for_entities_on_connection(
        &self,
        connection_id: Option<&str>,
        entities: &[(MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        self.playback_items_for_entities(connection_id, entities)
            .await
    }

    async fn list_playback_items_for_provider_items(
        &self,
        provider_items: &[(String, String)],
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        // One `provider_item_id IN (...)` list per connection, each served by
        // `idx_media_server_playback_items_provider_item`, chunked so a caller
        // can never pass the bind limit.
        let mut ids_by_connection: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (connection_id, provider_item_id) in provider_items {
            ids_by_connection
                .entry(connection_id.as_str())
                .or_default()
                .push(provider_item_id.clone());
        }
        let mut items = Vec::new();
        for (connection_id, mut ids) in ids_by_connection {
            ids.sort();
            ids.dedup();
            for chunk in ids.chunks(PLAYBACK_ENTITY_ID_CHUNK) {
                let sql = playback_items_sql(
                    false,
                    &format!(
                        "connection_id = {{}} AND provider_item_id IN ({})",
                        vec!["{}"; chunk.len()].join(", ")
                    ),
                );
                let mut args = Vec::with_capacity(chunk.len() + 1);
                args.push(SqlArg::Text(connection_id.to_string()));
                args.extend(chunk.iter().cloned().map(SqlArg::Text));
                let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
                for row in &rows {
                    items.push(row_to_playback_item(row)?);
                }
            }
        }
        Ok(items)
    }

    async fn upsert_playback_items_for_connection(
        &self,
        connection_id: &str,
        items: Vec<MediaServerPlaybackItem>,
    ) -> AppResult<()> {
        validate_playback_item_connection_ids(connection_id, &items)?;
        let connection_id = connection_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "upsert_media_server_playback_items",
            move |tx| {
                let connection_id = connection_id.clone();
                let items = items.clone();
                Box::pin(async move {
                    for item in items {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "INSERT INTO media_server_playback_items (
                                connection_id, entity_kind, entity_id, provider_item_id, last_seen_at
                             ) VALUES ({}, {}, {}, {}, {})
                             ON CONFLICT (connection_id, entity_kind, entity_id) DO UPDATE SET
                                provider_item_id = excluded.provider_item_id,
                                last_seen_at = excluded.last_seen_at",
                            &[
                                SqlArg::Text(connection_id.clone()),
                                SqlArg::Text(item.entity_kind.as_str().to_string()),
                                SqlArg::Text(item.entity_id),
                                SqlArg::Text(item.provider_item_id),
                                SqlArg::Timestamp(item.last_seen_at),
                            ],
                        )
                        .await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn replace_playback_items_for_connection(
        &self,
        connection_id: &str,
        items: Vec<MediaServerPlaybackItem>,
    ) -> AppResult<()> {
        validate_playback_item_connection_ids(connection_id, &items)?;
        validate_playback_items_distinct(&items)?;
        // A rescan that maps what is stored writes nothing and opens no write
        // transaction. Otherwise the difference is read again under the
        // writer, so rows another writer stored meanwhile are judged too.
        let stored = stored_playback_rows(self.datastore.read_exec(), connection_id).await?;
        if PlaybackRowsDiff::between(&stored, &items).is_empty() {
            return Ok(());
        }
        let connection_id = connection_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_media_server_playback_items",
            move |tx| {
                let connection_id = connection_id.clone();
                let items = items.clone();
                Box::pin(async move {
                    let stored = stored_playback_rows(SqlExec::Tx(tx), &connection_id).await?;
                    let diff = PlaybackRowsDiff::between(&stored, &items);
                    delete_playback_rows(tx, &connection_id, &diff.gone).await?;
                    upsert_playback_rows(tx, &connection_id, &diff.upserts).await
                })
            },
        )
        .await
    }

    async fn compare_and_set_emby_base_url(
        &self,
        connection_id: &str,
        expected_base_url: &str,
        expected_server_id: &str,
        new_base_url: &str,
    ) -> AppResult<bool> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "compare_and_set_emby_base_url",
            "UPDATE media_server_connections
                SET base_url = {}, updated_at = {}
              WHERE id = {}
                AND provider = 'emby'
                AND base_url = {}
                AND EXISTS (
                    SELECT 1
                      FROM emby_media_server_details
                     WHERE connection_id = media_server_connections.id
                       AND server_id = {}
                )",
            vec![
                SqlArg::Text(new_base_url.to_string()),
                SqlArg::Timestamp(chrono::Utc::now()),
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Text(expected_base_url.to_string()),
                SqlArg::Text(expected_server_id.to_string()),
            ],
        )
        .await?;
        Ok(rows == 1)
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_media_server_connection",
            move |tx| {
                let id = id.clone();
                Box::pin(async move {
                    let rows = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM media_server_connections WHERE id = {}",
                        &[SqlArg::Text(id.clone())],
                    )
                    .await?;
                    if rows == 0 {
                        return Err(AppError::not_found_reason(
                            crate::error_reasons::MEDIA_SERVER_CONNECTION_NOT_FOUND,
                            format!("media server connection {id}"),
                        ));
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn has_external_accounts(&self, id: &str) -> AppResult<bool> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id FROM user_external_accounts WHERE connection_id = {} LIMIT 1",
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        Ok(row.is_some())
    }

    async fn has_notification_channels(&self, id: &str) -> AppResult<bool> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id FROM notification_channels WHERE media_server_connection_id = {}
             UNION ALL
             SELECT id FROM notification_subscriptions
              WHERE target_kind = 'media_server_connection'
                AND target_id = {}
             LIMIT 1",
            &[SqlArg::Text(id.to_string()), SqlArg::Text(id.to_string())],
        )
        .await?;
        Ok(row.is_some())
    }
}

fn connection_insert_args(connection: &MediaServerConnection) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(connection.id.clone()),
        SqlArg::Text(connection.provider.as_str().to_string()),
        SqlArg::Text(connection.display_name.clone()),
        SqlArg::Text(connection.base_url.clone()),
        SqlArg::OptText(connection.external_url.clone()),
        SqlArg::Bool(connection.enabled),
        SqlArg::Bool(connection.login_enabled),
        SqlArg::Bool(connection.linking_enabled),
        SqlArg::Bool(connection.auto_add_enabled),
        SqlArg::I64(connection.default_app_permissions.bits() as i64),
        SqlArg::Timestamp(connection.created_at),
        SqlArg::Timestamp(connection.updated_at),
    ]
}

async fn replace_connection_details(
    tx: &mut crate::queries::sql_runtime::SqlTx<'_>,
    connection: &MediaServerConnection,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<()> {
    for table in [
        "jellyfin_media_server_details",
        "plex_media_server_details",
        "emby_media_server_details",
        "media_server_path_mappings",
        "media_server_default_library_grants",
    ] {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!("DELETE FROM {table} WHERE connection_id = {{}}"),
            &[SqlArg::Text(connection.id.clone())],
        )
        .await?;
    }

    match connection.provider {
        MediaServerProvider::Jellyfin => {
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                "INSERT INTO jellyfin_media_server_details (
                     connection_id, api_key, silo_api_url, silo_server_id, created_at, updated_at
                 ) VALUES ({}, {}, {}, {}, {}, {})",
                &[
                    SqlArg::Text(connection.id.clone()),
                    encrypted_api_key_arg(encryption_key, connection.api_key.as_ref())?,
                    SqlArg::OptText(connection.silo_api_url.clone()),
                    SqlArg::OptText(connection.silo_server_id.clone()),
                    SqlArg::Timestamp(connection.created_at),
                    SqlArg::Timestamp(connection.updated_at),
                ],
            )
            .await?;
        }
        MediaServerProvider::Plex => {
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                "INSERT INTO plex_media_server_details (connection_id, machine_id, api_key, created_at, updated_at)
                 VALUES ({}, {}, {}, {}, {})",
                &[
                    SqlArg::Text(connection.id.clone()),
                    SqlArg::OptText(connection.machine_id.clone()),
                    encrypted_api_key_arg(encryption_key, connection.api_key.as_ref())?,
                    SqlArg::Timestamp(connection.created_at),
                    SqlArg::Timestamp(connection.updated_at),
                ],
            )
            .await?;
        }
        MediaServerProvider::Emby => {
            SqlRuntime::execute(
                SqlExec::Tx(tx),
                "INSERT INTO emby_media_server_details (
                     connection_id, api_key, server_id, connect_enabled, created_at, updated_at
                 ) VALUES ({}, {}, {}, {}, {}, {})",
                &[
                    SqlArg::Text(connection.id.clone()),
                    encrypted_api_key_arg(encryption_key, connection.api_key.as_ref())?,
                    SqlArg::OptText(connection.emby_server_id.clone()),
                    SqlArg::Bool(connection.emby_connect_enabled),
                    SqlArg::Timestamp(connection.created_at),
                    SqlArg::Timestamp(connection.updated_at),
                ],
            )
            .await?;
        }
    }

    for mapping in &connection.path_mappings {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO media_server_path_mappings (
                 id, connection_id, source_path, destination_path, sort_order
             ) VALUES ({}, {}, {}, {}, {})",
            &[
                SqlArg::Text(scryer_domain::Id::new().0),
                SqlArg::Text(connection.id.clone()),
                SqlArg::Text(mapping.source_path.clone()),
                SqlArg::Text(mapping.destination_path.clone()),
                SqlArg::I64(mapping.sort_order),
            ],
        )
        .await?;
    }

    for grant in &connection.default_library_grants {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO media_server_default_library_grants (
                 connection_id, library_id, permissions
             ) VALUES ({}, {}, {})",
            &[
                SqlArg::Text(connection.id.clone()),
                SqlArg::Text(grant.library_id.clone()),
                SqlArg::I64(grant.permissions.bits() as i64),
            ],
        )
        .await?;
    }

    Ok(())
}

fn encrypted_api_key_arg(
    encryption_key: Option<&EncryptionKey>,
    api_key: Option<&String>,
) -> AppResult<SqlArg> {
    let value = api_key
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(|value| maybe_encrypt_value(encryption_key, value))
        .transpose()?;
    Ok(SqlArg::OptText(value))
}

fn validate_playback_item_connection_ids(
    connection_id: &str,
    items: &[MediaServerPlaybackItem],
) -> AppResult<()> {
    if items.iter().any(|item| item.connection_id != connection_id) {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_PLAYBACK_CONNECTION_MISMATCH,
            "playback mapping connection ID does not match persistence target",
        ));
    }
    Ok(())
}

/// A replacement names each entity once, as the primary key holds it.
fn validate_playback_items_distinct(items: &[MediaServerPlaybackItem]) -> AppResult<()> {
    let mut seen = HashSet::with_capacity(items.len());
    for item in items {
        if !seen.insert((item.entity_kind.as_str(), item.entity_id.as_str())) {
            return Err(AppError::Repository(format!(
                "playback mapping names {} {} twice",
                item.entity_kind.as_str(),
                item.entity_id
            )));
        }
    }
    Ok(())
}

/// A connection's stored mapping as `(kind, entity id) -> provider item id`:
/// only the columns a replacement compares, read through the primary key.
async fn stored_playback_rows(
    exec: SqlExec<'_, '_>,
    connection_id: &str,
) -> AppResult<HashMap<(String, String), String>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT entity_kind, entity_id, provider_item_id
           FROM media_server_playback_items
          WHERE connection_id = {}",
        &[SqlArg::Text(connection_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok((
                (row.text("entity_kind")?, row.text("entity_id")?),
                row.text("provider_item_id")?,
            ))
        })
        .collect()
}

/// What turns a stored mapping into a wanted one: the rows to remove and the
/// rows that are new or name another provider item. A row that is unchanged
/// is in neither and keeps its stored `last_seen_at`.
struct PlaybackRowsDiff<'a> {
    /// `(kind, entity id)` of stored rows the wanted mapping lacks, in byte
    /// order.
    gone: Vec<(&'a str, &'a str)>,
    upserts: Vec<&'a MediaServerPlaybackItem>,
}

impl<'a> PlaybackRowsDiff<'a> {
    fn between(
        stored: &'a HashMap<(String, String), String>,
        wanted: &'a [MediaServerPlaybackItem],
    ) -> Self {
        let mut wanted_keys = HashSet::with_capacity(wanted.len());
        let mut upserts = Vec::new();
        for item in wanted {
            let key = (
                item.entity_kind.as_str().to_string(),
                item.entity_id.clone(),
            );
            if stored.get(&key) != Some(&item.provider_item_id) {
                upserts.push(item);
            }
            wanted_keys.insert(key);
        }
        let mut gone = stored
            .keys()
            .filter(|key| !wanted_keys.contains(*key))
            .map(|(kind, id)| (kind.as_str(), id.as_str()))
            .collect::<Vec<_>>();
        gone.sort_unstable();
        Self { gone, upserts }
    }

    fn is_empty(&self) -> bool {
        self.gone.is_empty() && self.upserts.is_empty()
    }
}

/// Removes `gone` rows of one connection: one `entity_id IN (...)` list per
/// kind, split to stay under the bind limit.
async fn delete_playback_rows(
    tx: &mut crate::queries::sql_runtime::SqlTx<'_>,
    connection_id: &str,
    gone: &[(&str, &str)],
) -> AppResult<()> {
    let mut ids_by_kind: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (kind, id) in gone {
        ids_by_kind.entry(kind).or_default().push((*id).to_string());
    }
    let limit = max_binds(&SqlExec::Tx(tx));
    for (kind, ids) in ids_by_kind {
        let (ids, per_statement) = id_list_statements(&ids, 1, 2, limit, PLAYBACK_ENTITY_ID_CHUNK);
        for chunk in ids.chunks(per_statement) {
            let sql = format!(
                "DELETE FROM media_server_playback_items
                  WHERE connection_id = {{}} AND entity_kind = {{}} AND entity_id IN ({})",
                vec!["{}"; chunk.len()].join(", ")
            );
            let mut args = Vec::with_capacity(chunk.len() + 2);
            args.push(SqlArg::Text(connection_id.to_string()));
            args.push(SqlArg::Text(kind.to_string()));
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
        }
    }
    Ok(())
}

/// Binds per upserted row, and rows per statement once the bind limit allows.
const PLAYBACK_ROW_BINDS: usize = 5;
const PLAYBACK_UPSERT_ROWS: usize = 180;

/// Writes `items` of one connection as multi-row upserts, each statement
/// under the bind limit.
async fn upsert_playback_rows(
    tx: &mut crate::queries::sql_runtime::SqlTx<'_>,
    connection_id: &str,
    items: &[&MediaServerPlaybackItem],
) -> AppResult<()> {
    let per_statement =
        (max_binds(&SqlExec::Tx(tx)) / PLAYBACK_ROW_BINDS).clamp(1, PLAYBACK_UPSERT_ROWS);
    for chunk in items.chunks(per_statement) {
        let sql = format!(
            "INSERT INTO media_server_playback_items (
                connection_id, entity_kind, entity_id, provider_item_id, last_seen_at
             ) VALUES {}
             ON CONFLICT (connection_id, entity_kind, entity_id) DO UPDATE SET
                provider_item_id = excluded.provider_item_id,
                last_seen_at = excluded.last_seen_at",
            vec!["({}, {}, {}, {}, {})"; chunk.len()].join(", ")
        );
        let mut args = Vec::with_capacity(chunk.len() * PLAYBACK_ROW_BINDS);
        for item in chunk {
            args.push(SqlArg::Text(connection_id.to_string()));
            args.push(SqlArg::Text(item.entity_kind.as_str().to_string()));
            args.push(SqlArg::Text(item.entity_id.clone()));
            args.push(SqlArg::Text(item.provider_item_id.clone()));
            args.push(SqlArg::Timestamp(item.last_seen_at));
        }
        SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
    }
    Ok(())
}

/// Entity ids bound into one statement once a list is split past the bind limit.
const PLAYBACK_ENTITY_ID_CHUNK: usize = 900;

/// `entity_kind = {} AND entity_id IN (...)` for `ids` entity ids of one kind,
/// served by `idx_media_server_playback_items_entity`.
fn playback_kind_predicate(ids: usize) -> String {
    format!(
        "(entity_kind = {{}} AND entity_id IN ({}))",
        vec!["{}"; ids].join(", ")
    )
}

/// The mapping rows matching `predicate`, narrowed to one connection when
/// `on_connection` is set (its bind comes first).
fn playback_items_sql(on_connection: bool, predicate: &str) -> String {
    let connection = if on_connection {
        "connection_id = {} AND "
    } else {
        ""
    };
    format!(
        "SELECT connection_id, entity_kind, entity_id, provider_item_id, last_seen_at
           FROM media_server_playback_items
          WHERE {connection}({predicate})
          ORDER BY entity_kind, entity_id, connection_id"
    )
}

fn row_to_playback_item(row: &SqlRow) -> AppResult<MediaServerPlaybackItem> {
    let entity_kind = row.text("entity_kind")?;
    let entity_kind = MediaServerPlaybackEntityKind::parse(&entity_kind).ok_or_else(|| {
        AppError::Repository(format!(
            "invalid media server playback entity kind {entity_kind}"
        ))
    })?;
    Ok(MediaServerPlaybackItem {
        connection_id: row.text("connection_id")?,
        entity_kind,
        entity_id: row.text("entity_id")?,
        provider_item_id: row.text("provider_item_id")?,
        last_seen_at: row.timestamp("last_seen_at")?,
    })
}

async fn fetch_connections(
    datastore: &StoreDatastore,
    sql: &str,
    args: &[SqlArg],
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<Vec<MediaServerConnection>> {
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), sql, args).await?;
    let mut connections = Vec::with_capacity(rows.len());
    for row in rows {
        connections.push(row_to_connection(datastore, &row, encryption_key).await?);
    }
    Ok(connections)
}

async fn fetch_optional_connection(
    datastore: &StoreDatastore,
    sql: &str,
    args: &[SqlArg],
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<Option<MediaServerConnection>> {
    match SqlRuntime::fetch_optional(datastore.read_exec(), sql, args).await? {
        Some(row) => row_to_connection(datastore, &row, encryption_key)
            .await
            .map(Some),
        None => Ok(None),
    }
}

async fn row_to_connection(
    datastore: &StoreDatastore,
    row: &SqlRow,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<MediaServerConnection> {
    let id = row.text("id")?;
    let provider = MediaServerProvider::parse(&row.text("provider")?)
        .ok_or_else(|| AppError::Repository("invalid media server provider".into()))?;
    let mut connection = MediaServerConnection {
        id: id.clone(),
        provider: provider.clone(),
        display_name: row.text("display_name")?,
        base_url: row.text("base_url")?,
        external_url: row.opt_text("external_url")?,
        enabled: row.bool("enabled")?,
        login_enabled: row.bool("login_enabled")?,
        linking_enabled: row.bool("linking_enabled")?,
        auto_add_enabled: row.bool("auto_add_enabled")?,
        default_app_permissions: AppPermissionMask::from_bits_retain(
            row.i64("default_app_permissions")? as u64,
        ),
        default_library_grants: Vec::new(),
        machine_id: None,
        api_key: None,
        emby_server_id: None,
        emby_connect_enabled: false,
        silo_api_url: None,
        silo_server_id: None,
        path_mappings: Vec::new(),
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    };

    match provider {
        MediaServerProvider::Jellyfin => {
            let (api_key, silo_api_url, silo_server_id) =
                load_jellyfin_details(datastore, &id, encryption_key).await?;
            connection.api_key = api_key;
            connection.silo_api_url = silo_api_url;
            connection.silo_server_id = silo_server_id;
        }
        MediaServerProvider::Plex => {
            connection.machine_id = load_plex_machine_id(datastore, &id).await?;
            connection.api_key =
                load_api_key(datastore, "plex_media_server_details", &id, encryption_key).await?;
        }
        MediaServerProvider::Emby => {
            connection.api_key =
                load_api_key(datastore, "emby_media_server_details", &id, encryption_key).await?;
            let (server_id, connect_enabled) = load_emby_details(datastore, &id).await?;
            connection.emby_server_id = server_id;
            connection.emby_connect_enabled = connect_enabled;
        }
    }
    connection.path_mappings = load_path_mappings(datastore, &id).await?;
    connection.default_library_grants = load_default_library_grants(datastore, &id).await?;
    Ok(connection)
}

async fn load_api_key(
    datastore: &StoreDatastore,
    table: &str,
    id: &str,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<Option<String>> {
    let row = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        &format!("SELECT api_key FROM {table} WHERE connection_id = {{}}"),
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    row.map(|row| {
        row.opt_text("api_key")?
            .map(|raw| decrypt_value(encryption_key, raw, "media server api_key", false))
            .transpose()
    })
    .transpose()
    .map(Option::flatten)
}

async fn load_emby_details(
    datastore: &StoreDatastore,
    id: &str,
) -> AppResult<(Option<String>, bool)> {
    let row = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT server_id, connect_enabled
           FROM emby_media_server_details
          WHERE connection_id = {}",
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    row.map(|row| Ok((row.opt_text("server_id")?, row.bool("connect_enabled")?)))
        .transpose()
        .map(Option::unwrap_or_default)
}

/// A Jellyfin connection's key and, when its server is Silo, Silo's native
/// address and identity, in one read.
async fn load_jellyfin_details(
    datastore: &StoreDatastore,
    id: &str,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<(Option<String>, Option<String>, Option<String>)> {
    let row = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT api_key, silo_api_url, silo_server_id
           FROM jellyfin_media_server_details
          WHERE connection_id = {}",
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    let Some(row) = row else {
        return Ok((None, None, None));
    };
    let api_key = row
        .opt_text("api_key")?
        .map(|raw| decrypt_value(encryption_key, raw, "media server api_key", false))
        .transpose()?;
    Ok((
        api_key,
        row.opt_text("silo_api_url")?,
        row.opt_text("silo_server_id")?,
    ))
}

async fn load_plex_machine_id(datastore: &StoreDatastore, id: &str) -> AppResult<Option<String>> {
    let row = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT machine_id FROM plex_media_server_details WHERE connection_id = {}",
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    row.map(|row| row.opt_text("machine_id"))
        .transpose()
        .map(Option::flatten)
}

async fn load_path_mappings(
    datastore: &StoreDatastore,
    id: &str,
) -> AppResult<Vec<MediaServerPathMapping>> {
    let rows = SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT source_path, destination_path, sort_order
           FROM media_server_path_mappings
          WHERE connection_id = {}
          ORDER BY sort_order ASC",
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(MediaServerPathMapping {
                source_path: row.text("source_path")?,
                destination_path: row.text("destination_path")?,
                sort_order: row.i64("sort_order")?,
            })
        })
        .collect()
}

async fn load_default_library_grants(
    datastore: &StoreDatastore,
    id: &str,
) -> AppResult<Vec<MediaServerDefaultLibraryGrant>> {
    let rows = SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT library_id, permissions
           FROM media_server_default_library_grants
          WHERE connection_id = {}
          ORDER BY library_id ASC",
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(MediaServerDefaultLibraryGrant {
                library_id: row.text("library_id")?,
                permissions: LibraryPermissionMask::from_bits_retain(
                    row.i64("permissions")? as u64,
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod playback_items_tests;
