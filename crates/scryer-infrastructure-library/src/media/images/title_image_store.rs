use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, SqlTx, StoreDatastore};
use crate::workflow::stores::{
    PreparedDomainEvent, append_prepared_domain_event_tx, prepare_domain_event,
};
use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, TitleArtworkCatalog, TitleArtworkRecord, TitleArtworkResolution,
    TitleImageBlob, TitleImageKind, TitleImageRepository, TitleImageSourceResult,
    TitleImageSyncTask, TitleImageUpsert, TitleImageVariantRecord, TitleImageVariantSpec,
};
use scryer_domain::{Id, NewDomainEvent};
use std::sync::Arc;

use super::{normalize_title_image_source_url, title_artwork_store, title_image_blob_digest};

#[derive(Clone)]
pub struct TitleImageStore {
    datastore: StoreDatastore,
}

impl TitleImageStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl TitleImageRepository for TitleImageStore {
    async fn list_title_image_refresh_work(
        &self,
        limit: usize,
        skipped: &[TitleImageSyncTask],
    ) -> AppResult<Vec<TitleImageSyncTask>> {
        list_prioritized_refresh_work(&self.datastore, limit, skipped).await
    }

    async fn clear_title_image_cache(&self) -> AppResult<()> {
        SqlRuntime::run_in_transaction(&self.datastore, "clear_title_image_cache", move |tx| {
            Box::pin(async move { clear_title_image_cache_tx(tx).await })
        })
        .await
    }

