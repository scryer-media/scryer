//! Titles made from the copy of a disc that stayed on the worker that read
//! it: which worker runs them, what a lost copy does, and which reads leave
//! their disc there.

use super::resumed_reads::{end, kept_read_leaving, row};
use super::*;
use crate::ImportRepository;
use crate::optical::refusal::{CopyLost, PassReason};
use crate::optical::{chosen_titles, folder, held_copy};
use crate::transcoding::jobs::disc::DiscStage;
use crate::transcoding::jobs::refusal::JobReason;
use crate::transcoding::jobs::{
    OpticalPlacement, OpticalRangeTitle, OpticalRangesRead, OpticalRead, OpticalReadFile,
    TranscodeSource,
};
use scryer_domain::{
    DiscImportTitleState, OpticalDiscPlace, OpticalDiscType, OpticalHeldCopy, OpticalHeldFile,
    OpticalImport, OpticalPlace, OpticalReadPhase, OpticalReadReport, OpticalReaderKind,
    OpticalTitleReason, OpticalUploadReason,
};

pub(super) const ID: &str = "9f4b6d7c-1082-4edf-b61a-5d2c7a4e8fb6";
pub(super) const TITLES: [&str; 2] = ["00001", "00002"];

/// Whether `worker` says that it holds reads for Scryer.
fn says_it_holds(f: &Fixture, worker: &str, hold_reads: bool) {
    says_it_makes(f, worker, hold_reads, None);
}

/// [`says_it_holds`], and that it makes titles of what it holds, analysed by
/// the revision `analysis`.
pub(super) fn says_it_makes(f: &Fixture, worker: &str, hold_reads: bool, analysis: Option<u32>) {
    let mut workers = f.link.optical.lock().unwrap();
    workers.retain(|known| known.worker_id != worker);
    workers.push(crate::optical::inventory::OpticalWorker {
        worker_id: worker.into(),
        name: "Synthetic".into(),
        off: false,
        started_at: None,
        optical: Some(scryer_transcode_link::checkin::Optical {
            menu_clips: false,
            menu_pages: false,
            resume_reads: true,
            hold_reads,
            early_previews: false,
            clip_ranges: false,
            title_builds: analysis
                .map(|analysis| scryer_transcode_link::checkin::TitleBuilds { analysis }),
            contract: scryer_transcode_link::checkin::OPTICAL_CONTRACT,
            readers: vec![],
            drives: vec![],
        }),
    });
    drop(workers);
    f.app.transcode_queue().note_drives_reported(worker);
}

fn copy_on(worker: &str, files: &[(&str, Vec<u8>)]) -> OpticalHeldCopy {
    OpticalHeldCopy {
        worker_id: worker.into(),
        read: "synthetic-read".into(),
        files: files
            .iter()
            .filter(|(path, _)| path.ends_with(".m2ts"))
            .enumerate()
            .map(|(index, (path, data))| OpticalHeldFile {
                index: index as u32,
                path: (*path).into(),
                size: data.len() as u64,
                blake3: blake3::hash(data).to_hex().to_string(),
            })
            .collect(),
    }
}

/// An import whose disc its worker holds, with nothing of the disc in
/// Scryer's folder but its navigation, and its titles queued.
pub(super) struct HeldDisc {
    pub(super) f: Fixture,
    imports: Arc<TrackingImportRepo>,
    pub(super) scratch: tempfile::TempDir,
    /// The worker that holds the disc.
    pub(super) holder: String,
    /// Another worker that could copy a title as well.
    pub(super) other: String,
}

async fn held_disc() -> HeldDisc {
    held_disc_with(|copy| copy).await
}

async fn held_disc_with(edit: impl FnOnce(OpticalHeldCopy) -> OpticalHeldCopy) -> HeldDisc {
    let (f, imports, scratch) = disc_copy_fixture().await;
    let other = f.worker("Other", software_worker()).await;
    let holder = f.worker("Holder", software_worker()).await;
    says_it_holds(&f, &other, true);
    says_it_holds(&f, &holder, true);
    held_disc_on(f, imports, scratch, other, holder, edit).await
}

/// The titles of a disc that `holder` keeps, queued with the profile the
/// fixture's quality profile names.
pub(super) async fn held_disc_on(
    f: Fixture,
    imports: Arc<TrackingImportRepo>,
    scratch: tempfile::TempDir,
    other: String,
    holder: String,
    edit: impl FnOnce(OpticalHeldCopy) -> OpticalHeldCopy,
) -> HeldDisc {
    let (files, _) = crate::optical::titles::tests::disc();
    seed_read_disc(
        &f,
        &imports,
        scratch.path(),
        ID,
        OpticalReaderKind::FreeMkv,
        &TITLES,
    )
    .await;
    std::fs::remove_dir_all(tree(&scratch)).expect("the disc is not here");
    held_copy::keep_blocking(scratch.path(), ID, &edit(copy_on(&holder, &files))).unwrap();
    {
        let mut rows = imports.optical_rows.lock().await;
        let row = rows.last_mut().unwrap();
        row.worker_id = holder.clone();
        row.disc_place = OpticalPlace::WORKER;
    }
    f.app.queue_optical_titles_if_ready(ID).await;
    HeldDisc {
        f,
        imports,
        scratch,
        holder,
        other,
    }
}

pub(super) fn tree(scratch: &tempfile::TempDir) -> std::path::PathBuf {
    folder::import_folder(scratch.path(), ID)
        .unwrap()
        .join(folder::TREE_FOLDER)
}

