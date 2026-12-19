//! The artworks the metadata gateway lists for each title, the operator's
//! choice among them, and the one rule that turns both into the title's
//! poster and background addresses.
//!
//! `titles.poster_url` and `titles.background_url` stay the single place
//! every reader takes a title's artwork from. [`resolve_title_artwork_tx`] is
//! the only writer that decides them from the catalog: the chosen artwork
//! while it is not gone, else the best listed artwork that is not gone, else
//! the address the caller hands in (the gateway's own pick), else the title's
//! current address.

use std::collections::{HashMap, HashSet};

use chrono::Utc;
use scryer_application::{
    AppError, AppResult, TITLE_ARTWORK_LIMIT_PER_KIND, TitleArtworkCatalog, TitleArtworkListing,
    TitleArtworkRecord, TitleArtworkResolution, TitleImageKind, title_artwork_id,
};

use super::normalize_title_image_source_url;
use super::title_image_store::title_image_source_columns;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx};

/// Title ids bound per read. Far below either engine's bind limit.
const TITLE_ID_CHUNK: usize = 200;
/// Artwork ids bound per delete.
const ARTWORK_ID_CHUNK: usize = 500;
/// Rows rewritten per `CASE id` update. Each row binds at most thirteen
/// values, far below either engine's bind limit.
const UPDATE_ROWS_PER_STATEMENT: usize = 200;
/// Days a gone mark holds while the gateway still lists the artwork. The
/// gateway checks its own artwork, so a mark this old on an artwork it lists
/// again is cleared and the host is asked again.
const UNAVAILABLE_MARK_EXPIRY_DAYS: i64 = 3;
/// Hours within which only one artwork of a title and kind is marked gone,
/// so a host that refuses everything at once cannot walk a title through its
/// whole list.
const UNAVAILABLE_MARK_SPACING_HOURS: i64 = 24;

const KINDS: [TitleImageKind; 2] = [TitleImageKind::Poster, TitleImageKind::Fanart];

/// One title's artworks as the gateway lists them, with the gateway's rank
/// of each.
pub(crate) struct TitleArtworkReplacement<'a> {
    pub title_id: &'a str,
    pub listings: &'a [TitleArtworkListing],
}

/// A title and kind whose address [`resolve_title_artwork_tx`] decides.
/// `fallback` is the address a title with no stored artworks of the kind
/// takes; `None` keeps the title's current one.
pub(crate) struct TitleArtworkResolveRequest<'a> {
    pub title_id: &'a str,
    pub kind: TitleImageKind,
    pub fallback: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StoredArtworkRow {
    thumbnail_url: Option<String>,
    source: String,
    language: Option<String>,
    width: Option<i32>,
    height: Option<i32>,
    rank: i32,
    listed: bool,
    /// A gone mark older than [`UNAVAILABLE_MARK_EXPIRY_DAYS`].
    expired_mark: bool,
    chosen: bool,
}

#[derive(Clone, Debug)]
struct WantedArtwork {
    id: String,
    title_id: String,
    kind: TitleImageKind,
    url: String,
    thumbnail_url: Option<String>,
    source: String,
    language: Option<String>,
    width: Option<i32>,
    height: Option<i32>,
    rank: i32,
}

fn kind_from_row(row: &SqlRow) -> AppResult<TitleImageKind> {
    let kind = row.text("kind")?;
    TitleImageKind::parse(&kind)
        .ok_or_else(|| AppError::Repository(format!("unknown title artwork kind {kind}")))
}

fn placeholders(count: usize) -> String {
    vec!["{}"; count].join(", ")
}