    async fn upsert_title_image_source_result(
        &self,
        title_id: &str,
        result: TitleImageSourceResult,
        event: Option<NewDomainEvent>,
    ) -> AppResult<TitleImageUpsert> {
        let title_id = title_id.to_string();
        // Serialized and compressed here so the transaction only binds it.
        let event = event
            .as_ref()
            .map(prepare_domain_event)
            .transpose()?
            .map(Arc::new);
        // One copy of the image files, shared by every attempt.
        let result = Arc::new(result);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "upsert_title_image_source_result",
            move |tx| {
                let title_id = title_id.clone();
                let result = Arc::clone(&result);
                let event = event.clone();
                Box::pin(async move {
                    upsert_title_image_source_result_tx(tx, &title_id, &result, event.as_deref())
                        .await
                })
            },
        )
        .await
    }

    async fn get_title_image_blob(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        variant_key: &str,
    ) -> AppResult<Option<TitleImageBlob>> {
        fetch_title_image_blob(self.datastore.read_exec(), title_id, kind, variant_key).await
    }

    async fn get_title_image_blob_for_source(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        variant_key: &str,
        source_url: &str,
    ) -> AppResult<Option<TitleImageBlob>> {
        // Stored sources are normalized; an address that does not normalize
        // was never stored.
        let Ok(source_url) = normalize_title_image_source_url(source_url) else {
            return Ok(None);
        };
        fetch_optional_blob(
            self.datastore.read_exec(),
            "SELECT tib.format, tib.digest, tib.bytes
             FROM title_image_variants tiv
             INNER JOIN title_images ti ON ti.id = tiv.title_image_id
             INNER JOIN title_image_blobs tib ON tib.digest = tiv.blob_digest
             WHERE ti.title_id = {} AND ti.kind = {} AND tiv.variant_key = {}
               AND ti.source_url = {}",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(kind.as_str().to_string()),
                SqlArg::Text(variant_key.to_string()),
                SqlArg::Text(source_url),
            ],
        )
        .await
    }

    async fn list_title_artworks(
        &self,
        title_id: &str,
        kind: TitleImageKind,
    ) -> AppResult<TitleArtworkCatalog> {
        title_artwork_store::list_title_artworks(self.datastore.read_exec(), title_id, kind).await
    }

    async fn has_title_artwork_choice(
        &self,
        title_id: &str,
        kind: TitleImageKind,
    ) -> AppResult<bool> {
        title_artwork_store::has_title_artwork_choice(self.datastore.read_exec(), title_id, kind)
            .await
    }

    async fn get_title_artwork(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        artwork_id: &str,
    ) -> AppResult<Option<TitleArtworkRecord>> {
        title_artwork_store::get_title_artwork(
            self.datastore.read_exec(),
            title_id,
            kind,
            artwork_id,
        )
        .await
    }

    async fn choose_title_artwork(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        artwork_id: &str,
        chosen_by: Option<String>,
        adopted: TitleImageSourceResult,
        event: NewDomainEvent,
    ) -> AppResult<TitleArtworkResolution> {
        let title_id = title_id.to_string();
        let artwork_id = artwork_id.to_string();
        let event = Arc::new(prepare_domain_event(&event)?);
        // One copy of the image files, shared by every attempt.
        let adopted = Arc::new(adopted);
        SqlRuntime::run_in_transaction(&self.datastore, "choose_title_artwork", move |tx| {
            let title_id = title_id.clone();
            let artwork_id = artwork_id.clone();
            let chosen_by = chosen_by.clone();
            let adopted = Arc::clone(&adopted);
            let event = event.clone();
            Box::pin(async move {
                title_artwork_store::lock_title_row_tx(tx, &title_id).await?;
                if !title_artwork_store::save_title_artwork_choice_tx(
                    tx,
                    &title_id,
                    kind,
                    &artwork_id,
                    chosen_by,
                )
                .await?
                {
                    return Err(AppError::not_found_reason(
                        scryer_application::error_reasons::catalog::TITLE_ARTWORK_NOT_FOUND,
                        format!("title artwork {artwork_id}"),
                    ));
                }
                let resolution = resolve_one_tx(tx, &title_id, kind).await?;
                // The chosen artwork is not gone now, so the title presents
                // its address and the image is stored.
                let _stored =
                    upsert_title_image_source_result_tx(tx, &title_id, &adopted, Some(&event))
                        .await?;
                Ok(resolution)
            })
        })
        .await
    }

    async fn clear_title_artwork_choice(
        &self,
        title_id: &str,
        kind: TitleImageKind,
    ) -> AppResult<TitleArtworkResolution> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "clear_title_artwork_choice", move |tx| {
            let title_id = title_id.clone();
            Box::pin(async move {
                title_artwork_store::lock_title_row_tx(tx, &title_id).await?;
                title_artwork_store::delete_title_artwork_choice_tx(tx, &title_id, kind).await?;
                resolve_one_tx(tx, &title_id, kind).await
            })
        })
        .await
    }

    async fn mark_title_artwork_unavailable(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        url: &str,
    ) -> AppResult<Option<TitleArtworkResolution>> {
        // Most reports name an artwork already marked or not stored; they
        // take no write transaction.
        if !title_artwork_store::title_artwork_markable(
            self.datastore.read_exec(),
            title_id,
            kind,
            url,
        )
        .await?
        {
            return Ok(None);
        }
        let title_id = title_id.to_string();
        let url = url.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "mark_title_artwork_unavailable",
            move |tx| {
                let title_id = title_id.clone();
                let url = url.clone();
                Box::pin(async move {
                    title_artwork_store::lock_title_row_tx(tx, &title_id).await?;
                    if !title_artwork_store::mark_title_artwork_unavailable_tx(
                        tx, &title_id, kind, &url,
                    )
                    .await?
                    {
                        return Ok(None);
                    }
                    resolve_one_tx(tx, &title_id, kind).await.map(Some)
                })
            },
        )
        .await
    }
}

/// Resolve one title's address of one kind from its stored artworks alone.
async fn resolve_one_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    kind: TitleImageKind,
) -> AppResult<TitleArtworkResolution> {
    title_artwork_store::resolve_title_artwork_tx(
        tx,
        &[title_artwork_store::TitleArtworkResolveRequest {
            title_id,
            kind,
            fallback: None,
        }],
    )
    .await?
    .pop()
    .map(|(_, resolution)| resolution)
    .ok_or_else(|| {
        AppError::not_found_reason(
            scryer_application::error_reasons::catalog::TITLE_NOT_FOUND,
            format!("title {title_id}"),
        )
    })
}

const IMAGE_REFRESH_PRIORITIES: &[(TitleImageKind, &str, u32)] =
    scryer_application::TITLE_IMAGE_VARIANTS;