impl HeldDisc {
    pub(super) async fn job_of(&self, title: &str) -> TranscodeJob {
        let id = self
            .f
            .app
            .open_disc_import_title_job(&format!("import-{ID}"), title)
            .await
            .expect("read")
            .expect("the title's copy is queued");
        self.f.job(&id).await
    }

    pub(super) async fn titles(&self) -> Vec<(DiscImportTitleState, Option<String>)> {
        disc_title_holds(&self.imports, &format!("import-{ID}"))
            .await
            .into_iter()
            .map(|(_, state, reason, _, _)| (state, reason))
            .collect()
    }

    async fn end(&self, job: &TranscodeJob, outcome: TranscodePassOutcome) {
        self.f
            .app
            .transcode_pass_ended(
                &self.holder,
                &job.id,
                self.f.job(&job.id).await.run,
                pass_end(outcome, "PASS_SYNTHETIC"),
            )
            .await
            .expect("answered");
        self.f.pass().await;
    }
}

/// Only the navigation is on Scryer, and yet a title is made of the same
/// stretches of the same clips, streams and chapters as from the disc
/// itself.
#[tokio::test]
async fn a_title_of_a_workers_copy_plays_what_the_disc_would() {
    let here = {
        let (f, imports, scratch) = disc_copy_fixture().await;
        seed_read_disc(
            &f,
            &imports,
            scratch.path(),
            ID,
            OpticalReaderKind::FreeMkv,
            &TITLES,
        )
        .await;
        f.app.queue_optical_titles_if_ready(ID).await;
        let mut titles = Vec::new();
        for title in TITLES {
            let job = f
                .app
                .open_disc_import_title_job(&format!("import-{ID}"), title)
                .await
                .expect("read")
                .expect("queued");
            titles.push(f.job(&job).await.disc.expect("a disc's title"));
        }
        titles
    };
    let held = held_disc().await;
    for (title, mut here) in TITLES.into_iter().zip(here) {
        let mut there = held.job_of(title).await.disc.expect("a disc's title");
        let copy = there.worker_copy.take().expect("the worker's copy");
        assert_eq!(copy.worker_id, held.holder);
        assert_eq!(copy.files.len(), 1, "only what the title plays");
        assert!(there.clip_records.is_empty(), "no clip is here to record");
        assert!(here.worker_copy.is_none());
        here.root = there.root.clone();
        here.clip_records = there.clip_records.clone();
        assert_eq!(
            serde_json::to_value(&there).unwrap(),
            serde_json::to_value(&here).unwrap()
        );
    }
    assert!(!tree(&held.scratch).exists());
}

/// A copy that lacks a clip a title plays, or has less of it than the title
/// plays, makes no job: the title is held for its disc to be read again.
#[tokio::test]
async fn a_title_whose_clip_the_worker_lacks_is_held() {
    let without: fn(OpticalHeldCopy) -> OpticalHeldCopy = |mut copy| {
        copy.files.clear();
        copy
    };
    let short: fn(OpticalHeldCopy) -> OpticalHeldCopy = |mut copy| {
        copy.files[0].size = 1;
        copy
    };
    for edit in [without, short] {
        let held = held_disc_with(edit).await;
        let lost = (
            DiscImportTitleState::Held,
            Some(CopyLost::Gone.code().to_string()),
        );
        assert_eq!(held.titles().await, [lost.clone(), lost]);
    }
}

/// While the worker with the copy is away its title waits and says for
/// what, though another worker is free; it runs once that worker is back.
#[tokio::test]
async fn a_title_of_a_workers_copy_waits_for_that_worker() {
    let held = held_disc().await;
    let first = held.job_of(TITLES[0]).await;
    held.f.link.disconnect(&held.holder);
    held.f.pass().await;
    assert!(held.f.started().is_empty(), "no other worker takes it");
    assert_eq!(
        held.f.waiting_for(&first).await.as_deref(),
        Some(JobReason::WaitingForDiscCopyWorker.code())
    );
    let writes = held.f.jobs.writes();
    held.f.pass().await;
    assert_eq!(held.f.jobs.writes(), writes, "waiting writes nothing");

    // It is back, but no longer says that it holds reads.
    held.f.link.connect(&held.holder);
    says_it_holds(&held.f, &held.holder, false);
    held.f.pass().await;
    assert!(held.f.started().is_empty());

    says_it_holds(&held.f, &held.holder, true);
    held.f.pass().await;
    let started = held.f.link.started.lock().unwrap().clone();
    let [(worker, start)] = started.as_slice() else {
        panic!("one title at a time on its one worker: {started:?}");
    };
    assert_eq!(worker, &held.holder);
    let TranscodeSource::Kept(source) = &start.source else {
        panic!("not of the worker's copy: {:?}", start.source);
    };
    assert_eq!(source.copy.read, "synthetic-read");
    assert!(!source.extents.is_empty());
}

/// Its worker drops out during a title: the title goes back to the queue
/// for that worker however long it stays away, and no run is counted lost.
#[tokio::test]
async fn a_title_whose_worker_left_goes_on_there_when_it_is_back() {
    let held = held_disc().await;
    held.f.pass().await;
    let id = held.f.started()[0].job_id.clone();
    let queue = held.f.app.transcode_queue();
    queue.set_worker_away_limit(Duration::ZERO);
    for run in 1..=5 {
        let job = held.f.job(&id).await;
        assert_eq!((job.state, job.run), (TranscodeJobState::Running, run));
        held.f.link.disconnect(&held.holder);
        held.f.pass().await;
        let job = held.f.job(&id).await;
        assert_eq!((job.state, job.failed_runs), (TranscodeJobState::Queued, 0));
        held.f.pass().await;
        assert_eq!(
            held.f.waiting_for(&job).await.as_deref(),
            Some(JobReason::WaitingForDiscCopyWorker.code())
        );
        held.f.link.connect(&held.holder);
        held.f.pass().await;
    }
    assert!(
        held.f
            .link
            .started
            .lock()
            .unwrap()
            .iter()
            .all(|(worker, _)| *worker != held.other)
    );
}

