//! What the operator picked in an open disc import, a start that waits for
//! its disc to be scanned, and which import a disc in a drive has.
use std::collections::HashMap;

use scryer_application::AppResult;
use scryer_domain::{
    MediaFacet, OpticalDraft, OpticalDraftChange, OpticalDraftOrigin, OpticalDraftPieces,
    OpticalDraftTitle, OpticalDraftTitleState, OpticalDriveDisc, OpticalDriveImport,
    OpticalImportAccess, OpticalImportState, OpticalOpenImportDisc, OpticalStartWait,
    OpticalTitleScan, optical_copy_expires_at,
};

use super::optical_import::{give_answers, invalid};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

/// The most ids, titles or drives one statement names; more are named in
/// chunks of this many.
const CHUNK: usize = 200;

fn marks(count: usize) -> String {
    vec!["{}"; count].join(", ")
}

fn number(value: u32) -> SqlArg {
    SqlArg::I64(i64::from(value))
}

/// The drafts of `ids`, those of imports that exist, in the order asked for.
/// One statement a table.
pub(super) async fn drafts(
    db: &StoreDatastore,
    ids: &[String],
) -> AppResult<Vec<(String, OpticalDraft)>> {
    let mut found: HashMap<String, OpticalDraft> = HashMap::new();
    for chunk in ids.chunks(CHUNK) {
        let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
        let named = marks(chunk.len());
        let rows = async |sql: String| SqlRuntime::fetch_all(db.read_exec(), &sql, &args).await;
        for row in rows(format!(
            "SELECT o.id, o.draft_title_id, o.draft_quality_profile_id,
                    t.name AS title_name, t.facet AS title_facet,
                    t.library_id AS title_library_id
             FROM optical_imports o LEFT JOIN titles t ON t.id = o.draft_title_id
             WHERE o.id IN ({named})"
        ))
        .await?
        {
            found.insert(
                row.text("id")?,
                OpticalDraft {
                    title_id: row.opt_text("draft_title_id")?,
                    title_name: row.opt_text("title_name")?,
                    title_facet: row
                        .opt_text("title_facet")?
                        .as_deref()
                        .and_then(MediaFacet::parse),
                    title_library_id: row.opt_text("title_library_id")?,
                    quality_profile_id: row.opt_text("draft_quality_profile_id")?,
                    ..OpticalDraft::default()
                },
            );
        }
        let mut episodes: HashMap<(String, String), Vec<String>> = HashMap::new();
        for row in rows(format!(
            "SELECT optical_import_id, disc_title_id, episode_id FROM optical_draft_episodes
             WHERE optical_import_id IN ({named})
             ORDER BY optical_import_id, disc_title_id, position"
        ))
        .await?
        {
            episodes
                .entry((row.text("optical_import_id")?, row.text("disc_title_id")?))
                .or_default()
                .push(row.text("episode_id")?);
        }
        for row in rows(format!(
            "SELECT optical_import_id, disc_title_id, state, origin, asked_for
             FROM optical_draft_titles WHERE optical_import_id IN ({named})
             ORDER BY optical_import_id, disc_title_id"
        ))
        .await?
        {
            let import = row.text("optical_import_id")?;
            let title = draft_title(&row, &import, &mut episodes)?;
            if let Some(draft) = found.get_mut(&import) {
                draft.titles.push(title);
            }
        }
        for row in rows(format!(
            "SELECT optical_import_id, disc_title_id, first_chapter, last_chapter
             FROM optical_draft_pieces WHERE optical_import_id IN ({named})
             ORDER BY optical_import_id, disc_title_id, first_chapter"
        ))
        .await?
        {
            if let Some(draft) = found.get_mut(&row.text("optical_import_id")?) {
                add_piece(&mut draft.pieces, &row)?;
            }
        }
    }
    Ok(ids.iter().filter_map(|id| found.remove_entry(id)).collect())
}

/// What decides who may see each of the imports `ids` that exists.
pub(super) async fn access(
    db: &StoreDatastore,
    ids: &[String],
) -> AppResult<Vec<OpticalImportAccess>> {
    let mut found = Vec::new();
    for chunk in ids.chunks(CHUNK) {
        let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
        let sql = format!(
            "SELECT id, library_id, created_by FROM optical_imports WHERE id IN ({})",
            marks(chunk.len())
        );
        for row in SqlRuntime::fetch_all(db.read_exec(), &sql, &args).await? {
            found.push(OpticalImportAccess {
                id: row.text("id")?,
                library_id: row.opt_text("library_id")?,
                created_by: row.text("created_by")?,
            });
        }
    }
    Ok(found)
}

