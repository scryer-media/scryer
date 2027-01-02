//! Full hashes: what answers an ask, what a read records, and what it never
//! records, on synthetic files and a fake table.

use std::assert_matches;
use std::sync::atomic::AtomicUsize;

use super::*;
use crate::backend::Extra;

/// A table the tests fill and inspect. A recorded hash is what the row then
/// holds.
#[derive(Default)]
struct FakeStore {
    rows: Mutex<HashMap<HashRow, StoredHash>>,
    asked: AtomicUsize,
    recorded: Mutex<Vec<(HashRow, KnownHash)>>,
}

impl FakeStore {
    fn holds(&self, row: &HashRow, stored: StoredHash) {
        self.rows.lock().unwrap().insert(row.clone(), stored);
    }
    fn asked(&self) -> usize {
        self.asked.load(std::sync::atomic::Ordering::SeqCst)
    }
    fn recorded(&self) -> Vec<(HashRow, KnownHash)> {
        self.recorded.lock().unwrap().clone()
    }
}

impl HashStore for FakeStore {
    fn stored<'a>(&'a self, row: &'a HashRow) -> StoreFuture<'a, Option<StoredHash>> {
        self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let stored = self.rows.lock().unwrap().get(row).cloned();
        Box::pin(async move { stored })
    }
    fn record<'a>(&'a self, row: &'a HashRow, hash: &'a KnownHash) -> StoreFuture<'a, ()> {
        self.holds(
            row,
            StoredHash {
                blake3: hash.blake3.clone(),
                crc: hash.crc,
                mark: Some(hash.mark.clone()),
            },
        );
        self.recorded
            .lock()
            .unwrap()
            .push((row.clone(), hash.clone()));
        Box::pin(async {})
    }
}

struct Fixture {
    _temp: tempfile::TempDir,
    disk: Disk,
    store: Arc<FakeStore>,
    path: PathBuf,
}

const BYTES: &[u8] = b"synthetic fixture media bytes";

fn fixture() -> Fixture {
    let temp = tempfile::tempdir().expect("temp dir");
    let disk = Disk::with_seams(Arc::new(SystemBackend), Arc::new(SystemClock));
    disk.set_volumes([(temp.path().to_path_buf(), VolumeClass::LibraryRoot)]);
    disk.count_whole_reads();
    let store = Arc::new(FakeStore::default());
    disk.install_hash_store(store.clone());
    let path = temp.path().join("Fixture Show - 01.mkv");
    std::fs::write(&path, BYTES).unwrap();
    Fixture {
        _temp: temp,
        disk,
        store,
        path,
    }
}

impl Fixture {
    fn mark(&self) -> Mark {
        self.disk.fingerprint_followed_blocking(&self.path).unwrap()
    }
    fn reads(&self) -> usize {
        self.disk.whole_reads_of(&self.path)
    }
    fn row() -> HashRow {
        HashRow::Id("fixture-row".into())
    }
    fn of_row(&self) -> HashAsk {
        HashAsk::new(&self.path).of_row(Self::row())
    }
    fn rowless(&self) -> HashAsk {
        HashAsk::new(&self.path)
    }
    /// Gives the file `seconds` as its modification time.
    fn set_modified(&self, seconds: u64) {
        std::fs::File::options()
            .write(true)
            .open(&self.path)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds))
            .unwrap();
    }
    fn stored(&self, blake3: &str, mark: Option<Mark>) -> StoredHash {
        StoredHash {
            blake3: blake3.into(),
            crc: None,
            mark,
        }
    }
}

fn expected_blake3() -> String {
    blake3::hash(BYTES).to_hex().to_string()
}