/// A copy that is gone or damaged, or whose worker was revoked, ends the
/// title's job with that reason; the title is held, and its disc may be read
/// again for it.
#[tokio::test]
async fn a_lost_copy_holds_the_title_until_its_disc_is_read_again() {
    for (lost, reason) in [
        (CopyLost::Gone, JobReason::DiscCopyGone),
        (CopyLost::Damaged, JobReason::DiscCopyDamaged),
    ] {
        let held = held_disc().await;
        held.f.pass().await;
        let id = held.f.started()[0].job_id.clone();
        let job = held.f.job(&id).await;
        held.end(&job, TranscodePassOutcome::CopyLost(lost)).await;
        let ended = held.f.job(&id).await;
        assert_eq!(
            (
                ended.state,
                ended.reason.as_ref().map(|reason| reason.code())
            ),
            (TranscodeJobState::Failed, Some(reason.code()))
        );
        let titles = held.titles().await;
        assert!(
            titles.contains(&(DiscImportTitleState::Held, Some(lost.code().into()))),
            "{titles:?}"
        );
        let row = held
            .imports
            .optical_import_summary(ID)
            .await
            .unwrap()
            .unwrap();
        assert!(row.unreadable_pending, "the disc is wanted again");
    }

    let held = held_disc().await;
    held.f
        .app
        .revoke_transcode_worker(&held.f.admin, &held.holder)
        .await
        .expect("revoked");
    held.f.pass().await;
    let lost = (
        DiscImportTitleState::Held,
        Some(CopyLost::Gone.code().to_string()),
    );
    assert_eq!(held.titles().await, [lost.clone(), lost]);
    assert!(held.f.started().is_empty());
}

/// Its worker is revoked or removed while it makes a title: that title and the
/// one that waits are held for their disc, and no other worker is given either.
#[tokio::test]
async fn a_worker_revoked_or_removed_during_a_title_holds_the_imports_titles() {
    for removed in [false, true] {
        let held = held_disc().await;
        held.f.pass().await;
        let running = held.f.started()[0].job_id.clone();
        let mut jobs = Vec::new();
        for title in TITLES {
            jobs.push(held.job_of(title).await.id);
        }
        assert!(jobs.contains(&running));
        let app = &held.f.app;
        if removed {
            app.remove_transcode_worker(&held.f.admin, &held.holder)
                .await
                .expect("removed");
        } else {
            app.revoke_transcode_worker(&held.f.admin, &held.holder)
                .await
                .expect("revoked");
        }
        held.f.pass().await;
        held.f.pass().await;
        for id in jobs {
            let job = held.f.job(&id).await;
            assert_eq!(
                (
                    job.state,
                    job.reason.as_ref().map(|reason| reason.code()),
                    job.failed_runs
                ),
                (
                    TranscodeJobState::Failed,
                    Some(JobReason::DiscCopyGone.code()),
                    0
                ),
                "removed: {removed}"
            );
        }
        let lost = (
            DiscImportTitleState::Held,
            Some(CopyLost::Gone.code().to_string()),
        );
        assert_eq!(held.titles().await, [lost.clone(), lost]);
        assert_eq!(held.f.started().len(), 1, "no other worker was asked");
        let row = held
            .imports
            .optical_import_summary(ID)
            .await
            .unwrap()
            .unwrap();
        assert!(row.unreadable_pending, "the disc is wanted again");
    }
}

/// A read that leaves its disc on its worker is whole once the worker says
/// that it holds every file. Scryer keeps what it said, and no byte of the
/// disc.
#[tokio::test]
async fn a_read_that_stays_with_its_worker_is_whole_by_what_the_worker_holds() {
    let read = kept_read_leaving(OpticalDiscPlace::Worker).await;
    let started = read.f.link.optical_started.lock().unwrap()[0].1.clone();
    assert_eq!(started.place, OpticalDiscPlace::Worker);
    let path = "BDMV/STREAM/00001.m2ts";
    let copy = copy_on(&read.worker, &[(path, read.clip.clone())]);
    let report = OpticalReadReport {
        reader: Some(OpticalReaderKind::FreeMkv),
        held: Some(copy.clone()),
        ..Default::default()
    };
    end(&read, 1, None, report, None).await;
    assert_eq!(row(&read).await.read_phase, OpticalReadPhase::Ready);
    assert_eq!(
        held_copy::read_blocking(read.scratch.path(), RUNNING_READ),
        Ok(copy.clone())
    );
    assert_eq!(read.ejected(), 1, "the drive is free again");

    // Less than every file, whole: nothing is kept of it.
    let mut short = copy.clone();
    short.files[0].size -= 1;
    let mut other_file = copy;
    other_file.files[0].path = "BDMV/STREAM/00002.m2ts".into();
    for held in [None, Some(short), Some(other_file)] {
        let read = kept_read_leaving(OpticalDiscPlace::Worker).await;
        let report = OpticalReadReport {
            held,
            ..Default::default()
        };
        let reason = Some(PassReason::ReadIncomplete);
        end(&read, 1, reason, report, None).await;
        assert_ne!(row(&read).await.read_phase, OpticalReadPhase::Ready);
        assert!(held_copy::read_blocking(read.scratch.path(), RUNNING_READ).is_err());
    }
}

