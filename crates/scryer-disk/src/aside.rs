//! Removing a move's source once a destination that was already there has
//! been adopted in its place. The paths alone cannot show that the two are
//! separate entries: a linked or second-mounted folder, another spelling of
//! one name, or a link at the destination can make the destination the
//! source's own entry, and removing the source would then remove the only
//! copy. So the filesystem is asked: the source is renamed aside first, and
//! removed only while the destination still holds the file it was adopted as.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::mark::{Holding, Numbers, Witness};
use super::{Depth, DiskError, EntryKind, Mark, PathReading, Remove, reason};

/// The pauses between attempts to put a set-aside source back once the first
/// attempt failed: doubling from a tenth of a second to five seconds, then
/// five seconds each, the last cut short so that together they come to thirty
/// seconds. With the first attempt that makes at most twelve renames.
pub const PUT_BACK_RETRY_PAUSES: [Duration; 11] = [
    Duration::from_millis(100),
    Duration::from_millis(200),
    Duration::from_millis(400),
    Duration::from_millis(800),
    Duration::from_millis(1_600),
    Duration::from_millis(3_200),
    Duration::from_secs(5),
    Duration::from_secs(5),
    Duration::from_secs(5),
    Duration::from_secs(5),
    Duration::from_millis(3_700),
];

/// How [`super::Disk::remove_source_beside_checked_blocking`] ended. Every outcome but
/// [`Self::Removed`] leaves the source's data in place; where, each says.
#[derive(Debug)]
pub enum AsideRemoval {
    /// The source was set aside, the destination still held its file, and
    /// the set-aside name was removed.
    Removed,
    /// Setting the source aside took the destination with it: the two were
    /// one entry, or the destination is a link that reaches the source. The
    /// source was put back and nothing was removed.
    SameEntry,
    /// The destination holds another file than the one it was adopted as.
    /// The source was put back and nothing was removed.
    DestinationChanged,
    /// The destination, or its folder's listing, did not read once the
    /// source was aside, so nothing says whether the two are one entry. The
    /// source was put back and nothing was removed.
    DestinationUnread(PathReading),
    /// The destination read once the source was aside, but what it showed
    /// does not tell whether the two are one entry, or whether it still
    /// holds the file it was adopted as: its folder's listing lacks its name
    /// as spelled, it shows the source's file number off the source's own
    /// named volume, or its numbers do not say it is the adopted file and
    /// its content could not be held to the source's. The source was put
    /// back and nothing was removed.
    CannotTell,
    /// The destination checked out, but removing the set-aside name failed.
    /// The source was put back.
    NotRemoved(DiskError),
    /// The destination checked out, removing the set-aside name answered a
    /// failure, and the name then read missing, while the source's own name
    /// did not read missing: it holds a file again, as when something put the
    /// source back meanwhile, or it did not read. Nothing more was done, for a
    /// later cleanup to retry.
    RemovalUnconfirmed(DiskError),
    /// The source could not be renamed aside. The source is where it was.
    NotSetAside(DiskError),
    /// The set-aside name `at` is already taken, by a file an interrupted
    /// attempt left there or by anything else, so the source was not set
    /// aside. The source is where it was, and nothing at `at` was touched.
    AsideNameTaken { at: PathBuf, error: DiskError },
    /// Putting the source back failed, and kept failing for thirty seconds
    /// of retries (see [`PUT_BACK_RETRY_PAUSES`]), so its file is at `at`,
    /// the set-aside name in the source's own folder, untouched. It is never
    /// removed there; an import that finds the source missing puts it back.
    PutBackFailed { at: PathBuf, error: DiskError },
    /// Putting the source back failed, and while it was retried the
    /// set-aside name `at` stopped holding the source's file, nor does the
    /// source's own name hold it: something else moved it. Nothing more was
    /// done; where the file is was not found.
    SetAsideMoved { at: PathBuf, error: DiskError },
    /// Only from [`super::Disk::tell_apart_by_set_aside_checked_blocking`]: the
    /// destination checked out as a separate entry, and the source was put
    /// back. Nothing was removed.
    Apart,
}

/// What a set-aside source becomes once the destination checked out as a
/// separate entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Settle {
    /// It is removed: the move's source goes.
    Remove,
    /// It is put back: only whether the two are one entry was asked.
    PutBack,
}

/// A put-back of a set-aside source that failed, with what the removal
/// would have answered had it succeeded.
struct Stuck {
    at: PathBuf,
    error: DiskError,
    then: AsideRemoval,
}

/// One attempt at putting a set-aside source back.
enum Attempt {
    /// The source's name holds its file again.
    PutBack,
    /// Neither the set-aside name nor the source's name holds the file.
    Moved,
    /// The rename failed, or the set-aside name did not read; try again.
    Failed(Option<DiskError>),
}

