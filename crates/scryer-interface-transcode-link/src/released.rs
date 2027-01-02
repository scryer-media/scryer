//! The disc reads whose import is over, remembered so a worker that was
//! away is told when it next connects.
//!
//! They are one small file in Scryer's own scratch, beside the import
//! folders, so they outlive a restart with no table for them: at most
//! [`MAX_RELEASED_READS`], each for as long as a worker may keep a read. A
//! file lost or not readable costs scratch on a worker until its own time
//! runs out, nothing else. It is read once, and written only when a read is
//! released or read again. The functions block.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use scryer_application::disk::{Access, Disk, DiskError, IfPresent, Replace, Staging};
use scryer_application::optical::folder::optical_root;
use scryer_transcode_link::chunks::{MAX_KEEP_SECS, MAX_RELEASED_READS, ReadId};
use tracing::warn;

/// The file's name: no import's folder has it, as theirs are UUIDs.
const FILE_NAME: &str = "released-reads";
/// The file's first line. Another one is another form, read as empty.
const HEADER: &str = "scryer released reads 1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Released {
    read: ReadId,
    /// When every worker has dropped it by itself, in seconds since 1970.
    until: i64,
}

pub struct ReleasedReads {
    file: PathBuf,
    /// Oldest first; `None` until it was read.
    list: Mutex<Option<Vec<Released>>>,
}

fn encode(list: &[Released]) -> Vec<u8> {
    let mut text = format!("{HEADER}\n");
    for released in list {
        text.push_str(&format!("{} {}\n", released.read, released.until));
    }
    text.into_bytes()
}

/// The reads a file names; `None` when it is not one of these files.
fn decode(bytes: &[u8]) -> Option<Vec<Released>> {
    let mut lines = std::str::from_utf8(bytes).ok()?.lines();
    if lines.next()? != HEADER {
        return None;
    }
    lines
        .take(MAX_RELEASED_READS)
        .map(|line| {
            let (read, until) = line.split_once(' ')?;
            Some(Released {
                read: read.parse().ok()?,
                until: until.parse().ok()?,
            })
        })
        .collect()
}

impl ReleasedReads {
    pub fn new(scratch: &Path) -> Self {
        Self {
            file: optical_root(scratch).join(FILE_NAME),
            list: Mutex::new(None),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<Vec<Released>>> {
        self.list.lock().unwrap_or_else(|error| error.into_inner())
    }

    /// The list, read from its file the first time. A file that could not
    /// be read is not taken for an empty one: it is read again next time.
    fn loaded<'a>(
        &self,
        list: &'a mut Option<Vec<Released>>,
    ) -> Result<&'a mut Vec<Released>, DiskError> {
        if list.is_none() {
            let bytes = Disk::process().read_blocking(&self.file).if_present()?;
            *list = Some(bytes.and_then(|bytes| decode(&bytes)).unwrap_or_default());
        }
        Ok(list.get_or_insert_default())
    }

    fn save(&self, list: &[Released]) -> Result<(), DiskError> {
        Disk::process()
            .write_staged_blocking(
                &self.file,
                &encode(list),
                Replace::Allowed,
                Access::OwnerOnly,
                Staging::Fixed,
                true,
            )
            .map(drop)
    }

    /// Change the list and keep it when `change` says that it changed. What
    /// cannot be kept still holds until Scryer restarts.
    fn change(
        &self,
        list: &mut Option<Vec<Released>>,
        change: impl FnOnce(&mut Vec<Released>) -> bool,
    ) {
        let changed = self.loaded(list).and_then(|list| {
            if change(list) {
                self.save(list)
            } else {
                Ok(())
            }
        });
        if let Err(error) = changed {
            warn!(reason = error.reason(), error = %error, "could not keep the list of released disc reads");
        }
    }

    /// The reads `released` names are released as of `now`, in seconds since
    /// 1970, and handed to `send`. It is asked, and they are sent, while no
    /// read can be withdrawn, so a read leased again is either not named or
    /// has its pass queued after what `send` queues.
    pub fn release_blocking(
        &self,
        released: impl FnOnce() -> Vec<ReadId>,
        now: i64,
        send: impl FnOnce(Vec<ReadId>),
    ) {
        let mut guard = self.lock();
        let reads = released();
        if reads.is_empty() {
            return;
        }
        self.add(&mut guard, &reads, now);
        send(reads);
    }

