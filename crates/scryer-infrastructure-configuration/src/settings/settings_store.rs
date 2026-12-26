use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{AppError, AppResult, SettingsRepository, SystemInfoProvider};
use scryer_domain::Id;
// Setting values are open JSON: each setting key holds its own shape, and the
// settings records the application reads carry `serde_json::Value`.
use serde_json::Value as JsonValue;
use sqlx::{Row, types::Json};

use crate::config_store::current_encryption_key;
use crate::encryption::{EncryptionKey, decrypt_value, encrypt_value, is_encrypted};
use crate::queries::sql_runtime::{
    SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTarget, SqlTx, StoreDatastore, repo_err,
};
use crate::settings::read_cache::{CacheLookup, GenerationCache};
use crate::types::{SettingDefinitionSeed, SettingsValueRecord};

/// Point reads with defaults are keyed per scope id, and some callers pass a
/// title id, so this key space grows with the library. The bound keeps it to
/// a few megabytes; the hot global keys are read back after a reset.
const WITH_DEFAULTS_CACHE_MAX_ENTRIES: usize = 8_192;
/// One entry per `(scope, key_name)`, a space bounded by the definitions.
const EXPLICIT_CACHE_MAX_ENTRIES: usize = 4_096;

/// Identifies the encryption key cached values were decrypted with, without
/// keeping another copy of the key material. `None` when no key is loaded.
type KeyFingerprint = Option<u64>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct WithDefaultsKey {
    scope: String,
    key_name: String,
    scope_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct SettingKey {
    scope: String,
    key_name: String,
}

/// Every explicit value stored for one `(scope, key_name)`, by scope id, in
/// the order the database returned them.
#[derive(Debug, Default)]
struct ExplicitRows {
    unscoped: Vec<String>,
    scoped: HashMap<String, Vec<String>>,
}

impl ExplicitRows {
    fn first_for(&self, scope_id: Option<&str>) -> Option<String> {
        match scope_id {
            None => self.unscoped.first().cloned(),
            Some(scope_id) => self
                .scoped
                .get(scope_id)
                .and_then(|values| values.first().cloned()),
        }
    }
}

/// Reads served from memory until a write through this store invalidates
/// them. See [`crate::settings::read_cache`] for the fill fence.
struct SettingsReadCache {
    /// `get_setting_with_defaults` / `get_setting_json` results, negative
    /// results included.
    with_defaults:
        GenerationCache<WithDefaultsKey, Option<Arc<SettingsValueRecord>>, KeyFingerprint>,
    /// Explicit rows per key, serving both `get_setting_json_explicit` and
    /// `list_setting_json_explicit_for_scope_ids`. Holding the rows that exist
    /// (rather than one entry per requested scope id) keeps per-title lookups
    /// from growing the cache with the library.
    explicit: GenerationCache<SettingKey, Arc<ExplicitRows>, KeyFingerprint>,
}

impl SettingsReadCache {
    fn new() -> Self {
        Self {
            with_defaults: GenerationCache::new(WITH_DEFAULTS_CACHE_MAX_ENTRIES),
            explicit: GenerationCache::new(EXPLICIT_CACHE_MAX_ENTRIES),
        }
    }

    fn invalidate_all(&self) {
        self.with_defaults.invalidate_all();
        self.explicit.invalidate_all();
    }

    fn invalidate_keys(&self, keys: &[SettingKey]) {
        self.with_defaults.invalidate_where(|cached| {
            keys.iter()
                .any(|key| key.scope == cached.scope && key.key_name == cached.key_name)
        });
        self.explicit
            .invalidate_where(|cached| keys.contains(cached));
    }
}

/// Invalidates on drop, so a write invalidates after it settles, and also
/// when its future is dropped mid-flight, where the commit may already have
/// landed.
struct InvalidateOnDrop<'a> {
    cache: &'a SettingsReadCache,
    /// `None` invalidates everything.
    keys: Option<Vec<SettingKey>>,
}

impl<'a> InvalidateOnDrop<'a> {
    fn all(cache: &'a SettingsReadCache) -> Self {
        Self { cache, keys: None }
    }

    fn keys(cache: &'a SettingsReadCache, keys: Vec<SettingKey>) -> Self {
        Self {
            cache,
            keys: Some(keys),
        }
    }
}

impl Drop for InvalidateOnDrop<'_> {
    fn drop(&mut self) {
        match &self.keys {
            None => self.cache.invalidate_all(),
            Some(keys) => self.cache.invalidate_keys(keys),
        }
    }
}

fn setting_key(scope: &str, key_name: &str) -> SettingKey {
    SettingKey {
        scope: scope.trim().to_string(),
        key_name: key_name.trim().to_string(),
    }
}

fn key_fingerprint(key: Option<&EncryptionKey>) -> KeyFingerprint {
    key.map(|key| {
        let mut hasher = DefaultHasher::new();
        key.to_base64().hash(&mut hasher);
        hasher.finish()
    })
}

#[derive(Clone)]
pub struct SettingsStore {
    datastore: StoreDatastore,
    encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
    cache: Arc<SettingsReadCache>,
}

impl SettingsStore {
    pub fn new(
        datastore: StoreDatastore,
        encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
    ) -> Self {
        Self {
            datastore,
            encryption_key,
            cache: Arc::new(SettingsReadCache::new()),
        }
    }

    /// Drop every cached read. Writes through this store invalidate on their
    /// own; this is for code that changes `settings_values` or
    /// `settings_definitions` without going through the store.
    pub fn invalidate_cache(&self) {
        self.cache.invalidate_all();
    }

    fn encryption_key(&self) -> AppResult<Option<EncryptionKey>> {
        current_encryption_key(&self.encryption_key)
    }

    async fn cached_setting_with_defaults(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<Arc<SettingsValueRecord>>> {
        let encryption_key = self.encryption_key()?;
        let key = WithDefaultsKey {
            scope: scope.trim().to_string(),
            key_name: key_name.trim().to_string(),
            scope_id: normalize_scope_id(scope_id),
        };
        if key.scope.is_empty() || key.key_name.is_empty() {
            // The read reports the validation error.
            return get_setting_with_defaults_exec(
                self.datastore.read_exec(),
                &key.scope,
                &key.key_name,
                key.scope_id,
                encryption_key.as_ref(),
            )
            .await
            .map(|record| record.map(Arc::new));
        }

        let tag = key_fingerprint(encryption_key.as_ref());
        let ticket = match self.cache.with_defaults.lookup(&tag, &key) {
            CacheLookup::Hit(record) => return Ok(record),
            CacheLookup::Miss(ticket) => ticket,
        };
        let record = get_setting_with_defaults_exec(
            self.datastore.read_exec(),
            &key.scope,
            &key.key_name,
            key.scope_id.clone(),
            encryption_key.as_ref(),
        )
        .await?
        .map(Arc::new);
        #[cfg(test)]
        self.cache.with_defaults.before_fill().await;
        self.cache
            .with_defaults
            .fill(ticket, tag, key, record.clone());
        Ok(record)
    }

    /// The explicit rows of one key, from the cache or one query. `None` when
    /// a stored row cannot be decoded: the caller then falls back to its own
    /// narrower query, so one bad row keeps failing only the reads that touch
    /// it, as before the cache.
    async fn cached_explicit_rows(
        &self,
        scope: &str,
        key_name: &str,
        encryption_key: Option<&EncryptionKey>,
    ) -> AppResult<Option<Arc<ExplicitRows>>> {
        let key = setting_key(scope, key_name);
        let tag = key_fingerprint(encryption_key);
        let ticket = match self.cache.explicit.lookup(&tag, &key) {
            CacheLookup::Hit(rows) => return Ok(Some(rows)),
            CacheLookup::Miss(ticket) => ticket,
        };
        let Some(rows) = list_explicit_setting_rows_exec(
            self.datastore.read_exec(),
            &key.scope,
            &key.key_name,
            encryption_key,
        )
        .await?
        else {
            return Ok(None);
        };
        let rows = Arc::new(rows);
        #[cfg(test)]
        self.cache.explicit.before_fill().await;
        self.cache.explicit.fill(ticket, tag, key, rows.clone());
        Ok(Some(rows))
    }

    fn engine_name(&self) -> &'static str {
        match &self.datastore {
            StoreDatastore::Sqlite { .. } => "sqlite",
            StoreDatastore::Postgres { .. } => "postgres",
        }
    }

