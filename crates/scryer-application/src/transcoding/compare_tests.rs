use std::path::Path;

use super::*;
use scryer_transcode_link::messages::PassEnd;

use crate::transcoding::jobs::{TranscodePassEnd, TranscodePassOutcome};

fn compare_id() -> String {
    format!("{COMPARE_PREFIX}{}", uuid::Uuid::new_v4())
}

fn comparison(id: &str, worker_id: &str) -> Comparison {
    Comparison {
        id: id.to_string(),
        worker_id: worker_id.to_string(),
        start_seconds: 12.0,
        length_us: COMPARE_LENGTH_US,
        encoded_us: 0,
        state: ComparisonState::Running,
        halves: HashMap::new(),
        reason: None,
        error_output: None,
        slot: None,
        timer: None,
    }
}

/// A task that would run for good, and its handle.
fn endless_timer() -> tokio::task::JoinHandle<()> {
    tokio::spawn(std::future::pending::<()>())
}

/// Whether `task` was stopped, rather than having ended or still running.
async fn stopped(task: tokio::task::JoinHandle<()>) -> bool {
    tokio::time::timeout(std::time::Duration::from_secs(30), task)
        .await
        .expect("a stopped timer task ends")
        .is_err_and(|error| error.is_cancelled())
}

/// A comparison's timer goes with it: replacing the comparison, taking it
/// out, or giving it its next timer stops the one it had.
#[tokio::test]
async fn a_comparison_owns_its_timer_task() {
    let compares = Comparisons::default();
    let first = compare_id();
    compares.replace("user-1", comparison(&first, "worker-1"));
    let deadline = endless_timer();
    compares.set_timer(&first, deadline.abort_handle(), true);
    // The next timer replaces the deadline.
    let expiry = endless_timer();
    compares.set_timer(&first, expiry.abort_handle(), false);
    assert!(stopped(deadline).await);
    // A new comparison for the user replaces this one and its timer.
    let replaced = compares
        .replace("user-1", comparison(&compare_id(), "worker-1"))
        .expect("the earlier comparison");
    drop(replaced);
    assert!(stopped(expiry).await);

    let second = compare_id();
    compares.replace("user-2", comparison(&second, "worker-2"));
    let timer = endless_timer();
    compares.set_timer(&second, timer.abort_handle(), false);
    drop(compares.take(&second));
    assert!(stopped(timer).await);
}

/// A deadline timer is kept only by a comparison still running, and one no
/// comparison takes is stopped at once.
#[tokio::test]
async fn a_timer_no_comparison_takes_is_stopped() {
    let compares = Comparisons::default();
    let ended = compare_id();
    compares.replace("user-1", comparison(&ended, "worker-1"));
    assert!(compares.end(
        None,
        &ended,
        Ending::Failed {
            reason: ComparisonReason::Test(refusal::ArgumentsTestReason::NoAnswer),
            error_output: None,
        },
    ));
    let late_deadline = endless_timer();
    compares.set_timer(&ended, late_deadline.abort_handle(), true);
    assert!(stopped(late_deadline).await);
    let gone = endless_timer();
    compares.set_timer(&compare_id(), gone.abort_handle(), false);
    assert!(stopped(gone).await);
}

/// Shutdown stops every comparison's timer.
#[tokio::test]
async fn shutdown_stops_every_comparison_timer() {
    let compares = Comparisons::default();
    let mut timers = Vec::new();
    for user in ["user-1", "user-2"] {
        let id = compare_id();
        compares.replace(user, comparison(&id, "worker-1"));
        let timer = endless_timer();
        compares.set_timer(&id, timer.abort_handle(), true);
        timers.push(timer);
    }
    compares.stop_timers();
    for timer in timers {
        assert!(stopped(timer).await);
    }
}

