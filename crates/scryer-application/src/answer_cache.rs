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
/// never kept: the next caller asks again. An answer past its lifetime, and
/// what a failure left, is dropped when a key not kept is asked for.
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

    /// Without an answer, and nobody is asking for one. Only meaningful
    /// under the cache's lock, where no new holder can appear.
    fn abandoned(self: &Arc<Self>) -> bool {
        self.answer.get().is_none() && Arc::strong_count(self) == 1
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
        if !answers.contains_key(&key) {
            answers.retain(|_, kept| !kept.expired(now, self.ttl) && !kept.abandoned());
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

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;

    const KEPT_FOR: Duration = Duration::from_secs(60);

    #[tokio::test(start_paused = true)]
    async fn what_failed_or_expired_is_dropped_when_another_key_is_asked_for() {
        let answers = AnswerCache::new(KEPT_FOR, 8);
        for key in ["first", "second"] {
            let failed: Result<u32, &str> = answers.get_or_ask(key, || async { Err("no") }).await;
            assert_eq!(failed, Err("no"));
        }
        assert_eq!(answers.len(), 1, "the first failure went with the second");
        let kept: Result<u32, &str> = answers.get_or_ask("third", || async { Ok(3) }).await;
        assert_eq!(kept, Ok(3));
        assert_eq!(answers.len(), 1);

        tokio::time::advance(KEPT_FOR).await;
        let next: Result<u32, &str> = answers.get_or_ask("fourth", || async { Ok(4) }).await;
        assert_eq!(next, Ok(4));
        assert_eq!(answers.len(), 1);
    }

    #[tokio::test]
    async fn an_answer_still_asked_for_is_not_dropped() {
        let answers = AnswerCache::new(KEPT_FOR, 8);
        let (reply, asked) = tokio::sync::oneshot::channel::<u32>();
        let slow = answers.get_or_ask("slow", || asked);
        tokio::pin!(slow);
        assert!(futures_util::poll!(slow.as_mut()).is_pending());

        let other: Result<u32, &str> = answers.get_or_ask("other", || async { Ok(1) }).await;
        assert_eq!(other, Ok(1));
        reply.send(7).expect("still asked for");
        assert_eq!(slow.await, Ok(7));
        let again: Result<u32, &str> = answers.get_or_ask("slow", || async { Err("asked") }).await;
        assert_eq!(again, Ok(7));
    }
}
