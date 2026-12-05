//! Inputs that already crashed or hung a worker.
//!
//! A job whose input took a worker down is refused again without another
//! worker being spent on it. The memo lives in memory only and holds a
//! bounded number of entries, oldest evicted first. Entries are grouped by
//! input length, so an input is hashed only when an entry of the same length
//! exists: the common case costs one map lookup.

use super::protocol::JobSpec;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Crashed,
    TimedOut,
}

pub(crate) struct PoisonMemo {
    capacity: usize,
    by_len: HashMap<u64, Vec<(blake3::Hash, Verdict)>>,
    order: VecDeque<(u64, blake3::Hash)>,
}

/// Total input length, the memo's cheap first key.
pub(crate) fn input_len(inputs: &[Arc<[u8]>]) -> u64 {
    inputs.iter().map(|input| input.len() as u64).sum()
}

/// Identity of a job's work: the kind of job and every input.
pub(crate) fn job_hash(spec: &JobSpec, inputs: &[Arc<[u8]>]) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new();
    let tag = spec.memo_tag();
    hasher.update(&(tag.len() as u64).to_le_bytes());
    hasher.update(&tag);
    for input in inputs {
        hasher.update(&(input.len() as u64).to_le_bytes());
        hasher.update(input);
    }
    hasher.finalize()
}

impl PoisonMemo {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            by_len: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.order.len()
    }

    pub(crate) fn lookup(&self, spec: &JobSpec, inputs: &[Arc<[u8]>]) -> Option<Verdict> {
        let entries = self.by_len.get(&input_len(inputs))?;
        let hash = job_hash(spec, inputs);
        entries
            .iter()
            .find(|(known, _)| *known == hash)
            .map(|(_, verdict)| *verdict)
    }

    pub(crate) fn insert(&mut self, spec: &JobSpec, inputs: &[Arc<[u8]>], verdict: Verdict) {
        if self.capacity == 0 {
            return;
        }
        let len = input_len(inputs);
        let hash = job_hash(spec, inputs);
        let entries = self.by_len.entry(len).or_default();
        if let Some(entry) = entries.iter_mut().find(|(known, _)| *known == hash) {
            entry.1 = verdict;
            return;
        }
        entries.push((hash, verdict));
        self.order.push_back((len, hash));
        while self.order.len() > self.capacity {
            let Some((old_len, old_hash)) = self.order.pop_front() else {
                break;
            };
            if let Some(entries) = self.by_len.get_mut(&old_len) {
                entries.retain(|(known, _)| *known != old_hash);
                if entries.is_empty() {
                    self.by_len.remove(&old_len);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(bytes: &[u8]) -> Vec<Arc<[u8]>> {
        vec![Arc::from(bytes)]
    }

    #[test]
    fn remembers_by_content_not_by_length() {
        let mut memo = PoisonMemo::new(4);
        memo.insert(&JobSpec::Digest, &input(b"abcd"), Verdict::Crashed);
        assert_eq!(
            memo.lookup(&JobSpec::Digest, &input(b"abcd")),
            Some(Verdict::Crashed)
        );
        assert_eq!(memo.lookup(&JobSpec::Digest, &input(b"abce")), None);
        assert_eq!(memo.lookup(&JobSpec::Digest, &input(b"abc")), None);
    }

    #[test]
    fn evicts_oldest_beyond_capacity() {
        let mut memo = PoisonMemo::new(2);
        memo.insert(&JobSpec::Digest, &input(b"one"), Verdict::Crashed);
        memo.insert(&JobSpec::Digest, &input(b"two"), Verdict::TimedOut);
        memo.insert(&JobSpec::Digest, &input(b"three"), Verdict::Crashed);
        assert_eq!(memo.len(), 2);
        assert_eq!(memo.lookup(&JobSpec::Digest, &input(b"one")), None);
        assert_eq!(
            memo.lookup(&JobSpec::Digest, &input(b"two")),
            Some(Verdict::TimedOut)
        );
        assert_eq!(
            memo.lookup(&JobSpec::Digest, &input(b"three")),
            Some(Verdict::Crashed)
        );
    }

    #[test]
    fn reinserting_updates_without_growing() {
        let mut memo = PoisonMemo::new(2);
        memo.insert(&JobSpec::Digest, &input(b"one"), Verdict::TimedOut);
        memo.insert(&JobSpec::Digest, &input(b"one"), Verdict::Crashed);
        assert_eq!(memo.len(), 1);
        assert_eq!(
            memo.lookup(&JobSpec::Digest, &input(b"one")),
            Some(Verdict::Crashed)
        );
    }

    #[test]
    fn input_boundaries_are_part_of_the_identity() {
        let split: Vec<Arc<[u8]>> = vec![Arc::from(&b"ab"[..]), Arc::from(&b"cd"[..])];
        let joined = input(b"abcd");
        assert_ne!(
            job_hash(&JobSpec::Digest, &split),
            job_hash(&JobSpec::Digest, &joined)
        );
    }
}