impl Stuck {
    /// What one retry settled, or the hold back to try again, keeping the
    /// latest rename failure.
    fn after(
        mut self: Box<Self>,
        source: &Path,
        attempt: Attempt,
    ) -> Result<AsideRemoval, Box<Self>> {
        match attempt {
            Attempt::PutBack => {
                tracing::info!(
                    source = %source.display(),
                    from = %self.at.display(),
                    "a move's source set aside was put back on a retry"
                );
                Ok(self.then)
            }
            Attempt::Moved => {
                tracing::error!(
                    source = %source.display(),
                    at = %self.at.display(),
                    "a move's source set aside could not be put back, and its file left the set-aside name for somewhere else"
                );
                Ok(AsideRemoval::SetAsideMoved {
                    at: self.at,
                    error: self.error,
                })
            }
            Attempt::Failed(error) => {
                if let Some(error) = error {
                    self.error = error;
                }
                Err(self)
            }
        }
    }

    /// The answer once every put-back retry failed: the file stays at the
    /// set-aside name, untouched.
    fn left_aside(self, source: &Path) -> AsideRemoval {
        tracing::error!(
            source = %source.display(),
            at = %self.at.display(),
            error = %self.error,
            "a move's source set aside could not be put back after thirty seconds of retries; it is left at its set-aside name"
        );
        AsideRemoval::PutBackFailed {
            at: self.at,
            error: self.error,
        }
    }
}

/// Runs `job` on a blocking thread; a panic there carries on here.
async fn blocking<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> T {
    match tokio::task::spawn_blocking(job).await {
        Ok(value) => value,
        Err(join) => std::panic::resume_unwind(join.into_panic()),
    }
}

/// What [`super::Disk::put_back_set_aside_source_blocking`] did.
#[derive(Debug)]
pub enum PutBackAside {
    /// The set-aside name held a regular file and it was renamed back to
    /// the source's name.
    PutBack,
    /// There was nothing to put back: no nonempty regular file at the
    /// set-aside name. An empty one there was removed. Nothing was moved.
    Nothing,
    /// Renaming it back failed, and a read after the failure found the
    /// nonempty file still at `at`.
    Failed { at: PathBuf, error: DiskError },
    /// The set-aside name `at` holds a nonempty file, and the source's name
    /// holds something again, so nothing was moved and nothing removed:
    /// the file at `at` is left for the operator, logged.
    SourceNameTaken { at: PathBuf },
}

/// The one hidden name in `source`'s own folder its file is set aside under.
/// It carries no media extension, so no scanner takes it for media, and it
/// matches no name a cleanup pass removes: not a staging, upgrade, recovery
/// or extraction name, and no `.partial`.
pub fn aside_path_for(source: &Path) -> PathBuf {
    let folder = source.parent().unwrap_or_else(|| Path::new("."));
    let digest = blake3::hash(source.as_os_str().as_encoded_bytes()).to_hex();
    folder.join(format!(".scry-ia-{}", &digest[..9]))
}

impl super::Disk {
    /// Removes `source` once the filesystem shows that `kept`, a destination
    /// that already held the file and was adopted, is a separate entry.
    /// `source_mark` is the caller's read of `source` that it has just
    /// proved is still the file it imported; nothing reads it again.
    /// `kept_mark` is the read of `kept`, links not followed, taken when it
    /// was adopted. `depth` is the operator's verification setting.
    ///
    /// 1. The source is renamed, never replacing anything, to
    ///    [`aside_path_for`]. A refused rename leaves it where it was.
    /// 2. `kept` is read, links not followed. A link is also read followed,
    ///    so a link that reached the source shows it no longer does.
    /// 3. Where `kept` now shows the source's own nonzero file number and no
    ///    other name, on the source's own named volume, it is the set-aside
    ///    file: the source goes back. The same number on another volume, or
    ///    one not named, cannot tell: a second view of one folder can name
    ///    another volume, and two volumes can number a file alike. The source
    ///    goes back either way. Numbers that differ say nothing here.
    /// 4. `kept` must still hold the file `kept_mark` marks: its numbers say
    ///    so and its length and modification time have not moved, or else its
    ///    content matches the set-aside source's at `depth`.
    ///    Content that differs is [`AsideRemoval::DestinationChanged`]; a
    ///    check that cannot run is [`AsideRemoval::CannotTell`]. The source
    ///    goes back either way.
    /// 5. `kept`'s folder is listed once and must hold `kept`'s name, byte
    ///    for byte. A second view of a folder can keep answering a renamed
    ///    name from its cache, and a mount can number one entry apart under
    ///    two spellings, so file numbers never stand in for the listing,
    ///    which is the folder's own word. A name the listing lacks as spelled
    ///    cannot tell, since the folder may hold it in another case or
    ///    normalization; a listing that fails is unread. The source goes back
    ///    either way.
    /// 6. The set-aside name is removed.
    ///
    /// What stays unproven: on a second cached view of one folder that also
    /// lists the renamed name from its cache, the two read as separate. A
    /// destination that is a second hard link of the source's file elsewhere
    /// is kept and the source goes: the library entry for the source's name
    /// is gone, the data is not.
    ///
    /// Probes, for one adopted destination: one rename, one read of `kept`,
    /// a second read when `kept` is a link, one listing of `kept`'s folder,
    /// then one removal. Where `kept`'s numbers do not say it is the adopted
    /// file, one open of `kept` and of the set-aside name and two stats of
    /// each handle, each read whole at [`Depth::Full`] and sampled otherwise.
    /// A put-back adds one rename. A put-back that fails is retried, each
    /// retry one read of the set-aside name and one rename, plus one read of
    /// the source's name when the set-aside name's numbers do not say it
    /// holds the file; see [`PUT_BACK_RETRY_PAUSES`].
    ///
    /// This twin pauses between retries on the calling thread, for up to
    /// thirty seconds: for a thread of its own, such as a worker process.
    /// Everywhere else use [`Self::remove_source_beside_checked`].
    pub fn remove_source_beside_checked_blocking(
        &self,
        source: &Path,
        source_mark: &Mark,
        kept: &Path,
        kept_mark: &Mark,
        depth: Depth,
    ) -> AsideRemoval {
        let held = Some(depth);
        self.beside_blocking(source, source_mark, kept, kept_mark, Settle::Remove, held)
    }