fn non_empty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// The artworks one title should hold, in stored order: per kind, normalized
/// addresses only, each once, in the gateway's rank order (0 is its pick),
/// renumbered densely from 0 and capped at [`TITLE_ARTWORK_LIMIT_PER_KIND`].
fn wanted_artworks(replacement: &TitleArtworkReplacement<'_>) -> Vec<WantedArtwork> {
    let mut wanted = Vec::new();
    for kind in KINDS {
        let mut listed = replacement
            .listings
            .iter()
            .filter(|listing| listing.kind == kind)
            .filter_map(|listing| {
                normalize_title_image_source_url(&listing.url)
                    .ok()
                    .map(|url| (url, listing))
            })
            .collect::<Vec<_>>();
        // The gateway does not send its list in rank order. A stable sort
        // keeps its order among equal ranks.
        listed.sort_by_key(|(_, listing)| listing.rank);
        let mut seen = HashSet::new();
        for (url, listing) in listed {
            if !seen.insert(url.clone()) {
                continue;
            }
            if seen.len() > TITLE_ARTWORK_LIMIT_PER_KIND {
                break;
            }
            let thumbnail_url = listing
                .thumbnail_url
                .as_deref()
                .and_then(|url| normalize_title_image_source_url(url).ok());
            wanted.push(WantedArtwork {
                id: title_artwork_id(replacement.title_id, kind, &url),
                title_id: replacement.title_id.to_string(),
                kind,
                rank: i32::try_from(seen.len() - 1).unwrap_or(i32::MAX),
                url,
                thumbnail_url,
                source: non_empty(Some(&listing.source)).unwrap_or_else(|| "unknown".to_string()),
                language: non_empty(listing.language.as_deref()),
                width: listing.width.filter(|width| *width > 0),
                height: listing.height.filter(|height| *height > 0),
            });
        }
    }
    wanted
}

/// One stored artwork the gateway lists again whose stored fields differ, or
/// whose gone mark has expired.
struct ArtworkUpdate {
    artwork: WantedArtwork,
    clear_mark: bool,
}

/// `WHEN {} THEN {}` once per row of a `CASE id` expression.
fn case_arms(count: usize) -> String {
    vec!["WHEN {} THEN {}"; count].join(" ")
}