/// The disc stays with its worker when that worker can make the titles from
/// it, and goes to Scryer, with the reason, whenever it cannot.
#[tokio::test]
async fn a_disc_is_sent_only_when_its_worker_cannot_make_the_titles() {
    let f = fixture();
    let able = f.worker("Able", software_worker()).await;
    let hardware = f.worker("Hardware", hardware_only_worker()).await;
    let old = f.worker("Old", software_worker()).await;
    says_it_holds(&f, &able, true);
    says_it_holds(&f, &hardware, true);
    says_it_holds(&f, &old, false);
    let maker = f.worker("Maker", software_worker()).await;
    let quick = f.worker("Quick", hardware_only_worker()).await;
    let unable = f.worker("Unable", without_encoders()).await;
    let newer = f.worker("Newer", software_worker()).await;
    // It takes only encodes on its hardware, and its hardware has no encoder.
    let neither = WorkerCheckIn {
        hardware_encoders_passed: vec![],
        ..hardware_only_worker()
    };
    let neither = f.worker("Neither", neither).await;
    let analysis = scryer_media_types::ANALYSIS_REVISION;
    for worker in [&maker, &quick, &unable, &neither] {
        says_it_makes(&f, worker, true, Some(analysis));
    }
    says_it_makes(&f, &newer, true, Some(analysis + 1));
    let remux = f
        .app
        .create_transcode_profile(
            &f.admin,
            crate::transcode_profiles::tests::remux_draft("Remux"),
        )
        .await
        .expect("created");
    let encode = f.profile("Encode", TranscodeHardware::PreferGpu).await;
    let encode = f
        .app
        .services
        .config
        .transcode_profiles
        .get(&encode)
        .await
        .expect("read")
        .expect("stored");

    let place = async |worker: &str, disc_type, profile, chosen, edit: fn(&mut OpticalImport)| {
        let mut row = OpticalImport::navigating(
            ID.into(),
            f.admin.id.clone(),
            worker.into(),
            "drive-1".into(),
            Utc::now(),
        );
        edit(&mut row);
        let read = OpticalRead::new(
            worker.into(),
            "drive-1".into(),
            "ab".repeat(32),
            vec![OpticalReaderKind::FreeMkv],
            vec![OpticalReadFile {
                path: "BDMV/STREAM/00001.m2ts".into(),
                length: 6144,
            }],
        );
        f.app
            .optical_disc_place(&row, disc_type, profile, chosen, &read)
            .await
            .expect("decided")
    };
    let same: fn(&mut OpticalImport) = |_| {};
    let here: fn(&mut OpticalImport) = |row| row.read_phase = OpticalReadPhase::Ready;
    use OpticalDiscType::{BluRay, Dvd};
    assert_eq!(
        place(&able, BluRay, &remux, true, same).await,
        OpticalPlace::WORKER
    );
    // A worker that takes only encodes on its hardware makes titles too, and
    // one that cannot encode them, or says of them what this Scryer does not
    // read, copies them for another worker to encode.
    for worker in [&maker, &quick, &unable, &newer] {
        assert_eq!(
            place(worker, BluRay, &encode, true, same).await,
            OpticalPlace::WORKER
        );
    }
    for (worker, disc_type, profile, chosen, edit, reason) in [
        (
            &neither,
            BluRay,
            &encode,
            true,
            same,
            OpticalUploadReason::ProfileEncodes,
        ),
        (
            &unable,
            Dvd,
            &encode,
            true,
            same,
            OpticalUploadReason::DiscFormat,
        ),
        (
            &unable,
            BluRay,
            &encode,
            true,
            here,
            OpticalUploadReason::AlreadyStarted,
        ),
        (
            &maker,
            Dvd,
            &encode,
            true,
            same,
            OpticalUploadReason::DiscFormat,
        ),
        (
            &able,
            BluRay,
            &encode,
            true,
            same,
            OpticalUploadReason::ProfileEncodes,
        ),
        (
            &able,
            Dvd,
            &remux,
            true,
            same,
            OpticalUploadReason::DiscFormat,
        ),
        (
            &able,
            BluRay,
            &remux,
            false,
            same,
            OpticalUploadReason::TitlesNotChosen,
        ),
        (
            &old,
            BluRay,
            &remux,
            true,
            same,
            OpticalUploadReason::WorkerTooOld,
        ),
        (
            &hardware,
            BluRay,
            &remux,
            true,
            same,
            OpticalUploadReason::WorkerCannotCopy,
        ),
        (
            &able,
            BluRay,
            &remux,
            true,
            here,
            OpticalUploadReason::AlreadyStarted,
        ),
    ] {
        assert_eq!(
            place(worker, disc_type, profile, chosen, edit).await,
            OpticalPlace::uploaded(reason)
        );
    }
    // Scryer has some of an earlier read's bytes.
    f.link
        .optical_held
        .store(1, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        place(&able, BluRay, &remux, true, same).await,
        OpticalPlace::uploaded(OpticalUploadReason::AlreadyStarted)
    );
}