fn end(outcome: TranscodePassOutcome, code: PassEnd, guard: Option<&str>) -> TranscodePassEnd {
    TranscodePassEnd {
        title: None,
        phases: Vec::new(),
        outcome,
        code: PassEndCode::Pass(code),
        facts: Vec::new(),
        guard: guard.map(|guard| TranscodePassGuard::of(guard.to_string())),
        detail: "ffmpeg said no".to_string(),
        source: None,
        attachments: None,
        carried: None,
        guard_filter: None,
        guard_stream: None,
        exit_code: None,
        ran: None,
        fields_found: None,
    }
}

#[test]
fn only_a_prefixed_uuid_names_a_comparison() {
    assert!(is_compare_job(&compare_id()));
    assert!(!is_compare_job("compare-"));
    assert!(!is_compare_job("compare-../job"));
    assert!(!is_compare_job(&uuid::Uuid::new_v4().to_string()));
    assert!(!is_compare_job("job-1"));
}

#[test]
fn each_half_is_named_by_its_upload_target() {
    assert_eq!(
        CompareHalf::of_target(Target::CompareSource { run: COMPARE_RUN }),
        Some(CompareHalf::Source)
    );
    assert_eq!(
        CompareHalf::of_target(Target::CompareEncode { run: COMPARE_RUN }),
        Some(CompareHalf::Encode)
    );
    assert_eq!(CompareHalf::of_target(Target::Side { run: 1 }), None);
    assert_eq!(CompareHalf::Source.file_name(), "r1-cmp-source.mp4");
    assert_eq!(CompareHalf::Encode.file_name(), "r1-cmp-encode.mp4");
}

#[test]
fn a_start_must_lie_inside_the_source() {
    assert_eq!(start_us(0.0, Some(60_000_000)).ok(), Some(0));
    assert_eq!(start_us(12.5, Some(60_000_000)).ok(), Some(12_500_000));
    assert_eq!(start_us(12.5, None).ok(), Some(12_500_000));
    for (start, duration) in [
        (60.0, Some(60_000_000)),
        (-1.0, Some(60_000_000)),
        (f64::NAN, None),
        (f64::INFINITY, None),
    ] {
        let error = start_us(start, duration).expect_err("refused");
        assert_eq!(
            error.validation_reason(),
            Some(refusal::ArgumentsTestReason::StartOutOfRange.code())
        );
    }
}

#[test]
fn a_pass_end_decides_how_the_comparison_ends() {
    let done = end(TranscodePassOutcome::Done, PassEnd::PassDone, None);
    assert!(matches!(ending_of(&done, true), Ending::Ready));
    assert!(matches!(
        ending_of(&done, false),
        Ending::Failed { reason, .. } if reason == ComparisonReason::Test(refusal::ArgumentsTestReason::NoAnswer)
    ));
    let refused = end(
        TranscodePassOutcome::Refused,
        PassEnd::PassRefused,
        Some("GUARD_MUXER"),
    );
    assert!(matches!(
        ending_of(&refused, false),
        Ending::Failed { reason, error_output: Some(_) } if reason.code() == "GUARD_MUXER"
    ));
    let failed = end(
        TranscodePassOutcome::Failed,
        PassEnd::PassFfmpegFailed,
        None,
    );
    assert!(matches!(
        ending_of(&failed, false),
        Ending::Failed { reason, .. } if reason.code() == "PASS_FFMPEG_FAILED"
    ));
    let cancelled = end(
        TranscodePassOutcome::Cancelled,
        PassEnd::PassCancelled,
        None,
    );
    assert!(matches!(
        ending_of(&cancelled, false),
        Ending::Failed { reason, .. } if reason == ComparisonReason::Test(refusal::ArgumentsTestReason::ConnectionLost)
    ));
}