/// Rewrite changed artworks, one statement per chunk of rows.
async fn update_title_artworks_tx(tx: &mut SqlTx<'_>, updates: &[ArtworkUpdate]) -> AppResult<()> {
    for chunk in updates.chunks(UPDATE_ROWS_PER_STATEMENT) {
        let arms = case_arms(chunk.len());
        let cleared = chunk
            .iter()
            .filter(|update| update.clear_mark)
            .map(|update| update.artwork.id.clone())
            .collect::<Vec<_>>();
        let unavailable = if cleared.is_empty() {
            String::new()
        } else {
            format!(
                ",
                    unavailable_at = CASE WHEN id IN ({}) THEN NULL ELSE unavailable_at END",
                placeholders(cleared.len())
            )
        };
        let sql = format!(
            "UPDATE title_artworks
                SET thumbnail_url = CASE id {arms} END,
                    source = CASE id {arms} END,
                    language = CASE id {arms} END,
                    width = CASE id {arms} END,
                    height = CASE id {arms} END,
                    \"rank\" = CASE id {arms} END,
                    listed = {{}}{unavailable}
              WHERE id IN ({})",
            placeholders(chunk.len())
        );
        let mut args = Vec::with_capacity(chunk.len() * 13 + cleared.len() + 1);
        let id = |update: &ArtworkUpdate| SqlArg::Text(update.artwork.id.clone());
        for update in chunk {
            args.push(id(update));
            args.push(SqlArg::OptText(update.artwork.thumbnail_url.clone()));
        }
        for update in chunk {
            args.push(id(update));
            args.push(SqlArg::Text(update.artwork.source.clone()));
        }
        for update in chunk {
            args.push(id(update));
            args.push(SqlArg::OptText(update.artwork.language.clone()));
        }
        for update in chunk {
            args.push(id(update));
            args.push(SqlArg::OptI64(update.artwork.width.map(i64::from)));
        }
        for update in chunk {
            args.push(id(update));
            args.push(SqlArg::OptI64(update.artwork.height.map(i64::from)));
        }
        for update in chunk {
            args.push(id(update));
            args.push(SqlArg::I64(i64::from(update.artwork.rank)));
        }
        args.push(SqlArg::Bool(true));
        args.extend(cleared.into_iter().map(SqlArg::Text));
        args.extend(chunk.iter().map(id));
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

/// Replace each title's stored artworks with what the gateway lists now, in
/// the caller's transaction. Two reads per chunk of titles; only rows that
/// differ are written, so an unchanged list writes nothing. A gone mark stays
/// on an artwork the gateway still lists until it is older than
/// [`UNAVAILABLE_MARK_EXPIRY_DAYS`]; then the listing clears it and the host
/// is asked again. A chosen artwork the gateway stopped listing is kept,
/// unlisted; every other one it stopped listing is deleted. A choice that
/// names an artwork the title neither holds nor is listed again is deleted.
pub(crate) async fn replace_title_artworks_tx(
    tx: &mut SqlTx<'_>,
    replacements: &[TitleArtworkReplacement<'_>],
) -> AppResult<()> {
    if replacements.is_empty() {
        return Ok(());
    }
    let title_ids = replacements
        .iter()
        .map(|replacement| replacement.title_id.to_string())
        .collect::<Vec<_>>();
    let mark_expired_before = Utc::now() - chrono::Duration::days(UNAVAILABLE_MARK_EXPIRY_DAYS);
    let mut stored = HashMap::<String, StoredArtworkRow>::new();
    let mut choices = Vec::<(String, String, String)>::new();
    for chunk in title_ids.chunks(TITLE_ID_CHUNK) {
        let ids = placeholders(chunk.len());
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let sql = format!(
            "SELECT a.id, a.thumbnail_url, a.source, a.language, a.width, a.height, a.rank,
                    a.listed, a.unavailable_at, c.artwork_id AS chosen_id
               FROM title_artworks a
               LEFT JOIN title_artwork_choices c
                 ON c.title_id = a.title_id AND c.kind = a.kind AND c.artwork_id = a.id
              WHERE a.title_id IN ({ids})"
        );
        for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &sql, &args).await? {
            stored.insert(
                row.text("id")?,
                StoredArtworkRow {
                    thumbnail_url: row.opt_text("thumbnail_url")?,
                    source: row.text("source")?,
                    language: row.opt_text("language")?,
                    width: row.opt_i32("width")?,
                    height: row.opt_i32("height")?,
                    rank: row.i32("rank")?,
                    listed: row.bool("listed")?,
                    expired_mark: row
                        .opt_timestamp("unavailable_at")?
                        .is_some_and(|marked| marked < mark_expired_before),
                    chosen: row.opt_text("chosen_id")?.is_some(),
                },
            );
        }
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT title_id, kind, artwork_id FROM title_artwork_choices
                  WHERE title_id IN ({ids})"
            ),
            &args,
        )
        .await?
        {
            choices.push((
                row.text("title_id")?,
                row.text("kind")?,
                row.text("artwork_id")?,
            ));
        }
    }

    let mut inserts = Vec::new();
    let mut updates = Vec::new();
    let mut wanted_ids = HashSet::new();
    for replacement in replacements {
        for artwork in wanted_artworks(replacement) {
            wanted_ids.insert(artwork.id.clone());
            let next = StoredArtworkRow {
                thumbnail_url: artwork.thumbnail_url.clone(),
                source: artwork.source.clone(),
                language: artwork.language.clone(),
                width: artwork.width,
                height: artwork.height,
                rank: artwork.rank,
                listed: true,
                expired_mark: false,
                chosen: false,
            };
            match stored.get(&artwork.id) {
                None => inserts.push(artwork),
                Some(current)
                    if StoredArtworkRow {
                        chosen: false,
                        ..current.clone()
                    } != next =>
                {
                    updates.push(ArtworkUpdate {
                        clear_mark: current.expired_mark,
                        artwork,
                    })
                }
                Some(_) => {}
            }
        }
    }
    let mut unlist = Vec::new();
    let mut delete = Vec::new();
    for (id, row) in &stored {
        if wanted_ids.contains(id) {
            continue;
        }
        if row.chosen {
            if row.listed {
                unlist.push(id.clone());
            }
        } else {
            delete.push(id.clone());
        }
    }
    let dangling = choices
        .into_iter()
        .filter(|(_, _, artwork_id)| {
            !stored.contains_key(artwork_id) && !wanted_ids.contains(artwork_id)
        })
        .map(|(title_id, kind, _)| (title_id, kind))
        .collect::<Vec<_>>();

    if !inserts.is_empty() {
        let rows = inserts
            .into_iter()
            .map(|artwork| {
                vec![
                    SqlArg::Text(artwork.id),
                    SqlArg::Text(artwork.title_id),
                    SqlArg::Text(artwork.kind.as_str().to_string()),
                    SqlArg::Text(artwork.url),
                    SqlArg::OptText(artwork.thumbnail_url),
                    SqlArg::Text(artwork.source),
                    SqlArg::OptText(artwork.language),
                    SqlArg::OptI64(artwork.width.map(i64::from)),
                    SqlArg::OptI64(artwork.height.map(i64::from)),
                    SqlArg::I64(i64::from(artwork.rank)),
                    SqlArg::Bool(true),
                ]
            })
            .collect::<Vec<_>>();
        SqlRuntime::execute_batch_insert(
            tx,
            "INSERT INTO title_artworks (
                id, title_id, kind, url, thumbnail_url, source, language, width, height, \"rank\", listed
             )",
            11,
            rows,
            "",
        )
        .await?;
    }
    update_title_artworks_tx(tx, &updates).await?;
    for chunk in unlist.chunks(ARTWORK_ID_CHUNK) {
        let sql = format!(
            "UPDATE title_artworks SET listed = {{}} WHERE id IN ({})",
            placeholders(chunk.len())
        );
        let mut args = vec![SqlArg::Bool(false)];
        args.extend(chunk.iter().cloned().map(SqlArg::Text));
        tx.execute(&sql, &args).await?;
    }
    for chunk in delete.chunks(ARTWORK_ID_CHUNK) {
        let sql = format!(
            "DELETE FROM title_artworks WHERE id IN ({})",
            placeholders(chunk.len())
        );
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        tx.execute(&sql, &args).await?;
    }
    for chunk in dangling.chunks(UPDATE_ROWS_PER_STATEMENT) {
        let sql = format!(
            "DELETE FROM title_artwork_choices WHERE {}",
            vec!["(title_id = {} AND kind = {})"; chunk.len()].join(" OR ")
        );
        let args = chunk
            .iter()
            .flat_map(|(title_id, kind)| {
                [SqlArg::Text(title_id.clone()), SqlArg::Text(kind.clone())]
            })
            .collect::<Vec<_>>();
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

/// Write each title's changed address of one kind, one statement per chunk.
/// A changed address clears the title's local image path, which named the
/// image of the old one.
async fn update_title_addresses_tx(
    tx: &mut SqlTx<'_>,
    kind: TitleImageKind,
    changes: &[(String, Option<String>)],
) -> AppResult<()> {
    let (url_column, local_column) = title_image_source_columns(kind);
    for chunk in changes.chunks(UPDATE_ROWS_PER_STATEMENT) {
        let sql = format!(
            "UPDATE titles
                SET {url_column} = CASE id {} END,
                    {local_column} = NULL
              WHERE id IN ({})",
            case_arms(chunk.len()),
            placeholders(chunk.len())
        );
        let mut args = Vec::with_capacity(chunk.len() * 3);
        for (title_id, url) in chunk {
            args.push(SqlArg::Text(title_id.clone()));
            args.push(SqlArg::OptText(url.clone()));
        }
        args.extend(
            chunk
                .iter()
                .map(|(title_id, _)| SqlArg::Text(title_id.clone())),
        );
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

/// Decide each requested title's address of each requested kind from its
/// stored artworks and choice, in the caller's transaction, and write it only
/// where it differs: the chosen artwork while it is not gone, else the best
/// listed artwork that is not gone, else the caller's fallback, else the
/// current address. A choice that names no stored artwork counts for nothing.
/// Three reads and at most two writes per chunk of titles. Returns each
/// resolution with its title, in request order; a title that does not exist
/// has none.
pub(crate) async fn resolve_title_artwork_tx(
    tx: &mut SqlTx<'_>,
    requests: &[TitleArtworkResolveRequest<'_>],
) -> AppResult<Vec<(String, TitleArtworkResolution)>> {
    if requests.is_empty() {
        return Ok(Vec::new());
    }
    let mut title_ids = requests
        .iter()
        .map(|request| request.title_id.to_string())
        .collect::<Vec<_>>();
    title_ids.sort();
    title_ids.dedup();

    let mut current = HashMap::<String, (Option<String>, Option<String>)>::new();
    let mut chosen = HashMap::<(String, TitleImageKind), (String, bool)>::new();
    let mut best = HashMap::<(String, TitleImageKind), String>::new();
    for chunk in title_ids.chunks(TITLE_ID_CHUNK) {
        let ids = placeholders(chunk.len());
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!("SELECT id, poster_url, background_url FROM titles WHERE id IN ({ids})"),
            &args,
        )
        .await?
        {
            current.insert(
                row.text("id")?,
                (row.opt_text("poster_url")?, row.opt_text("background_url")?),
            );
        }
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT c.title_id, c.kind, a.url, a.unavailable_at
                   FROM title_artwork_choices c
                   JOIN title_artworks a ON a.id = c.artwork_id
                  WHERE c.title_id IN ({ids})"
            ),
            &args,
        )
        .await?
        {
            let gone = row.opt_timestamp("unavailable_at")?.is_some();
            chosen.insert(
                (row.text("title_id")?, kind_from_row(&row)?),
                (row.text("url")?, gone),
            );
        }
        let mut best_args = args.clone();
        best_args.push(SqlArg::Bool(true));
        best_args.push(SqlArg::Bool(true));
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT a.title_id, a.kind, a.url, a.rank
                   FROM title_artworks a
                  WHERE a.title_id IN ({ids})
                    AND a.listed = {{}}
                    AND a.unavailable_at IS NULL
                    AND a.rank = (
                        SELECT MIN(b.rank)
                          FROM title_artworks b
                         WHERE b.title_id = a.title_id
                           AND b.kind = a.kind
                           AND b.listed = {{}}
                           AND b.unavailable_at IS NULL
                    )
                  ORDER BY a.title_id, a.kind, a.url"
            ),
            &best_args,
        )
        .await?
        {
            best.entry((row.text("title_id")?, kind_from_row(&row)?))
                .or_insert(row.text("url")?);
        }
    }

    let mut resolutions = Vec::with_capacity(requests.len());
    let mut poster_changes = Vec::new();
    let mut background_changes = Vec::new();
    for request in requests {
        let Some((poster, background)) = current.get_mut(request.title_id) else {
            continue;
        };
        let present = match request.kind {
            TitleImageKind::Poster => poster,
            TitleImageKind::Fanart => background,
        };
        let key = (request.title_id.to_string(), request.kind);
        let next = match chosen.get(&key) {
            Some((url, false)) => Some(url.clone()),
            _ => match best.get(&key) {
                Some(url) => Some(url.clone()),
                // Nothing stored is live: the gateway's own pick, which it
                // only names while its host serves it, else what the title
                // shows now.
                None => request
                    .fallback
                    .and_then(|url| non_empty(Some(url)))
                    .or_else(|| present.clone()),
            },
        };
        let changed = next != *present;
        if changed {
            // A title requested twice for one kind resolves against what the
            // first request wrote.
            *present = next.clone();
            match request.kind {
                TitleImageKind::Poster => &mut poster_changes,
                TitleImageKind::Fanart => &mut background_changes,
            }
            .push((request.title_id.to_string(), next.clone()));
        }
        resolutions.push((
            request.title_id.to_string(),
            TitleArtworkResolution {
                kind: request.kind,
                url: next,
                changed,
            },
        ));
    }
    dedup_last(&mut poster_changes);
    dedup_last(&mut background_changes);
    update_title_addresses_tx(tx, TitleImageKind::Poster, &poster_changes).await?;
    update_title_addresses_tx(tx, TitleImageKind::Fanart, &background_changes).await?;
    Ok(resolutions)
}

