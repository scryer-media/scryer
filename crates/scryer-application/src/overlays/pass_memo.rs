//! Remote answers kept for the length of one pass, so a pass asks each
//! question once however many walks or pages reach it. Failures are kept
//! too, so a failing server or source is not asked again in the same pass,
//! but everything goes with the pass: the next pass asks afresh.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::{Arc, Mutex};

use super::ports::PlexMovieVersion;
use crate::AppResult;

/// Entries one memo holds at most; past it a pass asks again rather than
/// remember more.
const MEMO_LIMIT: usize = 100_000;

/// `(connection id, title name, TMDB id)`.
type VersionKey = (String, String, String);

#[derive(Default)]
pub(super) struct PassMemo {
    plex_versions: Mutex<HashMap<VersionKey, AppResult<Vec<PlexMovieVersion>>>>,
    /// `(connection id, content id)` Silo was asked about and does not hold.
    silo_absent: Mutex<HashSet<(String, String)>>,
    /// Source URLs whose fetch failed, with the failure.
    failed_sources: Mutex<HashMap<String, crate::AppError>>,
}

tokio::task_local! {
    static PASS_MEMO: Arc<PassMemo>;
}

/// Run `work` as one pass. A pass started inside another is part of it.
pub(super) async fn in_pass<F: Future>(work: F) -> F::Output {
    if PASS_MEMO.try_with(|_| ()).is_ok() {
        work.await
    } else {
        PASS_MEMO.scope(Arc::new(PassMemo::default()), work).await
    }
}

fn memo() -> Option<Arc<PassMemo>> {
    PASS_MEMO.try_with(Arc::clone).ok()
}

/// The movie's versions on the connection, asked once per pass.
pub(super) async fn plex_versions<F>(
    connection_id: &str,
    name: &str,
    tmdb_id: &str,
    ask: F,
) -> AppResult<Vec<PlexMovieVersion>>
where
    F: Future<Output = AppResult<Vec<PlexMovieVersion>>>,
{
    let Some(memo) = memo() else {
        return ask.await;
    };
    let key = (
        connection_id.to_string(),
        name.to_string(),
        tmdb_id.to_string(),
    );
    if let Some(known) = memo.plex_versions.lock().expect("pass memo").get(&key) {
        return known.clone();
    }
    let answer = ask.await;
    let mut known = memo.plex_versions.lock().expect("pass memo");
    if known.len() < MEMO_LIMIT {
        known.insert(key, answer.clone());
    }
    answer
}

/// Of `content_ids`, those this pass has not yet found absent from Silo on
/// the connection.
pub(super) fn silo_unknown(connection_id: &str, content_ids: Vec<String>) -> Vec<String> {
    let Some(memo) = memo() else {
        return content_ids;
    };
    let absent = memo.silo_absent.lock().expect("pass memo");
    content_ids
        .into_iter()
        .filter(|id| !absent.contains(&(connection_id.to_string(), id.clone())))
        .collect()
}

/// Note which of `asked` Silo answered it does not hold.
pub(super) fn silo_answered(connection_id: &str, asked: &[String], existing: &HashSet<String>) {
    let Some(memo) = memo() else {
        return;
    };
    let mut absent = memo.silo_absent.lock().expect("pass memo");
    for id in asked.iter().filter(|id| !existing.contains(*id)) {
        if absent.len() >= MEMO_LIMIT {
            break;
        }
        absent.insert((connection_id.to_string(), id.clone()));
    }
}