async fn list_prioritized_refresh_work(
    datastore: &StoreDatastore,
    limit: usize,
    skipped: &[TitleImageSyncTask],
) -> AppResult<Vec<TitleImageSyncTask>> {
    for &(kind, variant_key, _) in IMAGE_REFRESH_PRIORITIES {
        // The skipped rows are excluded client-side so the SQL text stays identical
        // across iterations and keeps its place in the statement cache. Over-fetching
        // by the number of skipped rows for this kind leaves the same first `limit`
        // survivors the interpolated `AND NOT (...)` clauses used to produce.
        let skipped_for_kind = skipped.iter().filter(|task| task.kind == kind).count();
        let (sql, args) =
            build_variant_refresh_sql(kind, variant_key, limit.saturating_add(skipped_for_kind));
        let candidates = fetch_refresh_candidates(datastore.read_exec(), &sql, &args, kind).await?;
        let candidates = retain_unskipped(candidates, skipped, limit);
        let mut tasks = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            let variants = missing_variant_specs(
                datastore.read_exec(),
                candidate.kind,
                &candidate.title_id,
                &candidate.source_url,
                candidate.cached_source_url.as_deref(),
            )
            .await?;
            if !variants.is_empty() {
                tasks.push(TitleImageSyncTask {
                    title_id: candidate.title_id,
                    kind: candidate.kind,
                    source_url: candidate.source_url,
                    variants,
                });
            }
        }
        if !tasks.is_empty() {
            return Ok(tasks);
        }
    }
    Ok(Vec::new())
}

/// Drops the rows the caller already deferred, preserving the query's order, then
/// truncates to the caller's real limit.
fn retain_unskipped(
    candidates: Vec<RefreshCandidate>,
    skipped: &[TitleImageSyncTask],
    limit: usize,
) -> Vec<RefreshCandidate> {
    candidates
        .into_iter()
        .filter(|candidate| {
            !skipped.iter().any(|task| {
                task.kind == candidate.kind
                    && task.title_id == candidate.title_id
                    && task.source_url == candidate.source_url
            })
        })
        .take(limit)
        .collect()
}

fn build_variant_refresh_sql(
    kind: TitleImageKind,
    variant_key: &str,
    limit: usize,
) -> (String, Vec<SqlArg>) {
    let source_col = match kind {
        TitleImageKind::Poster => "poster_url",
        TitleImageKind::Fanart => "background_url",
    };

    let sql = format!(
        "SELECT t.id AS title_id, t.{source_col} AS source_url, ti.source_url AS cached_source_url
         FROM titles t
         LEFT JOIN title_images ti
           ON ti.title_id = t.id
          AND ti.kind = {{}}
         LEFT JOIN title_image_variants pv
           ON pv.title_image_id = ti.id
          AND pv.variant_key = {{}}
         WHERE NULLIF(TRIM(t.{source_col}), '') IS NOT NULL
           AND TRIM(t.{source_col}) NOT LIKE {{}}
           AND (
                ti.id IS NULL
                OR ti.source_url <> t.{source_col}
                OR pv.id IS NULL
           )
         ORDER BY t.created_at ASC
         LIMIT {{}}"
    );

    let args = vec![
        SqlArg::Text(kind.as_str().to_string()),
        SqlArg::Text(variant_key.to_string()),
        SqlArg::Text(local_title_image_route_pattern().to_string()),
        SqlArg::I64(limit as i64),
    ];
    (sql, args)
}

fn local_title_image_route_pattern() -> &'static str {
    "/images/titles/%"
}

async fn fetch_refresh_tasks(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
    kind: TitleImageKind,
) -> AppResult<Vec<RefreshCandidate>> {
    SqlRuntime::fetch_all(exec, sql, args)
        .await?
        .into_iter()
        .map(|row| {
            Ok(RefreshCandidate {
                title_id: row.text("title_id")?,
                kind,
                source_url: row.text("source_url")?,
                cached_source_url: row.opt_text("cached_source_url")?,
            })
        })
        .collect()
}

async fn fetch_refresh_candidates(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
    kind: TitleImageKind,
) -> AppResult<Vec<RefreshCandidate>> {
    fetch_refresh_tasks(exec, sql, args, kind).await
}

