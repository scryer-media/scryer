use super::*;
use scryer_application::disk::ScratchDir;
use scryer_application::optical::folder::{
    create_import_folder_blocking, remove_import_folder_blocking,
};
use scryer_transcode_command::PassSpec;
use scryer_transcode_link::accept::{Authorized, JobGrant, Leases, UploadLimits};
use scryer_transcode_link::api::{Route, Target};
use scryer_transcode_link::checkin::{OPTICAL_CONTRACT, Optical};
use scryer_transcode_link::chunks::CHUNK;

const IMPORT: &str = "11111111-1111-4111-8111-111111111111";
const OTHER: &str = "22222222-2222-4222-8222-222222222222";
/// Three chunks, the last of them short.
const SIZE: u64 = 2 * CHUNK + 5;

fn read(index: u32) -> ReadId {
    format!("{index:032x}").parse().unwrap()
}

/// The synthetic bytes of chunk `chunk`, told apart by `seed`.
fn chunk(chunk: u32, seed: u8) -> Vec<u8> {
    let (_, length) = chunk_span(SIZE, chunk).unwrap();
    vec![seed ^ (chunk as u8 + 1); length as usize]
}

fn hash(index: u32, data: &[u8]) -> Hash {
    chunk_hash(SIZE, index, data).unwrap()
}

/// An import's folder with one read in it, and a lease to store by.
struct Lab {
    scratch: ScratchDir,
    held: HeldRead,
    leases: Leases,
}

impl Lab {
    fn new() -> Self {
        let scratch = Disk::process().scratch_dir_blocking("chunk-store").unwrap();
        create_import_folder_blocking(scratch.path(), IMPORT).unwrap();
        let held = HeldRead::of(scratch.path(), IMPORT, read(1)).unwrap();
        held.open_blocking().unwrap();
        let leases = Leases::new(UploadLimits::default());
        leases.grant(
            "drive-worker",
            JobGrant {
                job: "read".into(),
                handle: String::new(),
                size: 0,
                output_budget: SIZE,
            },
        );
        let spec: PassSpec = crate::convert::disc_read_spec(&start());
        assert!(leases.allow_resumed_read(
            "drive-worker",
            "read",
            1,
            &spec,
            &Optical {
                menu_clips: false,
                menu_pages: false,
                contract: OPTICAL_CONTRACT,
                readers: vec![],
                drives: vec![],
                resume_reads: true,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
            },
            &crate::registry::disc_ffmpeg(),
        ));
        Self {
            scratch,
            held,
            leases,
        }
    }

    fn admit(&self, index: u32) -> ChunkWrite {
        let asked = self.leases.authorize(
            "drive-worker",
            Route::UploadChunk {
                job: "read".into(),
                target: Target::Disc { run: 1, index: 0 },
                size: SIZE,
                index,
            },
        );
        let Ok(Authorized::UploadChunk { file, index }) = asked else {
            panic!("not a chunk: {asked:?}");
        };
        let (_, length) = chunk_span(SIZE, index).unwrap();
        self.leases.admit_chunk(&file, index, length).unwrap()
    }

    /// Store a chunk and have the map name it.
    fn store(&self, store: &ChunkStore, index: u32, seed: u8) -> Result<Stored, LinkError> {
        let stored = self.store_only(store, index, seed)?;
        store.lock_blocking(&self.held, 0, SIZE).save()?;
        Ok(stored)
    }

    fn store_only(&self, store: &ChunkStore, index: u32, seed: u8) -> Result<Stored, LinkError> {
        let data = chunk(index, seed);
        store.lock_blocking(&self.held, 0, SIZE).store(
            &self.admit(index),
            index,
            hash(index, &data),
            &data,
        )
    }

