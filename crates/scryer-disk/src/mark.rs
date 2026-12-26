//! What one read of a file said about which file it is and which version of
//! it, kept opaque. A caller holds a [`Mark`] and asks what it means: is this
//! path still that file, are these two one file, are they on one volume. No
//! number in it is handed out.
//!
//! A mark carries whatever the platform offered: the device and inode on
//! unix, a zero inode included; the volume serial and file index on Windows,
//! the index only on a volume that keeps it for a file's life; and length
//! and times everywhere. Each answer says when the platform's facts were not
//! enough to tell.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::backend::RawStat;
use super::reading::EntryKind;
use super::{Check, ContentHashes, ContentSample, Depth};

/// Whether two marks are one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sameness {
    Same,
    Different,
    /// The platform gave no file number for one of them, or gave zero for
    /// both, which some network and FUSE filesystems report for every file.
    CannotTell,
}

/// Whether two paths name one directory entry, as far as one cheap look
/// tells. Only [`super::Disk::remove_source_beside_checked_blocking`] settles it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryAlias {
    /// The paths are one as written, or both read as one file that the read
    /// does not show to have another name.
    Same,
    /// Nothing here shows one entry. They may still be one, through a linked
    /// or mounted folder, another spelling, or a link at the second path.
    Distinct,
    /// The read of the source failed. Nothing is guessed.
    CannotTell,
}

impl super::Disk {
    /// Whether `dest` plainly names the directory entry `source` names: a
    /// cheap early refusal, never a proof that the two are separate. `dest_read`
    /// is the caller's read of `dest` itself, links not followed.
    ///
    /// Paths that are one as written are one entry and read nothing. Another
    /// spelling of the same name is not judged here: on a volume that tells
    /// case apart it is another file. A destination the read shows to have
    /// another name is not judged further. Otherwise the source is read once,
    /// links not followed, and one file is one entry.
    pub fn entry_alias_blocking(&self, source: &Path, dest: &Path, dest_read: &Mark) -> EntryAlias {
        if source == dest {
            return EntryAlias::Same;
        }
        if dest_read.has_other_names() {
            return EntryAlias::Distinct;
        }
        match self.fingerprint_blocking(source) {
            Ok(read) => Self::entry_alias_of(source, &read, dest, dest_read),
            Err(_) => EntryAlias::CannotTell,
        }
    }

    /// [`Self::entry_alias_blocking`] for a caller that already holds
    /// `source_read`, its read of `source` itself, links not followed. Reads
    /// nothing, so it never answers [`EntryAlias::CannotTell`].
    pub fn entry_alias_of(
        source: &Path,
        source_read: &Mark,
        dest: &Path,
        dest_read: &Mark,
    ) -> EntryAlias {
        if source == dest {
            return EntryAlias::Same;
        }
        if dest_read.has_other_names() {
            return EntryAlias::Distinct;
        }
        match source_read.same_file(dest_read) {
            Sameness::Same => EntryAlias::Same,
            Sameness::Different | Sameness::CannotTell => EntryAlias::Distinct,
        }
    }
}

/// What a caller holds that a marked file's content can be held to, once
/// the file numbers do not say the name still holds that file.
#[derive(Clone, Debug)]
pub enum Witness {
    /// Another file that holds the content the marked file held: the two
    /// are compared, at the depth asked.
    File(PathBuf),
    /// What a copy streamed out of the marked file: its hashes, and the
    /// sample taken of those bytes as they passed.
    Streamed {
        hashes: ContentHashes,
        sample: ContentSample,
    },
    /// The sample an earlier read took of the marked file's content, with
    /// no hashes of the whole: a live sample of the name is held to it at
    /// every depth, since the witness holds no more than that sample.
    Sampled(ContentSample),
}