    pub async fn batch_ensure_setting_definitions(
        &self,
        definitions: Vec<SettingDefinitionSeed>,
    ) -> AppResult<()> {
        let _invalidate = InvalidateOnDrop::all(&self.cache);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "batch_ensure_setting_definitions",
            move |tx| {
                let definitions = definitions.clone();
                Box::pin(async move {
                    let now = Utc::now();
                    for definition in definitions {
                        upsert_setting_definition_tx(tx, definition, now).await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    pub async fn batch_get_settings_with_defaults(
        &self,
        keys: Vec<(String, String, Option<String>)>,
    ) -> AppResult<Vec<Option<SettingsValueRecord>>> {
        let encryption_key = self.encryption_key()?;
        let mut scope_groups: HashMap<(String, Option<String>), Vec<usize>> = HashMap::new();
        for (idx, (scope, _key_name, scope_id)) in keys.iter().enumerate() {
            scope_groups
                .entry((scope.clone(), normalize_scope_id(scope_id.clone())))
                .or_default()
                .push(idx);
        }

        let mut results = vec![None; keys.len()];
        for ((scope, scope_id), indices) in scope_groups {
            let all_for_scope = list_settings_with_defaults_exec(
                self.datastore.read_exec(),
                &scope,
                scope_id.clone(),
                encryption_key.as_ref(),
            )
            .await?;

            for idx in indices {
                let key_name = keys[idx].1.trim();
                results[idx] = all_for_scope
                    .iter()
                    .find(|row| row.key_name == key_name)
                    .cloned();
            }
        }

        Ok(results)
    }

    pub async fn batch_upsert_settings_if_not_overridden(
        &self,
        entries: Vec<(String, String, String, String)>,
    ) -> AppResult<()> {
        if entries.is_empty() {
            return Ok(());
        }

        let encryption_key = self.encryption_key()?;
        let _invalidate = InvalidateOnDrop::all(&self.cache);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "batch_upsert_settings_if_not_overridden",
            move |tx| {
                let entries = entries.clone();
                let encryption_key = encryption_key.clone();
                Box::pin(async move {
                    let mut scope_cache: HashMap<String, Vec<SettingsValueRecord>> = HashMap::new();

                    for (scope, _key_name, _value_json, _source) in &entries {
                        if !scope_cache.contains_key(scope) {
                            let rows = list_settings_with_defaults_exec(
                                SqlExec::Tx(tx),
                                scope,
                                None,
                                encryption_key.as_ref(),
                            )
                            .await?;
                            scope_cache.insert(scope.clone(), rows);
                        }
                    }

                    for (scope, key_name, value_json, source) in entries {
                        let has_override = scope_cache
                            .get(&scope)
                            .and_then(|settings| {
                                settings.iter().find(|row| row.key_name == key_name)
                            })
                            .is_some_and(SettingsValueRecord::has_override);
                        if has_override {
                            continue;
                        }

                        upsert_setting_value_tx(
                            tx,
                            &scope,
                            &key_name,
                            None,
                            &value_json,
                            &source,
                            None,
                            encryption_key.as_ref(),
                        )
                        .await?;
                    }

                    Ok(())
                })
            },
        )
        .await
    }

    pub async fn list_settings_with_defaults(
        &self,
        scope: impl Into<String>,
        scope_id: Option<String>,
    ) -> AppResult<Vec<SettingsValueRecord>> {
        let encryption_key = self.encryption_key()?;
        list_settings_with_defaults_exec(
            self.datastore.read_exec(),
            &scope.into(),
            scope_id,
            encryption_key.as_ref(),
        )
        .await
    }

    pub async fn get_setting_with_defaults(
        &self,
        scope: impl Into<String>,
        key_name: impl Into<String>,
        scope_id: Option<String>,
    ) -> AppResult<Option<SettingsValueRecord>> {
        Ok(self
            .cached_setting_with_defaults(&scope.into(), &key_name.into(), scope_id)
            .await?
            .map(Arc::unwrap_or_clone))
    }

    pub async fn upsert_setting_value(
        &self,
        scope: impl Into<String>,
        key_name: impl Into<String>,
        scope_id: Option<String>,
        value_json: impl Into<String>,
        source: impl Into<String>,
        updated_by_user_id: Option<String>,
    ) -> AppResult<SettingsValueRecord> {
        let scope = scope.into();
        let key_name = key_name.into();
        let value_json = value_json.into();
        let source = source.into();
        let encryption_key = self.encryption_key()?;
        let _invalidate = InvalidateOnDrop::keys(&self.cache, vec![setting_key(&scope, &key_name)]);
        SqlRuntime::run_in_transaction(&self.datastore, "upsert_setting_value", move |tx| {
            let scope = scope.clone();
            let key_name = key_name.clone();
            let scope_id = scope_id.clone();
            let value_json = value_json.clone();
            let source = source.clone();
            let updated_by_user_id = updated_by_user_id.clone();
            let encryption_key = encryption_key.clone();
            Box::pin(async move {
                upsert_setting_value_tx(
                    tx,
                    &scope,
                    &key_name,
                    scope_id,
                    &value_json,
                    &source,
                    updated_by_user_id,
                    encryption_key.as_ref(),
                )
                .await
            })
        })
        .await
    }

    pub async fn delete_setting_value(
        &self,
        scope: impl Into<String>,
        key_name: impl Into<String>,
        scope_id: Option<String>,
    ) -> AppResult<()> {
        let scope = scope.into();
        let key_name = key_name.into();
        let _invalidate = InvalidateOnDrop::keys(&self.cache, vec![setting_key(&scope, &key_name)]);
        SqlRuntime::run_in_transaction(&self.datastore, "delete_setting_value", move |tx| {
            let scope = scope.clone();
            let key_name = key_name.clone();
            let scope_id = scope_id.clone();
            Box::pin(async move { delete_setting_value_tx(tx, &scope, &key_name, scope_id).await })
        })
        .await
    }

    pub async fn delete_values_for_scope_id(&self, scope_id: &str) -> AppResult<u32> {
        let scope_id = scope_id.to_string();
        let _invalidate = InvalidateOnDrop::all(&self.cache);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_settings_values_for_scope_id",
            move |tx| {
                let scope_id = scope_id.clone();
                Box::pin(async move {
                    let rows = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM settings_values WHERE scope_id = {}",
                        &[SqlArg::Text(scope_id)],
                    )
                    .await?;
                    Ok(rows.min(u32::MAX as u64) as u32)
                })
            },
        )
        .await
    }

    /// Delete the rows of `key_names` in `scope` whose scope id is one of
    /// `scope_ids`, in one transaction. Each statement binds the scope and keys
    /// plus one value per scope id, chunked under SQLite's 32,766 and Postgres's
    /// 65,535 binds.
    pub async fn delete_values_for_keys_and_scope_ids(
        &self,
        scope: &str,
        key_names: &[&str],
        scope_ids: &[String],
    ) -> AppResult<u64> {
        const BIND_BUDGET: usize = 30_000;
        let chunk_size = BIND_BUDGET.saturating_sub(2 + key_names.len()).max(1);
        self.delete_values_for_keys_and_scope_ids_in_chunks(scope, key_names, scope_ids, chunk_size)
            .await
    }

    async fn delete_values_for_keys_and_scope_ids_in_chunks(
        &self,
        scope: &str,
        key_names: &[&str],
        scope_ids: &[String],
        chunk_size: usize,
    ) -> AppResult<u64> {
        let scope = scope.trim().to_string();
        let key_names = key_names
            .iter()
            .map(|key_name| key_name.trim().to_string())
            .filter(|key_name| !key_name.is_empty())
            .collect::<Vec<_>>();
        let mut scope_ids = scope_ids
            .iter()
            .map(|scope_id| scope_id.trim())
            .filter(|scope_id| !scope_id.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>();
        scope_ids.sort_unstable();
        scope_ids.dedup();
        if scope.is_empty() || key_names.is_empty() || scope_ids.is_empty() {
            return Ok(0);
        }
        let _invalidate = InvalidateOnDrop::keys(
            &self.cache,
            key_names
                .iter()
                .map(|key_name| setting_key(&scope, key_name))
                .collect(),
        );
        let chunk_size = chunk_size.max(1);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_settings_values_for_keys_and_scope_ids",
            move |tx| {
                let scope = scope.clone();
                let key_names = key_names.clone();
                let scope_ids = scope_ids.clone();
                Box::pin(async move {
                    let key_placeholders = std::iter::repeat_n("{}", key_names.len())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let mut deleted = 0u64;
                    for chunk in scope_ids.chunks(chunk_size) {
                        let id_placeholders = std::iter::repeat_n("{}", chunk.len())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let sql = format!(
                            "DELETE FROM settings_values
                              WHERE scope = {{}}
                                AND setting_definition_id IN (
                                    SELECT id FROM settings_definitions
                                     WHERE scope = {{}} AND key_name IN ({key_placeholders})
                                )
                                AND scope_id IN ({id_placeholders})"
                        );
                        let mut args =
                            vec![SqlArg::Text(scope.clone()), SqlArg::Text(scope.clone())];
                        args.extend(key_names.iter().cloned().map(SqlArg::Text));
                        args.extend(chunk.iter().cloned().map(SqlArg::Text));
                        deleted += SqlRuntime::execute(SqlExec::Tx(&mut *tx), &sql, &args).await?;
                    }
                    Ok(deleted)
                })
            },
        )
        .await
    }
}

#[async_trait]
impl SettingsRepository for SettingsStore {
    fn invalidate_cache(&self) {
        SettingsStore::invalidate_cache(self);
    }
    async fn get_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>> {
        Ok(self
            .cached_setting_with_defaults(scope, key_name, scope_id)
            .await?
            .map(|record| record.effective_value_json.clone()))
    }

    async fn get_setting_json_explicit(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>> {
        let encryption_key = self.encryption_key()?;
        if !scope.trim().is_empty()
            && !key_name.trim().is_empty()
            && let Some(rows) = self
                .cached_explicit_rows(scope, key_name, encryption_key.as_ref())
                .await?
        {
            return Ok(rows.first_for(normalize_scope_id(scope_id).as_deref()));
        }
        Ok(get_setting_explicit_exec(
            self.datastore.read_exec(),
            scope,
            key_name,
            scope_id,
            encryption_key.as_ref(),
        )
        .await?
        .map(|record| record.effective_value_json))
    }

    async fn list_setting_json_explicit_for_scope_ids(
        &self,
        scope: &str,
        key_name: &str,
        scope_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        if scope_ids.is_empty() {
            return Ok(Vec::new());
        }
        let scope = scope.trim();
        let key_name = key_name.trim();
        if scope.is_empty() || key_name.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED,
                "scope and key_name are required to read a setting".to_string(),
            ));
        }

        let encryption_key = self.encryption_key()?;
        if let Some(rows) = self
            .cached_explicit_rows(scope, key_name, encryption_key.as_ref())
            .await?
        {
            // `IN` semantics: exact scope id match, each requested id once.
            let mut seen = HashSet::with_capacity(scope_ids.len());
            let mut values = Vec::new();
            for scope_id in scope_ids {
                if !seen.insert(scope_id.as_str()) {
                    continue;
                }
                if let Some(stored) = rows.scoped.get(scope_id) {
                    values.extend(stored.iter().map(|value| (scope_id.clone(), value.clone())));
                }
            }
            return Ok(values);
        }

        let exec = self.datastore.read_exec();
        let postgres_timestamps = exec_is_postgres(&exec);
        let created_at = if postgres_timestamps {
            "sv.created_at::TEXT"
        } else {
            "sv.created_at"
        };
        let updated_at = if postgres_timestamps {
            "sv.updated_at::TEXT"
        } else {
            "sv.updated_at"
        };
        // Each statement binds three fixed values plus one per scope id; the
        // chunk keeps that under SQLite's 32,766 and Postgres's 65,535.
        const SCOPE_ID_CHUNK: usize = 30_000;
        let mut values = Vec::new();
        for chunk in scope_ids.chunks(SCOPE_ID_CHUNK) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "SELECT
                    d.id AS definition_id,
                    d.category,
                    d.scope,
                    d.key_name,
                    d.data_type,
                    d.default_value_json,
                    d.is_sensitive,
                    d.validation_json,
                    sv.value_json AS effective_value_json,
                    sv.value_json,
                    sv.source,
                    sv.scope_id,
                    sv.updated_by_user_id,
                    {created_at} AS created_at,
                    {updated_at} AS updated_at
                 FROM settings_definitions d
                 JOIN settings_values sv
                   ON sv.setting_definition_id = d.id
                  AND sv.scope = d.scope
                 WHERE d.scope = {{}}
                   AND d.key_name = {{}}
                   AND sv.scope = {{}}
                   AND sv.scope_id IN ({placeholders})"
            );
            let mut args = vec![
                SqlArg::Text(scope.to_string()),
                SqlArg::Text(key_name.to_string()),
                SqlArg::Text(scope.to_string()),
            ];
            args.extend(chunk.iter().cloned().map(SqlArg::Text));