#[derive(Clone, Debug)]
struct RefreshCandidate {
    title_id: String,
    kind: TitleImageKind,
    source_url: String,
    cached_source_url: Option<String>,
}

fn variant_specs_for_kind(kind: TitleImageKind) -> Vec<TitleImageVariantSpec> {
    scryer_application::title_image_variant_specs(kind)
}

async fn missing_variant_specs(
    exec: SqlExec<'_, '_>,
    kind: TitleImageKind,
    title_id: &str,
    source_url: &str,
    cached_source_url: Option<&str>,
) -> AppResult<Vec<TitleImageVariantSpec>> {
    // The selection query already carried `title_images.source_url` for this
    // (title, kind). When it is absent or stale every spec is missing regardless of
    // which variant rows exist, so the per-candidate round trip buys nothing.
    let normalized_source = normalize_title_image_source_url(source_url)?;
    let normalized_cached = cached_source_url
        .map(normalize_title_image_source_url)
        .transpose()?;
    if normalized_cached
        .as_deref()
        .is_none_or(|cached| cached != normalized_source)
    {
        return Ok(variant_specs_for_kind(kind));
    }

    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT ti.source_url, tiv.variant_key
           FROM title_images ti
           LEFT JOIN title_image_variants tiv ON tiv.title_image_id = ti.id
          WHERE ti.title_id = {} AND ti.kind = {}",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(kind.as_str().to_string()),
        ],
    )
    .await?;
    let stored_source = rows.first().map(|row| row.text("source_url")).transpose()?;
    let normalized_stored_source = stored_source
        .as_deref()
        .map(normalize_title_image_source_url)
        .transpose()?;
    let source_changed = normalized_stored_source
        .as_deref()
        .is_none_or(|stored_source| stored_source != normalized_source);
    let existing_keys = rows
        .iter()
        .filter_map(|row| row.opt_text("variant_key").transpose())
        .collect::<AppResult<std::collections::HashSet<_>>>()?;

    Ok(variant_specs_for_kind(kind)
        .into_iter()
        .filter(|spec| source_changed || !existing_keys.contains(spec.variant_key.as_str()))
        .collect())
}

async fn clear_title_image_cache_tx(tx: &mut SqlTx<'_>) -> AppResult<()> {
    for kind in [TitleImageKind::Poster, TitleImageKind::Fanart] {
        repair_local_title_image_source_tx(tx, kind).await?;
        clear_unrecoverable_local_title_image_source_tx(tx, kind).await?;
    }

    SqlRuntime::execute(SqlExec::Tx(tx), "DELETE FROM title_image_variants", &[]).await?;
    SqlRuntime::execute(SqlExec::Tx(tx), "DELETE FROM title_image_blobs", &[]).await?;
    SqlRuntime::execute(SqlExec::Tx(tx), "DELETE FROM title_images", &[]).await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE titles
            SET poster_local_path = NULL,
                background_local_path = NULL
          WHERE poster_local_path IS NOT NULL
             OR background_local_path IS NOT NULL",
        &[],
    )
    .await?;

    Ok(())
}

pub(super) fn title_image_source_columns(kind: TitleImageKind) -> (&'static str, &'static str) {
    match kind {
        TitleImageKind::Poster => ("poster_url", "poster_local_path"),
        TitleImageKind::Fanart => ("background_url", "background_local_path"),
    }
}