/// Keep the last change of each title, so a `CASE id` names it once.
fn dedup_last(changes: &mut Vec<(String, Option<String>)>) {
    let mut seen = HashSet::new();
    let mut kept = changes
        .drain(..)
        .rev()
        .filter(|(title_id, _)| seen.insert(title_id.clone()))
        .collect::<Vec<_>>();
    kept.reverse();
    *changes = kept;
}

/// Save the operator's choice and clear the chosen artwork's gone mark.
/// `false` when the title has no such artwork of that kind.
pub(crate) async fn save_title_artwork_choice_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    kind: TitleImageKind,
    artwork_id: &str,
    chosen_by: Option<String>,
) -> AppResult<bool> {
    let found = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT unavailable_at FROM title_artworks WHERE id = {} AND title_id = {} AND kind = {}",
        &[
            SqlArg::Text(artwork_id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(kind.as_str().to_string()),
        ],
    )
    .await?;
    let Some(row) = found else {
        return Ok(false);
    };
    if row.opt_timestamp("unavailable_at")?.is_some() {
        tx.execute(
            "UPDATE title_artworks SET unavailable_at = NULL WHERE id = {}",
            &[SqlArg::Text(artwork_id.to_string())],
        )
        .await?;
    }
    tx.execute(
        "INSERT INTO title_artwork_choices (title_id, kind, artwork_id, chosen_by, chosen_at)
         VALUES ({}, {}, {}, {}, {})
         ON CONFLICT (title_id, kind) DO UPDATE SET
            artwork_id = excluded.artwork_id,
            chosen_by = excluded.chosen_by,
            chosen_at = excluded.chosen_at",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(kind.as_str().to_string()),
            SqlArg::Text(artwork_id.to_string()),
            SqlArg::OptText(chosen_by),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await?;
    Ok(true)
}

/// Delete the choice of one kind. Unlisted artworks only the choice kept are
/// deleted with it.
pub(crate) async fn delete_title_artwork_choice_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    kind: TitleImageKind,
) -> AppResult<()> {
    let deleted = tx
        .execute(
            "DELETE FROM title_artwork_choices WHERE title_id = {} AND kind = {}",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(kind.as_str().to_string()),
            ],
        )
        .await?;
    if deleted > 0 {
        tx.execute(
            "DELETE FROM title_artworks WHERE title_id = {} AND kind = {} AND listed = {}",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(kind.as_str().to_string()),
                SqlArg::Bool(false),
            ],
        )
        .await?;
    }
    Ok(())
}