/// Whether a name still holds a marked file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holding {
    /// Its file numbers say it is the marked file. No content was read.
    Numbered,
    /// Its numbers do not say, and its content matched the witness at the
    /// depth asked.
    Verified,
    /// Its content differs from the witness.
    Differs,
    /// Nothing is told: the name did not read, a file did not read whole or
    /// changed while it was read. The words say why.
    Unsettled(String),
}

impl Holding {
    /// Whether the name was shown to hold the marked file.
    pub fn holds(&self) -> bool {
        matches!(self, Self::Numbered | Self::Verified)
    }
}

impl super::Disk {
    /// Whether `name` still holds the file `marked` was read of. One nonzero
    /// file number on one named volume, with the length and modification
    /// time `marked` recorded, says it does. Otherwise the numbers say
    /// nothing, not even that it is another file, and the content settles
    /// it: `name` is held to `witness` at `depth`, the operator's setting, by
    /// [`Self::check_blocking`] against another file or by
    /// [`Self::check_copy_source_blocking`] against what a copy streamed. A
    /// length or modification time that moved never answers on its own: it
    /// only sends one file's read to the content check. Nothing is changed.
    ///
    /// Probes: one read of `name`, links not followed. Where its numbers do
    /// not say, one open of `name` (and of the witness file) and two stats of
    /// each handle, each read whole at [`Depth::Full`] and sampled otherwise.
    pub fn still_holds_blocking(
        &self,
        name: &Path,
        marked: &Mark,
        witness: &Witness,
        depth: Depth,
    ) -> Holding {
        match self.fingerprint_blocking(name) {
            Ok(now) => self.still_holds_read_blocking(name, marked, &now, witness, depth),
            Err(reading) => Holding::Unsettled(format!(
                "{} did not read: {}",
                name.display(),
                reading.describe_absence()
            )),
        }
    }

    /// [`Self::still_holds_blocking`] for a caller that has just read `name`
    /// as `now`, links not followed. Where the numbers say, reads nothing.
    pub fn still_holds_read_blocking(
        &self,
        name: &Path,
        marked: &Mark,
        now: &Mark,
        witness: &Witness,
        depth: Depth,
    ) -> Holding {
        if marked.numbered_unwritten(now) {
            return Holding::Numbered;
        }
        let check = match witness {
            Witness::File(other) => self.check_blocking(name, other, depth),
            Witness::Streamed { hashes, sample } => {
                self.check_copy_source_blocking(name, hashes, sample, depth)
            }
            Witness::Sampled(sample) => self.check_sample_blocking(name, sample),
        };
        match check {
            Check::Same => Holding::Verified,
            Check::Differs => Holding::Differs,
            Check::Changed => {
                Holding::Unsettled(format!("{} changed while it was checked", name.display()))
            }
            Check::Unread(said) => Holding::Unsettled(said.to_string()),
        }
    }

    /// [`Self::still_holds_blocking`] off the async runtime.
    ///
    /// Probes as [`Self::still_holds_blocking`], on a blocking thread.
    pub async fn still_holds(
        &self,
        name: impl Into<PathBuf>,
        marked: &Mark,
        witness: Witness,
        depth: Depth,
    ) -> Holding {
        let (disk, name, marked) = (self.clone(), name.into(), marked.clone());
        tokio::task::spawn_blocking(move || {
            disk.still_holds_blocking(&name, &marked, &witness, depth)
        })
        .await
        .unwrap_or_else(|error| Holding::Unsettled(error.to_string()))
    }
}

/// How two names stand, told apart in the order of evidence: their numbers
/// first, then their content at the operator's depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pair {
    /// Their file numbers say one regular file, of one length and time. No
    /// content was read.
    OneFile,
    /// Their content differs at the depth asked: two separate files. No
    /// listing or rename is needed to say so.
    Differs,
    /// Their numbers do not say, and their content matched at the depth
    /// asked. Whether they are two directory entries is still open: only a
    /// listing or setting one aside settles that.
    Matched,
    /// Nothing is told: a name did not read, or a file changed while it was
    /// read. The words say why.
    Unsettled(String),
}