async fn repair_local_title_image_source_tx(
    tx: &mut SqlTx<'_>,
    kind: TitleImageKind,
) -> AppResult<()> {
    let (source_col, _) = title_image_source_columns(kind);
    let sql = format!(
        "UPDATE titles
            SET {source_col} = (
                SELECT ti.source_url
                  FROM title_images ti
                 WHERE ti.title_id = titles.id
                   AND ti.kind = {{}}
                   AND NULLIF(TRIM(ti.source_url), '') IS NOT NULL
                   AND TRIM(ti.source_url) NOT LIKE {{}}
                 LIMIT 1
            )
          WHERE TRIM(COALESCE({source_col}, '')) LIKE {{}}
            AND EXISTS (
                SELECT 1
                  FROM title_images ti
                 WHERE ti.title_id = titles.id
                   AND ti.kind = {{}}
                   AND NULLIF(TRIM(ti.source_url), '') IS NOT NULL
                   AND TRIM(ti.source_url) NOT LIKE {{}}
            )"
    );
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &sql,
        &[
            SqlArg::Text(kind.as_str().to_string()),
            SqlArg::Text(local_title_image_route_pattern().to_string()),
            SqlArg::Text(local_title_image_route_pattern().to_string()),
            SqlArg::Text(kind.as_str().to_string()),
            SqlArg::Text(local_title_image_route_pattern().to_string()),
        ],
    )
    .await?;
    Ok(())
}

async fn clear_unrecoverable_local_title_image_source_tx(
    tx: &mut SqlTx<'_>,
    kind: TitleImageKind,
) -> AppResult<()> {
    let (source_col, _) = title_image_source_columns(kind);
    let sql = format!(
        "UPDATE titles
            SET {source_col} = NULL,
                metadata_fetched_at = NULL,
                metadata_hydration_next_attempt_at = {{}},
                metadata_hydration_attempt_count = 0
          WHERE TRIM(COALESCE({source_col}, '')) LIKE {{}}"
    );
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &sql,
        &[
            SqlArg::Timestamp(Utc::now()),
            SqlArg::Text(local_title_image_route_pattern().to_string()),
        ],
    )
    .await?;
    Ok(())
}

pub(super) async fn upsert_title_image_source_result_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    result: &TitleImageSourceResult,
    event: Option<&PreparedDomainEvent>,
) -> AppResult<TitleImageUpsert> {
    let now = Utc::now();
    let (remote_source_column, _) = title_image_source_columns(result.kind);
    let current_source_sql =
        format!("SELECT {remote_source_column} AS source_url FROM titles WHERE id = {{}}");
    let current_source = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &current_source_sql,
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?
    .ok_or_else(|| {
        AppError::not_found_reason(
            scryer_application::error_reasons::catalog::TITLE_NOT_FOUND,
            format!("title {title_id}"),
        )
    })?
    .opt_text("source_url")?;
    let Some(current_source) = current_source else {
        return Ok(TitleImageUpsert::superseded());
    };
    let normalized_current_source = normalize_title_image_source_url(&current_source)?;
    let normalized_requested_source =
        normalize_title_image_source_url(&result.requested_source_url)?;
    let normalized_result_source = normalize_title_image_source_url(&result.source_url)?;
    if normalized_requested_source != normalized_result_source {
        return Err(AppError::Repository(
            "processed title image source does not match the requested source".to_string(),
        ));
    }
    if normalized_current_source != normalized_requested_source {
        return Ok(TitleImageUpsert::superseded());
    }

    let canonicalize_source_sql = format!(
        "UPDATE titles SET {remote_source_column} = {{}} WHERE id = {{}} AND {remote_source_column} = {{}} RETURNING id"
    );
    let canonicalized = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &canonicalize_source_sql,
        &[
            SqlArg::Text(normalized_result_source),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(current_source),
        ],
    )
    .await?;
    if canonicalized.is_none() {
        return Ok(TitleImageUpsert::superseded());
    }

    let existing = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id, source_url, source_etag FROM title_images WHERE title_id = {} AND kind = {}",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(result.kind.as_str().to_string()),
        ],
    )
    .await?
    .map(|row| {
        Ok::<_, AppError>((
            row.text("id")?,
            row.text("source_url")?,
            row.opt_text("source_etag")?,
        ))
    })
    .transpose()?;
    let source_changed = existing
        .as_ref()
        .is_some_and(|(_, source_url, _)| source_url != &result.source_url);
    // The image Scryer presents changes with its address or its bytes; the
    // first stored image is a change too.
    let presented_changed = existing.as_ref().is_none_or(|(_, source_url, etag)| {
        source_url != &result.source_url || etag != &result.source_etag
    });
    let image_id = match tx {
        SqlTx::Sqlite(_) => upsert_title_image_sqlite_tx(tx, title_id, result, now).await?,
        SqlTx::Postgres(_) => upsert_title_image_postgres_tx(tx, title_id, result, now).await?,
    };

    if source_changed {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "DELETE FROM title_image_variants WHERE title_image_id = {}",
            &[SqlArg::Text(image_id.clone())],
        )
        .await?;
    }

    for variant in &result.variants {
        upsert_title_image_blob_tx(tx, variant, now).await?;
        upsert_title_image_variant_tx(tx, &image_id, variant, now).await?;
    }

    if let Some(local_path) = preferred_local_variant_path(title_id, result.kind, &result.variants)
    {
        update_title_local_image_path_tx(tx, title_id, result.kind, local_path).await?;
    }

    let event = match event {
        Some(event) if presented_changed => Some(append_prepared_domain_event_tx(tx, event).await?),
        _ => None,
    };
    Ok(TitleImageUpsert::stored(event))
}