    /// Whether `kept`, a destination that already holds the source's content
    /// and is about to be adopted, is a separate entry from `source`, told by
    /// steps 1 to 5 of [`Self::remove_source_beside_checked_blocking`], after
    /// which the source is always put back instead of removed:
    /// [`AsideRemoval::Apart`] when it is separate, [`AsideRemoval::SameEntry`]
    /// when setting the source aside took the destination with it, and the
    /// same answers as a removal for everything else. Nothing is removed.
    ///
    /// Probes: two renames, one read of `kept`, a second read when `kept` is
    /// a link, one listing of `kept`'s folder, and the content check of step
    /// 4 where `kept`'s numbers do not say. A put-back that fails is retried
    /// as a removal's is, pausing on the calling thread.
    pub fn tell_apart_by_set_aside_checked_blocking(
        &self,
        source: &Path,
        source_mark: &Mark,
        kept: &Path,
        kept_mark: &Mark,
        depth: Depth,
    ) -> AsideRemoval {
        let held = Some(depth);
        self.beside_blocking(source, source_mark, kept, kept_mark, Settle::PutBack, held)
    }

    /// Names set aside and put back are this service's own, beside a source
    /// that is already there: they are not judged as writes.
    fn beside_blocking(
        &self,
        source: &Path,
        source_mark: &Mark,
        kept: &Path,
        kept_mark: &Mark,
        settle: Settle,
        depth: Option<Depth>,
    ) -> AsideRemoval {
        super::already_judged(|| {
            self.beside_unjudged(source, source_mark, kept, kept_mark, settle, depth)
        })
    }

    fn beside_unjudged(
        &self,
        source: &Path,
        source_mark: &Mark,
        kept: &Path,
        kept_mark: &Mark,
        settle: Settle,
        depth: Option<Depth>,
    ) -> AsideRemoval {
        let once =
            self.remove_source_beside_once(source, source_mark, kept, kept_mark, settle, depth);
        let mut stuck = match once {
            Ok(answer) => return answer,
            Err(stuck) => stuck,
        };
        for pause in PUT_BACK_RETRY_PAUSES {
            self.inner.clock.pause(pause);
            let attempt = self.put_back_attempt(source, source_mark, &stuck.at);
            stuck = match stuck.after(source, attempt) {
                Ok(answer) => return answer,
                Err(stuck) => stuck,
            };
        }
        stuck.left_aside(source)
    }

    /// [`Self::remove_source_beside_checked_blocking`] from the async runtime:
    /// each filesystem step runs on a blocking thread, and the pauses between
    /// put-back retries hold no thread.
    pub async fn remove_source_beside_checked(
        &self,
        source: &Path,
        source_mark: &Mark,
        kept: &Path,
        kept_mark: &Mark,
        depth: Depth,
    ) -> AsideRemoval {
        self.beside(source, source_mark, kept, kept_mark, Some(depth))
            .await
    }

    async fn beside(
        &self,
        source: &Path,
        source_mark: &Mark,
        kept: &Path,
        kept_mark: &Mark,
        depth: Option<Depth>,
    ) -> AsideRemoval {
        let once = {
            let (disk, source, source_mark, kept, kept_mark) = (
                self.clone(),
                source.to_path_buf(),
                source_mark.clone(),
                kept.to_path_buf(),
                kept_mark.clone(),
            );
            blocking(move || {
                disk.remove_source_beside_once(
                    &source,
                    &source_mark,
                    &kept,
                    &kept_mark,
                    Settle::Remove,
                    depth,
                )
            })
            .await
        };
        let mut stuck = match once {
            Ok(answer) => return answer,
            Err(stuck) => stuck,
        };
        for pause in PUT_BACK_RETRY_PAUSES {
            tokio::time::sleep(pause).await;
            let (disk, owned_source, owned_mark, at) = (
                self.clone(),
                source.to_path_buf(),
                source_mark.clone(),
                stuck.at.clone(),
            );
            let attempt =
                blocking(move || disk.put_back_attempt(&owned_source, &owned_mark, &at)).await;
            stuck = match stuck.after(source, attempt) {
                Ok(answer) => return answer,
                Err(stuck) => stuck,
            };
        }
        stuck.left_aside(source)
    }