            let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
            values.reserve(rows.len());
            for row in rows.iter() {
                let record = decode_settings_row(row, encryption_key.as_ref())?;
                if let Some(scope_id) = record.scope_id {
                    values.push((scope_id, record.effective_value_json));
                }
            }
        }
        Ok(values)
    }

    async fn any_explicit_setting_json_for_scope_ids(
        &self,
        scope: &str,
        key_name: &str,
    ) -> AppResult<bool> {
        let scope = scope.trim();
        let key_name = key_name.trim();
        if scope.is_empty() || key_name.is_empty() {
            return Ok(false);
        }
        let encryption_key = self.encryption_key()?;
        // The cached explicit rows are the same read every per-scope lookup of
        // this key already uses. `None` means a stored row would not decode,
        // so a row exists.
        Ok(self
            .cached_explicit_rows(scope, key_name, encryption_key.as_ref())
            .await?
            .is_none_or(|rows| !rows.scoped.is_empty()))
    }

    async fn list_explicit_setting_json_values(
        &self,
        scope: &str,
        key_name: &str,
    ) -> AppResult<Option<Vec<(String, String)>>> {
        let scope = scope.trim();
        let key_name = key_name.trim();
        if scope.is_empty() || key_name.is_empty() {
            return Ok(Some(Vec::new()));
        }
        let encryption_key = self.encryption_key()?;
        // The same cached read as `any_explicit_setting_json_for_scope_ids`.
        Ok(self
            .cached_explicit_rows(scope, key_name, encryption_key.as_ref())
            .await?
            .map(|rows| {
                rows.scoped
                    .iter()
                    .flat_map(|(scope_id, values)| {
                        values
                            .iter()
                            .map(move |value| (scope_id.clone(), value.clone()))
                    })
                    .collect()
            }))
    }

    async fn upsert_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
        value_json: String,
        source: &str,
        updated_by_user_id: Option<String>,
    ) -> AppResult<()> {
        self.upsert_setting_value(
            scope,
            key_name,
            scope_id,
            value_json,
            source,
            updated_by_user_id,
        )
        .await?;
        Ok(())
    }

    async fn upsert_global_settings_json(
        &self,
        scope: &str,
        values: &[(String, String)],
        source: &str,
        updated_by_user_id: Option<String>,
    ) -> AppResult<()> {
        let scope = scope.to_string();
        let values = values.to_vec();
        let source = source.to_string();
        let encryption_key = self.encryption_key()?;
        let _invalidate = InvalidateOnDrop::keys(
            &self.cache,
            values
                .iter()
                .map(|(key_name, _)| setting_key(&scope, key_name))
                .collect(),
        );
        SqlRuntime::run_in_transaction(&self.datastore, "upsert_global_settings_json", move |tx| {
            let scope = scope.clone();
            let values = values.clone();
            let source = source.clone();
            let actor = updated_by_user_id.clone();
            let encryption_key = encryption_key.clone();
            Box::pin(async move {
                for (key, value) in values {
                    upsert_setting_value_tx(
                        tx,
                        &scope,
                        &key,
                        None,
                        &value,
                        &source,
                        actor.clone(),
                        encryption_key.as_ref(),
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn delete_setting_value(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<()> {
        SettingsStore::delete_setting_value(self, scope, key_name, scope_id).await
    }

    async fn delete_values_for_scope_id(&self, scope_id: &str) -> AppResult<u32> {
        SettingsStore::delete_values_for_scope_id(self, scope_id).await
    }

    async fn delete_values_for_keys_and_scope_ids(
        &self,
        scope: &str,
        key_names: &[&str],
        scope_ids: &[String],
    ) -> AppResult<u64> {
        SettingsStore::delete_values_for_keys_and_scope_ids(self, scope, key_names, scope_ids).await
    }
}

#[async_trait]
impl SystemInfoProvider for SettingsStore {
    async fn datastore_info(&self) -> AppResult<scryer_application::DatastoreInfo> {
        Ok(scryer_application::DatastoreInfo {
            engine: self.engine_name().to_string(),
            current_migration_key: self.current_migration_version().await?,
        })
    }

    async fn current_migration_version(&self) -> AppResult<Option<String>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT version, description
               FROM _sqlx_migrations
              WHERE success = {}
              ORDER BY version DESC, description DESC
              LIMIT 1",
            &[SqlArg::Bool(true)],
        )
        .await?;

        row.map(|row| {
            let version = row.i64("version")?;
            let description = row.text("description")?;
            Ok(
                scryer_infrastructure_sql::migration::migration_key_from_version_and_desc(
                    version,
                    &description,
                ),
            )
        })
        .transpose()
    }

    async fn current_encryption_key_base64(&self) -> AppResult<Option<String>> {
        Ok(self.encryption_key()?.map(|key| key.to_base64()))
    }
}

/// Builds the definitions-with-values projection for one scope. With
/// `single_key` the statement is narrowed to one `key_name` and drops the
/// ordering so a point read never materialises the whole scope.
fn settings_with_defaults_sql(
    has_scope_id: bool,
    postgres_timestamps: bool,
    single_key: bool,
) -> String {
    let created_at = if postgres_timestamps {
        "sv.created_at::TEXT"
    } else {
        "sv.created_at"
    };
    let updated_at = if postgres_timestamps {
        "sv.updated_at::TEXT"
    } else {
        "sv.updated_at"
    };
    let scope_join = if has_scope_id {
        "AND sv.scope = {}
         AND sv.scope_id = {}"
    } else {
        "AND sv.scope = {}
         AND sv.scope_id IS NULL"
    };
    let tail = if single_key {
        "AND d.key_name = {}
         LIMIT 1"
    } else {
        "ORDER BY d.category, d.key_name"
    };

    format!(
        "SELECT
            d.id AS definition_id,
            d.category,
            d.scope,
            d.key_name,
            d.data_type,
            d.default_value_json,
            d.is_sensitive,
            d.validation_json,
            COALESCE(sv.value_json, d.default_value_json) AS effective_value_json,
            sv.value_json,
            sv.source,
            sv.scope_id,
            sv.updated_by_user_id,
            {created_at} AS created_at,
            {updated_at} AS updated_at
         FROM settings_definitions d
         LEFT JOIN settings_values sv
           ON sv.setting_definition_id = d.id
          AND sv.scope = d.scope
          {scope_join}
         WHERE d.scope = {{}}
         {tail}"
    )
}

fn explicit_setting_sql(has_scope_id: bool, postgres_timestamps: bool) -> String {
    let created_at = if postgres_timestamps {
        "sv.created_at::TEXT"
    } else {
        "sv.created_at"
    };
    let updated_at = if postgres_timestamps {
        "sv.updated_at::TEXT"
    } else {
        "sv.updated_at"
    };
    let scope_filter = if has_scope_id {
        "AND sv.scope_id = {}"
    } else {
        "AND sv.scope_id IS NULL"
    };

    format!(
        "SELECT
            d.id AS definition_id,
            d.category,
            d.scope,
            d.key_name,
            d.data_type,
            d.default_value_json,
            d.is_sensitive,
            d.validation_json,
            sv.value_json AS effective_value_json,
            sv.value_json,
            sv.source,
            sv.scope_id,
            sv.updated_by_user_id,
            {created_at} AS created_at,
            {updated_at} AS updated_at
         FROM settings_definitions d
         JOIN settings_values sv
           ON sv.setting_definition_id = d.id
          AND sv.scope = d.scope
         WHERE d.scope = {{}}
           AND d.key_name = {{}}
           AND sv.scope = {{}}
           {scope_filter}
         LIMIT 1"
    )
}

async fn list_settings_with_defaults_exec(
    exec: SqlExec<'_, '_>,
    scope: &str,
    scope_id: Option<String>,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<Vec<SettingsValueRecord>> {
    let has_scope_id = scope_id
        .as_ref()
        .is_some_and(|value| !value.trim().is_empty());
    let postgres_timestamps = exec_is_postgres(&exec);
    let sql = settings_with_defaults_sql(has_scope_id, postgres_timestamps, false);
    let normalized_scope_id = normalize_scope_id(scope_id);

    let args = if let Some(scope_id) = normalized_scope_id {
        vec![
            SqlArg::Text(scope.to_string()),
            SqlArg::Text(scope_id),
            SqlArg::Text(scope.to_string()),
        ]
    } else {
        vec![
            SqlArg::Text(scope.to_string()),
            SqlArg::Text(scope.to_string()),
        ]
    };

    let rows = SqlRuntime::fetch_all(exec, &sql, &args).await?;
    rows.iter()
        .map(|row| decode_settings_row(row, encryption_key))
        .collect()
}

async fn get_setting_with_defaults_exec(
    exec: SqlExec<'_, '_>,
    scope: &str,
    key_name: &str,
    scope_id: Option<String>,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<Option<SettingsValueRecord>> {
    let scope = scope.trim().to_string();
    let key_name = key_name.trim().to_string();
    if scope.is_empty() || key_name.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED,
            "scope and key_name are required to read a setting".to_string(),
        ));
    }

    let has_scope_id = scope_id
        .as_ref()
        .is_some_and(|value| !value.trim().is_empty());
    let postgres_timestamps = exec_is_postgres(&exec);
    let sql = settings_with_defaults_sql(has_scope_id, postgres_timestamps, true);
    let mut args = match normalize_scope_id(scope_id) {
        Some(scope_id) => vec![SqlArg::Text(scope.clone()), SqlArg::Text(scope_id)],
        None => vec![SqlArg::Text(scope.clone())],
    };
    args.push(SqlArg::Text(scope));
    args.push(SqlArg::Text(key_name));

    SqlRuntime::fetch_optional(exec, &sql, &args)
        .await?
        .map(|row| decode_settings_row(&row, encryption_key))
        .transpose()
}

async fn get_setting_explicit_exec(
    exec: SqlExec<'_, '_>,
    scope: &str,
    key_name: &str,
    scope_id: Option<String>,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<Option<SettingsValueRecord>> {
    let scope = scope.trim().to_string();
    let key_name = key_name.trim().to_string();
    if scope.is_empty() || key_name.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED,
            "scope and key_name are required to read a setting".to_string(),
        ));
    }

    let normalized_scope_id = normalize_scope_id(scope_id);
    let has_scope_id = normalized_scope_id.is_some();
    let postgres_timestamps = exec_is_postgres(&exec);
    let sql = explicit_setting_sql(has_scope_id, postgres_timestamps);

    let mut args = vec![
        SqlArg::Text(scope.clone()),
        SqlArg::Text(key_name),
        SqlArg::Text(scope),
    ];
    if let Some(scope_id) = normalized_scope_id {
        args.push(SqlArg::Text(scope_id));
    }

    SqlRuntime::fetch_optional(exec, &sql, &args)
        .await?
        .as_ref()
        .map(|row| decode_settings_row(row, encryption_key))
        .transpose()
}

/// Every explicit value of one `(scope, key_name)`, grouped by scope id.
/// `Ok(None)` when any row fails to decode, so the caller can fall back to
/// the narrow query that fails only for the row it asked about.
async fn list_explicit_setting_rows_exec(
    exec: SqlExec<'_, '_>,
    scope: &str,
    key_name: &str,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<Option<ExplicitRows>> {
    let sql = explicit_setting_rows_sql(exec_is_postgres(&exec));
    let args = [
        SqlArg::Text(scope.to_string()),
        SqlArg::Text(key_name.to_string()),
        SqlArg::Text(scope.to_string()),
    ];
    let rows = SqlRuntime::fetch_all(exec, &sql, &args).await?;
    let mut explicit = ExplicitRows::default();
    for row in rows.iter() {
        let Ok(record) = decode_settings_row(row, encryption_key) else {
            return Ok(None);
        };
        match record.scope_id {
            None => explicit.unscoped.push(record.effective_value_json),
            Some(scope_id) => explicit
                .scoped
                .entry(scope_id)
                .or_default()
                .push(record.effective_value_json),
        }
    }
    Ok(Some(explicit))
}

fn explicit_setting_rows_sql(postgres_timestamps: bool) -> String {
    let created_at = if postgres_timestamps {
        "sv.created_at::TEXT"
    } else {
        "sv.created_at"
    };
    let updated_at = if postgres_timestamps {
        "sv.updated_at::TEXT"
    } else {
        "sv.updated_at"
    };

    format!(
        "SELECT
            d.id AS definition_id,
            d.category,
            d.scope,
            d.key_name,
            d.data_type,
            d.default_value_json,
            d.is_sensitive,
            d.validation_json,
            sv.value_json AS effective_value_json,
            sv.value_json,
            sv.source,
            sv.scope_id,
            sv.updated_by_user_id,
            {created_at} AS created_at,
            {updated_at} AS updated_at
         FROM settings_definitions d
         JOIN settings_values sv
           ON sv.setting_definition_id = d.id
          AND sv.scope = d.scope
         WHERE d.scope = {{}}
           AND d.key_name = {{}}
           AND sv.scope = {{}}"
    )
}

async fn upsert_setting_definition_tx(
    tx: &mut SqlTx<'_>,
    definition: SettingDefinitionSeed,
    now: chrono::DateTime<Utc>,
) -> AppResult<()> {
    if definition.key_name.trim() == scryer_application::initial_auth::SETTING_KEY {
        return Err(AppError::validation_refused(
            scryer_application::initial_auth::refusal::MODE_CONFLICT,
            "initial authentication state is managed by setup",
        ));
    }
    let id = format!(
        "{}:{}:{}",
        definition.category.trim(),
        definition.scope.trim(),
        definition.key_name.trim()
    );
    let default_value = parse_setting_json_or_string(&definition.default_value_json, true)?;
    let validation = definition
        .validation_json
        .as_deref()
        .map(|value| parse_setting_json_or_string(value, false))
        .transpose()?;

    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO settings_definitions
            (id, category, scope, key_name, data_type, default_value_json, is_sensitive,
             validation_json, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {})
         ON CONFLICT(category, scope, key_name) DO UPDATE SET
            category = excluded.category,
            scope = excluded.scope,
            key_name = excluded.key_name,
            data_type = excluded.data_type,
            default_value_json = excluded.default_value_json,
            is_sensitive = excluded.is_sensitive,
            validation_json = excluded.validation_json,
            updated_at = excluded.updated_at",
        &[
            SqlArg::Text(id),
            SqlArg::Text(definition.category.trim().to_string()),
            SqlArg::Text(definition.scope.trim().to_string()),
            SqlArg::Text(definition.key_name.trim().to_string()),
            SqlArg::Text(definition.data_type.trim().to_string()),
            SqlArg::Json(default_value),
            SqlArg::Bool(definition.is_sensitive),
            SqlArg::OptJson(validation),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    Ok(())
}

#[expect(clippy::too_many_arguments)]
async fn upsert_setting_value_tx(
    tx: &mut SqlTx<'_>,
    scope: &str,
    key_name: &str,
    scope_id: Option<String>,
    value_json: &str,
    source: &str,
    updated_by_user_id: Option<String>,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<SettingsValueRecord> {
    let scope = scope.trim().to_string();
    let key_name = key_name.trim().to_string();
    if key_name == scryer_application::initial_auth::SETTING_KEY {
        return Err(AppError::validation_refused(
            scryer_application::initial_auth::refusal::MODE_CONFLICT,
            "initial authentication state is managed by setup",
        ));
    }
    if scope.is_empty() || key_name.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED,
            "scope and key_name are required to update a setting".to_string(),
        ));
    }

    let (definition_id, is_sensitive) = setting_definition_meta_tx(tx, &scope, &key_name)
        .await?
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::CONFIGURATION_UNKNOWN_SETTING_KEY,
                format!("unknown setting key: {}.{}", scope, key_name),
            )
        })?;

    let value_json = value_json.trim();
    if value_json.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::CONFIGURATION_SETTING_VALUE_EMPTY,
            "setting value cannot be empty".to_string(),
        ));
    }

    // Never kept in the clear, whatever the definition or the instance say.
    if key_name == scryer_application::optical::makemkv_key::SETTING
        && (!is_sensitive || encryption_key.is_none())
    {
        return Err(AppError::Repository(
            "the MakeMKV registration key requires an encryption key".into(),
        ));
    }

    let stored_value = stored_setting_value(value_json, is_sensitive, encryption_key)?;
    if key_name == "plugins.config" {
        if !is_sensitive || encryption_key.is_none() {
            return Err(AppError::Repository(
                "plugin settings require an encryption key".into(),
            ));
        }
        let installation_id = scope_id.as_ref().ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED,
                "plugin settings require an installed plugin",
            )
        })?;
        // Lock the installation in this transaction, serializing settings writes
        // against uninstall. A new installation gets a different scope identity.
        if SqlRuntime::execute(
            SqlExec::Tx(tx),
            "UPDATE plugin_installations SET updated_at = updated_at WHERE id = {}",
            &[SqlArg::Text(installation_id.clone())],
        )
        .await?
            == 0
        {
            return Err(AppError::not_found_reason(
                crate::error_reasons::CONFIGURATION_PLUGIN_NOT_INSTALLED,
                "plugin is no longer installed",
            ));
        }
    }
    let now = Utc::now();
    let normalized_scope_id = normalize_scope_id(scope_id);
    let existing_id = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id
           FROM settings_values
          WHERE setting_definition_id = {}
            AND scope = {}
            AND (({} IS NULL AND scope_id IS NULL) OR scope_id = {})",
        &[
            SqlArg::Text(definition_id.clone()),
            SqlArg::Text(scope.clone()),
            SqlArg::OptText(normalized_scope_id.clone()),
            SqlArg::OptText(normalized_scope_id.clone()),
        ],
    )
    .await?
    .map(|row| row.text("id"))
    .transpose()?;

    if let Some(existing_id) = existing_id {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "UPDATE settings_values
                SET value_json = {},
                    source = {},
                    updated_by_user_id = {},
                    updated_at = {}
              WHERE id = {}",
            &[
                SqlArg::Json(stored_value),
                SqlArg::Text(source.trim().to_string()),
                SqlArg::OptText(updated_by_user_id),
                SqlArg::Timestamp(now),
                SqlArg::Text(existing_id),
            ],
        )
        .await?;
    } else {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO settings_values
                (id, setting_definition_id, scope, scope_id, value_json, source,
                 updated_by_user_id, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text(Id::new().0),
                SqlArg::Text(definition_id),
                SqlArg::Text(scope.clone()),
                SqlArg::OptText(normalized_scope_id.clone()),
                SqlArg::Json(stored_value),
                SqlArg::Text(source.trim().to_string()),
                SqlArg::OptText(updated_by_user_id),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }

    get_setting_with_defaults_exec(
        SqlExec::Tx(tx),
        &scope,
        &key_name,
        normalized_scope_id,
        encryption_key,
    )
    .await?
    .ok_or_else(|| AppError::Repository("setting write did not persist".to_string()))
}