fn preferred_local_variant_path(
    title_id: &str,
    kind: TitleImageKind,
    variants: &[TitleImageVariantRecord],
) -> Option<String> {
    let preferred_key = match kind {
        TitleImageKind::Poster => "w250",
        TitleImageKind::Fanart => "w1280",
    };
    variants
        .iter()
        .find(|variant| variant.variant_key == preferred_key)
        .map(|variant| {
            super::synthesize_local_title_image_url(
                "",
                title_id,
                kind,
                &variant.variant_key,
                &variant.digest,
            )
        })
}

async fn upsert_title_image_blob_tx(
    tx: &mut SqlTx<'_>,
    variant: &TitleImageVariantRecord,
    now: chrono::DateTime<Utc>,
) -> AppResult<()> {
    let computed_digest = title_image_blob_digest(&variant.bytes);
    if variant.digest != computed_digest {
        return Err(AppError::Repository(format!(
            "title image variant {} supplied digest {} but bytes hash to {}",
            variant.variant_key, variant.digest, computed_digest
        )));
    }

    let inserted = SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO title_image_blobs (
            digest, format, width, height, bytes, created_at, updated_at
         ) VALUES ({}, {}, {}, {}, {}, {}, {})
         ON CONFLICT (digest) DO NOTHING",
        &[
            SqlArg::Text(variant.digest.clone()),
            SqlArg::Text(variant.format.clone()),
            SqlArg::I32(variant.width),
            SqlArg::I32(variant.height),
            SqlArg::OptBytes(Some(variant.bytes.clone())),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    if inserted > 0 {
        // Our own row landed: the digest collision check below only has something to
        // say when an existing row won the conflict.
        return Ok(());
    }

    let stored = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT format, width, height, bytes FROM title_image_blobs WHERE digest = {}",
        &[SqlArg::Text(variant.digest.clone())],
    )
    .await?
    .ok_or_else(|| {
        AppError::Repository(format!(
            "title image blob {} was not persisted",
            variant.digest
        ))
    })?;
    let stored_bytes = stored
        .opt_bytes("bytes")?
        .ok_or_else(|| AppError::Repository("title image blob missing bytes".into()))?;
    if stored.text("format")? != variant.format
        || stored.i32("width")? != variant.width
        || stored.i32("height")? != variant.height
        || stored_bytes != variant.bytes
    {
        return Err(AppError::Repository(format!(
            "title image blob {} conflicts with existing content",
            variant.digest
        )));
    }
    Ok(())
}

