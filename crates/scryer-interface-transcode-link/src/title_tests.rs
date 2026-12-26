//! Titles a worker makes and encodes of a disc it holds: what it is told, and
//! what it may send.

use super::*;
use scryer_application::transcoding::jobs::KeptDiscSource;
use scryer_transcode_link::kept_title::{PhaseFound, TitleFacts, TitleFile, TitleUse};
use scryer_transcode_link::messages::validate_push;

const FILE: TitleFile = TitleFile {
    size: 9_000,
    blake3: [7; 32],
};

fn title(items: usize) -> KeptDiscSource {
    crate::assemble::tests::disc::held(items)
        .kept_title()
        .expect("the worker has the clips")
}

fn pass(title: PassTitle) -> TranscodePass {
    TranscodePass {
        title: Some(title),
        ..copy_pass()
    }
}

fn may_send(fixture: &Fixture, target: Target) -> bool {
    let job = JOB.to_owned();
    fixture
        .jobs
        .leases()
        .authorize(WORKER, Route::UploadFinish { job, target })
        .is_ok()
}

/// The job carries the title's recipe beside its ranges. The pass that makes
/// the file sends nothing; the encode names that file, under the same lease,
/// and sends its pieces.
#[tokio::test]
async fn a_title_is_given_to_be_made_and_then_encoded() {
    let mut fixture = Fixture::new("title", 10);
    // A worker checks in before it opens its control stream; the pass that
    // makes the file is only for one whose ffmpeg does disc work.
    fixture
        .jobs
        .registry
        .note_optical(1, false, None, &crate::registry::disc_ffmpeg());
    let source = TranscodeSource::Kept(title(2));
    assert!(fixture.jobs.start(
        WORKER,
        &TranscodeStart {
            job_id: JOB.to_string(),
            run: 1,
            source: source.clone(),
            pass: pass(PassTitle::Build),
            mapped: None,
        },
    ));
    let job = fixture.pushes.try_recv().unwrap();
    assert!(validate_push(&job, &[]).is_ok(), "{job:?}");
    let Push::Job {
        size: 2000,
        kept: Some(_),
        title: Some(recipe),
        ..
    } = job
    else {
        panic!("not a job of a title: {job:?}");
    };
    assert_eq!(recipe.items.len(), 2);
    let build = fixture.pushes.try_recv().unwrap();
    assert!(validate_push(&build, &[]).is_ok(), "{build:?}");
    let Push::Pass {
        run: 1,
        spec,
        title: None,
        ..
    } = build
    else {
        panic!("not the pass that makes the file: {build:?}");
    };
    assert_eq!(
        spec.kind,
        scryer_transcode_command::PassKind::TitleBuild,
        "the worker makes the file"
    );
    let segment = |run| Target::Video { run, index: 0 };
    assert!(!may_send(&fixture, segment(1)), "no byte of it is sent");

    // Whether the run is new or goes on after a reconnect.
    fixture.jobs.act(
        WORKER,
        TranscodeRunAnswer::Continue {
            job_id: JOB.to_string(),
            run: 1,
            title_build: true,
        },
    );
    assert!(!may_send(&fixture, segment(1)));

    let used = TitleUse {
        file: FILE,
        phases: vec![],
    };
    fixture.jobs.act(
        WORKER,
        TranscodeRunAnswer::Start {
            job_id: JOB.to_string(),
            run: 2,
            pass: pass(PassTitle::Use(used.clone())),
            mapped: None,
            source,
        },
    );
    let encode = fixture.pushes.try_recv().unwrap();
    assert!(validate_push(&encode, &[]).is_ok(), "{encode:?}");
    let Push::Pass {
        run: 2,
        title: Some(named),
        ..
    } = encode
    else {
        panic!("not the encode of the file: {encode:?}");
    };
    assert_eq!(named, used);
    assert!(may_send(&fixture, segment(2)));
}

/// One play item's ranges read as they are, and the title made of them, are
/// not one source; a title is the same source however far its job is.
#[test]
fn a_title_is_told_apart_from_its_ranges() {
    let made = title(1);
    let handle = |kept: &KeptDiscSource| kept_handle(JOB, kept);
    let ranges = KeptDiscSource {
        title: None,
        ..made.clone()
    };
    assert_ne!(handle(&made), handle(&ranges));

    let mut disc = crate::assemble::tests::disc::held(1);
    disc.stage = scryer_application::transcoding::jobs::disc::DiscStage::Encode;
    disc.worker_title =
        Some(scryer_application::transcoding::jobs::worker_title::WorkerTitle::of(&facts(true)));
    let later = disc.kept_title().expect("held");
    assert_eq!(handle(&made), handle(&later));
}

/// Facts whose analysis is a JSON object, as one always is, or a sentence.
fn facts(object: bool) -> TitleFacts {
    let none: [(String, bool); 0] = [];
    TitleFacts {
        file: FILE,
        analysis: if object {
            none.into_iter().collect()
        } else {
            "a sentence".into()
        },
        edges: vec![],
        grids: vec![],
    }
}

/// What the worker measured and found is passed on, once it is within
/// bounds.
#[test]
fn a_titles_facts_are_checked_and_passed_on() {
    let ended = |object| {
        pass_end(PassReport {
            title: Some(facts(object)),
            phases: vec![PhaseFound::NoCues],
            ..report(PassEnd::PassDone)
        })
    };
    let good = ended(true);
    assert_eq!(good.title.map(|title| title.file), Some(FILE));
    assert_eq!(good.phases, [PhaseFound::NoCues]);
    assert!(ended(false).title.is_none());
}

/// The join's reason comes with the pass that ended by it, as a kind of
/// fault and as a fact beside it; one this Scryer does not know is a fault
/// of no kind.
#[test]
fn a_title_that_does_not_join_says_why() {
    use scryer_transcode_link::join::reasons;
    for (fault, kind) in [
        (
            reasons::TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED,
            DiscAppendFault::SeamCheck,
        ),
        (
            reasons::TRANSCODE_JOIN_APPEND_TRACK_MISMATCH,
            DiscAppendFault::Tracks,
        ),
        (
            reasons::TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED,
            DiscAppendFault::DolbyVision,
        ),
        ("TRANSCODE_JOIN_NEWER", DiscAppendFault::Other),
    ] {
        let end = pass_end(PassReport {
            fault: Some(fault.to_string()),
            ..report(PassEnd::PassTitleJoinFailed)
        });
        assert_eq!(end.outcome, TranscodePassOutcome::TitleJoinFailed(kind));
        assert_eq!(
            end.facts,
            [RefusalFact::new(refusal::JOIN_REASON_FACT, fault)]
        );
    }
}
