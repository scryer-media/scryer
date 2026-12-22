//! What the workers of a disc read said of the files Scryer accepted from
//! them.
//!
//! A run may find files held that an earlier one sent, or all of them, and
//! then has nothing of its own to say of them. What was said is kept beside
//! the files, by the BLAKE3 each was accepted by, so every run's report
//! names the damage of every file the import has. A file accepted without a
//! word of it, as when its run ended early, has no record: it is not taken
//! for a good one, and the worker is asked.
//!
//! The record is text: a header, a line for each file, and the BLAKE3 of
//! all that. Anything else is no record.

use std::collections::BTreeMap;

use scryer_transcode_command::ReaderKind;
use scryer_transcode_link::chunks::{Hash, hash_header_value, parse_hash_header};
use scryer_transcode_link::messages::{CacheFacts, PassEnd, PassReport, ReaderAttempt, Unreadable};

const HEADER: &str = "scryer disc read reports 1";
/// A field with nothing in it.
const NONE: &str = "-";

/// How well a file was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Damage {
    Whole,
    /// Its reader could not read these bytes, or cannot say how many.
    Unreadable(Option<u64>),
}

impl Damage {
    /// Both were said of the same bytes: damage once seen stays.
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Whole, other) => other,
            (own, Self::Whole) => own,
            (Self::Unreadable(own), Self::Unreadable(other)) => Self::Unreadable(own.max(other)),
        }
    }

    fn encode(self) -> String {
        match self {
            Self::Whole => "whole".to_owned(),
            Self::Unreadable(None) => "unreadable".to_owned(),
            Self::Unreadable(Some(bytes)) => bytes.to_string(),
        }
    }

    fn decode(text: &str) -> Option<Self> {
        Some(match text {
            "whole" => Self::Whole,
            "unreadable" => Self::Unreadable(None),
            bytes => Self::Unreadable(Some(bytes.parse().ok()?)),
        })
    }
}

/// What the run that delivered a file said of it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FileReport {
    /// The BLAKE3 the file was accepted by: this is said of no other bytes.
    root: Hash,
    reader: Option<ReaderKind>,
    damage: Damage,
    hashes_unverified: bool,
    /// The readers the run tried and how each ended, each pair once.
    tried: Vec<(ReaderKind, PassEnd)>,
}

/// What is known of a read's accepted files, by their place in its list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadRecord {
    files: BTreeMap<u32, FileReport>,
}

fn reader_code(reader: ReaderKind) -> &'static str {
    match reader {
        ReaderKind::FreeMkv => "free_mkv",
        ReaderKind::MakeMkv => "make_mkv",
        ReaderKind::Unknown => "unknown",
    }
}

fn reader_of(code: &str) -> ReaderKind {
    [ReaderKind::FreeMkv, ReaderKind::MakeMkv]
        .into_iter()
        .find(|reader| reader_code(*reader) == code)
        .unwrap_or(ReaderKind::Unknown)
}

fn end_of(code: &str) -> PassEnd {
    PassEnd::ALL
        .iter()
        .copied()
        .find(|end| end.code() == code)
        .unwrap_or(PassEnd::Unknown)
}

/// Whether a pass that ended so sent every file and says of each how well it
/// was read.
pub fn complete(end: PassEnd) -> bool {
    matches!(end, PassEnd::PassDone | PassEnd::PassDiscUnreadable)
}

fn distinct(tried: impl IntoIterator<Item = (ReaderKind, PassEnd)>) -> Vec<(ReaderKind, PassEnd)> {
    let mut all = Vec::new();
    for attempt in tried {
        if !all.contains(&attempt) {
            all.push(attempt);
        }
    }
    all
}

impl FileReport {
    fn encode(&self, index: u32) -> String {
        let tried: Vec<String> = self
            .tried
            .iter()
            .map(|(reader, end)| format!("{}:{}", reader_code(*reader), end.code()))
            .collect();
        format!(
            "{index} {} {} {} {} {}\n",
            hash_header_value(&self.root),
            self.reader.map_or(NONE, reader_code),
            self.damage.encode(),
            if self.hashes_unverified {
                "unverified"
            } else {
                "verified"
            },
            if tried.is_empty() {
                NONE.to_owned()
            } else {
                tried.join(",")
            },
        )
    }