async fn delete_setting_value_tx(
    tx: &mut SqlTx<'_>,
    scope: &str,
    key_name: &str,
    scope_id: Option<String>,
) -> AppResult<()> {
    let scope = scope.trim().to_string();
    let key_name = key_name.trim().to_string();
    if key_name == scryer_application::initial_auth::SETTING_KEY {
        return Err(AppError::validation_refused(
            scryer_application::initial_auth::refusal::MODE_CONFLICT,
            "initial authentication state is managed by setup",
        ));
    }
    if scope.is_empty() || key_name.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED,
            "scope and key_name are required to delete a setting override".to_string(),
        ));
    }

    let (definition_id, _is_sensitive) = setting_definition_meta_tx(tx, &scope, &key_name)
        .await?
        .ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::CONFIGURATION_UNKNOWN_SETTING_KEY,
            format!("unknown setting key: {}.{}", scope, key_name),
        )
    })?;
    let normalized_scope_id = normalize_scope_id(scope_id);

    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM settings_values
          WHERE setting_definition_id = {}
            AND scope = {}
            AND (({} IS NULL AND scope_id IS NULL) OR scope_id = {})",
        &[
            SqlArg::Text(definition_id),
            SqlArg::Text(scope),
            SqlArg::OptText(normalized_scope_id.clone()),
            SqlArg::OptText(normalized_scope_id),
        ],
    )
    .await?;
    Ok(())
}

