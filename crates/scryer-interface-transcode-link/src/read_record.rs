//! What the workers of a disc read said of the files Scryer accepted from
//! them.
//!
//! A run may find files held that an earlier one sent, or all of them, and
//! then has nothing of its own to say of them. What was said is kept beside
//! the files, by the BLAKE3 each was accepted by, so every run's report
//! names the damage of every file the import has. What a later report says
//! of the same bytes is joined to it by the link's own rule
//! ([`AcceptedFile::after`]). A file accepted without a word of it, or whose
//! reader had not had its last word, is not taken for a good one, and the
//! worker is asked.
//!
//! The record is text: a header, a line for each file, and the BLAKE3 of
//! all that. Anything else is no record.

use std::collections::BTreeMap;

use scryer_transcode_command::ReaderKind;
use scryer_transcode_link::chunks::{
    AcceptedFile, FileDamage, Hash, hash_header_value, parse_hash_header,
};
use scryer_transcode_link::messages::{CacheFacts, PassEnd, PassReport, ReaderAttempt, Unreadable};

const HEADER: &str = "scryer disc read reports 1";
/// A field with nothing in it.
const NONE: &str = "-";
/// The last field of a file two reads of the disc got different bytes of;
/// any other file has no such field.
const DISAGREE: &str = "disagree";

/// What was said of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FileReport {
    /// Of the bytes with this BLAKE3 and no others.
    said: AcceptedFile,
    /// The readers its run tried and how each ended, each pair once.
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

fn encode_damage(unreadable: Option<FileDamage>) -> String {
    match unreadable {
        None => "whole".to_owned(),
        Some(FileDamage { bytes: None }) => "unreadable".to_owned(),
        Some(FileDamage { bytes: Some(bytes) }) => bytes.to_string(),
    }
}