fn draft_title(
    row: &SqlRow,
    import: &str,
    episodes: &mut HashMap<(String, String), Vec<String>>,
) -> AppResult<OpticalDraftTitle> {
    let disc_title_id = row.text("disc_title_id")?;
    Ok(OpticalDraftTitle {
        state: OpticalDraftTitleState::parse(&row.text("state")?)
            .ok_or_else(|| invalid("draft title state"))?,
        origin: OpticalDraftOrigin::parse(&row.text("origin")?)
            .ok_or_else(|| invalid("draft title origin"))?,
        asked_for: row.bool("asked_for")?,
        episode_ids: episodes
            .remove(&(import.to_owned(), disc_title_id.clone()))
            .unwrap_or_default(),
        disc_title_id,
    })
}

/// Add one run's row to `pieces`, whose rows come title by title.
fn add_piece(pieces: &mut Vec<OpticalDraftPieces>, row: &SqlRow) -> AppResult<()> {
    let chapter = |value: i64| u32::try_from(value).map_err(|_| invalid("draft chapter"));
    let disc_title_id = row.text("disc_title_id")?;
    let first = chapter(row.i64("first_chapter")?)?;
    let last = row.opt_i64("last_chapter")?.map(chapter).transpose()?;
    if pieces
        .last()
        .is_none_or(|kept| kept.disc_title_id != disc_title_id)
    {
        pieces.push(OpticalDraftPieces {
            disc_title_id,
            first_chapters: Vec::new(),
            last_chapter: last,
        });
    }
    if let Some(kept) = pieces.last_mut()
        && first > 0
    {
        kept.first_chapters.push(first);
    }
    Ok(())
}

/// Write each of `titles` as it now is, in the caller's transaction.
async fn write_titles(tx: &mut SqlTx<'_>, id: &str, titles: &[OpticalDraftTitle]) -> AppResult<()> {
    for chunk in titles.chunks(CHUNK) {
        let mut args = vec![SqlArg::Text(id.to_owned())];
        args.extend(
            chunk
                .iter()
                .map(|title| SqlArg::Text(title.disc_title_id.clone())),
        );
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "DELETE FROM optical_draft_episodes
                 WHERE optical_import_id = {{}} AND disc_title_id IN ({})",
                marks(chunk.len())
            ),
            &args,
        )
        .await?;
        let mut args = Vec::with_capacity(chunk.len() * 5);
        for title in chunk {
            args.extend([
                SqlArg::Text(id.to_owned()),
                SqlArg::Text(title.disc_title_id.clone()),
                SqlArg::Text(title.state.as_str().into()),
                SqlArg::Text(title.origin.as_str().into()),
                SqlArg::Bool(title.asked_for),
            ]);
        }
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "INSERT INTO optical_draft_titles
                 (optical_import_id, disc_title_id, state, origin, asked_for) VALUES {}
                 ON CONFLICT (optical_import_id, disc_title_id) DO UPDATE
                 SET state = excluded.state, origin = excluded.origin,
                     asked_for = excluded.asked_for",
                vec!["({}, {}, {}, {}, {})"; chunk.len()].join(", ")
            ),
            &args,
        )
        .await?;
    }
    let mut episodes = Vec::new();
    for title in titles {
        for (position, episode) in (0_i64..).zip(&title.episode_ids) {
            episodes.push([
                SqlArg::Text(id.to_owned()),
                SqlArg::Text(title.disc_title_id.clone()),
                SqlArg::Text(episode.clone()),
                SqlArg::I64(position),
            ]);
        }
    }
    for chunk in episodes.chunks(CHUNK) {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "INSERT INTO optical_draft_episodes
                 (optical_import_id, disc_title_id, episode_id, position) VALUES {}",
                vec!["({}, {}, {}, {})"; chunk.len()].join(", ")
            ),
            &chunk.iter().flatten().cloned().collect::<Vec<_>>(),
        )
        .await?;
    }
    Ok(())
}