    /// The names in the read's folder.
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.held.folder())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// The chunks a store opened anew finds held.
    fn reopened(&self) -> Vec<u32> {
        let map = ChunkStore::default()
            .lock_blocking(&self.held, 0, SIZE)
            .chunks()
            .unwrap();
        map.map_or(Vec::new(), |map| {
            (0..map.chunks())
                .filter(|&i| map.get(i).is_some())
                .collect()
        })
    }

    fn file(&self, kind: FileKind) -> PathBuf {
        self.held.file(0, kind)
    }

    fn accept(&self, store: &ChunkStore) {
        store.lock_blocking(&self.held, 0, SIZE).accept().unwrap();
    }
}

fn start() -> scryer_application::transcoding::jobs::OpticalReadStart {
    use scryer_application::transcoding::jobs::{OpticalReadFile, OpticalReadStart};
    OpticalReadStart {
        job_id: "read".into(),
        run: 1,
        drive_id: "drive".into(),
        generation: 1,
        fingerprint: [3; 32],
        readers: vec![scryer_application::optical::OpticalReaderKind::FreeMkv],
        files: vec![OpticalReadFile {
            path: "BDMV/STREAM/00001.m2ts".into(),
            length: SIZE,
        }],
        titles: Vec::new(),
        ranges: None,
        place: scryer_application::optical::OpticalDiscPlace::Scryer,
        keep: None,
        menu_language: None,
    }
}

fn whole(seed: u8) -> Vec<u8> {
    (0..3).flat_map(|index| chunk(index, seed)).collect()
}

#[test]
fn chunks_in_any_order_are_held_after_a_restart_and_accepted_whole() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    assert_eq!(lab.reopened(), [0u32; 0]);
    for index in [2, 0] {
        assert_eq!(lab.store(&store, index, 0).unwrap(), Stored::Written);
    }
    assert_eq!(lab.reopened(), [0, 2]);
    assert_eq!(
        held_blocking(
            &lab.held,
            &[FileLength::Exactly(SIZE), FileLength::Exactly(9)]
        )
        .unwrap()
        .bytes,
        CHUNK + 5
    );
    assert_eq!(lab.store(&store, 0, 0).unwrap(), Stored::Held);
    assert_eq!(lab.store(&store, 1, 0).unwrap(), Stored::Written);
    assert_eq!(
        store.lock_blocking(&lab.held, 0, SIZE).accepted().unwrap(),
        None
    );
    lab.accept(&store);
    // A finish sent again finds it accepted, and changes nothing.
    lab.accept(&store);
    let root = store.lock_blocking(&lab.held, 0, SIZE).accepted().unwrap();
    let bytes = std::fs::read(lab.held.accepted_path(0)).unwrap();
    assert_eq!(bytes, whole(0));
    assert_eq!(root, Some(*blake3::hash(&bytes).as_bytes()));
}

#[test]
fn a_chunk_that_is_not_its_hash_is_refused_before_anything_is_written() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    let refused = store
        .lock_blocking(&lab.held, 0, SIZE)
        .store(&lab.admit(1), 1, hash(1, &chunk(1, 0)), &chunk(1, 7))
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::ChunkMismatch);
    assert_eq!(std::fs::read_dir(lab.held.folder()).unwrap().count(), 0);
}

#[test]
fn a_store_that_stops_with_a_chunk_half_kept_goes_on_without_that_chunk() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    for index in 0..2 {
        lab.store(&store, index, 0).unwrap();
    }
    let stop_at = |step| {
        let stop: Arc<OnStep> = Arc::new(move |at| {
            if at == step {
                Err(io::ErrorKind::Interrupted.into())
            } else {
                Ok(())
            }
        });
        *store.on_step.lock().unwrap() = Some(stop);
    };
    stop_at(Step::Written);
    // A new chunk's bytes are on the disk and named by no map.
    assert_eq!(
        lab.store(&store, 2, 0).unwrap_err().kind(),
        ErrorKind::StoreFailed
    );
    assert_eq!(lab.reopened(), [0, 1]);
    // Another chunk's bytes are replaced: the map no longer names them.
    assert!(lab.store(&store, 1, 9).is_err());
    assert_eq!(lab.reopened(), [0]);
    // A map half written beside the one in use is not read, and is taken
    // over by the next.
    let entries = std::fs::read_dir(lab.held.folder()).unwrap().count();
    lab.store(&ChunkStore::default(), 1, 0).unwrap();
    std::fs::write(lab.held.folder().join("0.map.new"), b"half a map").unwrap();
    assert_eq!(lab.reopened(), [0, 1]);
    lab.store(&ChunkStore::default(), 2, 0).unwrap();
    assert_eq!(lab.reopened(), [0, 1, 2]);
    assert_eq!(
        std::fs::read_dir(lab.held.folder()).unwrap().count(),
        entries
    );
    assert_eq!(std::fs::read(lab.file(FileKind::Part)).unwrap(), whole(0));
}