    /// One more try at putting the set-aside file back. The set-aside name is
    /// this service's own hidden name, so where the file is comes from which
    /// of the two names holds a file, never from which file each holds: file
    /// numbers can only confirm. A nonempty regular file at the set-aside name
    /// is renamed back when its numbers say it is the source's file, or when
    /// the source's name is missing; the rename never replaces anything. The
    /// source's name holding the source's numbers, or holding anything while
    /// the set-aside name holds no file, is the file put back. The file has
    /// moved only when neither name holds one. One read of the set-aside name
    /// and one rename, or two reads, or two reads and one rename.
    fn put_back_attempt(&self, source: &Path, source_mark: &Mark, aside: &Path) -> Attempt {
        let still_aside = match self.fingerprint_blocking(aside) {
            Ok(read) if source_mark.still_marks(&read) => return self.rename_back(aside, source),
            Ok(read) => read.kind() == Some(EntryKind::File) && !read.is_len(0),
            Err(PathReading::Missing { .. }) => false,
            Err(_) => return Attempt::Failed(None),
        };
        match self.fingerprint_blocking(source) {
            Ok(read) if source_mark.still_marks(&read) => Attempt::PutBack,
            Err(PathReading::Missing { .. }) if still_aside => self.rename_back(aside, source),
            _ if still_aside => Attempt::Failed(None),
            Ok(_) => Attempt::PutBack,
            Err(_) => Attempt::Moved,
        }
    }

    /// One rename of the set-aside file back to the source's name, never
    /// replacing anything.
    fn rename_back(&self, aside: &Path, source: &Path) -> Attempt {
        match self.move_exclusive_blocking(aside, source) {
            Ok(_) => Attempt::PutBack,
            Err(error) => Attempt::Failed(Some(error)),
        }
    }

    fn remove_source_beside_once(
        &self,
        source: &Path,
        source_mark: &Mark,
        kept: &Path,
        kept_mark: &Mark,
        settle: Settle,
        depth: Option<Depth>,
    ) -> Result<AsideRemoval, Box<Stuck>> {
        let aside = aside_path_for(source);
        if let Err(error) = self.move_exclusive_blocking(source, &aside) {
            match self.clear_reservation_and_set_aside(source, &aside, &error) {
                Some(Ok(())) => {}
                Some(Err(again)) => {
                    return self.after_refused_set_aside(source, source_mark, aside, again);
                }
                None => return self.after_refused_set_aside(source, source_mark, aside, error),
            }
        }

        let kept_now = match self.fingerprint_blocking(kept) {
            Ok(now) => now,
            Err(PathReading::Missing { .. }) => {
                return self.put_back(source, aside, AsideRemoval::SameEntry);
            }
            Err(reading) => {
                return self.put_back(source, aside, AsideRemoval::DestinationUnread(reading));
            }
        };
        if !kept_now.has_other_names() {
            match kept_now.numbers(source_mark) {
                Numbers::OneFile => return self.put_back(source, aside, AsideRemoval::SameEntry),
                Numbers::OffVolume => {
                    return self.put_back(source, aside, AsideRemoval::CannotTell);
                }
                Numbers::Unsaid => {}
            }
        }
        let held = match depth {
            _ if kept_mark.numbered_unwritten(&kept_now) => Holding::Numbered,
            Some(depth) => {
                let witness = Witness::File(aside.clone());
                self.still_holds_read_blocking(kept, kept_mark, &kept_now, &witness, depth)
            }
            None => Holding::Unsettled("no verification depth to hold it to".to_owned()),
        };
        match held {
            Holding::Numbered | Holding::Verified => {}
            Holding::Differs => {
                return self.put_back(source, aside, AsideRemoval::DestinationChanged);
            }
            Holding::Unsettled(said) => {
                tracing::debug!(
                    source = %source.display(),
                    kept = %kept.display(),
                    reason = %said,
                    "an adopted destination's numbers moved and its content could not be held to the source's"
                );
                return self.put_back(source, aside, AsideRemoval::CannotTell);
            }
        }
        if kept_mark.kind() == Some(EntryKind::Symlink) {
            match self.fingerprint_followed_blocking(kept) {
                Ok(_) => {}
                Err(PathReading::Missing { .. }) => {
                    return self.put_back(source, aside, AsideRemoval::SameEntry);
                }
                Err(reading) => {
                    return self.put_back(source, aside, AsideRemoval::DestinationUnread(reading));
                }
            }
        }
        if let Some(answer) = self.unlisted(kept) {
            return self.put_back(source, aside, answer);
        }
        if settle == Settle::PutBack {
            return self.put_back(source, aside, AsideRemoval::Apart);
        }

        match self.remove_blocking(&aside, Remove::File) {
            Ok(_) => Ok(AsideRemoval::Removed),
            Err(error) => match self.fingerprint_blocking(&aside) {
                // The removal may have taken effect though it answered a
                // failure, or something may have put the source back: the
                // source's own name tells which. Missing there too, the
                // removal took effect.
                Err(PathReading::Missing { .. }) => match self.fingerprint_blocking(source) {
                    Err(PathReading::Missing { .. }) => {
                        tracing::info!(
                            source = %source.display(),
                            at = %aside.display(),
                            error = %error,
                            "removing a move's set-aside source answered a failure, but neither name holds it any more; it was removed"
                        );
                        Ok(AsideRemoval::Removed)
                    }
                    _ => Ok(AsideRemoval::RemovalUnconfirmed(error)),
                },
                _ => self.put_back(source, aside, AsideRemoval::NotRemoved(error)),
            },
        }
    }