#[tokio::test]
async fn a_file_with_no_row_is_answered_from_the_cache_while_it_fits() {
    let fixture = fixture();

    let first = fixture.disk.full_hash(fixture.rowless()).await;
    let FullHashAnswer::Read(read) = first else {
        panic!("the first ask reads: {first:?}");
    };
    assert_eq!(read.blake3, expected_blake3());
    assert_eq!(read.size_bytes, BYTES.len() as u64);
    assert_eq!(fixture.reads(), 1);

    let second = fixture.disk.full_hash(fixture.rowless()).await;
    assert_matches!(
        second, FullHashAnswer::Cached(ref known) if known.blake3 == expected_blake3()
    );
    assert_eq!(fixture.reads(), 1, "the second ask read nothing");
    assert_eq!(
        fixture.store.asked(),
        0,
        "a file with no row never asks the table"
    );
    assert!(fixture.store.recorded().is_empty());

    fixture.set_modified(1_000_000);
    assert_matches!(
        fixture.disk.full_hash(fixture.rowless()).await,
        FullHashAnswer::Read(_)
    );
    assert_eq!(
        fixture.reads(),
        2,
        "another modification time is read again"
    );
}

#[tokio::test]
async fn a_stored_hash_answers_while_the_file_fits_its_mark_and_is_read_again_once_it_does_not() {
    let fixture = fixture();
    fixture.store.holds(
        &Fixture::row(),
        fixture.stored("stored-hash", Some(fixture.mark())),
    );

    let answer = fixture.disk.full_hash(fixture.of_row()).await;
    assert_matches!(answer, FullHashAnswer::Stored(ref known) if known.blake3 == "stored-hash");
    assert_eq!(fixture.reads(), 0);
    assert!(
        fixture.store.recorded().is_empty(),
        "nothing read, nothing written"
    );

    fixture.set_modified(1_000_000);
    let answer = fixture.disk.full_hash(fixture.of_row()).await;
    assert_matches!(answer, FullHashAnswer::Read(ref known) if known.blake3 == expected_blake3());
    assert_eq!(fixture.reads(), 1);
    let recorded = fixture.store.recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].0, Fixture::row());
    assert_eq!(recorded[0].1.blake3, expected_blake3());
    assert_eq!(recorded[0].1.mark.modified(), fixture.mark().modified());
    assert_eq!(
        fixture.disk.inner.cache.hashes.len(),
        0,
        "a hash with a row is kept on the row only"
    );
}

#[tokio::test]
async fn a_hash_stored_without_a_mark_is_read_once_and_recorded_with_one() {
    let fixture = fixture();
    fixture
        .store
        .holds(&Fixture::row(), fixture.stored("unmarked-hash", None));

    let answer = fixture.disk.full_hash(fixture.of_row()).await;
    assert_matches!(answer, FullHashAnswer::Read(ref known) if known.blake3 == expected_blake3());
    assert_eq!(fixture.reads(), 1);
    assert_eq!(fixture.store.recorded().len(), 1);

    let answer = fixture.disk.full_hash(fixture.of_row()).await;
    assert_matches!(
        answer, FullHashAnswer::Stored(ref known) if known.blake3 == expected_blake3()
    );
    assert_eq!(fixture.reads(), 1, "the recorded mark answers the next ask");
}

#[tokio::test]
async fn asks_of_one_path_at_once_read_it_once() {
    let fixture = fixture();
    let (left, right) = tokio::join!(
        fixture.disk.full_hash(fixture.rowless()),
        fixture.disk.full_hash(fixture.rowless()),
    );
    let answers = [left, right];
    assert_eq!(
        answers
            .iter()
            .filter(|answer| matches!(answer, FullHashAnswer::Read(_)))
            .count(),
        1
    );
    assert!(
        answers
            .iter()
            .any(|answer| matches!(answer, FullHashAnswer::Cached(_)))
    );
    assert_eq!(fixture.reads(), 1);
    assert_eq!(
        fixture.disk.inner.hash_turns.paths_out(),
        0,
        "a path's turn is dropped with its last ask"
    );
}