#[test]
fn a_users_next_comparison_replaces_the_last_and_files_are_served_only_when_ready() {
    let store = Comparisons::default();
    let first = compare_id();
    assert!(store.replace("user-a", comparison(&first, "w1")).is_none());
    let second = compare_id();
    let replaced = store
        .replace("user-a", comparison(&second, "w1"))
        .expect("the first is replaced");
    assert_eq!(replaced.id, first);
    assert!(store.worker_of(&first).is_none(), "the first is gone");

    // Halves are recorded only for the worker that runs it.
    let path = Path::new("/scratch")
        .join(&second)
        .join("r1-cmp-source.mp4");
    let record = |worker: &str, half: CompareHalf| {
        store.with_running(worker, &second, |comparison| {
            comparison.halves.insert(
                half,
                HalfFile {
                    path: path.clone(),
                    size: 7,
                },
            );
        })
    };
    assert!(record("w2", CompareHalf::Source).is_none());
    assert!(record("w1", CompareHalf::Source).is_some());
    assert!(
        store
            .ready_file("user-a", &second, CompareHalf::Source)
            .is_none(),
        "nothing is served while it runs"
    );
    assert!(record("w1", CompareHalf::Encode).is_some());
    assert!(
        !store.end(Some("w2"), &second, Ending::Ready),
        "not its worker"
    );
    assert!(store.end(Some("w1"), &second, Ending::Ready));
    assert!(!store.end(Some("w1"), &second, Ending::Ready), "ends once");
    assert_eq!(
        store.ready_file("user-a", &second, CompareHalf::Source),
        Some((path.clone(), 7))
    );
    assert!(
        store
            .ready_file("user-b", &second, CompareHalf::Source)
            .is_none(),
        "another user's comparison is not served"
    );
    assert!(
        store
            .ready_file("user-a", &first, CompareHalf::Source)
            .is_none(),
        "a replaced comparison is not served"
    );
    let view = store.view_of("user-a").expect("kept");
    assert_eq!(view.state, ComparisonState::Ready);
    assert_eq!(view.source_bytes, Some(7));
    assert!(store.take(&second).is_some());
    assert!(store.view_of("user-a").is_none());
}

#[test]
fn a_comparison_made_of_a_jobs_pass_carries_only_its_video() {
    use scryer_transcode_command as command;
    let spec = crate::transcoding::jobs::pass_spec::pass_spec(
        &crate::transcoding::jobs::pass_spec::tests::pass(plan::PlannedEncoder::SvtAv1),
    );
    let spec = compare_spec(spec, 1234, COMPARE_LENGTH_US, CompareCodec::Hevc);
    assert_eq!(spec.kind, command::PassKind::Compare);
    assert_eq!(spec.source.unwrap().seek_cs, 1234);
    assert_eq!(spec.length_us, Some(COMPARE_LENGTH_US));
    assert!(spec.tracks.is_empty() && spec.audio_arguments.is_empty());
    spec.validate().expect("a comparison pass the worker takes");
    assert!(
        spec.fields_used().contains(&command::fields::COMPARE),
        "a worker that does not read the comparison is not given one"
    );
}

/// Write `name` in `dir` and return its path.
fn touch(dir: &Path, name: &str) -> std::path::PathBuf {
    std::fs::create_dir_all(dir).expect("folder");
    let path = dir.join(name);
    std::fs::write(&path, b"x").expect("written");
    path
}

#[tokio::test]
async fn the_start_up_sweep_removes_only_the_files_comparisons_build() {
    let scratch = tempfile::tempdir().expect("scratch");
    let root = scratch.path();
    // A comparison folder holding only what Scryer built goes whole.
    let gone = compare_id();
    for name in built_names() {
        touch(&root.join(&gone), &name);
    }
    // One holding a file Scryer did not build keeps that file and itself.
    let kept = compare_id();
    touch(&root.join(&kept), "r1-cmp-source.mp4");
    let neighbour = touch(&root.join(&kept), "notes.txt");
    // A job's folder and a folder only named like a comparison are left.
    let job_piece = touch(&root.join("job-1"), "r1-cmp-source.mp4");
    let lookalike = touch(&root.join("compare-not-a-uuid"), "r1-cmp-source.mp4");
    let loose = touch(root, "r1-cmp-encode.mp4");

    sweep_comparisons(root).await;

    assert!(!root.join(&gone).exists(), "a built comparison folder goes");
    assert!(!root.join(&kept).join("r1-cmp-source.mp4").exists());
    assert!(neighbour.exists(), "a file Scryer did not build is kept");
    assert!(job_piece.exists(), "a job's file is kept");
    assert!(lookalike.exists(), "a folder not named by Scryer is kept");
    assert!(loose.exists(), "a file outside a comparison folder is kept");
}