    /// Whether `kept`'s folder lists `kept`'s name byte for byte: `None` when
    /// it does, else why the source goes back. A name not listed as spelled
    /// cannot tell: the folder may list it in another case or normalization.
    fn unlisted(&self, kept: &Path) -> Option<AsideRemoval> {
        match self.listed_as_spelled_blocking(kept) {
            Ok(true) => None,
            Ok(false) => Some(AsideRemoval::CannotTell),
            Err(error) => Some(AsideRemoval::DestinationUnread(PathReading::Unreachable {
                observed_at: self.inner.clock.now(),
                cause: error.reason(),
            })),
        }
    }

    /// Whether `path`'s folder lists `path`'s name byte for byte. False for
    /// a path with no folder or no name, and for a name the folder lists
    /// only in another case or normalization, as a case- or
    /// normalization-insensitive volume opens it under either spelling.
    /// One listing of the folder.
    pub fn listed_as_spelled_blocking(&self, path: &Path) -> Result<bool, DiskError> {
        let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
            return Ok(false);
        };
        Ok(self
            .list_blocking(folder)?
            .iter()
            .any(|entry| entry.path.file_name() == Some(name)))
    }

    /// After a set-aside rename refused because the set-aside name is taken:
    /// when an empty regular file holds that name, while the source is still
    /// at its own name, it is a reservation an interrupted set-aside left, or
    /// an empty source set aside earlier. It holds no data, so it is removed
    /// and the set-aside is tried once more. `None` where that does not
    /// apply, or the removal failed; a nonempty file there is never touched.
    /// One read and one removal of the set-aside name, and one rename, on
    /// that failure alone.
    fn clear_reservation_and_set_aside(
        &self,
        source: &Path,
        aside: &Path,
        error: &DiskError,
    ) -> Option<Result<(), DiskError>> {
        if error.left().is_some() || error.reason() != reason::DISK_DESTINATION_EXISTS {
            return None;
        }
        match self.fingerprint_blocking(aside) {
            Ok(read) if read.kind() == Some(EntryKind::File) && read.is_len(0) => {}
            _ => return None,
        }
        self.remove_blocking(aside, Remove::File).ok()?;
        tracing::info!(
            at = %aside.display(),
            "an empty file left at a move's set-aside name was removed"
        );
        Some(self.move_exclusive_blocking(source, aside).map(|_| ()))
    }

    /// After a set-aside rename failed. A taken set-aside name is named. A
    /// failure that left something at the set-aside name may have moved the
    /// source there and lost the reply, or left only a reservation of its
    /// own: the set-aside name is read once, and the source is put back when
    /// that name holds the source's file. Where it holds another nonempty
    /// regular file, the source is read once too: a source that reads
    /// missing went to the set-aside name under a number its volume made up
    /// for the new name, and is put back. An empty file there is a
    /// reservation and is never put back as the source. A put-back never
    /// replaces anything.
    fn after_refused_set_aside(
        &self,
        source: &Path,
        source_mark: &Mark,
        aside: PathBuf,
        error: DiskError,
    ) -> Result<AsideRemoval, Box<Stuck>> {
        if error.left().is_none() {
            if error.reason() == reason::DISK_DESTINATION_EXISTS {
                tracing::warn!(
                    source = %source.display(),
                    at = %aside.display(),
                    "a move's set-aside name holds a file while the source is at its own name; both are kept"
                );
                return Ok(AsideRemoval::AsideNameTaken { at: aside, error });
            }
            return Ok(AsideRemoval::NotSetAside(error));
        }
        let at_aside = match self.fingerprint_blocking(&aside) {
            Ok(read) if read.kind() == Some(EntryKind::File) && !read.is_len(0) => read,
            _ => return Ok(AsideRemoval::NotSetAside(error)),
        };
        if source_mark.still_marks(&at_aside)
            || matches!(
                self.fingerprint_blocking(source),
                Err(PathReading::Missing { .. })
            )
        {
            return self.put_back(source, aside, AsideRemoval::NotSetAside(error));
        }
        Ok(AsideRemoval::NotSetAside(error))
    }

    /// Puts back a source an interrupted removal left at its set-aside name,
    /// for an import that finds the source missing. Only a nonempty regular
    /// file at the set-aside name is moved, and only by a rename that never
    /// replaces anything. The caller keeps this from running while a removal
    /// of the same source is in flight.
    ///
    /// An empty file there is a reservation a set-aside left, never a source:
    /// a rename that reserves its name first can leave it behind when the
    /// source vanished before the rename. It holds no data, so it is removed,
    /// on a fresh read that says it is a regular empty file immediately
    /// before the removal, whether the source's name is missing or taken.
    ///
    /// A source name that is taken again keeps what is there, and a nonempty
    /// file at the set-aside name is never removed and is named for the
    /// operator.
    ///
    /// Probes: one read of the set-aside name, then one rename when it holds
    /// a nonempty regular file, or one removal when it holds an empty one. A
    /// rename that fails reads the set-aside name once more.
    pub fn put_back_set_aside_source_blocking(&self, source: &Path) -> PutBackAside {
        super::already_judged(|| self.put_back_set_aside_unjudged(source))
    }

    fn put_back_set_aside_unjudged(&self, source: &Path) -> PutBackAside {
        let aside = aside_path_for(source);
        match self.fingerprint_blocking(&aside) {
            Ok(read) if read.kind() == Some(EntryKind::File) && read.is_len(0) => {
                match self.remove_blocking(&aside, Remove::File) {
                    Ok(_) => tracing::info!(
                        at = %aside.display(),
                        "an empty file left at a move's set-aside name was removed"
                    ),
                    Err(error) => tracing::warn!(
                        at = %aside.display(),
                        error = %error,
                        "an empty file left at a move's set-aside name could not be removed"
                    ),
                }
                return PutBackAside::Nothing;
            }
            Ok(read) if read.kind() == Some(EntryKind::File) => {}
            _ => return PutBackAside::Nothing,
        }
        match self.move_exclusive_blocking(&aside, source) {
            Ok(_) => {
                tracing::warn!(
                    source = %source.display(),
                    from = %aside.display(),
                    "an import source an interrupted cleanup set aside was put back"
                );
                PutBackAside::PutBack
            }
            Err(error) if error.reason() == reason::DISK_DESTINATION_EXISTS => {
                tracing::warn!(
                    source = %source.display(),
                    at = %aside.display(),
                    "an import source an interrupted cleanup set aside is at its set-aside name, and the source's name is taken again; both are kept"
                );
                PutBackAside::SourceNameTaken { at: aside }
            }
            // The file is named as still there only on a fresh read that
            // finds it: a rename that failed because it went elsewhere
            // leaves nothing here to wait on.
            Err(error) => match self.fingerprint_blocking(&aside) {
                Ok(read) if read.kind() == Some(EntryKind::File) && !read.is_len(0) => {
                    PutBackAside::Failed { at: aside, error }
                }
                _ => PutBackAside::Nothing,
            },
        }
    }

    /// Renames the set-aside source back, never replacing anything, and
    /// answers `then`; or what failed, for the caller to retry.
    fn put_back(
        &self,
        source: &Path,
        aside: PathBuf,
        then: AsideRemoval,
    ) -> Result<AsideRemoval, Box<Stuck>> {
        match self.move_exclusive_blocking(&aside, source) {
            Ok(_) => Ok(then),
            Err(error) => {
                tracing::warn!(
                    source = %source.display(),
                    at = %aside.display(),
                    error = %error,
                    "a move's source set aside could not be put back; retrying"
                );
                Err(Box::new(Stuck {
                    at: aside,
                    error,
                    then,
                }))
            }
        }
    }
}