/// The stretches of clips chosen titles play stay where the whole disc would,
/// and are sent for the same reasons. A title MakeMKV writes as its own file
/// is always sent, and no reason is given.
#[tokio::test]
async fn chosen_stretches_stay_with_a_worker_that_can_make_the_titles() {
    let f = fixture();
    let able = f.worker("Able", software_worker()).await;
    let old = f.worker("Old", software_worker()).await;
    let maker = f.worker("Maker", software_worker()).await;
    says_it_holds(&f, &able, true);
    says_it_holds(&f, &old, false);
    says_it_makes(
        &f,
        &maker,
        true,
        Some(scryer_media_types::ANALYSIS_REVISION),
    );
    let remux = f
        .app
        .create_transcode_profile(
            &f.admin,
            crate::transcode_profiles::tests::remux_draft("Remux"),
        )
        .await
        .expect("created");
    let encode = f.profile("Encode", TranscodeHardware::PreferGpu).await;
    let encode = f
        .app
        .services
        .config
        .transcode_profiles
        .get(&encode)
        .await
        .expect("read")
        .expect("stored");
    let stretches = |worker: &str| {
        let clips = vec![scryer_transcode_command::ClipRange {
            path: "BDMV/STREAM/00001.m2ts".into(),
            clip_length: 12_288,
            offset: 6_144,
            length: 6_144,
        }];
        let titles = vec![OpticalRangeTitle {
            disc_title_id: TITLES[0].into(),
            files: vec![0],
        }];
        OpticalRead::of_ranges(
            worker.into(),
            "drive-1".into(),
            "ab".repeat(32),
            OpticalRangesRead { clips, titles },
        )
        .expect("a stretch of a clip")
    };
    let own_file = |worker: &str| {
        let request = scryer_transcode_command::TitleRequest {
            source: scryer_transcode_command::TitleSource::Playlist { number: 1 },
            clips: vec![1],
            max_bytes: 1 << 20,
        };
        OpticalRead::of_titles(
            worker.into(),
            "drive-1".into(),
            "ab".repeat(32),
            vec![(TITLES[0].into(), request)],
        )
    };
    // Only a read of chosen titles has a size of its own beside the disc's.
    let whole = OpticalRead::new(
        able.clone(),
        "drive-1".into(),
        "ab".repeat(32),
        vec![scryer_domain::OpticalReaderKind::MakeMkv],
        vec![crate::transcoding::jobs::OpticalReadFile {
            path: "BDMV/STREAM/00001.m2ts".into(),
            length: 12_288,
        }],
    );
    assert_eq!(whole.chosen_bytes(), None);
    assert_eq!(stretches(&able).chosen_bytes(), Some(6_144));
    assert_eq!(own_file(&able).chosen_bytes(), Some(1 << 20));
    let place = async |read: OpticalRead, profile| {
        let row = OpticalImport::navigating(
            ID.into(),
            f.admin.id.clone(),
            read.worker_id.clone(),
            "drive-1".into(),
            Utc::now(),
        );
        f.app
            .optical_disc_place(&row, OpticalDiscType::BluRay, profile, true, &read)
            .await
            .expect("decided")
    };
    for (worker, profile, expected) in [
        (&able, &remux, OpticalPlace::WORKER),
        (&maker, &encode, OpticalPlace::WORKER),
        (
            &able,
            &encode,
            OpticalPlace::uploaded(OpticalUploadReason::ProfileEncodes),
        ),
        (
            &old,
            &remux,
            OpticalPlace::uploaded(OpticalUploadReason::WorkerTooOld),
        ),
    ] {
        assert_eq!(place(stretches(worker), profile).await, expected);
        assert_eq!(
            place(own_file(worker), profile).await,
            OpticalPlace::default()
        );
    }
    f.link
        .optical_held
        .store(1, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        place(stretches(&able), &remux).await,
        OpticalPlace::uploaded(OpticalUploadReason::AlreadyStarted)
    );
}

/// A worker that reads discs, and could copy and encode, but is given no jobs,
/// or has no room to make a title beside the read, would keep the read where
/// nobody can go on with it. The read is sent to Scryer.
#[tokio::test]
async fn stretches_are_sent_when_their_worker_would_never_make_the_titles() {
    let f = fixture();
    let remux = f
        .app
        .create_transcode_profile(
            &f.admin,
            crate::transcode_profiles::tests::remux_draft("Remux"),
        )
        .await
        .expect("created");
    let encode = f.profile("Encode", TranscodeHardware::PreferGpu).await;
    let encode = f.stored_profile(&encode).await;
    // One stretch of 6144 bytes: itself, its title and the title's one piece.
    let need = 3 * 6_144;
    let with_free = |free| WorkerCheckIn {
        scratch_free_bytes: Some(free),
        ..software_worker()
    };
    // It cannot encode a title, only copy it for another worker.
    let copies_with_free = |free| WorkerCheckIn {
        scratch_free_bytes: Some(free),
        ..without_encoders()
    };
    let mut lacks_ffmpeg = software_worker();
    lacks_ffmpeg.ffmpeg.found = false;
    let below_floor = WorkerCheckIn {
        scratch_below_floor: true,
        ..software_worker()
    };
    let no_room = OpticalPlace::uploaded(OpticalUploadReason::WorkerLacksRoom);
    let no_jobs = OpticalPlace::uploaded(OpticalUploadReason::WorkerGetsNoJobs);
    let kept = OpticalPlace::WORKER;
    for (name, check_in, copied, encoded) in [
        ("Room", with_free(need), kept, kept),
        ("Tight", with_free(need - 1), kept, no_room),
        ("Copies", copies_with_free(need), kept, kept),
        ("Copies, tight", copies_with_free(need - 1), kept, no_room),
        ("Below floor", below_floor, no_room, no_room),
        ("No ffmpeg", lacks_ffmpeg, no_jobs, no_jobs),
    ] {
        let worker = f.worker(name, check_in).await;
        says_it_makes(
            &f,
            &worker,
            true,
            Some(scryer_media_types::ANALYSIS_REVISION),
        );
        let clips = vec![scryer_transcode_command::ClipRange {
            path: FIRST_CLIP.into(),
            clip_length: 12_288,
            offset: 6_144,
            length: 6_144,
        }];
        let titles = vec![OpticalRangeTitle {
            disc_title_id: TITLES[0].into(),
            files: vec![0],
        }];
        let read = OpticalRead::of_ranges(
            worker.clone(),
            "drive-1".into(),
            "ab".repeat(32),
            OpticalRangesRead { clips, titles },
        )
        .expect("a stretch of a clip");
        let row = OpticalImport::navigating(
            ID.into(),
            f.admin.id.clone(),
            worker,
            "drive-1".into(),
            Utc::now(),
        );
        for (profile, expected) in [(&remux, copied), (&encode, encoded)] {
            let place = f
                .app
                .optical_disc_place(&row, OpticalDiscType::BluRay, profile, true, &read)
                .await
                .expect("decided");
            assert_eq!(place, expected, "{name} {}", profile.name);
        }
    }
}