/// The condition under which the artwork at a title's address of one kind
/// may be marked gone now: it is stored, not marked, and no other artwork of
/// the title and kind was marked within [`UNAVAILABLE_MARK_SPACING_HOURS`].
/// Binds title id, kind, url and the spacing cutoff.
const MARKABLE_ARTWORK: &str = "title_artworks.title_id = {} AND title_artworks.kind = {}
       AND title_artworks.url = {} AND title_artworks.unavailable_at IS NULL
       AND NOT EXISTS (
           SELECT 1 FROM title_artworks recent
            WHERE recent.title_id = title_artworks.title_id
              AND recent.kind = title_artworks.kind
              AND recent.unavailable_at > {}
       )";

fn markable_args(
    title_id: &str,
    kind: TitleImageKind,
    url: String,
    now: chrono::DateTime<Utc>,
) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(title_id.to_string()),
        SqlArg::Text(kind.as_str().to_string()),
        SqlArg::Text(url),
        SqlArg::Timestamp(now - chrono::Duration::hours(UNAVAILABLE_MARK_SPACING_HOURS)),
    ]
}

/// Whether [`mark_title_artwork_unavailable_tx`] would mark anything now. A
/// read, so a report about an artwork already marked, not stored, or inside
/// the spacing window takes no write transaction.
pub(crate) async fn title_artwork_markable(
    exec: SqlExec<'_, '_>,
    title_id: &str,
    kind: TitleImageKind,
    url: &str,
) -> AppResult<bool> {
    let Ok(url) = normalize_title_image_source_url(url) else {
        return Ok(false);
    };
    Ok(SqlRuntime::fetch_optional(
        exec,
        &format!("SELECT 1 AS present FROM title_artworks WHERE {MARKABLE_ARTWORK}"),
        &markable_args(title_id, kind, url, Utc::now()),
    )
    .await?
    .is_some())
}