/// What a folder of links built in a link's place holds, by paths relative
/// to it: folders, each after the folder that holds it, and links, each
/// with the path it points at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkFolderPlan {
    pub folders: Vec<PathBuf>,
    pub links: Vec<(PathBuf, PathBuf)>,
}

/// The names, beside a link, that [`super::Disk::replace_link_with_folder_blocking`]
/// fills a folder under and sets the link aside under. The caller builds
/// them, the same way for the same link every time, so a later
/// [`super::Disk::settle_link_swap_blocking`] finds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkSwapNames {
    pub staging: PathBuf,
    pub aside: PathBuf,
}

/// How [`super::Disk::replace_link_with_folder_blocking`] ended. Every
/// outcome but [`Self::Replaced`] leaves the link at its name as it was.
#[derive(Debug)]
pub enum LinkSwap {
    /// The filled folder took the link's name and the link is gone.
    Replaced,
    /// The name no longer held the link that was read: nothing was swapped.
    LinkChanged,
    /// The filesystem cannot hold the links: nothing was swapped.
    LinksNotPossible,
    /// Something failed and what was done was undone, but for the names in
    /// `left`, for a later settle.
    Failed {
        error: DiskError,
        left: Vec<PathBuf>,
    },
}

/// How [`super::Disk::settle_link_swap_blocking`] ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkSwapSettle {
    /// The filled folder holds the link's name and the link is gone.
    Finished,
    /// The link holds its name again, or never left it, and the filled
    /// folder is gone.
    Undone,
    /// The names hold nothing a swap leaves, something else, or what could
    /// not be settled: nothing more was done.
    LeftAsIs,
}

