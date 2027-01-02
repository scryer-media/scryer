//! A small in-memory copy of the index files kept in optical imports'
//! folders: the menu's `menu.json`, the previews' `previews.json`, and what
//! the stored navigation files say of the menu. Each picture or preview
//! file is served from here, not from its index read and decoded again.
//!
//! The copy holds the last [`INDEXED_IMPORTS`] imports used. Only the
//! functions that write an index change it, and they change the copy as
//! they write; an import's entries go when its folder goes. A read that
//! raced a write or a removal is not kept, so the copy never holds an index
//! older than the one on disk.

use std::collections::VecDeque;
use std::sync::Mutex;

/// The most imports whose indexes are held at once.
pub const INDEXED_IMPORTS: usize = 16;

/// One kind of index, by import id, the most recently used last.
pub(crate) struct ImportIndexes<T> {
    inner: Mutex<Inner<T>>,
}

struct Inner<T> {
    /// Changed by every write and removal, so a read that started before
    /// one is not kept.
    epoch: u64,
    entries: VecDeque<(String, T)>,
}

impl<T> Default for ImportIndexes<T> {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Inner {
                epoch: 0,
                entries: VecDeque::new(),
            }),
        }
    }
}

impl<T: Clone> ImportIndexes<T> {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner<T>> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }

    /// The index held for `id`.
    pub(crate) fn get(&self, id: &str) -> Option<T> {
        let mut inner = self.lock();
        let at = inner.entries.iter().position(|(held, _)| held == id)?;
        let entry = inner.entries.remove(at)?;
        let value = entry.1.clone();
        inner.entries.push_back(entry);
        Some(value)
    }

    /// The index held for `id`, or the one `read` finds, which is held when
    /// nothing wrote or removed an index while it read.
    pub(crate) fn read_through<E>(
        &self,
        id: &str,
        read: impl FnOnce() -> Result<Option<T>, E>,
    ) -> Result<Option<T>, E> {
        if let Some(held) = self.get(id) {
            return Ok(Some(held));
        }
        let epoch = self.lock().epoch;
        let found = read()?;
        if let Some(found) = &found {
            let mut inner = self.lock();
            if inner.epoch == epoch && !inner.entries.iter().any(|(held, _)| held == id) {
                Self::push(&mut inner, id, found.clone());
            }
        }
        Ok(found)
    }

    /// Hold `value` as the index of `id`, as it was just written.
    pub(crate) fn put(&self, id: &str, value: T) {
        let mut inner = self.lock();
        inner.epoch = inner.epoch.wrapping_add(1);
        inner.entries.retain(|(held, _)| held != id);
        Self::push(&mut inner, id, value);
    }

    /// Hold nothing for `id`.
    pub(crate) fn forget(&self, id: &str) {
        let mut inner = self.lock();
        inner.epoch = inner.epoch.wrapping_add(1);
        inner.entries.retain(|(held, _)| held != id);
    }

    fn push(inner: &mut Inner<T>, id: &str, value: T) {
        inner.entries.push_back((id.to_owned(), value));
        while inner.entries.len() > INDEXED_IMPORTS {
            inner.entries.pop_front();
        }
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    #[test]
    fn the_least_recently_used_import_goes_past_the_bound() {
        let indexes = ImportIndexes::<u32>::default();
        for n in 0..INDEXED_IMPORTS as u32 {
            indexes.put(&n.to_string(), n);
        }
        // Using the first keeps it; the second is then the oldest.
        assert_eq!(indexes.get("0"), Some(0));
        indexes.put("new", 99);
        assert_eq!(indexes.get("1"), None);
        assert_eq!(indexes.get("0"), Some(0));
        assert_eq!(indexes.get("new"), Some(99));
    }

    #[test]
    fn a_read_that_raced_a_write_or_a_removal_is_not_held() {
        let indexes = ImportIndexes::<u32>::default();
        let read = indexes.read_through("a", || {
            indexes.put("a", 2);
            Ok::<_, ()>(Some(1))
        });
        assert_eq!(read, Ok(Some(1)));
        assert_eq!(indexes.get("a"), Some(2));

        let read = indexes.read_through("b", || {
            indexes.forget("b");
            Ok::<_, ()>(Some(1))
        });
        assert_eq!(read, Ok(Some(1)));
        assert_eq!(indexes.get("b"), None);

        // An index that is not there is not held.
        assert_eq!(indexes.read_through("c", || Ok::<_, ()>(None)), Ok(None));
        assert_eq!(
            indexes.read_through("c", || Ok::<_, ()>(Some(3))),
            Ok(Some(3))
        );
        assert_eq!(
            indexes.read_through("c", || Ok::<_, ()>(Some(4))),
            Ok(Some(3))
        );
    }
}
