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
                contract: OPTICAL_CONTRACT,
                readers: vec![],
                drives: vec![],
                resume_reads: true,
            },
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

    fn store(&self, store: &ChunkStore, index: u32, seed: u8) -> Result<Stored, LinkError> {
        let data = chunk(index, seed);
        store.lock_blocking(&self.held, 0, SIZE).store(
            &self.admit(index),
            index,
            hash(index, &data),
            &data,
        )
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
        keep: None,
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
        held_bytes_blocking(&lab.held, &[SIZE, 9]).unwrap(),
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
    let digest = blake3::hash(lab.file(FileKind::Map).as_os_str().as_encoded_bytes()).to_hex();
    let half = lab
        .held
        .folder()
        .join(format!(".scry-sf-{}.partial", &digest[..9]));
    std::fs::write(&half, b"half a map").unwrap();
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
    let store = ChunkStore::default();
    let fill = || {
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
    let refused = lab.store(&store, 1, 0).unwrap_err();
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
        reads_elsewhere_blocking(scratch, IMPORT, &reads(IMPORT)),
        [read(1)].into()
    );
    assert_eq!(
        reads_elsewhere_blocking(scratch, OTHER, &reads(OTHER)),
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
    // New chunks, as a first read sends them.
    let size = 64 * CHUNK;
    let mut fresh = Vec::new();
    for index in 0..64u32 {
        let data = vec![index as u8; CHUNK as usize];
        let digest = chunk_hash(size, index, &data).unwrap();
        let locked = store.lock_blocking(&lab.held, 9, size);
        let admitted = lab.admit(1);
        let started = std::time::Instant::now();
        locked.store(&admitted, index, digest, &data).unwrap();
        fresh.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    fresh.sort_by(f64::total_cmp);
    println!(
        "4 MiB chunk new: median {:.1} ms, p90 {:.1} ms, min {:.1} ms",
        fresh[32], fresh[57], fresh[0]
    );
}