async fn upsert_title_image_variant_tx(
    tx: &mut SqlTx<'_>,
    image_id: &str,
    variant: &TitleImageVariantRecord,
    now: chrono::DateTime<Utc>,
) -> AppResult<()> {
    let variant_id = Id::new().0;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO title_image_variants (
            id, title_image_id, variant_key, blob_digest, created_at, updated_at
         ) VALUES ({}, {}, {}, {}, {}, {})
         ON CONFLICT (title_image_id, variant_key) DO UPDATE SET
            blob_digest = excluded.blob_digest,
            updated_at = excluded.updated_at",
        &[
            SqlArg::Text(variant_id),
            SqlArg::Text(image_id.to_string()),
            SqlArg::Text(variant.variant_key.clone()),
            SqlArg::Text(variant.digest.clone()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    Ok(())
}

async fn update_title_local_image_path_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    kind: TitleImageKind,
    local_path: String,
) -> AppResult<()> {
    let local_path_column = match kind {
        TitleImageKind::Poster => "poster_local_path",
        TitleImageKind::Fanart => "background_local_path",
    };
    let update_title_sql = format!("UPDATE titles SET {local_path_column} = {{}} WHERE id = {{}}");
    let rows = SqlRuntime::execute(
        SqlExec::Tx(tx),
        &update_title_sql,
        &[SqlArg::Text(local_path), SqlArg::Text(title_id.to_string())],
    )
    .await?;
    if rows == 0 {
        return Err(AppError::not_found_reason(
            scryer_application::error_reasons::catalog::TITLE_NOT_FOUND,
            format!("title {title_id}"),
        ));
    }
    Ok(())
}

async fn upsert_title_image_sqlite_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    result: &TitleImageSourceResult,
    now: chrono::DateTime<Utc>,
) -> AppResult<String> {
    let existing = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM title_images WHERE title_id = {} AND kind = {}",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(result.kind.as_str().to_string()),
        ],
    )
    .await?
    .map(|row| row.text("id"))
    .transpose()?;

    if let Some(image_id) = existing {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "UPDATE title_images SET
                source_url = {},
                source_etag = {},
                source_last_modified = {},
                source_format = {},
                source_width = {},
                source_height = {},
                updated_at = {}
             WHERE id = {}",
            &title_image_update_args(&image_id, result, now),
        )
        .await?;
        Ok(image_id)
    } else {
        let image_id = Id::new().0;
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO title_images (
                id, title_id, provider, provider_image_id, kind, source_url, source_etag,
                source_last_modified, source_format, source_width, source_height,
                created_at, updated_at
            ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            &title_image_insert_args(&image_id, title_id, result, now),
        )
        .await?;
        Ok(image_id)
    }
}

async fn upsert_title_image_postgres_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    result: &TitleImageSourceResult,
    now: chrono::DateTime<Utc>,
) -> AppResult<String> {
    let image_id = Id::new().0;
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "INSERT INTO title_images (
            id, title_id, provider, provider_image_id, kind, source_url, source_etag,
            source_last_modified, source_format, source_width, source_height,
            created_at, updated_at
         ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
         ON CONFLICT (title_id, kind) DO UPDATE SET
            source_url = excluded.source_url,
            source_etag = excluded.source_etag,
            source_last_modified = excluded.source_last_modified,
            source_format = excluded.source_format,
            source_width = excluded.source_width,
            source_height = excluded.source_height,
            updated_at = excluded.updated_at
         RETURNING id",
        &title_image_insert_args(&image_id, title_id, result, now),
    )
    .await?
    .ok_or_else(|| AppError::Repository("failed to upsert title image".into()))?;
    row.text("id")
}

fn title_image_insert_args(
    image_id: &str,
    title_id: &str,
    result: &TitleImageSourceResult,
    now: chrono::DateTime<Utc>,
) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(image_id.to_string()),
        SqlArg::Text(title_id.to_string()),
        SqlArg::Text("tvdb".to_string()),
        SqlArg::OptText(None),
        SqlArg::Text(result.kind.as_str().to_string()),
        SqlArg::Text(result.source_url.clone()),
        SqlArg::OptText(result.source_etag.clone()),
        SqlArg::OptText(result.source_last_modified.clone()),
        SqlArg::Text(result.source_format.clone()),
        SqlArg::I32(result.source_width),
        SqlArg::I32(result.source_height),
        SqlArg::Timestamp(now),
        SqlArg::Timestamp(now),
    ]
}

fn title_image_update_args(
    image_id: &str,
    result: &TitleImageSourceResult,
    now: chrono::DateTime<Utc>,
) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(result.source_url.clone()),
        SqlArg::OptText(result.source_etag.clone()),
        SqlArg::OptText(result.source_last_modified.clone()),
        SqlArg::Text(result.source_format.clone()),
        SqlArg::I32(result.source_width),
        SqlArg::I32(result.source_height),
        SqlArg::Timestamp(now),
        SqlArg::Text(image_id.to_string()),
    ]
}