#[test]
fn only_a_map_that_is_gone_or_no_map_of_the_file_means_nothing_is_held() {
    let lab = Lab::new();
    // Each fill is by a store that knows nothing of the file yet.
    let fill = || {
        let store = ChunkStore::default();
        for index in 0..3 {
            lab.store(&store, index, 0).unwrap();
        }
        assert_eq!(lab.reopened(), [0, 1, 2]);
    };
    fill();
    std::fs::write(lab.file(FileKind::Map), b"no map").unwrap();
    assert_eq!(lab.reopened(), [0u32; 0]);
    fill();
    std::fs::write(
        lab.file(FileKind::Map),
        ChunkMap::new(SIZE + 1).unwrap().encode(),
    )
    .unwrap();
    assert_eq!(lab.reopened(), [0u32; 0]);
    fill();
    std::fs::remove_file(lab.file(FileKind::Map)).unwrap();
    assert_eq!(lab.reopened(), [0u32; 0]);
    fill();
    // The data is shorter than its map says.
    std::fs::File::options()
        .write(true)
        .open(lab.file(FileKind::Part))
        .unwrap()
        .set_len(SIZE - 1)
        .unwrap();
    assert_eq!(lab.reopened(), [0u32; 0]);
    fill();

    // Anything else is the store's trouble, and nothing is removed for it.
    std::fs::remove_file(lab.file(FileKind::Map)).unwrap();
    std::fs::create_dir(lab.file(FileKind::Map)).unwrap();
    let refused = lab.store(&ChunkStore::default(), 1, 0).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::StoreFailed);
    assert!(lab.file(FileKind::Map).is_dir());
    assert_eq!(std::fs::read(lab.file(FileKind::Part)).unwrap(), whole(0));
}

#[test]
fn a_full_disk_is_told_apart_and_keeps_what_is_held() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    lab.store(&store, 0, 0).unwrap();
    for (error, kind) in [
        (io::ErrorKind::StorageFull, ErrorKind::StoreFull),
        (io::ErrorKind::QuotaExceeded, ErrorKind::StoreFull),
        (io::ErrorKind::PermissionDenied, ErrorKind::StoreFailed),
    ] {
        let full: Arc<OnStep> = Arc::new(move |_| Err(error.into()));
        *store.on_step.lock().unwrap() = Some(full);
        assert_eq!(lab.store(&store, 1, 0).unwrap_err().kind(), kind);
    }
    assert_eq!(lab.reopened(), [0]);
}

#[test]
fn other_bytes_for_an_accepted_file_put_it_back_in_progress() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    for index in 0..3 {
        lab.store(&store, index, 0).unwrap();
    }
    lab.accept(&store);
    // The same chunk again leaves it accepted.
    assert_eq!(lab.store(&store, 1, 0).unwrap(), Stored::Held);
    assert!(lab.held.accepted_path(0).exists());
    assert_eq!(lab.store(&store, 1, 9).unwrap(), Stored::Written);
    assert!(!lab.held.accepted_path(0).exists());
    assert_eq!(
        store.lock_blocking(&lab.held, 0, SIZE).accepted().unwrap(),
        None
    );
    assert_eq!(lab.reopened(), [0, 1, 2]);
}

