//! File versions as location rows store them, read without changing the
//! text, so rows written by any earlier version still read.
//!
//! On unix a version is `dev:ino:len:mtime:mtime_nsec:ctime:ctime_nsec`; a
//! symlink's is `symlink:<target>:<modified>`, and other platforms write
//! `len:<scheme>:<value>`. Only the leading `:`-separated fields are read.
//!
//! File numbers only ever say "the same file". One nonzero device and file
//! number on both sides is that quick yes; any other pair, a number that
//! moved, a zero number or none, says nothing: not that the file changed,
//! not that it was replaced. Only [`StoredVersion::link_group`] answers
//! [`Sameness::Different`], for grouping a hardlinked file's names, since a
//! hard link is defined by its number. Where these say
//! [`Sameness::CannotTell`], the caller settles the question by content
//! through the disk service.
//!
//! A symlink's leading fields are a prefix of its target and the link's own
//! time, so two symlink versions read alike are one link text, and say
//! nothing about the file it names. The other platforms' spelling holds no
//! file number, so it never says the same file.

use crate::Sameness;

/// The fields that name the file.
const FILE_FIELDS: usize = 2;
/// The fields that name the file and its content.
const CONTENT_FIELDS: usize = 5;

/// What a version read now says of the file a recorded one names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Since {
    /// The same file by its numbers, at the recorded length and time.
    Unchanged,
    /// The same file by its numbers, its length or time moved.
    Written,
    /// The numbers do not say.
    Unsaid,
}

/// One stored version, borrowed. No probe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoredVersion<'a>(&'a str);

impl<'a> StoredVersion<'a> {
    pub fn new(text: &'a str) -> Self {
        Self(text)
    }

    /// Whether both versions name one file: [`Sameness::Same`] for one
    /// device and one nonzero file number, or one symlink text, and
    /// [`Sameness::CannotTell`] for anything else, since numbers that differ
    /// or are missing never say two files.
    pub fn same_file(self, other: Self) -> Sameness {
        self.compare(other, FILE_FIELDS)
    }

    /// Whether both versions name one file, by its numbers, at the length and
    /// modification time recorded: [`Sameness::Same`] only then, or for one
    /// symlink text, and [`Sameness::CannotTell`] for anything else. A length
    /// or time that moved under the same numbers never says the content
    /// changed either; it only leaves the question to a content check.
    pub fn same_content(self, other: Self) -> Sameness {
        self.compare(other, CONTENT_FIELDS)
    }

    /// What this version, read now, says of the file `recorded` names:
    /// [`Since::Unchanged`] for the same numbers at the recorded length and
    /// modification time, or one symlink text; [`Since::Written`] for the
    /// same numbers with either moved, the file written since; and
    /// [`Since::Unsaid`] where the numbers moved or are missing, which says
    /// nothing and leaves the question to a content check. No probe.
    pub fn since(self, recorded: Self) -> Since {
        match (self.same_content(recorded), self.same_file(recorded)) {
            (Sameness::Same, _) => Since::Unchanged,
            (_, Sameness::Same) => Since::Written,
            _ => Since::Unsaid,
        }
    }

    /// Whether both versions are names of one hardlinked file, for grouping
    /// the names a link count counts: [`Sameness::Same`] as
    /// [`Self::same_file`] says; [`Sameness::Different`] for two nonzero
    /// file numbers that differ or sit on two devices, for two symlink versions
    /// that differ, and for a symlink beside a numbered file; and
    /// [`Sameness::CannotTell`] for anything else.
    ///
    /// This is the one place file numbers tell two files apart. A hard link
    /// is defined by its number and never spans devices: two names of one
    /// file share both, so two nonzero numbers that differ in either are two
    /// link groups by definition, whatever their content. Both versions are read in the
    /// same pass as the link count that counts the names. Content cannot
    /// answer this question, since two separate files can hold the same
    /// bytes. A zero or missing number still says nothing. No answer here selects a file for removal.
    pub fn link_group(self, other: Self) -> Sameness {
        if self.same_file(other) == Sameness::Same {
            return Sameness::Same;
        }
        let apart = match (self.is_symlink(), other.is_symlink()) {
            (true, true) => true,
            (true, false) => other.numbered(),
            (false, true) => self.numbered(),
            (false, false) => self.numbered() && other.numbered(),
        };
        match apart {
            true => Sameness::Different,
            false => Sameness::CannotTell,
        }
    }

    fn numbered(self) -> bool {
        self.file_number().is_some_and(|number| number != 0)
    }

    /// The device and file number as one key, for finding versions that
    /// name one file; `None` for a symlink's version and for text with fewer
    /// fields. A zero number is kept: a caller that groups by the key to find
    /// two names of one file treats every such name as possibly one file.
    pub fn file_key(self) -> Option<String> {
        if self.is_symlink() {
            return None;
        }
        let mut fields = self.0.split(':');
        Some(format!("{}:{}", fields.next()?, fields.next()?))
    }

    fn compare(self, other: Self, fields: usize) -> Sameness {
        let alike = || {
            self.0
                .split(':')
                .take(fields)
                .eq(other.0.split(':').take(fields))
        };
        let one_file =
            (self.numbered() && other.numbered()) || (self.is_symlink() && other.is_symlink());
        match one_file && alike() {
            true => Sameness::Same,
            false => Sameness::CannotTell,
        }
    }

    /// The length and modification time of a unix version, its third to
    /// fifth fields, as written; `None` for a symlink's version and for any
    /// other spelling. Read only by the record fit in the hash service.
    pub(crate) fn length_and_time(self) -> Option<(&'a str, &'a str, &'a str)> {
        self.file_number()?;
        let mut fields = self.0.split(':').skip(FILE_FIELDS);
        Some((fields.next()?, fields.next()?, fields.next()?))
    }

    /// Whether this is a symlink's version, whose text is the link's own
    /// and names no file.
    pub fn is_symlink(self) -> bool {
        self.0.starts_with("symlink:")
    }

    /// The file number of a unix version, whose first two fields are a
    /// device and a file number; `None` for any other spelling.
    fn file_number(self) -> Option<u64> {
        if self.is_symlink() {
            return None;
        }
        let mut fields = self.0.split(':');
        let device = fields.next()?;
        let number = fields.next()?;
        let digits = |field: &str| !field.is_empty() && field.bytes().all(|b| b.is_ascii_digit());
        if !digits(device) || !digits(number) {
            return None;
        }
        number.parse().ok()
    }
}

/// What a restore records of the name it restores to, as text compared
/// whole: `file:<len>:<secs>:<nanos>` for a file (`unknown` for a time not
/// read), and `symlink`, `non-file` or `missing` otherwise. No probe.
pub fn restore_target_state(reading: crate::PathReading) -> String {
    match reading.kind() {
        Some(crate::EntryKind::Symlink) => "symlink".to_string(),
        Some(crate::EntryKind::File) => {
            let modified = reading
                .modified()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| format!("{}:{}", duration.as_secs(), duration.subsec_nanos()))
                .unwrap_or_else(|| "unknown".to_string());
            format!("file:{}:{modified}", reading.size().unwrap_or(0))
        }
        Some(_) => "non-file".to_string(),
        None => "missing".to_string(),
    }
}
