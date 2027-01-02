//! The stills of a disc's titles that came ahead of its read, by import, and
//! how the work on them ended. An import holds at most [`MAX_EARLY_STILLS`]
//! stills and as many misses; its rows go with its scratch folder.
use scryer_application::optical::early_previews::MAX_EARLY_STILLS;
use scryer_application::{AppError, AppResult};
use scryer_domain::{
    OpticalEarlyMiss, OpticalEarlyPreviewFault, OpticalEarlyPreviews, OpticalEarlyPreviewsEnd,
    OpticalEarlyPreviewsState, OpticalEarlyStill, OpticalEarlyStillId,
};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

/// The most misses one statement writes.
const CHUNK: usize = 60;

/// Takes a still of an open import, in place of the same one kept before, up
/// to the most an import holds.
const KEEP: &str = "INSERT INTO optical_early_previews
    (optical_import_id, title, part, sample, samples, at_ms, length_ms, chapter, size_bytes)
    SELECT {}, {}, {}, {}, {}, {}, {}, {}, {}
    WHERE EXISTS (SELECT 1 FROM optical_imports WHERE id = {} AND state = 'open')
      AND ((SELECT COUNT(*) FROM optical_early_previews WHERE optical_import_id = {}) < {}
        OR EXISTS (SELECT 1 FROM optical_early_previews
                   WHERE optical_import_id = {} AND title = {} AND part = {} AND sample = {}))
    ON CONFLICT (optical_import_id, title, part, sample) DO UPDATE
    SET samples = excluded.samples, at_ms = excluded.at_ms, length_ms = excluded.length_ms,
        chapter = excluded.chapter, size_bytes = excluded.size_bytes";

fn invalid(field: &str) -> AppError {
    AppError::Repository(format!("invalid optical early preview {field}"))
}

fn long(value: u64, field: &str) -> AppResult<SqlArg> {
    i64::try_from(value)
        .map(SqlArg::I64)
        .map_err(|_| invalid(field))
}

fn number(value: u32) -> SqlArg {
    SqlArg::I64(i64::from(value))
}

/// The title, part and sample as they are stored: part 0 is the whole title.
fn place(id: OpticalEarlyStillId) -> [SqlArg; 3] {
    [
        number(id.title),
        number(id.part.unwrap_or(0)),
        number(id.sample),
    ]
}

fn u32_of(row: &SqlRow, column: &'static str) -> AppResult<u32> {
    u32::try_from(row.i64(column)?).map_err(|_| invalid(column))
}

fn u64_of(row: &SqlRow, column: &'static str) -> AppResult<u64> {
    u64::try_from(row.i64(column)?).map_err(|_| invalid(column))
}

fn id_of(row: &SqlRow) -> AppResult<OpticalEarlyStillId> {
    Ok(OpticalEarlyStillId {
        title: u32_of(row, "title")?,
        part: Some(u32_of(row, "part")?).filter(|part| *part > 0),
        sample: u32_of(row, "sample")?,
    })
}

fn still_of(row: &SqlRow) -> AppResult<OpticalEarlyStill> {
    Ok(OpticalEarlyStill {
        id: id_of(row)?,
        samples: u32_of(row, "samples")?,
        at_ms: u64_of(row, "at_ms")?,
        length_ms: u64_of(row, "length_ms")?,
        chapter: row
            .opt_i64("chapter")?
            .map(|chapter| u32::try_from(chapter).map_err(|_| invalid("chapter")))
            .transpose()?,
        size_bytes: u64_of(row, "size_bytes")?,
    })
}

fn most() -> SqlArg {
    SqlArg::I64(i64::try_from(MAX_EARLY_STILLS).unwrap_or(i64::MAX))
}