#[test]
fn an_empty_file_is_held_once_accepted() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    let empty = || store.lock_blocking(&lab.held, 4, 0);
    assert_eq!(empty().accepted().unwrap(), None);
    empty().accept().unwrap();
    assert_eq!(
        empty().accepted().unwrap(),
        Some(*blake3::hash(b"").as_bytes())
    );
}

#[test]
fn a_removed_import_is_not_given_a_folder_again_and_its_neighbours_stay() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    lab.store(&store, 0, 0).unwrap();
    let scratch = lab.scratch.path();
    create_import_folder_blocking(scratch, OTHER).unwrap();
    let beside = HeldRead::of(scratch, OTHER, read(1)).unwrap();
    beside.open_blocking().unwrap();
    let own = HeldRead::of(scratch, OTHER, read(2)).unwrap();
    own.open_blocking().unwrap();
    std::fs::write(beside.accepted_path(0), b"synthetic neighbour").unwrap();

    let reads = |import| -> HashSet<ReadId> {
        reads_of_import_blocking(scratch, import)
            .unwrap()
            .into_iter()
            .collect()
    };
    assert_eq!(reads(IMPORT), [read(1)].into());
    assert_eq!(reads(OTHER), [read(1), read(2)].into());
    assert_eq!(
        reads_elsewhere_blocking(scratch, Some(IMPORT), &reads(IMPORT)).unwrap(),
        [read(1)].into()
    );
    assert_eq!(
        reads_elsewhere_blocking(scratch, Some(OTHER), &reads(OTHER)).unwrap(),
        [read(1)].into()
    );

    remove_import_folder_blocking(scratch, IMPORT).unwrap();
    assert!(lab.held.open_blocking().is_err());
    assert!(lab.store(&store, 1, 0).is_err());
    assert!(!import_folder(scratch, IMPORT).unwrap().exists());
    assert_eq!(
        std::fs::read(beside.accepted_path(0)).unwrap(),
        b"synthetic neighbour"
    );
    assert!(own.folder().is_dir());
}

#[test]
fn new_chunks_wait_for_the_map_by_count_and_by_time() {
    let start = Instant::now();
    let noted = |unsaved| Noted {
        unsaved,
        since: (unsaved > 0).then_some(start),
        ..Noted::default()
    };
    assert!(!noted(0).due(start + UNSAVED_FOR));
    assert!(!noted(UNSAVED_CHUNKS - 1).due(start));
    assert!(noted(UNSAVED_CHUNKS).due(start));
    assert!(noted(1).due(start + UNSAVED_FOR));
}

#[test]
fn a_chunk_waiting_for_the_map_is_known_to_its_store_and_kept_when_it_rests() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    for index in [0, 2] {
        lab.store_only(&store, index, 0).unwrap();
    }
    // Other files taken meanwhile do not make it forget them.
    for index in 1..20 {
        drop(store.lock_blocking(&lab.held, index, SIZE));
    }
    assert_eq!(lab.store_only(&store, 0, 0).unwrap(), Stored::Held);
    store.rest_blocking(&lab.held).unwrap();
    assert_eq!(lab.reopened(), [0, 2]);
}

#[test]
fn a_map_that_finds_no_room_names_what_it_did_and_is_written_later() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    lab.store(&store, 0, 0).unwrap();
    let full: Arc<OnStep> = Arc::new(|at| match at {
        Step::Map => Err(io::ErrorKind::StorageFull.into()),
        Step::Begun | Step::Written => Ok(()),
    });
    *store.on_step.lock().unwrap() = Some(full);
    assert_eq!(
        lab.store(&store, 1, 0).unwrap_err().kind(),
        ErrorKind::StoreFull
    );
    assert_eq!(lab.reopened(), [0]);
    // A chunk the map names is not replaced while the map cannot say so.
    assert_eq!(
        lab.store(&store, 0, 9).unwrap_err().kind(),
        ErrorKind::StoreFull
    );
    assert_eq!(lab.reopened(), [0]);
    let data = std::fs::read(lab.file(FileKind::Part)).unwrap();
    assert!(data.starts_with(&chunk(0, 0)));
    // With room again, nothing has to be sent twice.
    *store.on_step.lock().unwrap() = None;
    assert_eq!(lab.store(&store, 1, 0).unwrap(), Stored::Held);
    assert_eq!(lab.reopened(), [0, 1]);
}