async fn setting_definition_meta_tx(
    tx: &mut SqlTx<'_>,
    scope: &str,
    key_name: &str,
) -> AppResult<Option<(String, bool)>> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT id, category, is_sensitive
           FROM settings_definitions
          WHERE scope = {} AND key_name = {}",
        &[
            SqlArg::Text(scope.to_string()),
            SqlArg::Text(key_name.to_string()),
        ],
    )
    .await?;

    if rows.is_empty() {
        return Ok(None);
    }
    if rows.len() > 1 {
        let mut categories = rows
            .iter()
            .map(|row| row.text("category"))
            .collect::<AppResult<Vec<_>>>()?;
        categories.sort();
        categories.dedup();
        return Err(AppError::validation_refused(
            crate::error_reasons::CONFIGURATION_SETTING_KEY_AMBIGUOUS,
            format!(
                "ambiguous setting key {}.{} found in categories: {}",
                scope,
                key_name,
                categories.join(", ")
            ),
        ));
    }

    let row = rows.into_iter().next().expect("checked non-empty");
    Ok(Some((row.text("id")?, row.bool("is_sensitive")?)))
}

fn decode_settings_row(
    row: &SqlRow,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<SettingsValueRecord> {
    let default_value_json =
        json_to_logical_string(setting_json(row, "default_value_json")?, None)?;
    let validation_json = optional_setting_json(row, "validation_json")?
        .map(|value| json_to_logical_string(value, None))
        .transpose()?;
    let effective_value_json =
        json_to_logical_string(setting_json(row, "effective_value_json")?, encryption_key)?;
    let value_json = optional_setting_json(row, "value_json")?
        .map(|value| json_to_logical_string(value, encryption_key))
        .transpose()?;

    Ok(SettingsValueRecord {
        definition_id: row.text("definition_id")?,
        category: row.text("category")?,
        scope: row.text("scope")?,
        key_name: row.text("key_name")?,
        data_type: row.text("data_type")?,
        default_value_json,
        is_sensitive: row.bool("is_sensitive")?,
        validation_json,
        effective_value_json,
        value_json,
        source: row.opt_text("source")?,
        scope_id: row.opt_text("scope_id")?,
        updated_by_user_id: row.opt_text("updated_by_user_id")?,
        created_at: row.opt_text("created_at")?,
        updated_at: row.opt_text("updated_at")?,
    })
}

fn setting_json(row: &SqlRow, column: &str) -> AppResult<JsonValue> {
    Ok(optional_setting_json(row, column)?.unwrap_or(JsonValue::Null))
}

fn optional_setting_json(row: &SqlRow, column: &str) -> AppResult<Option<JsonValue>> {
    match row {
        SqlRow::Sqlite(row) => {
            let raw: Option<String> = row.try_get(column).map_err(repo_err)?;
            raw.map(|raw| parse_sqlite_json_storage(&raw)).transpose()
        }
        SqlRow::Postgres(row) => {
            let raw: Option<Json<JsonValue>> = row.try_get(column).map_err(repo_err)?;
            Ok(raw.map(|value| value.0))
        }
    }
}

fn parse_sqlite_json_storage(raw: &str) -> AppResult<JsonValue> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(JsonValue::Null);
    }

    match scryer_codec::json::from_str(trimmed) {
        Ok(value) => Ok(value),
        Err(_) => Ok(JsonValue::String(trimmed.to_string())),
    }
}