#[tokio::test]
async fn a_file_that_changes_while_it_is_read_records_nothing() {
    for with_row in [false, true] {
        let fixture = fixture();
        let path = fixture.path.clone();
        let touched = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let once = touched.clone();
        let progress = Progress::to(move |_, _| {
            if !once.swap(true, std::sync::atomic::Ordering::SeqCst) {
                std::fs::File::options()
                    .write(true)
                    .open(&path)
                    .unwrap()
                    .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(3_000_000))
                    .unwrap();
            }
        });
        let ask = match with_row {
            true => fixture.of_row(),
            false => fixture.rowless(),
        }
        .progress(progress);

        let answer = fixture.disk.full_hash(ask).await;
        assert!(touched.load(std::sync::atomic::Ordering::SeqCst));
        assert_matches!(answer, FullHashAnswer::Changed, "{answer:?}");
        assert!(fixture.store.recorded().is_empty());
        assert_eq!(fixture.disk.inner.cache.hashes.len(), 0);
    }
}

#[tokio::test]
async fn a_cancelled_ask_reads_nothing_and_records_nothing() {
    let fixture = fixture();
    let ask = fixture.of_row().cancel(Cancel::when(|| true));

    assert_matches!(fixture.disk.full_hash(ask).await, FullHashAnswer::Cancelled);
    assert!(fixture.store.recorded().is_empty());
    assert_eq!(fixture.disk.inner.cache.hashes.len(), 0);
}

#[tokio::test]
async fn a_change_through_the_owner_forgets_the_cached_hash() {
    let fixture = fixture();
    assert_matches!(
        fixture.disk.full_hash(fixture.rowless()).await,
        FullHashAnswer::Read(_)
    );
    assert_eq!(fixture.disk.inner.cache.hashes.len(), 1);

    fixture
        .disk
        .remove_blocking(&fixture.path, Remove::File)
        .unwrap();
    assert_eq!(fixture.disk.inner.cache.hashes.len(), 0);
    std::fs::write(&fixture.path, BYTES).unwrap();

    assert_matches!(
        fixture.disk.full_hash(fixture.rowless()).await,
        FullHashAnswer::Read(_)
    );
    assert_eq!(fixture.reads(), 2);
}

#[test]
fn a_read_that_began_before_an_eviction_is_not_kept() {
    let cache = crate::cache::StatCache::default();
    let path = Path::new("/srv/fixture-media/a.mkv");
    let known = KnownHash {
        size_bytes: 1,
        blake3: "read-before".into(),
        crc: None,
        mark: stat(1, 5, 1, 7, 100),
    };
    let epoch = cache.epoch();
    cache.evict(path);
    cache.record_hash(path, known.clone(), epoch);
    assert_eq!(cache.hashes.len(), 0);

    cache.record_hash(path, known, cache.epoch());
    assert_eq!(cache.hashes.len(), 1);
}

#[test]
fn the_cache_holds_a_bounded_number_of_hashes_and_drops_the_oldest_first() {
    let cache = crate::hashed::HashCache::default();
    let known = |index: usize| KnownHash {
        size_bytes: 1,
        blake3: index.to_string(),
        crc: None,
        mark: stat(1, 5, 1, index as u64 + 1, 100),
    };
    let path = |index: usize| PathBuf::from(format!("/srv/fixture-media/{index}.mkv"));
    for index in 0..crate::hashed::HASH_CACHE_MAX {
        cache.record_if(&path(index), known(index), || true);
    }
    // The first path recorded again is now the newest, not the oldest.
    cache.record_if(&path(0), known(0), || true);
    let past = crate::hashed::HASH_CACHE_MAX;
    cache.record_if(&path(past), known(past), || true);
    assert!(cache.len() <= crate::hashed::HASH_CACHE_MAX * 3 / 4 + 1);
    assert!(cache.len() >= crate::hashed::HASH_CACHE_MAX * 3 / 4);
    assert!(
        cache.kept(&path(0)).is_some(),
        "a path recorded again outlives older ones"
    );
    assert!(cache.kept(&path(1)).is_none());
}