impl super::Disk {
    /// Fill a folder at `names.staging` by `plan` and swap it in for the
    /// link at `link`, which read `expected_raw` when the caller read it.
    ///
    /// 1. The staging folder is created; one already there is left for a
    ///    settle, and nothing more is done.
    /// 2. Its folders and links are created.
    /// 3. While `link` is still a link reading `expected_raw`, it is renamed
    ///    to `names.aside`, never replacing anything.
    /// 4. The staging folder is moved onto the link's name as
    ///    [`Self::move_folder_to_free_name_blocking`] moves it; on failure
    ///    the link is put back.
    /// 5. The set-aside link is removed.
    ///
    /// Anything failing before step 5 removes the staging folder's links and
    /// folders again. Only what this call built is removed, and the link,
    /// only once the folder holds its name. Nothing behind the link, or
    /// behind any link made, is read or changed.
    ///
    /// Probes: one folder creation per folder and one link per link; one
    /// read of `link` and one link read; two renames, one more on the
    /// fallback of step 4; one read and one removal of the set-aside link.
    pub fn replace_link_with_folder_blocking(
        &self,
        link: &Path,
        expected_raw: &Path,
        plan: &LinkFolderPlan,
        names: &LinkSwapNames,
    ) -> LinkSwap {
        // The folder the link sits in is judged once; the names made in the
        // new folder and beside the link are this conversion's own.
        let staging = &names.staging;
        if let Err(error) = self.judge_write(staging.parent(), super::DiskVerb::CreateDir, staging)
        {
            return LinkSwap::Failed {
                error,
                left: Vec::new(),
            };
        }
        super::already_judged(|| {
            self.replace_link_with_folder_unjudged(link, expected_raw, plan, names)
        })
    }

    fn replace_link_with_folder_unjudged(
        &self,
        link: &Path,
        expected_raw: &Path,
        plan: &LinkFolderPlan,
        names: &LinkSwapNames,
    ) -> LinkSwap {
        let LinkSwapNames { staging, aside } = names;
        if let Err(error) = self.create_dir_blocking(staging, super::Parents::MustExist) {
            return LinkSwap::Failed {
                error,
                left: Vec::new(),
            };
        }
        let undo = |outcome: LinkSwap| -> LinkSwap {
            let kept = match self.remove_links_and_empty_folders_blocking(staging) {
                super::BuiltFolderRemoval::Kept { .. } => vec![staging.clone()],
                _ => Vec::new(),
            };
            if kept.is_empty() {
                return outcome;
            }
            tracing::warn!(
                folder = %staging.display(),
                "a folder of links built for a link could not be removed again; the next settle removes it"
            );
            match outcome {
                LinkSwap::Failed { error, mut left } => {
                    left.extend(kept);
                    LinkSwap::Failed { error, left }
                }
                other => other,
            }
        };
        for at in &plan.folders {
            if let Err(error) =
                self.create_dir_blocking(&staging.join(at), super::Parents::MustExist)
            {
                return undo(LinkSwap::Failed {
                    error,
                    left: Vec::new(),
                });
            }
        }
        for (at, target) in &plan.links {
            match self.link_blocking(target, &staging.join(at), super::Link::Symbolic) {
                Ok(super::LinkOutcome::Linked) => {}
                Ok(super::LinkOutcome::NotPossible) => return undo(LinkSwap::LinksNotPossible),
                Err(error) => {
                    return undo(LinkSwap::Failed {
                        error,
                        left: Vec::new(),
                    });
                }
            }
        }
        // The link is set aside only while it is still the link that was read.
        let unchanged = self.uncached_blocking(link).is(EntryKind::Symlink)
            && matches!(
                self.read_link_at_blocking(link),
                super::LinkRead::Link(now) if now.as_path() == expected_raw
            );
        if !unchanged {
            return undo(LinkSwap::LinkChanged);
        }
        if let Err(error) = self.move_exclusive_blocking(link, aside) {
            return undo(LinkSwap::Failed {
                error,
                left: Vec::new(),
            });
        }
        if let Err(error) = self.move_folder_to_free_name_blocking(staging, link) {
            if let Err(restore) = self.move_exclusive_blocking(aside, link) {
                tracing::warn!(
                    link = %link.display(),
                    error = %restore,
                    "could not put a link back after its folder of links failed to take its name; the next settle restores it"
                );
                let mut left = vec![aside.clone(), staging.clone()];
                left.extend(error.left().map(|left| left.at().to_path_buf()));
                return LinkSwap::Failed { error, left };
            }
            let left = error.left().map(|left| left.at().to_path_buf());
            return match undo(LinkSwap::Failed {
                error,
                left: Vec::new(),
            }) {
                LinkSwap::Failed {
                    error,
                    left: mut kept,
                } => {
                    kept.extend(left);
                    LinkSwap::Failed { error, left: kept }
                }
                other => other,
            };
        }
        if let Err(error) = self.remove_link_blocking(aside) {
            tracing::warn!(
                link = %link.display(),
                error = %error,
                "could not remove a link its folder of links replaced; the next settle removes it"
            );
        }
        LinkSwap::Replaced
    }