/// `None` when `text` says nothing of damage.
fn decode_damage(text: &str) -> Option<Option<FileDamage>> {
    Some(match text {
        "whole" => None,
        "unreadable" => Some(FileDamage { bytes: None }),
        bytes => Some(FileDamage {
            bytes: Some(bytes.parse().ok()?),
        }),
    })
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
    fn encode(&self) -> String {
        let said = &self.said;
        let tried: Vec<String> = self
            .tried
            .iter()
            .map(|(reader, end)| format!("{}:{}", reader_code(*reader), end.code()))
            .collect();
        format!(
            "{} {} {} {} {} {} {}{}\n",
            said.index,
            hash_header_value(&said.blake3),
            reader_code(said.reader),
            encode_damage(said.unreadable),
            if said.hashes_unverified {
                "unverified"
            } else {
                "verified"
            },
            if said.provisional {
                "provisional"
            } else {
                "final"
            },
            if tried.is_empty() {
                NONE.to_owned()
            } else {
                tried.join(",")
            },
            if said.reads_disagree {
                format!(" {DISAGREE}")
            } else {
                String::new()
            },
        )
    }

    fn decode(line: &str) -> Option<(u32, Self)> {
        let mut fields = line.split(' ');
        let mut field = || fields.next();
        let mut said = AcceptedFile {
            index: field()?.parse().ok()?,
            blake3: parse_hash_header(field()?.as_bytes())?,
            reader: reader_of(field()?),
            unreadable: decode_damage(field()?)?,
            hashes_unverified: match field()? {
                "unverified" => true,
                "verified" => false,
                _ => return None,
            },
            provisional: match field()? {
                "provisional" => true,
                "final" => false,
                _ => return None,
            },
            reads_disagree: false,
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
        said.reads_disagree = match field() {
            None => false,
            Some(DISAGREE) => true,
            Some(_) => return None,
        };
        field()
            .is_none()
            .then_some((said.index, Self { said, tried }))
    }
}

impl ReadRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut text = format!("{HEADER}\n");
        for file in self.files.values() {
            text.push_str(&file.encode());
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
        self.files
            .get(&index)
            .filter(|file| file.said.blake3 == *root)
    }

    /// The report of a run that found all `accepted` files held and reached
    /// no worker; `None` when no reader had its last word on one of them.
    pub fn report(&self, accepted: &BTreeMap<u32, Hash>) -> Option<PassReport> {
        let files = accepted
            .iter()
            .map(|(index, root)| self.of(*index, root).filter(|file| !file.said.provisional))
            .collect::<Option<Vec<_>>>()?;
        let tried = distinct(files.iter().flat_map(|file| file.tried.iter().copied()));
        let mut report = PassReport {
            menu_clips: None,
            menu_pages: None,
            end: PassEnd::PassDone,
            reader: None,
            tried: tried
                .into_iter()
                .map(|(reader, end)| ReaderAttempt::new(reader, end))
                .collect(),
            read_cause: None,
            navigation_fault: None,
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
            title: None,
            phases: Vec::new(),
            menu_text: None,
            titles: Vec::new(),
            kept: None,
            accepted: Vec::new(),
        };
        self.clone().settle(&mut report, accepted, &[]);
        report.accepted = files.iter().map(|file| file.said).collect();
        Some(report)
    }

    /// What was last said of each file.
    pub fn said(&self) -> Vec<AcceptedFile> {
        self.files.values().map(|file| file.said).collect()
    }

    /// Note what `report` says of the `accepted` files, and add to it what
    /// was said of them before; it then names every one of them. `unread`
    /// are files whose state could not be read: what is said of them stands
    /// for the bytes it names. A run that says it is done while a file, one
    /// that could not be read among them, has no last word is incomplete. Returns whether the record changed.
    ///
    /// A worker that names the files Scryer accepted vouches for those only.
    /// An older one names none: its run vouches for every file when it ended
    /// complete, and otherwise for those it lists as unreadable.
    pub fn settle(
        &mut self,
        report: &mut PassReport,
        accepted: &BTreeMap<u32, Hash>,
        unread: &[u32],
    ) -> bool {
        let every = complete(report.end);
        let names = !report.accepted.is_empty();
        let named: BTreeMap<u32, AcceptedFile> = report
            .accepted
            .iter()
            .map(|file| (file.index, *file))
            .collect();
        let mut unreadable: BTreeMap<u32, Option<u64>> = BTreeMap::new();
        for file in &report.unreadable {
            let known = unreadable.entry(file.index).or_default();
            *known = file.bytes.max(*known);
        }
        let tried = distinct(
            report
                .tried
                .iter()
                .map(|attempt| (attempt.reader, attempt.end)),
        );
        let joined = |new: Option<AcceptedFile>, before: Option<&FileReport>| {
            let said = match (new, before) {
                (Some(new), Some(before)) => new.after(&before.said),
                (Some(new), None) => new,
                (None, Some(before)) => before.said,
                (None, None) => return None,
            };
            // Those of the run that had the last word on these bytes.
            let known = before.filter(|before| {
                before.said.blake3 == said.blake3
                    && (tried.is_empty() || before.said.provisional == said.provisional)
            });
            let tried = known.map_or_else(|| tried.clone(), |before| before.tried.clone());
            Some((said.index, FileReport { said, tried }))
        };
        let mut files: BTreeMap<u32, FileReport> = unread
            .iter()
            .filter_map(|index| joined(named.get(index).copied(), self.files.get(index)))
            .collect();
        for (&index, root) in accepted {
            let before = self.of(index, root);
            let listed = unreadable.get(&index).map(|&bytes| FileDamage { bytes });
            let new = match named.get(&index).filter(|own| own.blake3 == *root) {
                Some(own) => Some(
                    AcceptedFile {
                        unreadable: listed,
                        ..*own
                    }
                    .after(own),
                ),
                None => (listed.is_some() || (every && !names)).then(|| AcceptedFile {
                    index,
                    blake3: *root,
                    reader: report
                        .reader
                        .or(before.map(|before| before.said.reader))
                        .unwrap_or(ReaderKind::Unknown),
                    unreadable: listed,
                    hashes_unverified: report.hashes_unverified,
                    reads_disagree: false,
                    provisional: names || (!every && before.is_some_and(|b| b.said.provisional)),
                }),
            };
            files.extend(joined(new, before));
        }
        for (&index, file) in &files {
            if let Some(damage) = file.said.unreadable {
                let known = unreadable.entry(index).or_default();
                *known = damage.bytes.max(*known);
            }
        }
        report.unreadable = unreadable
            .into_iter()
            .map(|(index, bytes)| Unreadable { index, bytes })
            .collect();
        report.accepted = files.values().map(|file| file.said).collect();
        report.hashes_unverified |= files.values().any(|file| file.said.hashes_unverified);
        report.reader = report.reader.or_else(|| {
            files
                .values()
                .map(|file| file.said.reader)
                .find(|reader| *reader != ReaderKind::Unknown)
        });
        let settled = |index: &u32| files.get(index).is_some_and(|file| !file.said.provisional);
        if every && !accepted.keys().chain(unread).all(settled) {
            report.end = PassEnd::PassUploadFailed;
        } else if report.end == PassEnd::PassDone && !report.unreadable.is_empty() {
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
            menu_clips: None,
            menu_pages: None,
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
        // It names what it said of each file, and is otherwise as it came.
        let named: Vec<_> = first.accepted.iter().map(|file| file.index).collect();
        assert_eq!(named, [0, 1, 2]);
        assert_eq!(
            PassReport {
                accepted: Vec::new(),
                ..first.clone()
            },
            before
        );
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

    fn vouched(index: u32, seed: u8) -> AcceptedFile {
        AcceptedFile {
            index,
            blake3: [seed; 32],
            reader: ReaderKind::FreeMkv,
            unreadable: None,
            hashes_unverified: false,
            provisional: false,
            reads_disagree: false,
        }
    }

    fn naming(end: PassEnd, files: &[AcceptedFile]) -> PassReport {
        PassReport {
            accepted: files.to_vec(),
            hashes_unverified: false,
            ..said(end, &[])
        }
    }

    #[test]
    fn a_worker_that_names_the_accepted_files_vouches_for_those_only() {
        let both = accepted(&[(0, 1), (1, 2)]);
        let mut record = ReadRecord::default();
        // Of other bytes, and of a file that is not accepted, nothing is
        // noted.
        let mut early = naming(
            PassEnd::PassUploadFailed,
            &[vouched(0, 1), vouched(1, 9), vouched(2, 3)],
        );
        assert!(record.settle(&mut early, &both, &[]));
        assert_eq!(record.files.keys().copied().collect::<Vec<_>>(), [0]);
        assert!(record.report(&both).is_none());
        // Done, and yet it names no word on the second: incomplete.
        let mut done = naming(PassEnd::PassDone, &[vouched(0, 1)]);
        assert!(!record.settle(&mut done, &both, &[]));
        assert_eq!(done.end, PassEnd::PassUploadFailed);
        // What was heard before need not be said again.
        let mut done = naming(PassEnd::PassDone, &[vouched(1, 2)]);
        assert!(record.settle(&mut done, &both, &[]));
        assert_eq!(done.end, PassEnd::PassDone);
        assert_eq!(record.report(&both).unwrap().end, PassEnd::PassDone);
    }

    #[test]
    fn a_provisional_word_is_kept_and_never_the_last() {
        let one = accepted(&[(0, 1)]);
        let open = AcceptedFile {
            unreadable: Some(FileDamage { bytes: Some(4) }),
            hashes_unverified: true,
            provisional: true,
            ..vouched(0, 1)
        };
        let mut record = ReadRecord::default();
        let mut early = naming(PassEnd::PassReaderFailed, &[open]);
        record.settle(&mut early, &one, &[]);
        assert_eq!(early.unreadable.len(), 1);
        let kept = ReadRecord::decode(&record.encode()).unwrap();
        assert_eq!(kept, record);
        assert!(kept.report(&one).is_none());
        // An older worker's early end is no last word either; its done is.
        let mut older = said(PassEnd::PassUploadFailed, &[(0, Some(2))]);
        record.settle(&mut older, &one, &[]);
        assert!(record.report(&one).is_none());
        for mut last in [
            naming(PassEnd::PassDone, &[vouched(0, 1)]),
            said(PassEnd::PassDone, &[]),
        ] {
            let mut record = kept.clone();
            assert!(record.settle(&mut last, &one, &[]));
            assert_eq!(last.end, PassEnd::PassDiscUnreadable);
            let again = record.report(&one).unwrap();
            assert_eq!(
                again.unreadable,
                [Unreadable {
                    index: 0,
                    bytes: Some(4)
                }]
            );
            assert!(again.hashes_unverified);
        }
    }

    #[test]
    fn what_is_said_of_a_file_that_cannot_be_looked_at_waits_for_its_bytes() {
        let mut record = ReadRecord::default();
        let bad = AcceptedFile {
            unreadable: Some(FileDamage { bytes: None }),
            ..vouched(0, 1)
        };
        let mut early = naming(PassEnd::PassUploadFailed, &[bad]);
        assert!(record.settle(&mut early, &BTreeMap::new(), &[0]));
        assert!(record.report(&accepted(&[(0, 9)])).is_none());
        let again = record.report(&accepted(&[(0, 1)])).unwrap();
        assert_eq!(again.end, PassEnd::PassDiscUnreadable);
    }

    #[test]
    fn a_done_run_needs_a_last_word_on_a_file_that_cannot_be_looked_at() {
        let one = accepted(&[(0, 1)]);
        let open = AcceptedFile {
            provisional: true,
            ..vouched(1, 2)
        };
        // Nothing said of the second, or nothing final.
        for words in [vec![vouched(0, 1)], vec![vouched(0, 1), open]] {
            let mut done = naming(PassEnd::PassDone, &words);
            ReadRecord::default().settle(&mut done, &one, &[1]);
            assert_eq!(done.end, PassEnd::PassUploadFailed);
        }
        // The last word may come with this run or an earlier one.
        let mut record = ReadRecord::default();
        let mut done = naming(PassEnd::PassDone, &[vouched(0, 1), vouched(1, 2)]);
        record.settle(&mut done, &one, &[1]);
        assert_eq!(done.end, PassEnd::PassDone);
        let mut again = naming(PassEnd::PassDone, &[vouched(0, 1)]);
        record.settle(&mut again, &one, &[1]);
        assert_eq!(again.end, PassEnd::PassDone);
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