fn stat(len: u64, modified: u64, device: u64, inode: u64, changed: i64) -> Mark {
    Mark::of_stat(&RawStat {
        kind: EntryKind::File,
        len,
        modified: Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(modified)),
        identity: None,
        links: Some(1),
        extra: Extra {
            device: Some(device),
            inode: Some(inode),
            changed: Some((changed, 0)),
            ..Default::default()
        },
    })
}

#[test]
fn a_hash_fits_a_file_by_length_and_modification_time_alone() {
    let fits = crate::hashed::fits_for_test;
    let recorded = stat(10, 5, 1, 7, 100);

    assert!(fits(&recorded, &stat(10, 5, 2, 7, 100)), "another volume");
    assert!(
        fits(&recorded, &stat(10, 5, 1, 7, 900)),
        "another change time"
    );
    assert!(
        fits(&recorded, &stat(10, 5, 1, 8, 100)),
        "another file number"
    );
    assert!(!fits(&recorded, &stat(11, 5, 1, 7, 100)), "another length");
    assert!(!fits(&recorded, &stat(10, 6, 1, 7, 100)), "another time");

    let no_time = Mark::of_stat(&RawStat {
        kind: EntryKind::File,
        len: 10,
        modified: None,
        identity: None,
        links: Some(1),
        extra: Extra::default(),
    });
    assert!(
        !fits(&no_time, &no_time),
        "no modification time fits nothing"
    );
    let folder = Mark::of_stat(&RawStat {
        kind: EntryKind::Directory,
        len: 10,
        modified: Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(5)),
        identity: None,
        links: Some(1),
        extra: Extra::default(),
    });
    assert!(!fits(&recorded, &folder), "a folder is no file");
    // A stored mark reads back to the same judgement.
    let stored = Mark::from_stored(&recorded.to_stored()).unwrap();
    assert!(fits(&stored, &stat(10, 5, 3, 9, 4)));
}

// ── Content checks ───────────────────────────────────────────────────────────

impl Fixture {
    /// A second file beside the fixture's, holding `bytes`.
    fn beside(&self, bytes: &[u8]) -> PathBuf {
        let other = self.path.with_file_name("Fixture Show - 01 copy.mkv");
        std::fs::write(&other, bytes).unwrap();
        other
    }
}

#[tokio::test]
async fn a_quick_check_samples_both_files_live_and_reads_neither_whole() {
    let fixture = fixture();
    let same = fixture.beside(BYTES);
    assert_eq!(
        fixture
            .disk
            .check(fixture.path.as_path(), same.as_path(), Depth::Quick)
            .await,
        Check::Same
    );
    let mut differing = BYTES.to_vec();
    differing[0] ^= 1;
    let other = fixture.beside(&differing);
    assert_eq!(
        fixture
            .disk
            .check(fixture.path.as_path(), other.as_path(), Depth::Quick)
            .await,
        Check::Differs
    );
    assert_eq!(fixture.reads(), 0);
    assert_eq!(fixture.disk.whole_reads_of(&other), 0);
    assert!(
        fixture.store.recorded().is_empty(),
        "a quick check stores nothing"
    );
    let missing = fixture.path.with_file_name("Fixture Show - 02.mkv");
    assert_matches!(
        fixture
            .disk
            .check(fixture.path.as_path(), missing.as_path(), Depth::Quick)
            .await,
        Check::Unread(_)
    );
}

#[tokio::test]
async fn a_check_that_cannot_open_a_file_keeps_the_errors_kind_and_words() {
    let fixture = fixture();
    let missing = fixture.path.with_file_name("Fixture Show - 03.mkv");
    let check = fixture
        .disk
        .check(fixture.path.as_path(), missing.as_path(), Depth::Quick)
        .await;
    let Check::Unread(UnreadCause::Failed { kind, said }) = check else {
        panic!("a missing file is unread: {check:?}");
    };
    assert_eq!(kind, std::io::ErrorKind::NotFound);
    assert!(
        said.starts_with(&format!(
            "repository: failed to open import content proof path: {}: ",
            missing.display()
        )),
        "{said}"
    );
}