fn parse_setting_json_or_string(raw: &str, empty_as_null: bool) -> AppResult<JsonValue> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return if empty_as_null {
            Ok(JsonValue::Null)
        } else {
            Ok(JsonValue::String(String::new()))
        };
    }

    match scryer_codec::json::from_str(trimmed) {
        Ok(value) => Ok(value),
        Err(_) => Ok(JsonValue::String(trimmed.to_string())),
    }
}

fn stored_setting_value(
    value_json: &str,
    is_sensitive: bool,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<JsonValue> {
    let logical_value = parse_setting_json_or_string(value_json, false)?;
    if !is_sensitive {
        return Ok(logical_value);
    }

    let Some(key) = encryption_key else {
        return Ok(logical_value);
    };

    let logical_json = scryer_codec::json::to_string(&logical_value)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    encrypt_value(key, &logical_json)
        .map(JsonValue::String)
        .map_err(|error| AppError::Repository(format!("failed to encrypt setting value: {error}")))
}

fn json_to_logical_string(
    value: JsonValue,
    encryption_key: Option<&EncryptionKey>,
) -> AppResult<String> {
    match value {
        JsonValue::String(stored) if is_encrypted(&stored) => {
            if let Some(key) = encryption_key {
                decrypt_value(key, &stored).map_err(|error| {
                    AppError::Repository(format!("failed to decrypt setting value: {error}"))
                })
            } else {
                Ok(stored)
            }
        }
        value => scryer_codec::json::to_string(&value)
            .map_err(|error| AppError::Repository(error.to_string())),
    }
}

fn normalize_scope_id(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let value = value.trim().to_string();
        if value.is_empty() { None } else { Some(value) }
    })
}

fn exec_is_postgres(exec: &SqlExec<'_, '_>) -> bool {
    matches!(
        exec,
        SqlExec::Target(SqlTarget::Postgres(_)) | SqlExec::Tx(SqlTx::Postgres(_))
    )
}

#[cfg(test)]
mod tests {
    use super::settings_with_defaults_sql;

    #[test]
    fn single_key_reads_filter_on_key_name_and_skip_the_scope_ordering() {
        for has_scope_id in [false, true] {
            for postgres in [false, true] {
                let listing = settings_with_defaults_sql(has_scope_id, postgres, false);
                assert!(listing.contains("ORDER BY d.category, d.key_name"));
                assert!(!listing.contains("d.key_name = {}"));
                // scope join (1 or 2 binds) + the definition scope filter.
                assert_eq!(listing.matches("{}").count(), 2 + usize::from(has_scope_id));

                let point = settings_with_defaults_sql(has_scope_id, postgres, true);
                assert!(point.contains("AND d.key_name = {}"));
                assert!(point.contains("LIMIT 1"));
                assert!(!point.contains("ORDER BY"));
                // ... plus the key_name bind.
                assert_eq!(point.matches("{}").count(), 3 + usize::from(has_scope_id));
            }
        }
    }
}

#[cfg(test)]
mod cache_tests {
    use std::sync::{Arc, RwLock};

    use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

    use super::*;

    const SCOPE: &str = "system";
    const ALPHA: &str = "fixture.alpha";
    const BETA: &str = "fixture.beta";
    const GAMMA: &str = "fixture.gamma";
    const DELTA: &str = "fixture.delta";
    const SECRET: &str = "fixture.secret";