    fn decode(line: &str) -> Option<(u32, Self)> {
        let mut fields = line.split(' ');
        let mut field = || fields.next();
        let index = field()?.parse().ok()?;
        let root = parse_hash_header(field()?.as_bytes())?;
        let reader = Some(field()?).filter(|code| *code != NONE).map(reader_of);
        let damage = Damage::decode(field()?)?;
        let hashes_unverified = match field()? {
            "unverified" => true,
            "verified" => false,
            _ => return None,
        };
        let tried = match field()? {
            NONE => Vec::new(),
            tried => tried
                .split(',')
                .map(|attempt| {
                    let (reader, end) = attempt.split_once(':')?;
                    Some((reader_of(reader), end_of(end)))
                })
                .collect::<Option<_>>()?,
        };
        field().is_none().then_some((
            index,
            Self {
                root,
                reader,
                damage,
                hashes_unverified,
                tried,
            },
        ))
    }
}

impl ReadRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut text = format!("{HEADER}\n");
        for (index, file) in &self.files {
            text.push_str(&file.encode(*index));
        }
        let seal = blake3::hash(text.as_bytes()).to_hex();
        text.push_str(&seal);
        text.push('\n');
        text.into_bytes()
    }

    /// `None` when `bytes` are not a whole record.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(bytes).ok()?.strip_suffix('\n')?;
        let (said, seal) = text.split_at(text.rfind('\n')? + 1);
        if blake3::hash(said.as_bytes()).to_hex().as_str() != seal {
            return None;
        }
        let mut lines = said.lines();
        if lines.next()? != HEADER {
            return None;
        }
        let files = lines.map(FileReport::decode).collect::<Option<_>>()?;
        Some(Self { files })
    }

    fn of(&self, index: u32, root: &Hash) -> Option<&FileReport> {
        self.files.get(&index).filter(|file| file.root == *root)
    }

    /// The report of a run that found all `accepted` files held and reached
    /// no worker; `None` when something was never said of one of them.
    pub fn report(&self, accepted: &BTreeMap<u32, Hash>) -> Option<PassReport> {
        let files = accepted
            .iter()
            .map(|(index, root)| self.of(*index, root))
            .collect::<Option<Vec<_>>>()?;
        let tried = distinct(files.iter().flat_map(|file| file.tried.iter().copied()));
        let mut report = PassReport {
            end: PassEnd::PassDone,
            reader: None,
            tried: tried
                .into_iter()
                .map(|(reader, end)| ReaderAttempt::new(reader, end))
                .collect(),
            read_cause: None,
            unreadable: Vec::new(),
            detail: String::new(),
            exit_code: None,
            wall_ms: 0,
            peak_scratch_bytes: 0,
            cache: CacheFacts::default(),
            problems: Vec::new(),
            guard: None,
            guard_filter: None,
            guard_stream: None,
            source: None,
            attachments: None,
            ran: None,
            fault: None,
            hashes_unverified: false,
            carried: None,
            fields: None,
            title_scan: None,
            titles: Vec::new(),
            kept: None,
        };
        self.clone().settle(&mut report, accepted, &[]);
        Some(report)
    }

    /// Note what `report` says of the `accepted` files, and add to it what
    /// was said of them before. `unread` are files whose state could not be
    /// read: what is known of them stays. Returns whether the record
    /// changed.
    pub fn settle(
        &mut self,
        report: &mut PassReport,
        accepted: &BTreeMap<u32, Hash>,
        unread: &[u32],
    ) -> bool {
        let every = complete(report.end);
        let mut said: BTreeMap<u32, Damage> = BTreeMap::new();
        for file in &report.unreadable {
            let damage = Damage::Unreadable(file.bytes);
            let known = said.entry(file.index).or_insert(Damage::Whole);
            *known = known.and(damage);
        }
        let tried = distinct(
            report
                .tried
                .iter()
                .map(|attempt| (attempt.reader, attempt.end)),
        );
        let mut files: BTreeMap<u32, FileReport> = unread
            .iter()
            .filter_map(|index| Some((*index, self.files.get(index)?.clone())))
            .collect();
        for (&index, root) in accepted {
            let damage = said
                .get(&index)
                .copied()
                .or_else(|| every.then_some(Damage::Whole));
            let file = match (self.of(index, root), damage) {
                (None, None) => continue,
                (Some(before), damage) => FileReport {
                    damage: before.damage.and(damage.unwrap_or(Damage::Whole)),
                    ..before.clone()
                },
                (None, Some(damage)) => FileReport {
                    root: *root,
                    reader: report.reader,
                    damage,
                    hashes_unverified: report.hashes_unverified,
                    tried: tried.clone(),
                },
            };
            files.insert(index, file);
        }
        for (&index, file) in &files {
            if file.damage != Damage::Whole {
                let known = said.entry(index).or_insert(Damage::Whole);
                *known = known.and(file.damage);
            }
        }
        report.unreadable = said
            .into_iter()
            .filter_map(|(index, damage)| match damage {
                Damage::Whole => None,
                Damage::Unreadable(bytes) => Some(Unreadable { index, bytes }),
            })
            .collect();
        report.hashes_unverified |= files.values().any(|file| file.hashes_unverified);
        report.reader = report
            .reader
            .or_else(|| files.values().find_map(|file| file.reader));
        if report.end == PassEnd::PassDone && !report.unreadable.is_empty() {
            report.end = PassEnd::PassDiscUnreadable;
        }
        let changed = files != self.files;
        self.files = files;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accepted(files: &[(u32, u8)]) -> BTreeMap<u32, Hash> {
        files
            .iter()
            .map(|&(index, seed)| (index, [seed; 32]))
            .collect()
    }

    /// A worker's report, built from the empty record's own.
    fn said(end: PassEnd, unreadable: &[(u32, Option<u64>)]) -> PassReport {
        PassReport {
            end,
            reader: Some(ReaderKind::MakeMkv),
            tried: vec![
                ReaderAttempt::new(ReaderKind::FreeMkv, PassEnd::PassReaderKeysMissing),
                ReaderAttempt::new(ReaderKind::MakeMkv, PassEnd::PassDone),
            ],
            unreadable: unreadable
                .iter()
                .map(|&(index, bytes)| Unreadable { index, bytes })
                .collect(),
            hashes_unverified: true,
            ..ReadRecord::default().report(&BTreeMap::new()).unwrap()
        }
    }

    #[test]
    fn what_a_run_said_is_said_again_by_a_run_that_reads_nothing() {
        let files = accepted(&[(0, 1), (1, 2), (2, 3)]);
        let mut record = ReadRecord::default();
        let mut first = said(PassEnd::PassDiscUnreadable, &[(1, Some(4096)), (2, None)]);
        let before = first.clone();
        assert!(record.settle(&mut first, &files, &[]));
        assert_eq!(first, before);
        let kept = ReadRecord::decode(&record.encode()).unwrap();
        assert_eq!(kept, record);
        let again = kept.report(&files).unwrap();
        assert_eq!(
            (again.end, &again.unreadable, again.reader, &again.tried),
            (first.end, &first.unreadable, first.reader, &first.tried)
        );
        assert!(again.hashes_unverified);
        // Said again, it changes nothing to write.
        assert!(!record.settle(&mut first, &files, &[]));
    }

    #[test]
    fn nothing_is_known_of_other_bytes_or_of_a_file_no_run_spoke_of() {
        let mut record = ReadRecord::default();
        let one = accepted(&[(0, 1)]);
        record.settle(&mut said(PassEnd::PassDone, &[]), &one, &[]);
        assert!(record.report(&one).is_some());
        assert!(record.report(&accepted(&[(0, 9)])).is_none());
        assert!(record.report(&accepted(&[(0, 1), (1, 1)])).is_none());
        // A run that ended early speaks only of the files it names.
        let both = accepted(&[(0, 1), (1, 1), (2, 1)]);
        let mut early = said(PassEnd::PassUploadFailed, &[(2, None)]);
        record.settle(&mut early, &both, &[]);
        assert!(record.report(&both).is_none());
        assert!(record.report(&accepted(&[(0, 1), (2, 1)])).is_some());
    }

    #[test]
    fn a_later_run_adds_to_what_was_said_and_takes_no_damage_back() {
        let files = accepted(&[(0, 1), (1, 2)]);
        let mut record = ReadRecord::default();
        record.settle(
            &mut said(PassEnd::PassDiscUnreadable, &[(0, None)]),
            &accepted(&[(0, 1)]),
            &[],
        );
        let mut later = PassReport {
            hashes_unverified: false,
            ..said(PassEnd::PassDone, &[])
        };
        record.settle(&mut later, &files, &[]);
        assert_eq!(later.end, PassEnd::PassDiscUnreadable);
        assert_eq!(
            later.unreadable,
            [Unreadable {
                index: 0,
                bytes: None
            }]
        );
        assert!(later.hashes_unverified);
        // A file that cannot be looked at keeps what was said of it.
        let mut blind = said(PassEnd::PassUploadFailed, &[]);
        record.settle(&mut blind, &accepted(&[(1, 2)]), &[0]);
        assert_eq!(blind.unreadable.len(), 1);
        assert!(record.report(&files).is_some());
    }

    #[test]
    fn a_record_cut_short_or_changed_is_none() {
        let mut record = ReadRecord::default();
        record.settle(
            &mut said(PassEnd::PassDone, &[]),
            &accepted(&[(0, 1), (7, 2)]),
            &[],
        );
        let whole = record.encode();
        for cut in 0..whole.len() {
            assert_eq!(ReadRecord::decode(&whole[..cut]), None);
        }
        let mut changed = whole.clone();
        changed[HEADER.len() + 1] ^= 1;
        assert_eq!(ReadRecord::decode(&changed), None);
    }
}