#[test]
fn an_unread_cause_reads_as_the_words_records_keep() {
    assert_eq!(UnreadCause::Cancelled.to_string(), "the read was cancelled");
    assert_eq!(UnreadCause::Unrecorded.to_string(), "nothing recorded fits");
    let refused = UnreadCause::refused(HashRefusal {
        reason: crate::reason::DISK_PATH_UNREACHABLE,
        sentence: "synthetic refusal".to_owned(),
    });
    assert_eq!(refused.to_string(), "synthetic refusal");
    assert_matches!(
        refused,
        UnreadCause::Refused {
            reason: crate::reason::DISK_PATH_UNREACHABLE,
            ..
        }
    );
    let failed = UnreadCause::failed(&std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "synthetic failure",
    ));
    assert_eq!(failed.to_string(), "synthetic failure");
}

#[tokio::test]
async fn a_full_check_compares_full_hashes_and_answers_a_row_from_its_fitting_record() {
    let fixture = fixture();
    let copy = fixture.beside(BYTES);
    let catalog = CheckSide::new(&fixture.path).of_row(Fixture::row());

    assert_eq!(
        fixture
            .disk
            .check(catalog.clone(), copy.as_path(), Depth::Full)
            .await,
        Check::Same
    );
    assert_eq!(fixture.reads(), 1);
    assert_eq!(fixture.disk.whole_reads_of(&copy), 1);
    assert_eq!(
        fixture.store.recorded().len(),
        1,
        "the row's read is recorded"
    );

    // The row's record fits the file, so the catalog file is not read again;
    // a rewrite of the copy that keeps its length is read and told apart.
    let mut differing = BYTES.to_vec();
    differing[3] ^= 1;
    std::fs::write(&copy, &differing).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&copy)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(2_000_000))
        .unwrap();
    assert_eq!(
        fixture
            .disk
            .check(catalog, copy.as_path(), Depth::Full)
            .await,
        Check::Differs
    );
    assert_eq!(fixture.reads(), 1, "the fitting record answered");
    assert_eq!(fixture.disk.whole_reads_of(&copy), 2);
}

#[tokio::test]
async fn one_catalog_file_is_held_to_its_recorded_hash_and_with_none_the_read_is_recorded() {
    let fixture = fixture();
    let catalog = || CheckSide::new(&fixture.path).of_row(Fixture::row());

    assert_eq!(
        fixture.disk.check_against(catalog(), None).await,
        Check::Same,
        "nothing recorded contradicts the file"
    );
    assert_eq!(fixture.reads(), 1);
    let recorded = fixture.store.recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].1.blake3, expected_blake3());

    assert_eq!(
        fixture
            .disk
            .check_against(catalog(), Some(&expected_blake3()))
            .await,
        Check::Same
    );
    assert_eq!(
        fixture
            .disk
            .check_against(catalog(), Some("another-files-hash"))
            .await,
        Check::Differs
    );
    assert_eq!(
        fixture.reads(),
        1,
        "the record fits, so nothing is read again"
    );
    let missing = fixture.path.with_file_name("Fixture Show - 02.mkv");
    assert_matches!(
        fixture
            .disk
            .check_against(missing.as_path(), Some(&expected_blake3()))
            .await,
        Check::Unread(_)
    );
}

#[test]
fn a_blocking_check_tells_apart_a_rewrite_that_keeps_the_length() {
    let fixture = fixture();
    let copy = fixture.beside(BYTES);
    for depth in [Depth::Quick, Depth::Full] {
        assert_eq!(
            fixture.disk.check_blocking(&fixture.path, &copy, depth),
            Check::Same
        );
    }
    let mut differing = BYTES.to_vec();
    differing[BYTES.len() - 1] ^= 1;
    std::fs::write(&copy, &differing).unwrap();
    for depth in [Depth::Quick, Depth::Full] {
        assert_eq!(
            fixture.disk.check_blocking(&fixture.path, &copy, depth),
            Check::Differs
        );
    }
}

