//! Answers of a remote service kept for a while in memory, asked for once
//! however many callers want one at the same time.

use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::OnceCell;
use tokio::time::Instant;

/// At most `capacity` answers by key, each reused for `ttl`. A failure is
/// never kept: the next caller asks again. An answer past its lifetime is
/// dropped when its key is asked for or room is needed.
pub(crate) struct AnswerCache<K, V> {
    ttl: Duration,
    capacity: usize,
    answers: Mutex<HashMap<K, Arc<Kept<V>>>>,
}

struct Kept<V> {
    answer: OnceCell<(Instant, V)>,
}

impl<V> Kept<V> {
    fn expired(&self, now: Instant, ttl: Duration) -> bool {
        self.answer
            .get()
            .is_some_and(|(at, _)| now.duration_since(*at) >= ttl)
    }
}

impl<K: Clone + Eq + Hash, V: Clone> AnswerCache<K, V> {
    pub(crate) fn new(ttl: Duration, capacity: usize) -> Self {
        Self {
            ttl,
            capacity,
            answers: Mutex::default(),
        }
    }

    /// The kept answer for `key`, or the one `ask` gets. Callers that come
    /// while it is asked for wait for that one answer; when it fails, or
    /// its caller goes away, the next of them asks.
    pub(crate) async fn get_or_ask<E, F, A>(&self, key: K, ask: F) -> Result<V, E>
    where
        F: FnOnce() -> A,
        A: Future<Output = Result<V, E>>,
    {
        self.entry(key)
            .answer
            .get_or_try_init(|| async { Ok((Instant::now(), ask().await?)) })
            .await
            .map(|(_, answer)| answer.clone())
    }

    fn entry(&self, key: K) -> Arc<Kept<V>> {
        let now = Instant::now();
        let mut answers = self.answers.lock().unwrap_or_else(PoisonError::into_inner);
        if answers
            .get(&key)
            .is_some_and(|kept| kept.expired(now, self.ttl))
        {
            answers.remove(&key);
        }
        if !answers.contains_key(&key) && answers.len() >= self.capacity {
            answers.retain(|_, kept| !kept.expired(now, self.ttl));
            if answers.len() >= self.capacity {
                // The oldest answer goes; one still asked for stays.
                let oldest = answers
                    .iter()
                    .filter_map(|(key, kept)| kept.answer.get().map(|(at, _)| (*at, key)))
                    .min_by_key(|(at, _)| *at)
                    .map(|(_, key)| key.clone());
                if let Some(oldest) = oldest {
                    answers.remove(&oldest);
                }
            }
        }
        answers
            .entry(key)
            .or_insert_with(|| {
                Arc::new(Kept {
                    answer: OnceCell::new(),
                })
            })
            .clone()
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}