/// Have `worker` copy the play items of the title of `job`, one a run, until
/// Scryer has the title's file; the job as it waits for its encode then.
pub(super) async fn copied_to_scryer(
    f: &Fixture,
    scratch: &std::path::Path,
    worker: &str,
    job: &str,
) -> TranscodeJob {
    let items = f.job(job).await.disc.expect("a disc's title").items.len();
    for item in 0..items {
        let running = f.job(job).await;
        assert_eq!(running.state, TranscodeJobState::Running, "item {item}");
        assert_eq!(running.worker_id.as_deref(), Some(worker));
        let dir = scratch.join(job);
        std::fs::create_dir_all(&dir).expect("the job's folder");
        let piece = dir.join(format!("r{}-side.mkv", running.run));
        std::fs::write(&piece, b"synthetic piece").expect("the piece");
        let piece = TranscodePiece {
            run: running.run,
            segment: None,
            path: piece.to_string_lossy().into_owned(),
            size: 15,
            crc: None,
            item: None,
            blake3: None,
        };
        assert!(
            f.app
                .record_transcode_piece(worker, job, piece)
                .await
                .expect("recorded")
        );
        f.app
            .transcode_pass_ended(
                worker,
                job,
                running.run,
                pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
            )
            .await
            .expect("answered");
        let added = wait_for("the item to be added", || async {
            let job = f.job(job).await;
            let disc = job.disc.as_ref().expect("a disc's title");
            let added = disc.stage == DiscStage::Encode || disc.next_item() > item;
            (added && job.state == TranscodeJobState::Queued).then_some(job)
        })
        .await;
        if item + 1 == items {
            assert_eq!(added.disc.as_ref().unwrap().stage, DiscStage::Encode);
            return added;
        }
        f.pass().await;
    }
    panic!("a title of no play item");
}

/// The machine with the drive can neither encode nor copy a title: what it read goes to Scryer, and
/// another worker copies the title from there and encodes it, with Scryer
/// between them. The machine with the drive is not needed again.
#[tokio::test]
async fn stretches_read_on_one_machine_are_transcoded_on_another_through_scryer() {
    let mut read = running_ranges_read().await;
    read.encodes_titles().await;
    read.f.app.services.config.transcode_assembler = Arc::new(DiscAssembler::default());
    let reader = WorkerCheckIn {
        pass_fields: Default::default(),
        ..without_encoders()
    };
    let capabilities = listed_capabilities(&reader, &[]);
    read.f.report_as(&read.worker, reader, capabilities).await;
    read.accept_title(0).await;
    read.accept_title(1).await;
    let report = read.titles_report(&[(TITLES[0], None), (TITLES[1], None)]);
    read.end(TranscodePassOutcome::Done, "PASS_DONE", None, report)
        .await;

    // It holds reads and makes titles, but neither encodes with this profile
    // nor reads the pass that copies one.
    says_it_makes(
        &read.f,
        &read.worker,
        true,
        Some(scryer_media_types::ANALYSIS_REVISION),
    );
    let job = title_job(&read.f.app, &read, TITLES[0]).await;
    let profile = job.plan.profile.profile(job.queued_at);
    let optical = read.f.job("read-job").await.optical.expect("the read");
    let import = OpticalImport {
        worker_id: read.worker.clone(),
        ..row(&read).await
    };
    let place = read
        .f
        .app
        .optical_disc_place(&import, OpticalDiscType::BluRay, &profile, true, &optical)
        .await
        .expect("decided");
    assert_eq!(
        place,
        OpticalPlace::uploaded(OpticalUploadReason::ProfileEncodes)
    );

    let disc = job.disc.as_ref().expect("a disc's title");
    assert_eq!(disc.stage, DiscStage::Remux);
    assert!(disc.worker_copy.is_none(), "tied to no worker");
    read.f.pass().await;
    assert!(read.f.link.started_on(&job.id).is_empty());

    let encoder = read.f.worker("Encoder", software_worker()).await;
    read.f.pass().await;
    let start = read.f.started().pop().expect("the copy");
    assert_eq!(start.job_id, job.id);
    assert!(start.pass.remux.is_some());
    assert!(
        matches!(start.source, TranscodeSource::Extents(_)),
        "read from Scryer: {:?}",
        start.source
    );
    let copied = copied_to_scryer(&read.f, read.scratch.path(), &encoder, &job.id).await;
    read.f.pass().await;
    let start = read.f.started().pop().expect("the encode");
    assert_eq!(start.job_id, job.id);
    assert!(start.pass.video.is_some());
    assert!(
        matches!(&start.source, TranscodeSource::File { path, .. } if path.to_string_lossy() == copied.source_path),
        "read from Scryer: {:?}",
        start.source
    );
    let ran_on = read.f.link.started_on(&job.id);
    assert_eq!(ran_on.len(), 2);
    assert!(ran_on.iter().all(|(worker, _)| *worker == encoder));
}