/// Write every split anew, in the caller's transaction.
async fn write_pieces(
    tx: &mut SqlTx<'_>,
    id: &str,
    pieces: &[OpticalDraftPieces],
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM optical_draft_pieces WHERE optical_import_id = {}",
        &[SqlArg::Text(id.to_owned())],
    )
    .await?;
    let mut rows = Vec::new();
    for title in pieces {
        let whole = title.first_chapters.is_empty().then_some(&0);
        for first in title.first_chapters.iter().chain(whole) {
            rows.push([
                SqlArg::Text(id.to_owned()),
                SqlArg::Text(title.disc_title_id.clone()),
                number(*first),
                SqlArg::OptI64(title.last_chapter.map(i64::from)),
            ]);
        }
    }
    for chunk in rows.chunks(CHUNK) {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "INSERT INTO optical_draft_pieces
                 (optical_import_id, disc_title_id, first_chapter, last_chapter) VALUES {}",
                vec!["({}, {}, {}, {})"; chunk.len()].join(", ")
            ),
            &chunk.iter().flatten().cloned().collect::<Vec<_>>(),
        )
        .await?;
    }
    Ok(())
}

/// Write one change of the open import `id`'s draft in one transaction.
/// Returns whether the import took it.
pub(super) async fn save(
    db: &StoreDatastore,
    id: &str,
    change: &OpticalDraftChange,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let id = id.to_owned();
    let change = change.clone();
    SqlRuntime::run_in_transaction(db, "save_optical_draft", move |tx| {
        let id = id.clone();
        let change = change.clone();
        Box::pin(async move {
            let mut set = vec!["updated_at = {}", "expires_at = {}"];
            let mut args = vec![
                SqlArg::Timestamp(at),
                SqlArg::Timestamp(optical_copy_expires_at(at)),
            ];
            if let Some(target) = &change.target {
                set.extend(["draft_title_id = {}", "draft_quality_profile_id = {}"]);
                args.push(SqlArg::OptText(target.title_id.clone()));
                args.push(SqlArg::OptText(target.quality_profile_id.clone()));
            }
            if change.forget_existing_files {
                set.push("existing_files = NULL");
            }
            args.push(SqlArg::Text(id.clone()));
            let sql = format!(
                "UPDATE optical_imports SET {} WHERE id = {{}} AND state = 'open'",
                set.join(", ")
            );
            if SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await? != 1 {
                return Ok(false);
            }
            write_titles(tx, &id, &change.titles).await?;
            if let Some(pieces) = &change.pieces {
                write_pieces(tx, &id, pieces).await?;
            }
            Ok(true)
        })
    })
    .await
}

const WAIT: &str = "UPDATE optical_imports
    SET draft_title_id = {}, draft_quality_profile_id = {}, start_waiting_by = {},
        start_waiting_at = {}, start_waiting_mode = {}, expires_at = {}, updated_at = {}
    WHERE id = {} AND state = 'open'
      AND (read_phase IN ('none', 'failed')
        OR (read_phase = 'navigating' AND title_scan = 'scanning'))";

/// Keep a start until its disc was scanned, with what it was started with,
/// in one transaction. Returns whether the import took it.
pub(super) async fn wait_start(
    db: &StoreDatastore,
    wait: &OpticalStartWait,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let wait = wait.clone();
    SqlRuntime::run_in_transaction(db, "wait_optical_start", move |tx| {
        let wait = wait.clone();
        Box::pin(async move {
            let kept = SqlRuntime::execute(
                SqlExec::Tx(tx),
                WAIT,
                &[
                    SqlArg::OptText(wait.target.title_id.clone()),
                    SqlArg::OptText(wait.target.quality_profile_id.clone()),
                    SqlArg::Text(wait.waiting.by.clone()),
                    SqlArg::Timestamp(wait.waiting.at),
                    SqlArg::OptText(wait.waiting.mode.map(|mode| mode.as_str().to_owned())),
                    SqlArg::Timestamp(optical_copy_expires_at(at)),
                    SqlArg::Timestamp(at),
                    SqlArg::Text(wait.id.clone()),
                ],
            )
            .await?;
            if kept != 1 {
                return Ok(false);
            }
            write_titles(tx, &wait.id, &wait.titles).await?;
            if let Some(answers) = &wait.answers {
                give_answers(tx, &wait.id, answers, at).await?;
            }
            Ok(true)
        })
    })
    .await
}