    const SETTINGS_DDL: &[&str] = &[
        "CREATE TABLE settings_definitions (
            id TEXT PRIMARY KEY,
            category TEXT NOT NULL,
            scope TEXT NOT NULL,
            key_name TEXT NOT NULL,
            data_type TEXT NOT NULL,
            default_value_json TEXT,
            is_sensitive INTEGER NOT NULL DEFAULT 0,
            validation_json TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            UNIQUE (category, scope, key_name)
        )",
        "CREATE TABLE settings_values (
            id TEXT PRIMARY KEY,
            setting_definition_id TEXT NOT NULL,
            scope TEXT NOT NULL,
            scope_id TEXT,
            value_json TEXT NOT NULL,
            source TEXT NOT NULL,
            updated_by_user_id TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (setting_definition_id) REFERENCES settings_definitions(id)
                ON DELETE CASCADE
        )",
    ];

    struct Fixture {
        store: SettingsStore,
        pool: SqlitePool,
        key: Arc<RwLock<Option<EncryptionKey>>>,
    }

    fn seed(key_name: &str, default_value_json: &str, is_sensitive: bool) -> SettingDefinitionSeed {
        SettingDefinitionSeed {
            category: "fixture".to_string(),
            scope: SCOPE.to_string(),
            key_name: key_name.to_string(),
            data_type: "string".to_string(),
            default_value_json: default_value_json.to_string(),
            is_sensitive,
            validation_json: None,
        }
    }

    async fn fixture() -> Fixture {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        for ddl in SETTINGS_DDL {
            sqlx::query(*ddl)
                .execute(&pool)
                .await
                .expect("settings ddl");
        }
        let key = Arc::new(RwLock::new(None));
        let store = SettingsStore::new(
            StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(()))),
            key.clone(),
        );
        store
            .batch_ensure_setting_definitions(vec![
                seed(ALPHA, "\"alpha-default\"", false),
                seed(BETA, "\"beta-default\"", false),
                seed(GAMMA, "\"gamma-1\"", false),
                seed(DELTA, "\"delta-default\"", false),
                seed(SECRET, "\"\"", true),
            ])
            .await
            .expect("seed definitions");
        Fixture { store, pool, key }
    }

    /// Rewrites one stored value behind the store's back, as an external
    /// writer would.
    async fn write_behind(pool: &SqlitePool, key_name: &str, scope_id: Option<&str>, json: &str) {
        let updated = sqlx::query(
            "UPDATE settings_values
                SET value_json = ?1
              WHERE setting_definition_id =
                    (SELECT id FROM settings_definitions WHERE key_name = ?2)
                AND COALESCE(scope_id, '') = ?3",
        )
        .bind(json)
        .bind(key_name)
        .bind(scope_id.unwrap_or(""))
        .execute(pool)
        .await
        .expect("write behind the store");
        assert_eq!(updated.rows_affected(), 1);
    }

    async fn upsert(store: &SettingsStore, key_name: &str, scope_id: Option<&str>, json: &str) {
        store
            .upsert_setting_json(
                SCOPE,
                key_name,
                scope_id.map(str::to_string),
                json.to_string(),
                "test",
                None,
            )
            .await
            .expect("upsert setting");
    }

    async fn get(store: &SettingsStore, key_name: &str) -> Option<String> {
        store
            .get_setting_json(SCOPE, key_name, None)
            .await
            .expect("read setting")
    }

    async fn explicit(
        store: &SettingsStore,
        key_name: &str,
        scope_id: Option<&str>,
    ) -> Option<String> {
        store
            .get_setting_json_explicit(SCOPE, key_name, scope_id.map(str::to_string))
            .await
            .expect("read explicit setting")
    }

    async fn list(
        store: &SettingsStore,
        key_name: &str,
        scope_ids: &[&str],
    ) -> Vec<(String, String)> {
        let scope_ids = scope_ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        let mut values = store
            .list_setting_json_explicit_for_scope_ids(SCOPE, key_name, &scope_ids)
            .await
            .expect("list explicit settings");
        values.sort();
        values
    }

    fn pairs(values: &[(&str, &str)]) -> Vec<(String, String)> {
        values
            .iter()
            .map(|(id, value)| (id.to_string(), value.to_string()))
            .collect()
    }

    #[tokio::test]
    async fn repeated_reads_are_served_from_memory_until_invalidated() {
        let Fixture { store, pool, .. } = fixture().await;
        upsert(&store, ALPHA, None, "\"one\"").await;
        upsert(&store, BETA, Some("title-a"), "\"a-one\"").await;
        upsert(&store, BETA, Some("title-b"), "\"b-one\"").await;

        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"one\""));
        assert_eq!(
            explicit(&store, ALPHA, None).await.as_deref(),
            Some("\"one\"")
        );
        assert_eq!(
            explicit(&store, BETA, Some("title-a")).await.as_deref(),
            Some("\"a-one\"")
        );
        let listed = list(
            &store,
            BETA,
            &["title-a", "title-b", "title-a", "title-none"],
        )
        .await;
        assert_eq!(
            listed,
            pairs(&[("title-a", "\"a-one\""), ("title-b", "\"b-one\"")])
        );

        write_behind(&pool, ALPHA, None, "\"two\"").await;
        write_behind(&pool, BETA, Some("title-a"), "\"a-two\"").await;
        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"one\""));
        assert_eq!(
            explicit(&store, ALPHA, None).await.as_deref(),
            Some("\"one\"")
        );
        assert_eq!(
            explicit(&store, BETA, Some(" title-a ")).await.as_deref(),
            Some("\"a-one\"")
        );
        assert_eq!(list(&store, BETA, &["title-a", "title-b"]).await, listed);

        store.invalidate_cache();
        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"two\""));
        assert_eq!(
            explicit(&store, ALPHA, None).await.as_deref(),
            Some("\"two\"")
        );
        assert_eq!(
            list(&store, BETA, &["title-a"]).await,
            pairs(&[("title-a", "\"a-two\"")])
        );
    }

    #[tokio::test]
    async fn an_absent_setting_is_cached_as_absent() {
        let Fixture { store, pool, .. } = fixture().await;
        assert_eq!(get(&store, "fixture.late").await, None);
        assert_eq!(explicit(&store, BETA, Some("title-a")).await, None);

        sqlx::query(
            "INSERT INTO settings_definitions
                (id, category, scope, key_name, data_type, default_value_json, is_sensitive,
                 created_at, updated_at)
             VALUES ('fixture:system:fixture.late', 'fixture', 'system', 'fixture.late',
                     'string', '\"late-default\"', 0,
                     '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(get(&store, "fixture.late").await, None);

        store.invalidate_cache();
        assert_eq!(
            get(&store, "fixture.late").await.as_deref(),
            Some("\"late-default\"")
        );
    }

    #[tokio::test]
    async fn every_store_write_invalidates_what_it_changed() {
        let Fixture { store, .. } = fixture().await;

        // upsert_setting_json, for point and explicit reads.
        assert_eq!(
            get(&store, ALPHA).await.as_deref(),
            Some("\"alpha-default\"")
        );
        assert_eq!(explicit(&store, BETA, Some("title-a")).await, None);
        assert!(list(&store, BETA, &["title-a"]).await.is_empty());
        upsert(&store, ALPHA, None, "\"upserted\"").await;
        upsert(&store, BETA, Some("title-a"), "\"a-upserted\"").await;
        upsert(&store, BETA, Some("title-b"), "\"b-upserted\"").await;
        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"upserted\""));
        assert_eq!(
            explicit(&store, BETA, Some("title-a")).await.as_deref(),
            Some("\"a-upserted\"")
        );
        assert_eq!(
            list(&store, BETA, &["title-a", "title-b"]).await,
            pairs(&[("title-a", "\"a-upserted\""), ("title-b", "\"b-upserted\"")])
        );

        // upsert_global_settings_json.
        store
            .upsert_global_settings_json(
                SCOPE,
                &[(ALPHA.to_string(), "\"global\"".to_string())],
                "test",
                None,
            )
            .await
            .unwrap();
        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"global\""));
        assert_eq!(
            explicit(&store, ALPHA, None).await.as_deref(),
            Some("\"global\"")
        );

        // delete_setting_value.
        SettingsRepository::delete_setting_value(&store, SCOPE, ALPHA, None)
            .await
            .unwrap();
        assert_eq!(
            get(&store, ALPHA).await.as_deref(),
            Some("\"alpha-default\"")
        );
        assert_eq!(explicit(&store, ALPHA, None).await, None);

        // delete_values_for_scope_id.
        assert_eq!(
            SettingsRepository::delete_values_for_scope_id(&store, "title-a")
                .await
                .unwrap(),
            1
        );
        assert_eq!(explicit(&store, BETA, Some("title-a")).await, None);
        assert_eq!(
            list(&store, BETA, &["title-a", "title-b"]).await,
            pairs(&[("title-b", "\"b-upserted\"")])
        );

        // batch_ensure_setting_definitions changes a default.
        assert_eq!(get(&store, GAMMA).await.as_deref(), Some("\"gamma-1\""));
        store
            .batch_ensure_setting_definitions(vec![seed(GAMMA, "\"gamma-2\"", false)])
            .await
            .unwrap();
        assert_eq!(get(&store, GAMMA).await.as_deref(), Some("\"gamma-2\""));

        // batch_upsert_settings_if_not_overridden.
        assert_eq!(
            get(&store, DELTA).await.as_deref(),
            Some("\"delta-default\"")
        );
        store
            .batch_upsert_settings_if_not_overridden(vec![(
                SCOPE.to_string(),
                DELTA.to_string(),
                "\"seeded\"".to_string(),
                "test".to_string(),
            )])
            .await
            .unwrap();
        assert_eq!(get(&store, DELTA).await.as_deref(), Some("\"seeded\""));
    }

    #[tokio::test]
    async fn deleting_keys_for_scope_ids_takes_only_those_rows_across_chunks() {
        let Fixture { store, .. } = fixture().await;
        for title in [
            "title-1",
            "title-2",
            "title-3",
            "title-4",
            "title-5",
            "title-keep",
        ] {
            upsert(&store, ALPHA, Some(title), "\"a\"").await;
            upsert(&store, BETA, Some(title), "\"b\"").await;
        }
        // Another key on a doomed id, and the same keys on a library id.
        upsert(&store, GAMMA, Some("title-1"), "\"other-key\"").await;
        upsert(&store, ALPHA, Some("library-1"), "\"library\"").await;
        // Warm the explicit-rows cache so the delete has to invalidate it.
        assert_eq!(list(&store, ALPHA, &["title-1"]).await.len(), 1);

        let doomed = ["title-1", "title-2", "title-3", "title-4", "title-5"]
            .map(str::to_string)
            .to_vec();
        // Two ids per statement, so five ids span three chunks.
        let deleted = store
            .delete_values_for_keys_and_scope_ids_in_chunks(SCOPE, &[ALPHA, BETA], &doomed, 2)
            .await
            .unwrap();
        assert_eq!(deleted, 10);

        for title in &doomed {
            assert_eq!(explicit(&store, ALPHA, Some(title)).await, None);
            assert_eq!(explicit(&store, BETA, Some(title)).await, None);
        }
        assert_eq!(
            list(&store, ALPHA, &["title-1", "title-2"]).await,
            pairs(&[])
        );
        assert_eq!(
            explicit(&store, ALPHA, Some("title-keep")).await.as_deref(),
            Some("\"a\"")
        );
        assert_eq!(
            explicit(&store, BETA, Some("title-keep")).await.as_deref(),
            Some("\"b\"")
        );
        assert_eq!(
            explicit(&store, GAMMA, Some("title-1")).await.as_deref(),
            Some("\"other-key\"")
        );
        assert_eq!(
            explicit(&store, ALPHA, Some("library-1")).await.as_deref(),
            Some("\"library\"")
        );
        assert_eq!(
            SettingsRepository::list_explicit_setting_json_values(&store, SCOPE, ALPHA)
                .await
                .unwrap()
                .map(|mut rows| {
                    rows.sort();
                    rows
                }),
            Some(vec![
                ("library-1".to_string(), "\"library\"".to_string()),
                ("title-keep".to_string(), "\"a\"".to_string()),
            ])
        );

        // The bind-budget entry point takes the same rows.
        assert_eq!(
            SettingsRepository::delete_values_for_keys_and_scope_ids(
                &store,
                SCOPE,
                &[ALPHA, BETA],
                &["title-keep".to_string()],
            )
            .await
            .unwrap(),
            2
        );
    }

    #[tokio::test]
    async fn a_write_to_one_key_leaves_other_keys_cached() {
        // Background jobs write cursor keys constantly; that must not flush
        // the hot keys everything else reads.
        let Fixture { store, pool, .. } = fixture().await;
        upsert(&store, ALPHA, None, "\"one\"").await;
        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"one\""));
        write_behind(&pool, ALPHA, None, "\"behind\"").await;

        upsert(&store, BETA, None, "\"cursor\"").await;
        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"one\""));
        assert_eq!(get(&store, BETA).await.as_deref(), Some("\"cursor\""));
    }

    #[tokio::test]
    async fn a_point_read_that_raced_a_write_does_not_cache_what_it_read() {
        let Fixture { store, .. } = fixture().await;
        upsert(&store, ALPHA, None, "\"before\"").await;

        let pause = store.cache.with_defaults.arm_fill_pause();
        let reader = tokio::spawn({
            let store = store.clone();
            async move { store.get_setting_json(SCOPE, ALPHA, None).await }
        });
        // The reader has read "before" and is parked before its fill.
        pause.reached.await.expect("reader reached its fill");
        upsert(&store, ALPHA, None, "\"after\"").await;
        pause.release.send(()).expect("reader is waiting");
        assert_eq!(
            reader.await.unwrap().unwrap().as_deref(),
            Some("\"before\"")
        );

        assert_eq!(store.cache.with_defaults.len(), 0);
        assert_eq!(get(&store, ALPHA).await.as_deref(), Some("\"after\""));
    }

    #[tokio::test]
    async fn an_explicit_read_that_raced_a_write_does_not_cache_what_it_read() {
        let Fixture { store, .. } = fixture().await;
        upsert(&store, BETA, Some("title-a"), "\"before\"").await;

        let pause = store.cache.explicit.arm_fill_pause();
        let reader = tokio::spawn({
            let store = store.clone();
            async move {
                store
                    .list_setting_json_explicit_for_scope_ids(SCOPE, BETA, &["title-a".to_string()])
                    .await
            }
        });
        pause.reached.await.expect("reader reached its fill");
        upsert(&store, BETA, Some("title-a"), "\"after\"").await;
        pause.release.send(()).expect("reader is waiting");
        assert_eq!(
            reader.await.unwrap().unwrap(),
            pairs(&[("title-a", "\"before\"")])
        );

        assert_eq!(store.cache.explicit.len(), 0);
        assert_eq!(
            explicit(&store, BETA, Some("title-a")).await.as_deref(),
            Some("\"after\"")
        );
    }

    #[tokio::test]
    async fn changing_the_encryption_key_drops_values_decrypted_under_the_old_key() {
        let Fixture { store, key, .. } = fixture().await;
        *key.write().unwrap() = Some(EncryptionKey::generate());
        upsert(&store, SECRET, None, "\"hunter-fixture\"").await;
        assert_eq!(
            get(&store, SECRET).await.as_deref(),
            Some("\"hunter-fixture\"")
        );
        assert_eq!(
            explicit(&store, SECRET, None).await.as_deref(),
            Some("\"hunter-fixture\"")
        );

        // Without the key the stored ciphertext comes back, not the plaintext
        // cached under the old key.
        *key.write().unwrap() = None;
        let point = get(&store, SECRET).await.expect("stored value");
        assert_ne!(point, "\"hunter-fixture\"");
        assert!(is_encrypted(&point), "{point}");
        let explicit_value = explicit(&store, SECRET, None).await.expect("stored value");
        assert!(is_encrypted(&explicit_value), "{explicit_value}");
    }

    #[tokio::test]
    async fn an_undecodable_row_fails_only_the_reads_that_touch_it() {
        let Fixture { store, pool, key } = fixture().await;
        let current = EncryptionKey::generate();
        *key.write().unwrap() = Some(current);
        upsert(&store, SECRET, Some("title-a"), "\"a-secret\"").await;
        upsert(&store, SECRET, Some("title-b"), "\"b-secret\"").await;
        // title-b now holds a value encrypted under some other key.
        let foreign = encrypt_value(&EncryptionKey::generate(), "\"b-foreign\"").unwrap();
        write_behind(
            &pool,
            SECRET,
            Some("title-b"),
            &serde_json::to_string(&foreign).unwrap(),
        )
        .await;
        store.invalidate_cache();

        assert_eq!(
            explicit(&store, SECRET, Some("title-a")).await.as_deref(),
            Some("\"a-secret\"")
        );
        assert_eq!(
            list(&store, SECRET, &["title-a"]).await,
            pairs(&[("title-a", "\"a-secret\"")])
        );
        assert!(
            store
                .get_setting_json_explicit(SCOPE, SECRET, Some("title-b".to_string()))
                .await
                .is_err()
        );
        assert!(
            store
                .list_setting_json_explicit_for_scope_ids(SCOPE, SECRET, &["title-b".to_string()])
                .await
                .is_err()
        );
        assert_eq!(store.cache.explicit.len(), 0);
    }

    #[tokio::test]
    async fn blank_scope_or_key_still_reports_the_validation_error() {
        let Fixture { store, .. } = fixture().await;
        assert!(store.get_setting_json(" ", ALPHA, None).await.is_err());
        assert!(
            store
                .get_setting_json_explicit(SCOPE, " ", None)
                .await
                .is_err()
        );
        assert!(
            store
                .list_setting_json_explicit_for_scope_ids(SCOPE, "", &["title-a".to_string()])
                .await
                .is_err()
        );
    }
}
