//! Titles made from the copy of a disc that stayed on the worker that read
//! it: which worker runs them, what a lost copy does, and which reads leave
//! their disc there.

use super::resumed_reads::{end, kept_read_leaving, row};
use super::*;
use crate::ImportRepository;
use crate::optical::refusal::{CopyLost, PassReason};
use crate::optical::{folder, held_copy};
use crate::transcoding::jobs::refusal::JobReason;
use crate::transcoding::jobs::{OpticalRead, OpticalReadFile, TranscodeSource};
use scryer_domain::{
    DiscImportTitleState, OpticalDiscPlace, OpticalDiscType, OpticalHeldCopy, OpticalHeldFile,
    OpticalImport, OpticalPlace, OpticalReadPhase, OpticalReadReport, OpticalReaderKind,
    OpticalUploadReason,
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
    let analysis = scryer_media_types::ANALYSIS_REVISION;
    for worker in [&maker, &quick, &unable] {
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
    // A worker that takes only encodes on its hardware makes titles too.
    for worker in [&maker, &quick] {
        assert_eq!(
            place(worker, BluRay, &encode, true, same).await,
            OpticalPlace::WORKER
        );
    }
    for (worker, disc_type, profile, chosen, edit, reason) in [
        (
            &unable,
            BluRay,
            &encode,
            true,
            same,
            OpticalUploadReason::ProfileEncodes,
        ),
        (
            &newer,
            BluRay,
            &encode,
            true,
            same,
            OpticalUploadReason::ProfileEncodes,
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

/// A worker whose ffmpeg has no encoder.
fn without_encoders() -> WorkerCheckIn {
    WorkerCheckIn {
        ffmpeg: ffmpeg_with(&[]),
        ..software_worker()
    }
}