const STOP_WAITING: &str = "UPDATE optical_imports
    SET start_waiting_by = NULL, start_waiting_at = NULL, start_waiting_mode = NULL,
        updated_at = {}
    WHERE id = {} AND state = 'open' AND start_waiting_at IS NOT NULL";

const REFUSE_WAITING: &str = "UPDATE optical_imports
    SET start_waiting_by = NULL, start_waiting_at = NULL, start_waiting_mode = NULL,
        attention_code = {}, attention_facts_json = {}, updated_at = {}
    WHERE id = {} AND state = 'open' AND start_waiting_at IS NOT NULL";

/// End the wait of a start that was not queued: taken back, or refused with
/// a code and its facts. Returns whether one waited.
pub(super) async fn end_start_wait(
    db: &StoreDatastore,
    id: &str,
    refused: Option<(&str, Option<String>)>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let row = [SqlArg::Timestamp(at), SqlArg::Text(id.to_owned())];
    let (sql, args) = match refused {
        None => (STOP_WAITING, row.to_vec()),
        Some((code, facts)) => {
            let mut args = vec![SqlArg::Text(code.to_owned()), SqlArg::OptText(facts)];
            args.extend(row);
            (REFUSE_WAITING, args)
        }
    };
    let changed = SqlRuntime::execute_write(db, "end_optical_start_wait", sql, args).await?;
    Ok(changed == 1)
}

const STARTS_WAITING: &str = "SELECT id, worker_id FROM optical_imports
    WHERE start_waiting_at IS NOT NULL AND state = 'open'
    ORDER BY worker_id, id LIMIT 500";

/// The open imports whose start waits, each with its worker.
pub(super) async fn starts_waiting(db: &StoreDatastore) -> AppResult<Vec<(String, String)>> {
    SqlRuntime::fetch_all(db.read_exec(), STARTS_WAITING, &[])
        .await?
        .into_iter()
        .map(|row| Ok((row.text("id")?, row.text("worker_id")?)))
        .collect()
}

/// A disc in one drive, seen since its worker's process started.
const OF_DISC: &str =
    "(worker_id = {} AND drive_id = {} AND drive_generation = {} AND drive_generation_at >= {})";

fn in_drives_sql(count: usize) -> String {
    format!(
        "SELECT id, worker_id, drive_id, drive_generation, state, read_phase, read_paused, title_scan
         FROM optical_imports
         WHERE ({}) AND state IN ('open', 'completed') AND read_phase <> 'navigation_failed'",
        vec![OF_DISC; count].join(" OR ")
    )
}