/// Mark the artwork at `url` gone, in one statement. `false`, with nothing
/// written, when no stored artwork of the title and kind has that address,
/// it is already marked, or another artwork of the title and kind was marked
/// within [`UNAVAILABLE_MARK_SPACING_HOURS`].
pub(crate) async fn mark_title_artwork_unavailable_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    kind: TitleImageKind,
    url: &str,
) -> AppResult<bool> {
    let Ok(url) = normalize_title_image_source_url(url) else {
        return Ok(false);
    };
    let now = Utc::now();
    let mut args = vec![SqlArg::Timestamp(now)];
    args.extend(markable_args(title_id, kind, url, now));
    let marked = tx
        .execute(
            &format!("UPDATE title_artworks SET unavailable_at = {{}} WHERE {MARKABLE_ARTWORK}"),
            &args,
        )
        .await?;
    Ok(marked > 0)
}

/// On Postgres, lock the title's row for the rest of the transaction, so a
/// pick, a gone mark and a hydration of one title decide its addresses one
/// after another. SQLite transactions already run one at a time.
pub(crate) async fn lock_title_row_tx(tx: &mut SqlTx<'_>, title_id: &str) -> AppResult<()> {
    if matches!(tx, SqlTx::Postgres(_)) {
        SqlRuntime::fetch_optional(
            SqlExec::Tx(tx),
            "SELECT id FROM titles WHERE id = {} FOR UPDATE",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
    }
    Ok(())
}

/// Forget every stored artwork and choice of a title: it now names another
/// work.
pub(crate) async fn clear_title_artworks_tx(tx: &mut SqlTx<'_>, title_id: &str) -> AppResult<()> {
    tx.execute(
        "DELETE FROM title_artwork_choices WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    tx.execute(
        "DELETE FROM title_artworks WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(())
}

fn record_from_row(
    row: &SqlRow,
    title_id: &str,
    kind: TitleImageKind,
) -> AppResult<TitleArtworkRecord> {
    Ok(TitleArtworkRecord {
        id: row.text("id")?,
        title_id: title_id.to_string(),
        kind,
        url: row.text("url")?,
        thumbnail_url: row.opt_text("thumbnail_url")?,
        source: row.text("source")?,
        language: row.opt_text("language")?,
        width: row.opt_i32("width")?,
        height: row.opt_i32("height")?,
        rank: row.i32("rank")?,
        listed: row.bool("listed")?,
        unavailable: row.opt_timestamp("unavailable_at")?.is_some(),
    })
}

const RECORD_COLUMNS: &str = "a.id, a.url, a.thumbnail_url, a.source, a.language, a.width, a.height, a.rank, a.listed, a.unavailable_at";

/// A title's artworks of one kind, in stored order, and its choice. Bounded
/// by the per-kind cap plus one unlisted chosen artwork.
pub(crate) async fn list_title_artworks(
    exec: SqlExec<'_, '_>,
    title_id: &str,
    kind: TitleImageKind,
) -> AppResult<TitleArtworkCatalog> {
    let rows = SqlRuntime::fetch_all(
        exec,
        &format!(
            "SELECT {RECORD_COLUMNS}, c.artwork_id AS chosen_id
               FROM title_artworks a
               LEFT JOIN title_artwork_choices c
                 ON c.title_id = a.title_id AND c.kind = a.kind AND c.artwork_id = a.id
              WHERE a.title_id = {{}} AND a.kind = {{}}
              ORDER BY a.rank, a.url
              LIMIT {{}}"
        ),
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(kind.as_str().to_string()),
            SqlArg::I64((TITLE_ARTWORK_LIMIT_PER_KIND + 1) as i64),
        ],
    )
    .await?;
    let mut catalog = TitleArtworkCatalog::default();
    for row in rows {
        if row.opt_text("chosen_id")?.is_some() {
            catalog.chosen_artwork_id = Some(row.text("id")?);
        }
        catalog
            .artworks
            .push(record_from_row(&row, title_id, kind)?);
    }
    Ok(catalog)
}

/// Whether the title has a choice of `kind` that names an artwork it holds.
pub(crate) async fn has_title_artwork_choice(
    exec: SqlExec<'_, '_>,
    title_id: &str,
    kind: TitleImageKind,
) -> AppResult<bool> {
    Ok(SqlRuntime::fetch_optional(
        exec,
        "SELECT 1 AS present
           FROM title_artwork_choices c
           JOIN title_artworks a ON a.id = c.artwork_id
          WHERE c.title_id = {} AND c.kind = {}",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(kind.as_str().to_string()),
        ],
    )
    .await?
    .is_some())
}

pub(crate) async fn get_title_artwork(
    exec: SqlExec<'_, '_>,
    title_id: &str,
    kind: TitleImageKind,
    artwork_id: &str,
) -> AppResult<Option<TitleArtworkRecord>> {
    SqlRuntime::fetch_optional(
        exec,
        &format!(
            "SELECT {RECORD_COLUMNS} FROM title_artworks a
              WHERE a.id = {{}} AND a.title_id = {{}} AND a.kind = {{}}"
        ),
        &[
            SqlArg::Text(artwork_id.to_string()),
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(kind.as_str().to_string()),
        ],
    )
    .await?
    .map(|row| record_from_row(&row, title_id, kind))
    .transpose()
}