impl super::Disk {
    /// How the names `left` and `right`, just read as `left_read` and
    /// `right_read` (links not followed), stand. Equal numbers on regular
    /// files whose length and time agree say one file; anything else is
    /// settled by [`Self::check_blocking`] at `depth`, the operator's
    /// setting. A length or time never answers on its own.
    ///
    /// Probes: none where the numbers say one file. Otherwise one open of
    /// each name and two stats of each handle, each read whole at
    /// [`Depth::Full`] and sampled otherwise.
    pub fn tell_pair_blocking(
        &self,
        left: &Path,
        left_read: &Mark,
        right: &Path,
        right_read: &Mark,
        depth: Depth,
    ) -> Pair {
        if left_read.numbers_say_one_file(right_read) {
            return Pair::OneFile;
        }
        match self.check_blocking(left, right, depth) {
            Check::Same => Pair::Matched,
            Check::Differs => Pair::Differs,
            Check::Changed => Pair::Unsettled(format!(
                "{} or {} changed while they were compared",
                left.display(),
                right.display()
            )),
            Check::Unread(said) => Pair::Unsettled(said.to_string()),
        }
    }

    /// [`Self::tell_pair_blocking`] off the async runtime, on a blocking
    /// thread. Probes as that.
    pub async fn tell_pair(
        &self,
        left: impl Into<PathBuf>,
        left_read: &Mark,
        right: impl Into<PathBuf>,
        right_read: &Mark,
        depth: Depth,
    ) -> Pair {
        let (disk, left, right) = (self.clone(), left.into(), right.into());
        let (left_read, right_read) = (left_read.clone(), right_read.clone());
        tokio::task::spawn_blocking(move || {
            disk.tell_pair_blocking(&left, &left_read, &right, &right_read, depth)
        })
        .await
        .unwrap_or_else(|error| Pair::Unsettled(error.to_string()))
    }
}

/// What moved between two reads of one name, numbers aside: never which
/// file it is. File numbers only ever say two reads are one file, so they
/// take no part here; whether the name still holds a marked file is
/// [`super::Disk::still_holds_blocking`]'s to settle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drift {
    /// Nothing read about it differs.
    Untouched,
    /// Its length, modification time and owner held; its change time or
    /// creation time did not.
    Touched,
    /// Its length and modification time held; its owner did not.
    Reowned,
    /// Its length or modification time differs.
    Rewritten,
    /// One of the marks names a volume only, so there is nothing to compare.
    CannotTell,
}

impl Drift {
    /// Nothing read about it differs. `false` when that is not shown.
    pub fn is_untouched(self) -> bool {
        self == Self::Untouched
    }

    /// Its length and modification time held. `false` when that is not
    /// shown.
    pub fn is_unwritten(self) -> bool {
        self.is_unwritten_by_its_owner() || self == Self::Reowned
    }

    /// [`Self::is_unwritten`], and its owner held too.
    pub fn is_unwritten_by_its_owner(self) -> bool {
        matches!(self, Self::Untouched | Self::Touched)
    }
}

/// What two reads' file numbers say. They only ever say "one file": numbers
/// that differ, or are missing, say nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Numbers {
    /// One nonzero file number on one named volume: one file.
    OneFile,
    /// One nonzero file number, on volumes that differ or one not named: a
    /// second view of one folder can name another volume, and two volumes
    /// can number a file alike, so this is the one answer that is neither.
    OffVolume,
    /// Nothing is said.
    Unsaid,
}

/// What a new hard link's name must show to be the file it was made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LinkLane {
    /// One volume and one file number: it is the link.
    Identity,
    /// The numbers do not say: its content must match the source's.
    Content,
    /// Nothing here can prove it: a read the disk service did not take, or
    /// not a regular file.
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Volume {
    Unix(u64),
    Windows(u64),
    Unknown,
}