async fn fetch_title_image_blob(
    exec: SqlExec<'_, '_>,
    title_id: &str,
    kind: TitleImageKind,
    variant_key: &str,
) -> AppResult<Option<TitleImageBlob>> {
    fetch_optional_blob(
        exec,
        "SELECT tib.format, tib.digest, tib.bytes
         FROM title_image_variants tiv
         INNER JOIN title_images ti ON ti.id = tiv.title_image_id
         INNER JOIN title_image_blobs tib ON tib.digest = tiv.blob_digest
         WHERE ti.title_id = {} AND ti.kind = {} AND tiv.variant_key = {}",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(kind.as_str().to_string()),
            SqlArg::Text(variant_key.to_string()),
        ],
    )
    .await
}

async fn fetch_optional_blob(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Option<TitleImageBlob>> {
    SqlRuntime::fetch_optional(exec, sql, args)
        .await?
        .map(|row| {
            Ok(TitleImageBlob {
                content_type: crate::title_images::content_type_for_format(row.text("format")?),
                etag: row.text("digest")?,
                bytes: row
                    .opt_bytes("bytes")?
                    .ok_or_else(|| AppError::Repository("title image blob missing bytes".into()))?,
            })
        })
        .transpose()
}

#[cfg(test)]
mod refresh_selection_tests {
    use super::*;
    use std::assert_matches;

    fn candidate(title_id: &str, kind: TitleImageKind, source_url: &str) -> RefreshCandidate {
        RefreshCandidate {
            title_id: title_id.to_string(),
            kind,
            source_url: source_url.to_string(),
            cached_source_url: None,
        }
    }

    fn task(title_id: &str, kind: TitleImageKind, source_url: &str) -> TitleImageSyncTask {
        TitleImageSyncTask {
            title_id: title_id.to_string(),
            kind,
            source_url: source_url.to_string(),
            variants: Vec::new(),
        }
    }

    #[test]
    fn refresh_sql_text_does_not_depend_on_limit_or_skipped_rows() {
        let (small, _) = build_variant_refresh_sql(TitleImageKind::Poster, "w250", 4);
        let (large, _) = build_variant_refresh_sql(TitleImageKind::Poster, "w250", 128);
        assert_eq!(small, large);
        assert!(!small.contains("AND NOT ("));
    }

    #[test]
    fn refresh_sql_binds_every_value_it_filters_on() {
        let (sql, args) = build_variant_refresh_sql(TitleImageKind::Fanart, "w1280", 64);
        assert_eq!(sql.matches("{}").count(), args.len());
        assert_matches!(args.last(), Some(SqlArg::I64(64)));
    }

    #[test]
    fn skipped_rows_are_dropped_in_query_order_and_truncated_to_the_limit() {
        let candidates = vec![
            candidate("a", TitleImageKind::Poster, "https://img/a.jpg"),
            candidate("b", TitleImageKind::Poster, "https://img/b.jpg"),
            candidate("c", TitleImageKind::Poster, "https://img/c.jpg"),
            candidate("d", TitleImageKind::Poster, "https://img/d.jpg"),
        ];
        let skipped = vec![task("b", TitleImageKind::Poster, "https://img/b.jpg")];
        let kept = retain_unskipped(candidates, &skipped, 2);
        let ids = kept
            .iter()
            .map(|candidate| candidate.title_id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["a", "c"]);
    }

    #[test]
    fn skipped_rows_only_match_their_own_kind_and_source_url() {
        let candidates = vec![
            candidate("a", TitleImageKind::Poster, "https://img/a.jpg"),
            candidate("b", TitleImageKind::Poster, "https://img/b.jpg"),
        ];
        let skipped = vec![
            // Same id, different kind.
            task("a", TitleImageKind::Fanart, "https://img/a.jpg"),
            // Same id, but the title's source url has since changed.
            task("b", TitleImageKind::Poster, "https://img/old-b.jpg"),
        ];
        let kept = retain_unskipped(candidates, &skipped, 8);
        assert_eq!(kept.len(), 2);
    }
}
