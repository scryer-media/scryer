use super::*;

#[test]
fn a_worker_with_three_parked_jobs_takes_work_and_one_with_four_does_not() {
    assert_eq!(DISPATCH_PARKED_JOB_LIMIT, 3);
    for parked in 0..=3 {
        assert!(worker_accepts_dispatch(parked).is_ok(), "{parked}");
        assert_eq!(dispatch_refusal_reason(parked), None);
    }
    let refused = worker_accepts_dispatch(4).expect_err("four parked jobs");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::WorkerReason::TooManyParkedJobs.code())
    );
    assert_eq!(
        dispatch_refusal_reason(4),
        Some(refusal::WorkerReason::TooManyParkedJobs)
    );
    assert_eq!(
        dispatch_refusal_reason(64),
        Some(refusal::WorkerReason::TooManyParkedJobs)
    );
}

fn row(job: &str, released: bool) -> ParkedJobState {
    ParkedJobState {
        job_id: job.to_string(),
        released,
    }
}

#[test]
fn reconciling_drops_released_rows_the_worker_let_go_and_repushes_the_rest() {
    let rows = [
        row("a", false),
        row("b", true),
        row("c", true),
        row("d", false),
    ];
    let listed = vec!["a".to_string(), "c".to_string(), "e".to_string()];
    let (gone, outcome) = reconcile(&rows, &listed);
    assert_eq!(gone, vec!["b".to_string()]);
    assert_eq!(outcome.release_again, vec!["c".to_string()]);
    assert_eq!(outcome.unreported, vec!["e".to_string()]);
    // "d" is still parked here even though the worker no longer lists it:
    // only an administrator's release or removing the worker drops it.
    assert_eq!(outcome.parked, 2);
}

#[test]
fn error_text_is_bounded_at_a_character_boundary_without_control_characters() {
    let text = format!("{}é\u{7}tail", "x".repeat(MAX_PARKED_ERROR_BYTES - 1));
    let bounded = bounded_text(&text, MAX_PARKED_ERROR_BYTES);
    assert_eq!(bounded.len(), MAX_PARKED_ERROR_BYTES - 1);
    assert_eq!(bounded_text("line\none\u{1b}", 64), "line\none");
}