/// A source held over one copy fits its earlier read by length and time; on
/// a platform that stamps neither read with a time, by its length alone. A
/// stored hash is never held that way: one read with no time does not fit.
#[test]
fn a_copied_source_with_no_time_on_either_read_fits_by_its_length() {
    use crate::hashed::{still_fits, still_fits_while_copied};
    let read = |len: u64, modified: Option<std::time::SystemTime>, inode: u64| {
        Mark::of_stat(&RawStat {
            len,
            modified,
            extra: Extra {
                device: Some(1),
                inode: Some(inode),
                ..Default::default()
            },
            ..super::mark::numbered(Some(1), Some(inode))
        })
    };
    let at_rest = Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(40));
    assert!(still_fits_while_copied(
        &read(9, None, 3),
        &read(9, None, 4)
    ));
    assert!(!still_fits(&read(9, None, 3), &read(9, None, 4)));
    assert!(!still_fits_while_copied(
        &read(9, None, 3),
        &read(10, None, 3)
    ));
    assert!(!still_fits_while_copied(
        &read(9, at_rest, 3),
        &read(9, None, 3)
    ));
    assert!(!still_fits_while_copied(
        &read(9, None, 3),
        &read(9, at_rest, 3)
    ));
    assert!(still_fits_while_copied(
        &read(9, at_rest, 3),
        &read(9, at_rest, 8)
    ));
}

/// Two reads of one name around a read of the file hold it unchanged by its
/// length and time alone: new file numbers never make it another file, and
/// a write that moves its time or length does.
#[test]
fn a_file_held_between_two_reads_ignores_its_numbers() {
    let read = |len: u64, secs: u64, inode: u64| {
        Mark::of_stat(&RawStat {
            len,
            modified: Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs)),
            extra: Extra {
                device: Some(1),
                inode: Some(inode),
                ..Default::default()
            },
            ..super::mark::numbered(Some(1), Some(inode))
        })
    };
    let disk = Disk::process();
    assert!(disk.held_between_reads(&read(9, 40, 3), &read(9, 40, 3)));
    assert!(disk.held_between_reads(&read(9, 40, 3), &read(9, 40, 8)));
    assert!(!disk.held_between_reads(&read(9, 40, 3), &read(9, 41, 3)));
    assert!(!disk.held_between_reads(&read(9, 40, 3), &read(10, 40, 3)));
}

#[test]
fn a_stored_version_holds_by_its_numbers_only_when_they_say_one_file() {
    let disk = Disk::process();
    let recorded = "7:42:1000:1700000000:5:1700000100:9";
    // The same numbers: the whole version holds it, change time included.
    assert!(disk.version_holds(recorded, recorded));
    assert!(!disk.version_holds("7:42:1000:1700000000:5:1700000200:0", recorded));
    // New numbers say nothing: length and modification time decide.
    assert!(disk.version_holds("8:99:1000:1700000000:5:1700000300:1", recorded));
    assert!(!disk.version_holds("8:99:1000:1700000001:5:1700000100:9", recorded));
    assert!(!disk.version_holds("8:99:1001:1700000000:5:1700000100:9", recorded));
    // A symlink and a spelling with no file number hold only as text.
    assert!(disk.version_holds("symlink:a:Ok(1)", "symlink:a:Ok(1)"));
    assert!(!disk.version_holds("symlink:b:Ok(1)", "symlink:a:Ok(1)"));
    assert!(!disk.version_holds("symlink:a:Ok(1)", recorded));
    assert!(disk.version_holds("1000:unix-nanos:5", "1000:unix-nanos:5"));
    assert!(!disk.version_holds("1000:unix-nanos:6", "1000:unix-nanos:5"));
    assert!(!disk.version_holds("1000:unix-nanos:5", recorded));
}