/// The open and finished imports of the discs in `discs`, one statement for
/// all of them.
pub(super) async fn in_drives(
    db: &StoreDatastore,
    discs: &[OpticalDriveDisc],
) -> AppResult<Vec<OpticalDriveImport>> {
    let mut found = Vec::new();
    for chunk in discs.chunks(CHUNK) {
        let mut args = Vec::with_capacity(chunk.len() * 4);
        for disc in chunk {
            args.extend([
                SqlArg::Text(disc.worker_id.clone()),
                SqlArg::Text(disc.drive_id.clone()),
                SqlArg::I64(
                    i64::try_from(disc.generation).map_err(|_| invalid("drive generation"))?,
                ),
                SqlArg::Timestamp(disc.since),
            ]);
        }
        for row in SqlRuntime::fetch_all(db.read_exec(), &in_drives_sql(chunk.len()), &args).await?
        {
            found.push(drive_import(&row)?);
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

fn drive_import(row: &SqlRow) -> AppResult<OpticalDriveImport> {
    Ok(OpticalDriveImport {
        id: row.text("id")?,
        worker_id: row.text("worker_id")?,
        drive_id: row.text("drive_id")?,
        generation: u64::try_from(row.i64("drive_generation")?)
            .map_err(|_| invalid("drive generation"))?,
        state: OpticalImportState::parse(&row.text("state")?).ok_or_else(|| invalid("state"))?,
        read_phase: super::optical_import::read_phase(row)?,
        title_scan: OpticalTitleScan::parse(&row.text("title_scan")?)
            .ok_or_else(|| invalid("title scan"))?,
    })
}

fn open_on_drives_sql(count: usize) -> String {
    format!(
        "SELECT DISTINCT worker_id, drive_id, read_phase, read_paused, disc_label
         FROM optical_imports WHERE {}",
        vec!["(state = 'open' AND worker_id = {} AND drive_id = {})"; count].join(" OR ")
    )
}

/// Which disc each open import on the drives `(worker, drive)` is of, one
/// statement for all of them.
pub(super) async fn open_on_drives(
    db: &StoreDatastore,
    drives: &[(String, String)],
) -> AppResult<Vec<OpticalOpenImportDisc>> {
    let mut found = Vec::new();
    for chunk in drives.chunks(CHUNK) {
        let args: Vec<SqlArg> = chunk
            .iter()
            .flat_map(|(worker, drive)| [worker, drive])
            .map(|id| SqlArg::Text(id.clone()))
            .collect();
        let sql = open_on_drives_sql(chunk.len());
        for row in SqlRuntime::fetch_all(db.read_exec(), &sql, &args).await? {
            found.push(OpticalOpenImportDisc {
                worker_id: row.text("worker_id")?,
                drive_id: row.text("drive_id")?,
                read_phase: super::optical_import::read_phase(&row)?,
                disc_label: row.opt_text("disc_label")?,
            });
        }
    }
    Ok(found)
}

const OPEN_OF_DISC: &str = "SELECT id FROM optical_imports
    WHERE state = 'open' AND worker_id = {} AND drive_id = {} AND disc_fingerprint = {}
      AND id <> {} AND read_phase <> 'navigation_failed'
    ORDER BY created_at DESC, id DESC LIMIT 1";

/// The newest open import of the disc `fingerprint` in a drive, but `except`.
pub(super) async fn open_of_disc(
    db: &StoreDatastore,
    worker: &str,
    drive: &str,
    fingerprint: &str,
    except: &str,
) -> AppResult<Option<String>> {
    let args = [worker, drive, fingerprint, except].map(|value| SqlArg::Text(value.to_owned()));
    SqlRuntime::fetch_optional(db.read_exec(), OPEN_OF_DISC, &args)
        .await?
        .map(|row| row.text("id"))
        .transpose()
}

const SEEN_AGAIN: &str = "UPDATE optical_imports
    SET drive_generation = {}, drive_generation_at = {}, expires_at = {}, updated_at = {}
    WHERE id = {} AND state = 'open'";

const GIVE_WAY: &str = "UPDATE optical_imports
    SET state = 'cancelled', read_phase = 'none', same_disc_import_id = {}, updated_at = {}
    WHERE id = {} AND state = 'open' AND read_phase = 'navigating' AND import_id IS NULL";

/// End the inspection `id` in favour of the open import `kept` of the same
/// disc, which is from now on the one of the disc as it was put in this
/// time. Returns whether it did: not when `kept` ended meanwhile.
pub(super) async fn give_way(
    db: &StoreDatastore,
    id: &str,
    kept: &str,
    generation: Option<u64>,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<bool> {
    let id = id.to_owned();
    let kept = kept.to_owned();
    let generation = generation
        .map(i64::try_from)
        .transpose()
        .map_err(|_| invalid("drive generation"))?;
    SqlRuntime::run_in_transaction(db, "continue_optical_import", move |tx| {
        let id = SqlArg::Text(id.clone());
        let kept = SqlArg::Text(kept.clone());
        Box::pin(async move {
            let seen = SqlRuntime::execute(
                SqlExec::Tx(tx),
                SEEN_AGAIN,
                &[
                    SqlArg::OptI64(generation),
                    SqlArg::OptTimestamp(generation.map(|_| at)),
                    SqlArg::Timestamp(optical_copy_expires_at(at)),
                    SqlArg::Timestamp(at),
                    kept.clone(),
                ],
            )
            .await?;
            if seen != 1 {
                return Ok(false);
            }
            let ended = SqlRuntime::execute(
                SqlExec::Tx(tx),
                GIVE_WAY,
                &[kept, SqlArg::Timestamp(at), id],
            )
            .await?;
            Ok(ended == 1)
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Duration, Utc};
    use scryer_application::ImportRepository;
    use scryer_application::optical::refusal::OpticalReason;
    use scryer_domain::{
        OpticalAnswersGiven, OpticalCopyMode, OpticalDraftTarget, OpticalExistingFiles,
        OpticalImport, OpticalReadPhase, OpticalStartWaiting,
    };
    use sqlx::sqlite::SqlitePoolOptions;

    use super::*;
    use crate::workflow::stores::ImportStore;

    const DISC: &str = "ab";

    fn now() -> DateTime<Utc> {
        DateTime::from_timestamp(1_750_000_000, 0).unwrap()
    }

    /// A store with one open inspected import, `disc`.
    async fn store() -> ImportStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        for sql in [
            "CREATE TABLE imports (id TEXT PRIMARY KEY NOT NULL)",
            "CREATE TABLE titles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, facet TEXT NOT NULL, library_id TEXT)",
            "CREATE TABLE quality_profiles (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL)",
            "INSERT INTO titles (id, name, facet, library_id) VALUES ('show', 'Synthetic Show', 'series', 'shows')",
        ] {
            sqlx::query(sql).execute(&pool).await.unwrap();
        }
        super::super::optical_import::tests::create_sqlite(&pool).await;
        let store = ImportStore::new(StoreDatastore::sqlite(pool, Default::default()));
        inspected(&store, "disc", 3, now()).await;
        store
    }

    async fn inspect(
        store: &ImportStore,
        id: &str,
        generation: u64,
        at: DateTime<Utc>,
    ) -> OpticalImport {
        let mut row = OpticalImport::navigating(
            id.into(),
            "operator".into(),
            "worker".into(),
            "tray".into(),
            at,
        );
        row.drive_generation = Some(generation);
        assert!(store.create_optical_import(&row).await.unwrap());
        row
    }

    async fn inspected(store: &ImportStore, id: &str, generation: u64, at: DateTime<Utc>) {
        let mut row = inspect(store, id, generation, at).await;
        row.read_phase = OpticalReadPhase::None;
        row.disc_fingerprint = Some(DISC.into());
        assert!(store.finish_optical_navigation(&row).await.unwrap());
    }

    async fn draft(store: &ImportStore) -> OpticalDraft {
        let mut found = store.optical_drafts(&["disc".into()]).await.unwrap();
        assert_eq!(found.len(), 1);
        found.remove(0).1
    }

    async fn row(store: &ImportStore, id: &str) -> OpticalImport {
        store.optical_import(id).await.unwrap().unwrap()
    }

    fn title(id: &str, state: OpticalDraftTitleState, episodes: &[&str]) -> OpticalDraftTitle {
        OpticalDraftTitle {
            disc_title_id: id.into(),
            state,
            origin: OpticalDraftOrigin::Suggested,
            asked_for: true,
            episode_ids: episodes.iter().map(|id| (*id).to_owned()).collect(),
        }
    }

    fn target() -> OpticalDraftTarget {
        OpticalDraftTarget {
            title_id: Some("show".into()),
            quality_profile_id: Some("profile".into()),
        }
    }

    #[tokio::test]
    async fn what_is_picked_comes_back_as_it_was_left() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let store = store().await;
            assert_eq!(draft(&store).await, OpticalDraft::default());
            let pieces = vec![
                OpticalDraftPieces {
                    disc_title_id: "00001".into(),
                    first_chapters: vec![1, 5],
                    last_chapter: Some(9),
                },
                OpticalDraftPieces {
                    disc_title_id: "00002".into(),
                    first_chapters: vec![],
                    last_chapter: None,
                },
            ];
            let change = OpticalDraftChange {
                target: Some(target()),
                titles: vec![
                    // Not in the order of their ids.
                    title("00001", OpticalDraftTitleState::Chosen, &["e2", "e1"]),
                    title("00002", OpticalDraftTitleState::Removed, &[]),
                ],
                pieces: Some(pieces.clone()),
                forget_existing_files: false,
            };
            assert!(
                store
                    .save_optical_draft("disc", &change, now())
                    .await
                    .unwrap()
            );
            let kept = draft(&store).await;
            assert_eq!(kept.title_id.as_deref(), Some("show"));
            assert_eq!(kept.title_name.as_deref(), Some("Synthetic Show"));
            assert_eq!(kept.title_facet, Some(MediaFacet::Series));
            assert_eq!(kept.title_library_id.as_deref(), Some("shows"));
            assert_eq!(
                store
                    .optical_import_access(&["none".into(), "disc".into()])
                    .await
                    .unwrap(),
                [OpticalImportAccess {
                    id: "disc".into(),
                    library_id: None,
                    created_by: "operator".into(),
                }]
            );
            assert_eq!(kept.quality_profile_id.as_deref(), Some("profile"));
            assert_eq!(kept.titles, change.titles);
            assert_eq!(kept.pieces, pieces);

            // One title changes; everything else stays.
            let mut again = title("00001", OpticalDraftTitleState::Chosen, &["e3"]);
            again.origin = OpticalDraftOrigin::Operator;
            let change = OpticalDraftChange {
                titles: vec![again.clone()],
                ..OpticalDraftChange::default()
            };
            assert!(
                store
                    .save_optical_draft("disc", &change, now())
                    .await
                    .unwrap()
            );
            let after = draft(&store).await;
            assert_eq!(after.titles, [again, kept.titles[1].clone()]);
            assert_eq!(after.pieces, pieces);
            assert_eq!(after.title_id, kept.title_id);

            // An ended import takes no change, and an unknown one has none.
            assert!(
                !store
                    .save_optical_draft("none", &change, now())
                    .await
                    .unwrap()
            );
            assert!(
                store
                    .optical_drafts(&["none".into()])
                    .await
                    .unwrap()
                    .is_empty()
            );
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn a_start_waits_with_all_it_was_started_with_until_it_ends() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let store = store().await;
            let wait = OpticalStartWait {
                id: "disc".into(),
                target: target(),
                titles: vec![title("00001", OpticalDraftTitleState::Chosen, &["e1"])],
                answers: Some(OpticalAnswersGiven {
                    accept_unvouched: true,
                    existing_files: Some(OpticalExistingFiles::Replace),
                    by: "operator".into(),
                }),
                waiting: OpticalStartWaiting {
                    by: "operator".into(),
                    at: now(),
                    mode: Some(OpticalCopyMode::SelectedTitles),
                },
            };
            assert!(store.wait_optical_start(&wait, now()).await.unwrap());
            let waits = row(&store, "disc").await;
            assert_eq!(waits.start_waiting, Some(wait.waiting.clone()));
            assert_eq!(
                waits.answers.existing_files,
                Some(OpticalExistingFiles::Replace)
            );
            assert_eq!(draft(&store).await.titles, wait.titles);
            assert_eq!(
                store.optical_starts_waiting().await.unwrap(),
                [("disc".to_owned(), "worker".to_owned())]
            );

            let refused = Some((
                OpticalReason::ScratchInsufficient,
                Some(r#"{"requiredBytes":"10"}"#.to_owned()),
            ));
            assert!(
                store
                    .end_optical_start_wait("disc", refused, now())
                    .await
                    .unwrap()
            );
            let ended = row(&store, "disc").await;
            assert_eq!(ended.start_waiting, None);
            assert_eq!(ended.state, OpticalImportState::Open);
            assert_eq!(
                ended.attention_code.as_deref(),
                Some(OpticalReason::ScratchInsufficient.code())
            );
            assert!(store.optical_starts_waiting().await.unwrap().is_empty());
            assert!(
                !store
                    .end_optical_start_wait("disc", None, now())
                    .await
                    .unwrap()
            );
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn a_disc_put_in_again_goes_on_with_its_open_import() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let store = store().await;
            let in_tray = |generation, since| OpticalDriveDisc {
                worker_id: "worker".into(),
                drive_id: "tray".into(),
                generation,
                since,
            };
            let ids = async |discs: &[OpticalDriveDisc]| {
                let found = store.optical_imports_in_drives(discs).await.unwrap();
                found
                    .into_iter()
                    .map(|import| import.id)
                    .collect::<Vec<_>>()
            };
            let before = now() - Duration::hours(1);
            assert_eq!(ids(&[in_tray(3, before)]).await, ["disc"]);
            assert!(ids(&[in_tray(4, before)]).await.is_empty());
            // The worker started again since: its count began anew.
            assert!(
                ids(&[in_tray(3, now() + Duration::hours(1))])
                    .await
                    .is_empty()
            );

            let later = now() + Duration::hours(2);
            inspect(&store, "again", 1, later).await;
            let kept = store
                .open_optical_import_of_disc("worker", "tray", DISC, "again")
                .await
                .unwrap();
            assert_eq!(kept.as_deref(), Some("disc"));
            for (worker, disc) in [("worker", "cd"), ("other", DISC)] {
                let other = store
                    .open_optical_import_of_disc(worker, "tray", disc, "again")
                    .await
                    .unwrap();
                assert_eq!(other, None);
            }
            assert!(
                store
                    .continue_optical_import("again", "disc", Some(1), later)
                    .await
                    .unwrap()
            );
            let again = row(&store, "again").await;
            assert_eq!(again.state, OpticalImportState::Cancelled);
            assert_eq!(again.same_disc_import_id.as_deref(), Some("disc"));
            assert_eq!(row(&store, "disc").await.state, OpticalImportState::Open);
            assert_eq!(ids(&[in_tray(1, later)]).await, ["disc"]);
            // The import that goes on has to be open.
            inspect(&store, "third", 2, later).await;
            assert!(
                !store
                    .continue_optical_import("third", "again", Some(2), later)
                    .await
                    .unwrap()
            );
            assert_eq!(row(&store, "third").await.state, OpticalImportState::Open);
        })
        .await
        .expect("bounded");
    }

    #[tokio::test]
    async fn open_imports_are_told_by_the_drive_they_are_on() {
        let store = store().await;
        let mut other = OpticalImport::navigating(
            "elsewhere".into(),
            "operator".into(),
            "worker".into(),
            "shelf".into(),
            now(),
        );
        other.disc_label = Some("SAMPLE_DISC".into());
        assert!(store.create_optical_import(&other).await.unwrap());
        let on = async |drives: &[(&str, &str)]| {
            let drives: Vec<_> = drives
                .iter()
                .map(|(worker, drive)| ((*worker).to_owned(), (*drive).to_owned()))
                .collect();
            store.open_optical_imports_on_drives(&drives).await.unwrap()
        };
        let found = on(&[("worker", "shelf"), ("other", "tray")]).await;
        assert_eq!(
            found,
            [OpticalOpenImportDisc {
                worker_id: "worker".into(),
                drive_id: "shelf".into(),
                read_phase: OpticalReadPhase::Navigating,
                disc_label: Some("SAMPLE_DISC".into()),
            }]
        );
        assert_eq!(
            on(&[("worker", "shelf"), ("worker", "tray")]).await.len(),
            2
        );
        assert!(on(&[]).await.is_empty());
        // An import that is over is of no disc in a drive.
        end(&store, "elsewhere").await;
        assert!(on(&[("worker", "shelf")]).await.is_empty());
    }

    async fn end(store: &ImportStore, id: &str) {
        SqlRuntime::execute_write(
            &store.datastore,
            "cancel_optical_import",
            "UPDATE optical_imports SET state = 'cancelled' WHERE id = {}",
            vec![SqlArg::Text(id.to_owned())],
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn reads_of_discs_in_drives_use_their_indexes() {
        let store = store().await;
        for (sql, index) in [
            (in_drives_sql(3), "idx_optical_imports_drive_disc"),
            (open_on_drives_sql(3), "idx_optical_imports_"),
            (OPEN_OF_DISC.to_owned(), "idx_optical_imports_"),
            (
                STARTS_WAITING.to_owned(),
                "idx_optical_imports_start_waiting",
            ),
        ] {
            let args = vec![SqlArg::Text("value".into()); sql.matches("{}").count()];
            let plan: Vec<String> = SqlRuntime::fetch_all(
                store.datastore.read_exec(),
                &format!("EXPLAIN QUERY PLAN {sql}"),
                &args,
            )
            .await
            .unwrap()
            .iter()
            .map(|row| row.text("detail").unwrap())
            .collect();
            assert!(
                plan.iter().any(|step| step.contains(index))
                    && !plan
                        .iter()
                        .any(|step| step.starts_with("SCAN optical_imports")
                            && !step.contains("INDEX")),
                "{plan:?}"
            );
        }
    }
}