#[test]
fn a_file_started_anew_touches_only_its_own_names() {
    let lab = Lab::new();
    let folder = lab.held.folder();
    let others = [
        "1.part",
        "1.map",
        "1.done",
        "10.part",
        "10.map",
        "10.done",
        "reports",
        "run",
        "Synthetic Notes.txt",
    ];
    for name in others {
        std::fs::write(folder.join(name), name).unwrap();
    }
    // Accepted, and its map lost: nothing is held, and nothing is deleted.
    for index in 0..3 {
        lab.store(&ChunkStore::default(), index, 0).unwrap();
    }
    lab.accept(&ChunkStore::default());
    std::fs::remove_file(lab.file(FileKind::Map)).unwrap();
    assert_eq!(lab.reopened(), [0u32; 0]);
    assert_eq!(std::fs::read(lab.file(FileKind::Done)).unwrap(), whole(0));

    lab.store(&ChunkStore::default(), 1, 9).unwrap();
    assert_eq!(lab.reopened(), [1]);
    let data = std::fs::read(lab.file(FileKind::Part)).unwrap();
    assert_eq!(data, [chunk(0, 0), chunk(1, 9), chunk(2, 0)].concat());
    for name in others {
        assert_eq!(std::fs::read(folder.join(name)).unwrap(), name.as_bytes());
    }
    let mut names: Vec<String> = others.iter().map(|&name| name.to_owned()).collect();
    names.extend(["0.map".to_owned(), "0.part".to_owned()]);
    names.sort();
    assert_eq!(lab.names(), names);
}

#[test]
fn what_is_noted_after_the_import_went_makes_no_folder() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    lab.store_only(&store, 0, 0).unwrap();
    let scratch = lab.scratch.path();
    remove_import_folder_blocking(scratch, IMPORT).unwrap();
    assert!(
        lab.held
            .keep_record_blocking(&ReadRecord::default())
            .is_err()
    );
    assert!(lab.held.note_run_blocking("read", 1).is_err());
    assert!(lab.store_only(&store, 1, 0).is_err());
    // Rested or found by its next chunk, whichever wrote the map failed.
    let _ = store.rest_blocking(&lab.held);
    assert!(!import_folder(scratch, IMPORT).unwrap().exists());
}

#[test]
fn the_run_noted_is_the_last_one() {
    let lab = Lab::new();
    assert!(!lab.held.has_run_blocking("read", 1).unwrap());
    lab.held.note_run_blocking("read", 1).unwrap();
    assert!(lab.held.has_run_blocking("read", 1).unwrap());
    lab.held.note_run_blocking("read", 2).unwrap();
    for (job, run, noted) in [("read", 1, false), ("read", 2, true), ("other", 2, false)] {
        assert_eq!(lab.held.has_run_blocking(job, run).unwrap(), noted);
    }
}

#[test]
fn a_file_no_one_uses_keeps_no_lock() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    let used = store.lock_blocking(&lab.held, 0, SIZE);
    for index in 1..50 {
        drop(store.lock_blocking(&lab.held, index, SIZE));
    }
    assert!(store.locks_kept() <= 2);
    drop(used);
}