    fn add(&self, list: &mut Option<Vec<Released>>, reads: &[ReadId], now: i64) {
        self.change(list, |list| {
            let before = list.len();
            list.retain(|released| released.until > now);
            let mut changed = list.len() != before;
            for &read in reads {
                if !list.iter().any(|released| released.read == read) {
                    list.push(Released {
                        read,
                        until: now.saturating_add(i64::from(MAX_KEEP_SECS)),
                    });
                    changed = true;
                }
            }
            if let Some(over) = list.len().checked_sub(MAX_RELEASED_READS) {
                list.drain(..over);
            }
            changed
        });
    }

    /// `read` is being read again: it is no longer one to drop.
    pub fn withdraw_blocking(&self, read: ReadId) {
        self.change(&mut self.lock(), |list| {
            let before = list.len();
            list.retain(|released| released.read != read);
            list.len() != before
        });
    }

    /// Hand the reads still released at `now` to `send`. No read is
    /// withdrawn meanwhile, so what `send` queues is ahead of a pass that
    /// reads one of them again.
    pub fn with_released_blocking(&self, now: i64, send: impl FnOnce(Vec<ReadId>)) {
        let mut guard = self.lock();
        match self.loaded(&mut guard) {
            Ok(list) => {
                let reads: Vec<ReadId> = list
                    .iter()
                    .filter(|released| released.until > now)
                    .map(|released| released.read)
                    .collect();
                send(reads);
            }
            Err(error) => {
                warn!(reason = error.reason(), error = %error, "could not read the list of released disc reads");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(index: u32) -> ReadId {
        format!("{index:032x}").parse().unwrap()
    }

    fn add(released: &ReleasedReads, reads: &[ReadId], now: i64) {
        released.release_blocking(|| reads.to_vec(), now, |sent| assert_eq!(sent, reads));
    }

    fn listed(released: &ReleasedReads, now: i64) -> Vec<ReadId> {
        let mut reads = Vec::new();
        released.with_released_blocking(now, |sent| reads = sent);
        reads
    }

    #[test]
    fn released_reads_outlive_a_restart_until_no_worker_keeps_them() {
        let scratch = Disk::process()
            .scratch_dir_blocking("released-reads")
            .unwrap();
        let first = ReleasedReads::new(scratch.path());
        assert!(listed(&first, 0).is_empty());
        add(&first, &[read(1), read(2)], 100);
        add(&first, &[read(3)], 200);

        let second = ReleasedReads::new(scratch.path());
        assert_eq!(listed(&second, 200), [read(1), read(2), read(3)]);
        second.withdraw_blocking(read(2));
        let later = 100 + i64::from(MAX_KEEP_SECS);
        let third = ReleasedReads::new(scratch.path());
        assert_eq!(listed(&third, 200), [read(1), read(3)]);
        assert_eq!(listed(&third, later), [read(3)]);
    }

    #[test]
    fn the_list_is_bounded_and_written_only_when_it_changes() {
        let scratch = Disk::process()
            .scratch_dir_blocking("released-bound")
            .unwrap();
        let released = ReleasedReads::new(scratch.path());
        released.withdraw_blocking(read(9));
        assert!(!released.file.exists());
        let most = u32::try_from(MAX_RELEASED_READS).unwrap();
        let reads: Vec<ReadId> = (0..most + 2).map(read).collect();
        add(&released, &reads, 1);
        let kept = listed(&released, 1);
        assert_eq!(kept.len(), MAX_RELEASED_READS);
        assert_eq!(kept[0], read(2));
        // A release said again changes nothing, so nothing is written.
        std::fs::remove_file(&released.file).unwrap();
        add(&released, &[read(5)], 1);
        assert!(!released.file.exists());
    }

    #[test]
    fn a_file_of_another_form_is_an_empty_list() {
        assert_eq!(decode(b"synthetic"), None);
        assert_eq!(decode(format!("{HEADER}\nnot a read\n").as_bytes()), None);
        assert_eq!(decode(b"\xff\xfe"), None);
        assert_eq!(decode(format!("{HEADER}\n").as_bytes()), Some(Vec::new()));
    }
}