#[test]
fn a_stored_version_fits_by_length_and_time_whatever_its_numbers() {
    let disk = Disk::process();
    let recorded = "7:42:1000:1700000000:5:1700000100:9";
    // A rename moves the change time; it still fits.
    assert!(disk.version_fits("7:42:1000:1700000000:5:1700000200:0", recorded));
    assert!(disk.version_fits("8:99:1000:1700000000:5:1700000300:1", recorded));
    assert!(!disk.version_fits("7:42:1000:1700000000:6:1700000100:9", recorded));
    assert!(!disk.version_fits("7:42:999:1700000000:5:1700000100:9", recorded));
    assert!(!disk.version_fits("symlink:a:Ok(1)", recorded));
}

/// A name that is a link is recorded by the file it reaches and held to
/// that record: a target rewritten in place, a link pointed at another file
/// and a link left dangling do not fit, even where the link itself is
/// untouched. A regular file is recorded and held the same way.
#[cfg(unix)]
#[test]
fn a_record_through_a_link_holds_the_file_it_reaches() {
    let fixture = fixture();
    let dir = fixture.path.parent().unwrap().to_path_buf();
    let link = dir.join("fixture-clip.m2ts");
    std::os::unix::fs::symlink(&fixture.path, &link).unwrap();
    fixture.set_modified(1_700_000_000);
    let disk = &fixture.disk;

    let record = disk.record_followed_blocking(&link).expect("recorded");
    assert_eq!(
        disk.still_fits_record_followed_blocking(&link, &record),
        Fit::Fits
    );
    // The link's own mark is not a file's: the record not following links
    // has nothing to hold it to.
    assert_eq!(
        disk.record_of_read(&disk.fingerprint_blocking(&link).unwrap()),
        None
    );
    let link_before = disk.fingerprint_blocking(&link).unwrap();

    // The target rewritten in place, its length kept: the link is untouched
    // but the record no longer fits.
    let mut rewritten = BYTES.to_vec();
    rewritten[0] ^= 1;
    std::fs::write(&fixture.path, &rewritten).unwrap();
    fixture.set_modified(1_700_000_100);
    assert!(
        link_before
            .compare(&disk.fingerprint_blocking(&link).unwrap())
            .is_untouched()
    );
    assert_eq!(
        disk.still_fits_record_followed_blocking(&link, &record),
        Fit::Moved
    );

    // Pointed at another file.
    let record = disk.record_followed_blocking(&link).expect("recorded");
    let other = dir.join("fixture-other.m2ts");
    std::fs::write(&other, b"another synthetic clip").unwrap();
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&other, &link).unwrap();
    assert_eq!(
        disk.still_fits_record_followed_blocking(&link, &record),
        Fit::Moved
    );

    // Dangling, and a name that is gone.
    std::fs::remove_file(&other).unwrap();
    assert_eq!(
        disk.still_fits_record_followed_blocking(&link, &record),
        Fit::Gone
    );
    assert_eq!(disk.record_followed_blocking(&link), Err(Fit::Gone));
    // A folder is not a file it can record.
    assert_eq!(disk.record_followed_blocking(&dir), Err(Fit::Moved));

    // A regular file: recorded and held by its length and time.
    let record = disk
        .record_followed_blocking(&fixture.path)
        .expect("recorded");
    assert_eq!(
        disk.still_fits_record_followed_blocking(&fixture.path, &record),
        Fit::Fits
    );
    fixture.set_modified(1_700_000_200);
    assert_eq!(
        disk.still_fits_record_followed_blocking(&fixture.path, &record),
        Fit::Moved
    );
}