    /// Finish or undo a [`Self::replace_link_with_folder_blocking`] of the
    /// link at `link` that was cut short, by what its names hold now:
    ///
    /// - the set-aside link, no name at `link` and the filled folder: the
    ///   folder takes the name and the link is removed;
    /// - the set-aside link, an empty folder at `link` that a rename fallback
    ///   reserved, and the filled folder: the filled folder replaces the
    ///   empty one, or the empty one is removed, only while it is empty, and
    ///   the filled one takes the name; then the link is removed;
    /// - the set-aside link and nothing else: the link is put back;
    /// - the set-aside link and a folder at `link`: the link is removed;
    /// - the filled folder beside the link, holding only links and folders:
    ///   its links and folders are removed.
    ///
    /// Anything else is left as it is. Probes: one read of each name, then
    /// what the step takes: at most two renames, one listing and one
    /// removal of the reserved folder, and one read and one removal of the
    /// link; undoing a filled folder reads it as
    /// [`Self::holds_only_links_and_folders_blocking`] does, then lists and
    /// removes it as [`Self::remove_links_and_empty_folders_blocking`] does.
    pub fn settle_link_swap_blocking(&self, link: &Path, names: &LinkSwapNames) -> LinkSwapSettle {
        super::already_judged(|| self.settle_link_swap_unjudged(link, names))
    }

    fn settle_link_swap_unjudged(&self, link: &Path, names: &LinkSwapNames) -> LinkSwapSettle {
        let LinkSwapNames { staging, aside } = names;
        let kind = |path: &Path| self.uncached_blocking(path);
        let staging_now = kind(staging);
        let aside_now = kind(aside);
        let link_now = kind(link);
        let staging_is_folder = staging_now.is(EntryKind::Directory);
        let removed_aside = || {
            matches!(
                self.remove_link_blocking(aside),
                Ok(super::LinkRemoval::Removed | super::LinkRemoval::AlreadyAbsent)
            )
        };
        let settled = if aside_now.is(EntryKind::Symlink) {
            match (link_now.exists(), staging_now.exists()) {
                // Cut short between the two renames: finish.
                (Some(false), Some(true)) if staging_is_folder => (self
                    .move_folder_to_free_name_blocking(staging, link)
                    .is_ok()
                    && removed_aside())
                .then_some(LinkSwapSettle::Finished),
                // Cut short inside the rename fallback, with the name
                // reserved by an empty folder: finish.
                (Some(true), Some(true))
                    if staging_is_folder && link_now.is(EntryKind::Directory) =>
                {
                    (self.fill_reserved_folder(staging, link) && removed_aside())
                        .then_some(LinkSwapSettle::Finished)
                }
                // Cut short after the link was set aside: put it back.
                (Some(false), Some(false)) => self
                    .move_exclusive_blocking(aside, link)
                    .is_ok()
                    .then_some(LinkSwapSettle::Undone),
                // Cut short before the set-aside link was removed: finish.
                (Some(true), Some(false)) if link_now.is(EntryKind::Directory) => {
                    removed_aside().then_some(LinkSwapSettle::Finished)
                }
                _ => None,
            }
        } else if aside_now.exists() == Some(false)
            && staging_is_folder
            && link_now.is(EntryKind::Symlink)
            && self.holds_only_links_and_folders_blocking(staging)
        {
            // Cut short while the folder was being filled: undo. Only while
            // the link it was filled for still holds its name and the folder
            // holds nothing but links and folders, the shape a fill leaves;
            // anything else at these names is not known to be a swap's and
            // is kept whole.
            matches!(
                self.remove_links_and_empty_folders_blocking(staging),
                super::BuiltFolderRemoval::Removed | super::BuiltFolderRemoval::AlreadyAbsent
            )
            .then_some(LinkSwapSettle::Undone)
        } else {
            None
        };
        settled.unwrap_or_else(|| {
            tracing::warn!(
                link = %link.display(),
                "left an interrupted swap of a link for a folder of links as it is"
            );
            LinkSwapSettle::LeftAsIs
        })
    }

    /// Move the filled folder `staging` onto `reserved`, an empty folder a
    /// rename fallback left at the name: replacing it by rename on Unix, or
    /// else removing it, only while it is empty, and moving onto the free
    /// name.
    fn fill_reserved_folder(&self, staging: &Path, reserved: &Path) -> bool {
        if self.has_entries_blocking(reserved).ok() != Some(false) {
            return false;
        }
        if cfg!(unix) && self.move_replacing_blocking(staging, reserved).is_ok() {
            return true;
        }
        self.remove_blocking(reserved, Remove::EmptyDir).is_ok()
            && self
                .move_folder_to_free_name_blocking(staging, reserved)
                .is_ok()
    }
}