/// What `worker` says it holds of a read of stretches: each by its place in
/// the read, its clip, its length and its hash.
pub(super) fn stretches_on(worker: &str, files: &[(u32, &str, u64, &str)]) -> OpticalHeldCopy {
    OpticalHeldCopy {
        worker_id: worker.into(),
        read: "synthetic-read".into(),
        files: files
            .iter()
            .map(|(index, path, size, hash)| OpticalHeldFile {
                index: *index,
                path: (*path).into(),
                size: *size,
                blake3: hash.repeat(32),
            })
            .collect(),
    }
}

pub(super) const FIRST_CLIP: &str = "BDMV/STREAM/00001.m2ts";
pub(super) const SECOND_CLIP: &str = "BDMV/STREAM/00002.m2ts";

/// The names in the folder of the import's titles.
pub(super) fn kept_names(read: &RunningRead) -> Vec<String> {
    let titles = chosen_titles::titles_folder(read.scratch.path(), RUNNING_READ).unwrap();
    let mut names: Vec<String> = std::fs::read_dir(titles)
        .expect("the titles' folder")
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

pub(super) async fn title_job(app: &AppUseCase, read: &RunningRead, title: &str) -> TranscodeJob {
    let id = app
        .open_disc_import_title_job(&format!("import-{RUNNING_READ}"), title)
        .await
        .expect("read")
        .expect("the title's job");
    read.f.job(&id).await
}

async fn holds_of(read: &RunningRead) -> Vec<(String, DiscImportTitleState, Option<String>)> {
    disc_title_holds(&read.imports, &format!("import-{RUNNING_READ}"))
        .await
        .into_iter()
        .map(|(id, state, reason, _, _)| (id, state, reason))
        .collect()
}

/// Two stretches of one clip, which the worker names by that one clip, stay
/// two files: each play item reads its own, from where the item starts in it,
/// whether the title is copied or encoded. Nothing of the disc comes here.
#[tokio::test]
async fn stretches_of_one_clip_stay_two_files_of_their_workers_copy() {
    let (files, part) = crate::optical::titles::tests::disc_of_one_clip_in_three();
    let stretch = |offset| scryer_transcode_command::ClipRange {
        path: FIRST_CLIP.into(),
        clip_length: part * 3,
        offset,
        length: part,
    };
    let plays = |id: &str, files: &[u32]| OpticalRangeTitle {
        disc_title_id: id.into(),
        files: files.to_vec(),
    };
    for encodes in [false, true] {
        let ranges = OpticalRangesRead {
            clips: vec![stretch(0), stretch(part * 2)],
            titles: vec![plays(TITLES[0], &[1]), plays(TITLES[1], &[0, 1])],
        };
        let mut read =
            running_ranges_read_of(&files, Vec::new(), ranges, OpticalDiscPlace::Worker).await;
        let started = read.f.link.optical_started.lock().unwrap()[0].1.clone();
        assert_eq!(started.place, OpticalDiscPlace::Worker);
        if encodes {
            read.encodes_titles().await;
        } else {
            read.has_its_film().await;
            read.f.names_no_transcode_profile().await;
        }
        let mut report = read.titles_report(&[(TITLES[0], None), (TITLES[1], None)]);
        report.held = Some(stretches_on(
            &read.worker,
            &[(0, FIRST_CLIP, part, "aa"), (1, FIRST_CLIP, part, "bb")],
        ));
        read.end(TranscodePassOutcome::Done, "PASS_DONE", None, report)
            .await;
        assert_eq!(row(&read).await.read_phase, OpticalReadPhase::Ready);
        assert_eq!(kept_names(&read), ["arrived.json"]);

        let (first, last) = ("aa".repeat(32), "bb".repeat(32));
        for (title, expected) in [
            (TITLES[0], vec![(1, &last)]),
            (TITLES[1], vec![(0, &first), (1, &last)]),
        ] {
            let disc = title_job(&read.f.app, &read, title)
                .await
                .disc
                .expect("a disc's title");
            let stage = if encodes {
                DiscStage::Title
            } else {
                DiscStage::Remux
            };
            assert_eq!(disc.stage, stage);
            let copy = disc.worker_copy.as_ref().expect("its worker's copy");
            assert_eq!(copy.worker_id, read.worker);
            assert_eq!(copy.files.len(), expected.len());
            let reads: Vec<_> = disc
                .items
                .iter()
                .flat_map(|item| disc.kept_extents(item).expect("held").extents)
                .map(|extent| {
                    let file = &copy.files[extent.file];
                    ((file.index, &file.blake3), extent.offset, extent.length)
                })
                .collect();
            let expected: Vec<_> = expected.into_iter().map(|file| (file, 0, part)).collect();
            assert_eq!(reads, expected, "{title}");
        }

        says_it_makes(
            &read.f,
            &read.worker,
            true,
            Some(scryer_media_types::ANALYSIS_REVISION),
        );
        read.f.pass().await;
        let started = read.f.link.started.lock().unwrap().clone();
        let [(worker, start)] = started.as_slice() else {
            panic!("one title at a time on its one worker: {started:?}");
        };
        assert_eq!(worker, &read.worker);
        let TranscodeSource::Kept(source) = &start.source else {
            panic!("not of the worker's copy: {:?}", start.source);
        };
        assert_eq!(source.copy.read, "synthetic-read");
        assert_eq!(source.title.is_some(), encodes);
    }
}

/// A read whose worker holds only some of the stretches makes the titles of
/// those; a title of another is held, with why when the worker said so.
#[tokio::test]
async fn a_title_whose_stretch_the_worker_lacks_leaves_the_others() {
    for (reason, said, held_for) in [
        (
            Some(PassReason::DriveReadError),
            Some(OpticalTitleReason::ReadError),
            OpticalTitleReason::ReadError,
        ),
        (None, None, OpticalTitleReason::NotRead),
    ] {
        let mut read = running_ranges_read_leaving(OpticalDiscPlace::Worker).await;
        read.has_its_film().await;
        read.f.names_no_transcode_profile().await;
        at_the_last_attempt(&mut read.f).await;
        let length = read.clip.len() as u64;
        let mut held = vec![(0, FIRST_CLIP, length, "aa")];
        if reason.is_none() {
            // Said done, but held shorter than it was asked for.
            held.push((1, SECOND_CLIP, length - 1, "bb"));
        }
        let mut report = read.titles_report(&[(TITLES[0], None), (TITLES[1], said)]);
        report.held = Some(stretches_on(&read.worker, &held));
        end(&read, 1, reason, report, None).await;

        assert_eq!(row(&read).await.read_phase, OpticalReadPhase::Ready);
        assert_eq!(
            holds_of(&read).await,
            [
                (TITLES[0].into(), DiscImportTitleState::Running, None),
                (
                    TITLES[1].into(),
                    DiscImportTitleState::Held,
                    Some(held_for.as_str().to_string())
                ),
            ]
        );
        let disc = title_job(&read.f.app, &read, TITLES[0]).await.disc;
        let copy = disc.and_then(|disc| disc.worker_copy).expect("held");
        assert_eq!(copy.files.len(), 1);
        assert_eq!(copy.files[0].blake3, "aa".repeat(32));
    }
}

/// Scryer stopped while it noted what a worker holds of the chosen titles,
/// before the note, after it, or once the read was marked placed: the next
/// start finishes that, gives the read to no worker, and queues each title
/// once however often Scryer starts.
#[tokio::test]
async fn a_start_finishes_the_note_of_stretches_that_stay_on_their_worker() {
    for (placement, noted) in [
        (OpticalPlacement::Moving, false),
        (OpticalPlacement::Moving, true),
        (OpticalPlacement::Moved, true),
    ] {
        let mut read = running_ranges_read_leaving(OpticalDiscPlace::Worker).await;
        read.has_its_film().await;
        read.f.names_no_transcode_profile().await;
        let length = read.clip.len() as u64;
        let held = [
            (0, FIRST_CLIP, length, "aa"),
            (1, SECOND_CLIP, length, "bb"),
        ];
        let copy = stretches_on(&read.worker, &held);
        if noted {
            let titles = TITLES
                .iter()
                .zip(&copy.files)
                .map(|(id, file)| {
                    let range = chosen_titles::KeptRange {
                        path: file.path.clone(),
                        offset: 0,
                        length,
                        blake3: file.blake3.clone(),
                    };
                    let named = OpticalHeldFile {
                        path: range.file_name(),
                        ..file.clone()
                    };
                    chosen_titles::RangedTitle {
                        disc_title_id: (*id).into(),
                        files: vec![range],
                        held: Some(OpticalHeldCopy {
                            files: vec![named],
                            ..copy.clone()
                        }),
                    }
                })
                .collect();
            chosen_titles::keep_ranges_blocking(
                read.scratch.path(),
                RUNNING_READ,
                Vec::new(),
                titles,
                Vec::new(),
                false,
            )
            .expect("noted");
        }
        let mut job = read.f.job("read-job").await;
        let optical = job.optical.as_mut().unwrap();
        optical.placement = Some(placement);
        match placement {
            OpticalPlacement::Moving => {
                optical.hold(Some(copy));
                optical.title_ends = read
                    .titles_report(&[(TITLES[0], None), (TITLES[1], None)])
                    .titles;
            }
            OpticalPlacement::Moved => {}
        }
        read.f.jobs.update(&job, None).await.expect("stored");

        let mut queued = Vec::new();
        for _ in 0..2 {
            let app = restarted(&read.f);
            let given = app
                .transcode_assignment_for_worker(&read.worker)
                .await
                .expect("loaded");
            assert!(given.iter().all(|given| given.drive.is_none()));
            within_deadline("the placement", app.transcode_queue().optical_tasks_ended()).await;
            assert_eq!(row(&read).await.read_phase, OpticalReadPhase::Ready);
            assert_eq!(kept_names(&read), ["arrived.json"]);
            let mut ids = Vec::new();
            for (title, hash) in TITLES.into_iter().zip(["aa", "bb"]) {
                let job = title_job(&app, &read, title).await;
                let copy = job.disc.and_then(|disc| disc.worker_copy).expect("held");
                assert_eq!(copy.read, "synthetic-read");
                assert_eq!(copy.files.len(), 1);
                assert_eq!(copy.files[0].blake3, hash.repeat(32));
                ids.push(job.id);
            }
            queued.push(ids);
        }
        assert_eq!(queued[0], queued[1], "{placement:?} {noted}");
        assert_eq!(disc_read_runs(&read.f, &read.worker), [(1, 4)]);
    }
}

/// A worker whose ffmpeg has no encoder.
pub(super) fn without_encoders() -> WorkerCheckIn {
    WorkerCheckIn {
        ffmpeg: ffmpeg_with(&[]),
        ..software_worker()
    }
}