/// What storing a chunk costs on this machine's disk. Run by hand.
#[test]
#[ignore = "a measurement, not a check"]
fn measure_storing_chunks() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    let mut taken = Vec::new();
    for seed in 1..=60u8 {
        let started = std::time::Instant::now();
        let data = chunk(0, seed);
        let digest = hash(0, &data);
        let admitted = lab.admit(0);
        let ready = started.elapsed();
        store
            .lock_blocking(&lab.held, 0, SIZE)
            .store(&admitted, 0, digest, &data)
            .unwrap();
        taken.push((started.elapsed() - ready).as_secs_f64() * 1000.0);
    }
    taken.sort_by(f64::total_cmp);
    println!(
        "4 MiB chunk replaced: median {:.1} ms, p90 {:.1} ms, min {:.1} ms",
        taken[30], taken[54], taken[0]
    );
    // New chunks, as a first read sends them: the first 2 GiB of a file, and
    // the last 1 GiB of one of 64 GiB, whose map names all before them. The
    // holes between are not written.
    for (index, size, from) in [(9, 512 * CHUNK, 0u32), (10, 16_384 * CHUNK, 16_128)] {
        if from > 0 {
            let mut map = ChunkMap::new(size).unwrap();
            for chunk in 0..from {
                map.set(chunk, Some([chunk as u8 | 1; 32]));
            }
            std::fs::File::create(lab.held.file(index, FileKind::Part))
                .unwrap()
                .set_len(u64::from(from) * CHUNK)
                .unwrap();
            lab.held.keep(index, &map).unwrap();
        }
        let whole = std::time::Instant::now();
        let mut fresh = Vec::new();
        for chunk in from..u32::try_from(size / CHUNK).unwrap() {
            let data = vec![chunk as u8; CHUNK as usize];
            let digest = chunk_hash(size, chunk, &data).unwrap();
            let mut locked = store.lock_blocking(&lab.held, index, size);
            let admitted = lab.admit(1);
            let started = std::time::Instant::now();
            locked.store(&admitted, chunk, digest, &data).unwrap();
            fresh.push(started.elapsed().as_secs_f64() * 1000.0);
        }
        store.rest_blocking(&lab.held).unwrap();
        let whole = whole.elapsed();
        fresh.sort_by(f64::total_cmp);
        println!(
            "{} new chunks after {from}: median {:.1} ms, p90 {:.1} ms, all {:.1} s",
            fresh.len(),
            fresh[fresh.len() / 2],
            fresh[fresh.len() * 9 / 10],
            whole.as_secs_f64(),
        );
    }
}

/// How long a title is, only its map says: from one byte to its most.
#[test]
fn a_title_is_held_by_the_length_it_came_with() {
    let lab = Lab::new();
    let store = ChunkStore::default();
    for index in 0..3 {
        lab.store(&store, index, 0).unwrap();
    }
    let accepted = |most| {
        store
            .accepted_blocking(&lab.held, &[FileLength::AtMost(most)], || Ok(()))
            .unwrap()
    };
    assert!(accepted(SIZE).roots.is_empty(), "still in progress");
    lab.accept(&store);
    let whole = accepted(SIZE);
    assert_eq!(whole.sizes, [(0, SIZE)].into());
    assert_eq!(
        whole.roots.get(&0),
        store
            .lock_blocking(&lab.held, 0, SIZE)
            .accepted()
            .unwrap()
            .as_ref()
    );
    assert_eq!(accepted(SIZE + 1).sizes, [(0, SIZE)].into());
    assert!(accepted(SIZE - 1).roots.is_empty(), "longer than asked for");
    let held = |length| held_blocking(&lab.held, &[length]).unwrap().bytes;
    assert_eq!(held(FileLength::AtMost(SIZE)), SIZE);
    assert_eq!(held(FileLength::AtMost(SIZE - 1)), 0);
    // An empty title is none.
    std::fs::remove_file(lab.file(FileKind::Map)).unwrap();
    std::fs::write(lab.file(FileKind::Done), b"").unwrap();
    assert!(accepted(SIZE).roots.is_empty());
}