/// `text` as [`Mark::to_stored`] writes it now, where an earlier mark stored
/// a Windows volume serial of zero as a volume.
fn zero_serial_as_unknown(text: &str) -> String {
    if text == format!("{WINDOWS_LANE}0") {
        return UNKNOWN_LANE.to_owned();
    }
    let mut fields: Vec<&str> = text.split(':').collect();
    if fields.first() == Some(&STORED_TAG) && fields.get(6) == Some(&"w0") {
        fields[6] = "-";
    }
    fields.join(":")
}

impl Volume {
    /// A Windows volume by its serial. A serial of zero names none: it is
    /// what a volume that has none reads as, and a stat that reads it keeps
    /// no volume either.
    fn windows(serial: u64) -> Self {
        match serial {
            0 => Self::Unknown,
            serial => Self::Windows(serial),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Facts {
    kind: EntryKind,
    len: u64,
    modified: Option<SystemTime>,
    changed: Option<(i64, i64)>,
    created: Option<SystemTime>,
    owner: Option<u32>,
    /// How many names the file has, where the read said; never stored.
    links: Option<u64>,
}

/// One read of a file, opaque. See the module text.
#[derive(Clone, Debug)]
pub struct Mark {
    volume: Volume,
    file: Option<u64>,
    /// Absent for a mark that names a volume only.
    facts: Option<Facts>,
    /// Whether the disk service read this mark itself, by its own stat of a
    /// name. A mark rebuilt from stored text or from a volume number is not,
    /// and neither is one built from std metadata, whether a caller held it
    /// or the service took it from a handle it opened: on Windows std's
    /// metadata names no volume or file. None of those ever proves a link.
    fresh: bool,
}

const STORED_TAG: &str = "mark1";
const UNIX_LANE: &str = "unix-dev:";
const WINDOWS_LANE: &str = "windows-volume:";
pub(crate) const UNKNOWN_LANE: &str = "unknown-volume";

impl Mark {
    pub(crate) fn of_stat(stat: &RawStat) -> Self {
        let (volume, file) = match (stat.extra.device, stat.extra.serial) {
            (Some(device), _) => (Volume::Unix(device), stat.extra.inode),
            (None, Some(serial)) => (
                Volume::Windows(serial),
                stat.extra.inode.filter(|_| !stat.extra.unnumbered),
            ),
            (None, None) => (Volume::Unknown, None),
        };
        Self {
            volume,
            file,
            facts: Some(Facts {
                kind: stat.kind,
                len: stat.len,
                modified: stat.modified,
                changed: stat.extra.changed,
                created: stat.extra.created,
                owner: stat.extra.owner,
                links: stat.links,
            }),
            fresh: true,
        }
    }

    /// The mark of the volume the platform numbers `number`, a unix device
    /// or a Windows volume serial. A serial of zero names no volume, as a
    /// stat that reads one does. No probe. Only for the import worker, whose
    /// payload carries that number until it carries a mark instead.
    #[doc(hidden)]
    pub fn on_volume(number: u64) -> Self {
        Self {
            volume: if cfg!(unix) {
                Volume::Unix(number)
            } else if cfg!(windows) {
                Volume::windows(number)
            } else {
                Volume::Unknown
            },
            file: None,
            facts: None,
            fresh: false,
        }
    }

    /// The mark of what an open handle said about its own file. No probe of
    /// a name, so it never proves a link.
    pub(crate) fn of_handle(stat: &RawStat) -> Self {
        Self {
            fresh: false,
            ..Self::of_stat(stat)
        }
    }

    /// The mark of metadata a caller already holds from an open handle. No
    /// probe. The disk service did not read it, so it never proves a link.
    pub fn of(metadata: &std::fs::Metadata) -> Self {
        Self {
            fresh: false,
            ..Self::of_stat(&RawStat::of(metadata))
        }
    }

    /// Whether the read named the volume the path is on.
    pub fn names_volume(&self) -> bool {
        self.volume != Volume::Unknown
    }

    /// Whether both marks are one file, by their numbers alone:
    /// [`Sameness::Same`] for one nonzero file number on one named volume,
    /// and [`Sameness::CannotTell`] for everything else. Numbers never say
    /// two marks are two files: a mount can renumber one file between two
    /// reads, or give it another number under another spelling, and a file
    /// reached through two mounts can read as on two volumes. Where the
    /// answer is not [`Sameness::Same`], only a content check settles it:
    /// [`super::Disk::still_holds_blocking`]. Never [`Sameness::Different`].
    /// No probe.
    pub fn same_file(&self, other: &Self) -> Sameness {
        match self.numbers(other) {
            Numbers::OneFile => Sameness::Same,
            Numbers::OffVolume | Numbers::Unsaid => Sameness::CannotTell,
        }
    }

    /// Whether both reads carry a nonzero file number and they are not one
    /// file's: the numbers moved. That says nothing about which file either
    /// is; it tells a caller that numbers will not answer for it. No probe.
    pub(crate) fn numbers_moved(&self, other: &Self) -> bool {
        let numbered = |file: Option<u64>| file.is_some_and(|number| number != 0);
        numbered(self.file) && numbered(other.file) && self.numbers(other) != Numbers::OneFile
    }

    /// What the two reads' file numbers say. No probe.
    pub(crate) fn numbers(&self, other: &Self) -> Numbers {
        match (self.file, other.file) {
            (Some(here), Some(there)) if here != 0 && here == there => {
                match self.same_volume(other) {
                    Sameness::Same => Numbers::OneFile,
                    Sameness::Different | Sameness::CannotTell => Numbers::OffVolume,
                }
            }
            _ => Numbers::Unsaid,
        }
    }

    /// How this mark, read of a name just hard-linked, can be the file
    /// `seen` was read as before the link. One nonzero file number on one
    /// named volume is the link. Anything else the numbers leave unsaid, so
    /// the content must say: a mount can number the new name apart from the
    /// file it names. `seen` and the link must both be the disk service's own
    /// reads of a regular file: a stored mark, a volume-only mark or one
    /// built from std metadata never proves. No probe.
    pub(crate) fn link_of(&self, seen: &Self) -> LinkLane {
        let (Some(linked), Some(_)) = (self.facts, seen.facts) else {
            return LinkLane::No;
        };
        if !self.fresh || !seen.fresh || linked.kind != EntryKind::File {
            return LinkLane::No;
        }
        match self.numbers(seen) {
            Numbers::OneFile => LinkLane::Identity,
            Numbers::OffVolume | Numbers::Unsaid => LinkLane::Content,
        }
    }

    /// The length read; `None` for a mark that names a volume only.
    #[expect(
        clippy::len_without_is_empty,
        reason = "Length is optional file metadata"
    )]
    pub fn len(&self) -> Option<u64> {
        self.facts.map(|facts| facts.len)
    }

    /// Whether both marks are on one volume, so they share its space. A
    /// rename between them can still be refused: two bind mounts of one
    /// device do not rename across. No probe.
    pub fn same_volume(&self, other: &Self) -> Sameness {
        match (self.volume, other.volume) {
            (Volume::Unknown, _) | (_, Volume::Unknown) => Sameness::CannotTell,
            (left, right) if left == right => Sameness::Same,
            _ => Sameness::Different,
        }
    }

    /// What moved between this mark and a later read of the same name,
    /// numbers aside: whether the file was written, reowned or touched
    /// between the two, never whether it is the same file. No probe. What
    /// kind of entry it is does not enter into it.
    pub fn compare(&self, later: &Self) -> Drift {
        let (Some(before), Some(after)) = (self.facts, later.facts) else {
            return Drift::CannotTell;
        };
        if before.len != after.len || before.modified != after.modified {
            Drift::Rewritten
        } else if before.owner != after.owner {
            Drift::Reowned
        } else if before.changed != after.changed || before.created != after.created {
            Drift::Touched
        } else {
            Drift::Untouched
        }
    }

    /// This mark without the link count it was read with, which is never
    /// stored.
    #[cfg(test)]
    pub(crate) fn as_stored(&self) -> Self {
        let mut mark = self.clone();
        if let Some(facts) = &mut mark.facts {
            facts.links = None;
        }
        mark.fresh = false;
        mark
    }

    /// Whether `now`, a later read of the same name, carries this mark's
    /// nonzero file number on its named volume, and so is the file this mark
    /// was read of. `false` says nothing: not that the name holds another
    /// file. Where it is `false`, [`super::Disk::still_holds_blocking`]
    /// settles it by content. No probe.
    pub fn still_marks(&self, now: &Self) -> bool {
        self.numbers(now) == Numbers::OneFile
    }

    /// Whether `now` is the file this mark was read of by its numbers, and
    /// its length and modification time have not moved since: the quick yes
    /// of [`super::Disk::still_holds_blocking`]. `false` says nothing; it
    /// only sends the question to a content check. No probe.
    pub(crate) fn numbered_unwritten(&self, now: &Self) -> bool {
        self.still_marks(now) && self.compare(now) != Drift::Rewritten
    }

    /// Whether this read and `other` are one regular file by their numbers,
    /// with one length and time: the first step of
    /// [`super::Disk::tell_pair_blocking`]. `false` says nothing about two
    /// files; only their content can. No probe.
    pub fn numbers_say_one_file(&self, other: &Self) -> bool {
        self.kind() == Some(EntryKind::File) && self.numbered_unwritten(other)
    }

    /// Whether this mark, read through the handle that wrote a file, should
    /// give way to `named`, a read of the file's name made right after: this
    /// mark's own numbers tell it apart from no other file, or it carries no
    /// modification time, as a share's write handle reads none, while its
    /// numbers say `named` is that file. The kind and length of `named` are
    /// the caller's to check, and where this mark has no numbers nothing here
    /// says `named` is the file. No probe.
    pub fn yields_to_name_read(&self, named: &Self) -> bool {
        !self.still_marks(self) || (self.modified().is_none() && self.still_marks(named))
    }

    /// The modification time read; `None` where the platform gave none or
    /// for a mark that names a volume only.
    pub fn modified(&self) -> Option<SystemTime> {
        self.facts.and_then(|facts| facts.modified)
    }

    /// Whether a regular file and another mark identify the same file. Uses only the two reads.
    pub fn same_regular_file(&self, other: &Self) -> Sameness {
        if self.kind() == Some(EntryKind::File) {
            self.same_file(other)
        } else {
            Sameness::Different
        }
    }

    /// Whether both reads identify one file and each reports exactly two names.
    pub fn proves_two_names_with(&self, other: &Self) -> bool {
        self.has_two_names() && other.has_two_names() && self.same_file(other) == Sameness::Same
    }

    /// Whether the read said the file has a name besides this one.
    pub fn has_other_names(&self) -> bool {
        self.facts
            .is_some_and(|facts| facts.links.is_some_and(|links| links > 1))
    }

    /// Unknown link counts do not prove this is the file's only name.
    pub fn has_one_name(&self) -> bool {
        self.facts.is_some_and(|facts| facts.links == Some(1))
    }

    /// Whether the read said the file has exactly two names. An unknown
    /// link count is not two.
    pub fn has_two_names(&self) -> bool {
        self.facts.is_some_and(|facts| facts.links == Some(2))
    }

    /// The original version spelling used by persisted location and review rows.
    #[cfg(unix)]
    pub fn legacy_unix_version(&self) -> Option<String> {
        let Volume::Unix(device) = self.volume else {
            return None;
        };
        let file = self.file?;
        let facts = self.facts?;
        let (modified, modified_ns) = since_epoch(facts.modified?);
        // Unix stat rounds seconds down and reports a nonnegative nanos field.
        let (modified, modified_ns) = if modified_ns < 0 {
            (modified.checked_sub(1)?, 1_000_000_000 + modified_ns)
        } else {
            (modified, modified_ns)
        };
        let (changed, changed_ns) = facts.changed?;
        let len = facts.len;
        Some(format!(
            "{device}:{file}:{len}:{modified}:{modified_ns}:{changed}:{changed_ns}"
        ))
    }

    /// What was at the path; `None` for a mark that names a volume only.
    pub fn kind(&self) -> Option<EntryKind> {
        self.facts.map(|facts| facts.kind)
    }

    /// Whether the file was exactly `len` bytes long when read.
    pub fn is_len(&self, len: u64) -> bool {
        self.facts.is_some_and(|facts| facts.len == len)
    }

    /// Whether the file was longer than `limit` bytes when read.
    pub fn exceeds(&self, limit: u64) -> bool {
        self.facts.is_some_and(|facts| facts.len > limit)
    }

    /// A mark of the volume alone, for a caller that keeps where something
    /// is without keeping which file it was.
    pub fn volume(&self) -> Self {
        Self {
            volume: self.volume,
            file: None,
            facts: None,
            fresh: false,
        }
    }

    /// The copy lane for this mark's volume.
    pub(crate) fn lane(&self) -> String {
        match self.volume {
            Volume::Unix(device) => format!("{UNIX_LANE}{device}"),
            Volume::Windows(serial) => format!("{WINDOWS_LANE}{serial}"),
            Volume::Unknown => UNKNOWN_LANE.to_owned(),
        }
    }

    /// The mark in a few words for a log line: its device and file number
    /// where the platform gave them, its length and modification time
    /// otherwise. For a person; nothing reads it back.
    pub fn label(&self) -> String {
        match (self.volume, self.file, self.facts) {
            (Volume::Unix(device), Some(file), _) => format!("dev={device} ino={file}"),
            (Volume::Windows(serial), Some(file), _) => format!("volume={serial} index={file}"),
            (_, _, Some(facts)) => {
                let modified = facts.modified.map(since_epoch).map_or_else(
                    || "unknown".to_owned(),
                    |(seconds, nanos)| {
                        let sign = if seconds < 0 || nanos < 0 { "-" } else { "" };
                        let (seconds, nanos) = (seconds.unsigned_abs(), nanos.unsigned_abs());
                        format!("{sign}{seconds}.{nanos:09}")
                    },
                );
                format!("len={} modified={modified}", facts.len)
            }
            _ => self.lane(),
        }
    }

    /// The mark as text, for a row, a journal or a message. Opaque: only
    /// [`Self::from_stored`] reads it. A volume-only mark is stored as its
    /// lane text.
    pub fn to_stored(&self) -> String {
        let Some(facts) = self.facts else {
            return self.lane();
        };
        let kind = match facts.kind {
            EntryKind::File => 'f',
            EntryKind::Directory => 'd',
            EntryKind::Symlink => 'l',
            EntryKind::Other => 'o',
        };
        let volume = match self.volume {
            Volume::Unix(device) => format!("u{device}"),
            Volume::Windows(serial) => format!("w{serial}"),
            Volume::Unknown => "-".to_owned(),
        };
        let number = |value: Option<u64>| value.map_or("-".to_owned(), |value| value.to_string());
        let pair = |value: Option<(i64, i64)>| {
            value.map_or("-".to_owned(), |(seconds, nanos)| {
                format!("{seconds}.{nanos}")
            })
        };
        [
            STORED_TAG.to_owned(),
            kind.to_string(),
            facts.len.to_string(),
            pair(facts.modified.map(since_epoch)),
            pair(facts.changed),
            pair(facts.created.map(since_epoch)),
            volume,
            number(self.file),
            number(facts.owner.map(u64::from)),
        ]
        .join(":")
    }

    /// The mark [`Self::to_stored`] wrote. `None` for text it did not write,
    /// another spelling of a number it writes included. A Windows volume
    /// serial of zero, which earlier marks stored as a volume, reads as the
    /// unknown volume it is.
    pub fn from_stored(text: &str) -> Option<Self> {
        Self::parsed(text).filter(|mark| {
            let stored = mark.to_stored();
            stored == text || stored == zero_serial_as_unknown(text)
        })
    }

    fn parsed(text: &str) -> Option<Self> {
        let volume_only = |volume| Self {
            volume,
            file: None,
            facts: None,
            fresh: false,
        };
        if text == UNKNOWN_LANE {
            return Some(volume_only(Volume::Unknown));
        }
        if let Some(device) = text.strip_prefix(UNIX_LANE) {
            return Some(volume_only(Volume::Unix(device.parse().ok()?)));
        }
        if let Some(serial) = text.strip_prefix(WINDOWS_LANE) {
            return Some(volume_only(Volume::windows(serial.parse().ok()?)));
        }
        let fields: Vec<&str> = text.split(':').collect();
        let [
            STORED_TAG,
            kind,
            len,
            modified,
            changed,
            created,
            volume,
            file,
            owner,
        ] = fields[..]
        else {
            return None;
        };
        fn number<T: std::str::FromStr>(text: &str) -> Option<Option<T>> {
            if text == "-" {
                Some(None)
            } else {
                text.parse().ok().map(Some)
            }
        }
        fn pair(text: &str) -> Option<Option<(i64, i64)>> {
            if text == "-" {
                return Some(None);
            }
            let (seconds, nanos) = text.split_once('.')?;
            let nanos = nanos
                .parse()
                .ok()
                .filter(|nanos: &i64| nanos.abs() < 1_000_000_000)?;
            Some(Some((seconds.parse().ok()?, nanos)))
        }
        let time = |text| -> Option<Option<SystemTime>> {
            match pair(text)? {
                None => Some(None),
                Some(at) => from_epoch(at).map(Some),
            }
        };
        let volume = match volume.split_at_checked(1)? {
            ("-", "") => Volume::Unknown,
            ("u", device) => Volume::Unix(device.parse().ok()?),
            ("w", serial) => Volume::windows(serial.parse().ok()?),
            _ => return None,
        };
        Some(Self {
            volume,
            file: number(file)?,
            facts: Some(Facts {
                kind: match kind {
                    "f" => EntryKind::File,
                    "d" => EntryKind::Directory,
                    "l" => EntryKind::Symlink,
                    "o" => EntryKind::Other,
                    _ => return None,
                },
                len: len.parse().ok()?,
                modified: time(modified)?,
                // A change time's nanoseconds are a count, never signed.
                changed: pair(changed)?.filter(|(_, nanos)| *nanos >= 0),
                created: time(created)?,
                owner: number(owner)?,
                links: None,
            }),
            fresh: false,
        })
    }
}

/// Seconds and nanoseconds from the epoch, the seconds negative before it.
fn since_epoch(at: SystemTime) -> (i64, i64) {
    match at.duration_since(UNIX_EPOCH) {
        Ok(after) => (
            i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
            i64::from(after.subsec_nanos()),
        ),
        Err(before) => {
            let before = before.duration();
            (
                -i64::try_from(before.as_secs()).unwrap_or(i64::MAX),
                -i64::from(before.subsec_nanos()),
            )
        }
    }
}

fn from_epoch((seconds, nanos): (i64, i64)) -> Option<SystemTime> {
    let span = Duration::new(
        seconds.unsigned_abs(),
        u32::try_from(nanos.unsigned_abs()).ok()?,
    );
    if seconds < 0 || nanos < 0 {
        UNIX_EPOCH.checked_sub(span)
    } else {
        UNIX_EPOCH.checked_add(span)
    }
}