/// Record a still whose file is kept. Returns whether the import took it:
/// one that ended does not, nor one that holds the most it may.
pub(super) async fn keep(
    db: &StoreDatastore,
    import_id: &str,
    still: &OpticalEarlyStill,
) -> AppResult<bool> {
    let import = || SqlArg::Text(import_id.to_owned());
    let mut args = vec![import()];
    args.extend(place(still.id));
    args.extend([
        number(still.samples),
        long(still.at_ms, "at_ms")?,
        long(still.length_ms, "length_ms")?,
        SqlArg::OptI64(still.chapter.map(i64::from)),
        long(still.size_bytes, "size_bytes")?,
        import(),
        import(),
        most(),
        import(),
    ]);
    args.extend(place(still.id));
    let kept = SqlRuntime::execute_write(db, "keep_optical_early_preview", KEEP, args).await?;
    Ok(kept == 1)
}

/// Record how the work on an import's early previews ended, in place of how
/// an earlier one did, in one transaction.
pub(super) async fn end(
    db: &StoreDatastore,
    import_id: &str,
    end: &OpticalEarlyPreviewsEnd,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<()> {
    let import_id = import_id.to_owned();
    let end = end.clone();
    SqlRuntime::run_in_transaction(db, "end_optical_early_previews", move |tx| {
        let import_id = import_id.clone();
        let end = end.clone();
        Box::pin(async move {
            let import = || SqlArg::Text(import_id.clone());
            let taken = SqlRuntime::execute(
                SqlExec::Tx(&mut *tx),
                "INSERT INTO optical_early_preview_ends (optical_import_id, state, cause, ended_at)
                 SELECT {}, {}, {}, {}
                 WHERE EXISTS (SELECT 1 FROM optical_imports WHERE id = {} AND state = 'open')
                 ON CONFLICT (optical_import_id) DO UPDATE
                 SET state = excluded.state, cause = excluded.cause, ended_at = excluded.ended_at",
                &[
                    import(),
                    SqlArg::Text(end.state.as_str().into()),
                    SqlArg::OptText(end.cause.map(|cause| cause.as_str().to_owned())),
                    SqlArg::Timestamp(at),
                    import(),
                ],
            )
            .await?;
            if taken != 1 {
                return Ok(());
            }
            SqlRuntime::execute(
                SqlExec::Tx(&mut *tx),
                "DELETE FROM optical_early_preview_misses WHERE optical_import_id = {}",
                &[import()],
            )
            .await?;
            for chunk in end
                .missing
                .get(..end.missing.len().min(MAX_EARLY_STILLS))
                .unwrap_or_default()
                .chunks(CHUNK)
            {
                let mut args = Vec::with_capacity(chunk.len() * 5);
                for miss in chunk {
                    args.push(import());
                    args.extend(place(miss.id));
                    args.push(SqlArg::Text(miss.fault.as_str().into()));
                }
                SqlRuntime::execute(
                    SqlExec::Tx(&mut *tx),
                    &format!(
                        "INSERT INTO optical_early_preview_misses
                         (optical_import_id, title, part, sample, fault) VALUES {}
                         ON CONFLICT (optical_import_id, title, part, sample) DO NOTHING",
                        vec!["({}, {}, {}, {}, {})"; chunk.len()].join(", ")
                    ),
                    &args,
                )
                .await?;
            }
            Ok(())
        })
    })
    .await
}

/// What is here of an import's early previews.
pub(super) async fn of(db: &StoreDatastore, import_id: &str) -> AppResult<OpticalEarlyPreviews> {
    let named = [SqlArg::Text(import_id.to_owned()), most()];
    let stills = SqlRuntime::fetch_all(
        db.read_exec(),
        "SELECT title, part, sample, samples, at_ms, length_ms, chapter, size_bytes
         FROM optical_early_previews WHERE optical_import_id = {}
         ORDER BY title, part, sample LIMIT {}",
        &named,
    )
    .await?
    .iter()
    .map(still_of)
    .collect::<AppResult<Vec<_>>>()?;
    let Some(ended) = SqlRuntime::fetch_optional(
        db.read_exec(),
        "SELECT state, cause FROM optical_early_preview_ends WHERE optical_import_id = {}",
        &named[..1],
    )
    .await?
    else {
        return Ok(OpticalEarlyPreviews { stills, end: None });
    };
    let missing = SqlRuntime::fetch_all(
        db.read_exec(),
        "SELECT title, part, sample, fault FROM optical_early_preview_misses
         WHERE optical_import_id = {} ORDER BY title, part, sample LIMIT {}",
        &named,
    )
    .await?
    .iter()
    .map(|row| {
        Ok(OpticalEarlyMiss {
            id: id_of(row)?,
            fault: fault(&row.text("fault")?),
        })
    })
    .collect::<AppResult<Vec<_>>>()?;
    Ok(OpticalEarlyPreviews {
        stills,
        end: Some(OpticalEarlyPreviewsEnd {
            state: OpticalEarlyPreviewsState::parse(&ended.text("state")?)
                .unwrap_or(OpticalEarlyPreviewsState::Unknown),
            cause: ended.opt_text("cause")?.as_deref().map(fault),
            missing,
        }),
    })
}

fn fault(code: &str) -> OpticalEarlyPreviewFault {
    OpticalEarlyPreviewFault::parse(code).unwrap_or(OpticalEarlyPreviewFault::Unknown)
}

/// One still of an import; `None` for one it does not have.
pub(super) async fn one(
    db: &StoreDatastore,
    import_id: &str,
    id: OpticalEarlyStillId,
) -> AppResult<Option<OpticalEarlyStill>> {
    let mut args = vec![SqlArg::Text(import_id.to_owned())];
    args.extend(place(id));
    SqlRuntime::fetch_optional(
        db.read_exec(),
        "SELECT title, part, sample, samples, at_ms, length_ms, chapter, size_bytes
         FROM optical_early_previews
         WHERE optical_import_id = {} AND title = {} AND part = {} AND sample = {}",
        &args,
    )
    .await?
    .as_ref()
    .map(still_of)
    .transpose()
}

/// Forget an import's early previews, whose files went. One without any
/// writes nothing.
pub(super) async fn delete_of(db: &StoreDatastore, import_id: &str) -> AppResult<()> {
    let id = [SqlArg::Text(import_id.to_owned())];
    let any = SqlRuntime::fetch_optional(
        db.read_exec(),
        "SELECT optical_import_id FROM optical_early_preview_ends WHERE optical_import_id = {}
         UNION ALL
         SELECT optical_import_id FROM optical_early_previews WHERE optical_import_id = {}
         LIMIT 1",
        &[id[0].clone(), id[0].clone()],
    )
    .await?;
    if any.is_none() {
        return Ok(());
    }
    SqlRuntime::run_in_transaction(db, "delete_optical_early_previews_of", move |tx| {
        let id = id.clone();
        Box::pin(async move {
            for sql in [
                "DELETE FROM optical_early_previews WHERE optical_import_id = {}",
                "DELETE FROM optical_early_preview_misses WHERE optical_import_id = {}",
                "DELETE FROM optical_early_preview_ends WHERE optical_import_id = {}",
            ] {
                SqlRuntime::execute(SqlExec::Tx(&mut *tx), sql, &id).await?;
            }
            Ok(())
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::stores::ImportStore;
    use scryer_application::ImportRepository;
    use sqlx::sqlite::SqlitePoolOptions;

    const SQLITE: &str =
        include_str!("../../../../scryer/src/db/migrations/0452_optical_early_previews.sql");
    const POSTGRES: &str = include_str!(
        "../../../../scryer/src/db/postgres/migrations/0452_optical_early_previews.sql"
    );

    #[test]
    fn the_early_preview_schema_is_the_same_on_both_engines() {
        let translated = POSTGRES
            .replace("timestamp with time zone", "TEXT")
            .replace(" bigint", " INTEGER")
            .replace(" text", " TEXT");
        assert_eq!(translated, SQLITE);
    }

    fn still(title: u32, part: Option<u32>, sample: u32) -> OpticalEarlyStill {
        OpticalEarlyStill {
            id: OpticalEarlyStillId {
                title,
                part,
                sample,
            },
            samples: 6,
            at_ms: u64::from(sample) * 60_000,
            length_ms: 1_400_000,
            chapter: (sample > 0).then_some(sample),
            size_bytes: 40_000,
        }
    }

    #[tokio::test]
    async fn early_stills_and_their_end_are_kept_replaced_and_forgotten_by_import() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            sqlx::raw_sql(
                "PRAGMA foreign_keys = ON;
                 CREATE TABLE optical_imports (id TEXT PRIMARY KEY NOT NULL, state TEXT NOT NULL);
                 INSERT INTO optical_imports VALUES
                 ('disc', 'open'), ('other', 'open'), ('full', 'open'), ('over', 'cancelled');",
            )
            .execute(&pool)
            .await
            .unwrap();
            sqlx::raw_sql(SQLITE).execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();

            let (second, first) = (still(1, Some(2), 0), still(1, None, 3));
            for kept in [&second, &first] {
                assert!(
                    store
                        .keep_optical_early_preview("disc", kept)
                        .await
                        .unwrap()
                );
            }
            assert!(
                store
                    .keep_optical_early_preview("other", &first)
                    .await
                    .unwrap()
            );
            assert!(
                !store
                    .keep_optical_early_preview("over", &first)
                    .await
                    .unwrap()
            );
            // The same still again takes the place of the one before.
            let again = OpticalEarlyStill {
                size_bytes: 41_000,
                ..second
            };
            assert!(
                store
                    .keep_optical_early_preview("disc", &again)
                    .await
                    .unwrap()
            );
            assert_eq!(
                store.optical_early_previews("disc").await.unwrap(),
                OpticalEarlyPreviews {
                    stills: vec![first, again],
                    end: None
                }
            );
            assert_eq!(
                store.optical_early_preview("disc", again.id).await.unwrap(),
                Some(again)
            );
            assert_eq!(
                store
                    .optical_early_preview("disc", still(1, Some(3), 0).id)
                    .await
                    .unwrap(),
                None
            );

            let miss = |fault| OpticalEarlyMiss {
                id: still(2, None, 1).id,
                fault,
            };
            let partial = OpticalEarlyPreviewsEnd {
                state: OpticalEarlyPreviewsState::Partial,
                cause: Some(OpticalEarlyPreviewFault::Stopped),
                missing: vec![miss(OpticalEarlyPreviewFault::ClipUnreadable)],
            };
            store
                .end_optical_early_previews("disc", &partial, now)
                .await
                .unwrap();
            assert_eq!(
                store.optical_early_previews("disc").await.unwrap().end,
                Some(partial)
            );
            let complete = OpticalEarlyPreviewsEnd {
                state: OpticalEarlyPreviewsState::Complete,
                cause: None,
                missing: Vec::new(),
            };
            store
                .end_optical_early_previews("disc", &complete, now)
                .await
                .unwrap();
            assert_eq!(
                store.optical_early_previews("disc").await.unwrap().end,
                Some(complete.clone())
            );
            store
                .end_optical_early_previews("over", &complete, now)
                .await
                .unwrap();
            assert_eq!(
                store.optical_early_previews("over").await.unwrap(),
                OpticalEarlyPreviews::default()
            );

            // An import holds no more than one pass may send, yet still
            // replaces what it holds.
            let most = u32::try_from(MAX_EARLY_STILLS).unwrap();
            for title in 0..most {
                assert!(
                    store
                        .keep_optical_early_preview("full", &still(title, None, 0))
                        .await
                        .unwrap()
                );
            }
            assert!(
                !store
                    .keep_optical_early_preview("full", &still(most, None, 0))
                    .await
                    .unwrap()
            );
            assert!(
                store
                    .keep_optical_early_preview("full", &still(0, None, 0))
                    .await
                    .unwrap()
            );

            store
                .delete_optical_early_previews_of("disc")
                .await
                .unwrap();
            assert_eq!(
                store.optical_early_previews("disc").await.unwrap(),
                OpticalEarlyPreviews::default()
            );
            assert_eq!(
                store.optical_early_previews("other").await.unwrap().stills,
                [first]
            );
        })
        .await
        .unwrap();
    }
}