/// A folder where a file should be is refused by its handle's kind, never
/// sampled or hashed as an empty file, whatever length its filesystem gives
/// it. Every entry point that samples or reads it fails, and none says the
/// folder holds, or differs from, any content.
#[tokio::test]
async fn a_folder_in_a_files_place_is_never_sampled_or_hashed() {
    let fixture = fixture();
    let folder = fixture.path.with_file_name("Fixture Show - 02.mkv");
    std::fs::create_dir(&folder).unwrap();
    let disk = &fixture.disk;
    let empty = disk
        .take_sample_or_error_blocking(&fixture.beside(b""))
        .unwrap()
        .expect("an empty file's sample");

    // Where a folder opens for reading, as on unix, the handle's kind refuses
    // it before any window is read: a refused read of a folder would fail
    // with another kind. Windows refuses the open itself.
    let refused = |error: io::Error| {
        if cfg!(unix) {
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{error}");
        }
    };
    refused(disk.take_sample_or_error_blocking(&folder).unwrap_err());
    refused(
        disk.check_sample_or_error_blocking(&folder, &empty)
            .unwrap_err(),
    );
    refused(
        disk.held_sample_or_error_blocking(&folder, std::slice::from_ref(&empty))
            .unwrap_err(),
    );
    assert_matches!(
        disk.check_sample_blocking(&folder, &empty),
        Check::Unread(_)
    );
    for depth in [Depth::Quick, Depth::Full] {
        assert_matches!(
            disk.check_blocking(&fixture.path, &folder, depth),
            Check::Unread(_)
        );
    }
    assert_matches!(
        disk.check(
            CheckSide::new(&fixture.path),
            CheckSide::new(&folder),
            Depth::Quick
        )
        .await,
        Check::Unread(_)
    );
    match disk.full_hash(HashAsk::new(&folder)).await {
        FullHashAnswer::Unreadable(refusal) => {
            if cfg!(unix) {
                assert_eq!(refusal.reason(), reason::DISK_WRONG_KIND);
            }
        }
        other => panic!("a folder has no full hash: {other:?}"),
    }
}

/// The kind check refuses what the handle's metadata says is no regular
/// file, as the typed refusal the disk service reads its reason from.
#[test]
fn only_a_regular_files_metadata_passes_the_kind_check() {
    let fixture = fixture();
    let folder = fixture.path.with_file_name("Fixture Show - 02");
    std::fs::create_dir(&folder).unwrap();

    let refusal =
        crate::copy::regular(RawStat::of(&std::fs::metadata(&folder).unwrap())).unwrap_err();
    assert_eq!(
        crate::backend::Refused::of(&refusal),
        Some(crate::backend::Refused::NotAFile)
    );
    assert!(crate::copy::regular(RawStat::of(&std::fs::metadata(&fixture.path).unwrap())).is_ok());
}

/// An empty regular file is still sampled: a valid zero-length sample that
/// it holds, and that another empty file matches.
#[tokio::test]
async fn an_empty_file_still_gives_a_zero_length_sample() {
    let fixture = fixture();
    let empty = fixture.beside(b"");
    let other_empty = fixture.path.with_file_name("Fixture Show - 03.mkv");
    std::fs::write(&other_empty, b"").unwrap();
    let disk = &fixture.disk;

    let sample = disk
        .take_sample_or_error_blocking(&empty)
        .unwrap()
        .expect("an empty file's sample");
    assert_eq!((sample.size_bytes, sample.sample_bytes), (0, 0));
    assert_eq!(sample.sample_blake3, blake3::hash(b"").to_hex().to_string());
    assert_eq!(
        disk.check_sample_or_error_blocking(&empty, &sample)
            .unwrap(),
        Check::Same
    );
    assert_eq!(
        disk.held_sample_or_error_blocking(&empty, std::slice::from_ref(&sample))
            .unwrap(),
        HeldSample::At(0)
    );
    for depth in [Depth::Quick, Depth::Full] {
        assert_eq!(
            disk.check_blocking(&empty, &other_empty, depth),
            Check::Same
        );
        assert_eq!(
            disk.check_blocking(&empty, &fixture.path, depth),
            Check::Differs
        );
    }
}