/// The source's bytes, unless its fetch already failed in this pass.
pub(super) async fn fetch_source<F>(source_url: &str, fetch: F) -> AppResult<Vec<u8>>
where
    F: Future<Output = AppResult<Vec<u8>>>,
{
    let memo = memo();
    if let Some(memo) = &memo
        && let Some(error) = memo
            .failed_sources
            .lock()
            .expect("pass memo")
            .get(source_url)
    {
        return Err(error.clone());
    }
    let fetched = fetch.await;
    if let (Some(memo), Err(error)) = (&memo, &fetched) {
        let mut failed = memo.failed_sources.lock().expect("pass memo");
        if failed.len() < MEMO_LIMIT {
            failed.insert(source_url.to_string(), error.clone());
        }
    }
    fetched
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::AppError;

    fn version(key: &str) -> PlexMovieVersion {
        PlexMovieVersion {
            item: super::super::ports::PlexPosterItem {
                rating_key: key.to_string(),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn a_pass_asks_plex_once_per_movie_and_the_next_pass_asks_again() {
        let asks = AtomicUsize::new(0);
        // Counted when awaited: a kept answer never awaits the question.
        let ask = |answer: AppResult<Vec<PlexMovieVersion>>| {
            let asks = &asks;
            async move {
                asks.fetch_add(1, Ordering::SeqCst);
                answer
            }
        };
        in_pass(async {
            for _ in 0..3 {
                let versions =
                    plex_versions("plex-1", "Synthetic", "1", ask(Ok(vec![version("a")])))
                        .await
                        .unwrap();
                assert_eq!(versions, vec![version("a")]);
            }
            // Another connection, and a failure, each asked once.
            plex_versions("plex-2", "Synthetic", "1", ask(Ok(Vec::new())))
                .await
                .unwrap();
            for _ in 0..2 {
                let failed = plex_versions(
                    "plex-1",
                    "Other",
                    "2",
                    ask(Err(AppError::Repository("unreachable".into()))),
                )
                .await;
                assert!(failed.is_err());
            }
            // A pass started inside this one is part of it.
            in_pass(plex_versions(
                "plex-1",
                "Synthetic",
                "1",
                ask(Ok(Vec::new())),
            ))
            .await
            .unwrap();
        })
        .await;
        assert_eq!(asks.load(Ordering::SeqCst), 3);

        // The failure is not kept past its pass.
        in_pass(async {
            let versions = plex_versions("plex-1", "Other", "2", ask(Ok(vec![version("b")])))
                .await
                .unwrap();
            assert_eq!(versions, vec![version("b")]);
        })
        .await;
        assert_eq!(asks.load(Ordering::SeqCst), 4);

        // Outside a pass nothing is kept.
        for _ in 0..2 {
            plex_versions("plex-1", "Synthetic", "1", ask(Ok(Vec::new())))
                .await
                .unwrap();
        }
        assert_eq!(asks.load(Ordering::SeqCst), 6);
    }

    #[tokio::test]
    async fn silo_is_not_asked_again_in_a_pass_about_what_it_does_not_hold() {
        let ids = |list: &[&str]| list.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        in_pass(async {
            let asked = silo_unknown("silo-1", ids(&["a", "b", "c"]));
            assert_eq!(asked, ids(&["a", "b", "c"]));
            silo_answered("silo-1", &asked, &HashSet::from(["b".to_string()]));
            assert_eq!(
                silo_unknown("silo-1", ids(&["a", "b", "c", "d"])),
                ids(&["b", "d"])
            );
            assert_eq!(
                silo_unknown("silo-2", ids(&["a"])),
                ids(&["a"]),
                "per connection"
            );
        })
        .await;
        in_pass(async {
            assert_eq!(
                silo_unknown("silo-1", ids(&["a"])),
                ids(&["a"]),
                "a new pass asks"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_failed_source_is_fetched_once_per_pass_and_a_fetched_one_every_time() {
        let fetches = AtomicUsize::new(0);
        let fetch = |answer: AppResult<Vec<u8>>| {
            let fetches = &fetches;
            async move {
                fetches.fetch_add(1, Ordering::SeqCst);
                answer
            }
        };
        in_pass(async {
            for _ in 0..3 {
                let failed = fetch_source(
                    "https://posters.invalid/a.jpg",
                    fetch(Err(AppError::Repository("timed out".into()))),
                )
                .await;
                assert_eq!(
                    failed.unwrap_err().to_string(),
                    AppError::Repository("timed out".into()).to_string()
                );
            }
            for _ in 0..2 {
                fetch_source("https://posters.invalid/b.jpg", fetch(Ok(vec![1])))
                    .await
                    .unwrap();
            }
        })
        .await;
        assert_eq!(fetches.load(Ordering::SeqCst), 3);
        in_pass(async {
            fetch_source("https://posters.invalid/a.jpg", fetch(Ok(vec![2])))
                .await
                .unwrap();
        })
        .await;
        assert_eq!(fetches.load(Ordering::SeqCst), 4);
    }
}