#[tokio::test]
async fn removing_one_comparison_leaves_the_others() {
    let scratch = tempfile::tempdir().expect("scratch");
    let root = scratch.path();
    let one = compare_id();
    let other = compare_id();
    for name in built_names() {
        touch(&root.join(&one), &name);
        touch(&root.join(&other), &name);
    }
    remove_comparison_files(Some(root), &one).await;
    assert!(!root.join(&one).exists());
    for name in built_names() {
        assert!(root.join(&other).join(&name).exists(), "{name} is kept");
    }
    // A name that is not a comparison's removes nothing.
    remove_comparison_files(Some(root), "..").await;
    remove_comparison_files(Some(root), "job-1").await;
    assert!(root.join(&other).exists());
}

#[test]
fn a_running_comparison_shows_how_far_its_worker_has_encoded() {
    let store = Comparisons::default();
    let id = compare_id();
    store.replace("user-a", comparison(&id, "w1"));
    let encoded = || {
        store
            .view_of("user-a")
            .expect("its comparison")
            .encoded_seconds
    };
    assert_eq!(encoded(), 0.0);

    // Another worker, another run and another comparison change nothing.
    store.encoded("w2", &id, COMPARE_RUN, 9_000_000);
    store.encoded("w1", &id, COMPARE_RUN + 1, 9_000_000);
    store.encoded("w1", &compare_id(), COMPARE_RUN, 9_000_000);
    assert_eq!(encoded(), 0.0);

    store.encoded("w1", &id, COMPARE_RUN, 12_500_000);
    assert_eq!(encoded(), 12.5);
    // It only moves forward, and never past the stretch's length.
    store.encoded("w1", &id, COMPARE_RUN, 4_000_000);
    assert_eq!(encoded(), 12.5);
    store.encoded("w1", &id, COMPARE_RUN, COMPARE_LENGTH_US * 3);
    assert_eq!(encoded(), COMPARE_LENGTH_US as f64 / 1_000_000.0);
}

#[test]
fn only_a_users_own_running_comparison_is_taken_to_stop_it() {
    let store = Comparisons::default();
    let id = compare_id();
    store.replace("user-a", comparison(&id, "w1"));

    // Another user, and another comparison's id, take nothing.
    assert!(store.take_running("user-b", None).is_none());
    assert!(store.take_running("user-b", Some(&id)).is_none());
    assert!(store.take_running("user-a", Some(&compare_id())).is_none());
    assert!(store.view_of("user-a").is_some());

    let taken = store.take_running("user-a", Some(&id)).expect("taken");
    assert_eq!(taken.id, id);
    assert!(store.view_of("user-a").is_none());
    assert!(store.worker_of(&id).is_none(), "its id is forgotten too");

    // One that has ended is kept, so its result can still be read.
    let ended = compare_id();
    store.replace("user-a", comparison(&ended, "w1"));
    let failed = Ending::Failed {
        reason: ComparisonReason::Test(refusal::ArgumentsTestReason::NoAnswer),
        error_output: None,
    };
    assert!(store.end(Some("w1"), &ended, failed));
    assert!(store.take_running("user-a", None).is_none());
    assert!(store.take_running("user-a", Some(&ended)).is_none());
    assert_eq!(
        store.view_of("user-a").map(|view| view.state),
        Some(ComparisonState::Failed)
    );
}
