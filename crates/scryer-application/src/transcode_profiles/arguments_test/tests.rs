use std::sync::Mutex;

use super::*;

/// Answers every test with `answer` and keeps what it was asked.
struct Stand {
    answer: Result<TrialEnd, TrialUnavailable>,
    asked: Mutex<Vec<(String, TrialSpec, Duration)>>,
}

impl Stand {
    fn answering(answer: Result<TrialEnd, TrialUnavailable>) -> Self {
        Self {
            answer,
            asked: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl ArgumentsTestRunner for Stand {
    async fn run_trial_on_worker(
        &self,
        worker_id: &str,
        spec: TrialSpec,
        deadline: Duration,
    ) -> AppResult<Result<TrialEnd, TrialUnavailable>> {
        self.asked
            .lock()
            .unwrap()
            .push((worker_id.to_string(), spec, deadline));
        Ok(self.answer.clone())
    }
}

fn expert(video: Option<&str>, audio: Option<&str>) -> TranscodeExpert {
    TranscodeExpert {
        video_arguments: video.map(str::to_string),
        audio_arguments: audio.map(str::to_string),
    }
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

fn worker() -> TestMachine {
    TestMachine::RemoteWorker("worker-1".into())
}

#[tokio::test]
async fn a_worker_is_pushed_the_checked_arguments_and_its_pass_is_the_result() {
    let stand = Stand::answering(Ok(TrialEnd::Passed {
        frames: Some(48),
        out_time_us: Some(2_000_000),
    }));
    let result = test_arguments_on(
        &stand,
        &expert(
            Some("-c:v libsvtav1 -crf 28"),
            Some("-c:a libopus -b:a 128k"),
        ),
        worker(),
    )
    .await
    .unwrap();
    assert_eq!(
        result,
        ArgumentsTest {
            passed: true,
            frames: Some(48),
            seconds: Some(2.0),
            error_output: None,
            reason: None,
            argument: None,
            accepted: None,
        }
    );
    let asked = stand.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "worker-1");
    assert_eq!(
        asked[0].1,
        TrialSpec {
            video_arguments: words("-c:v libsvtav1 -crf 28"),
            audio_arguments: words("-c:a libopus -b:a 128k"),
        }
    );
    assert_eq!(asked[0].2, TRIAL_DEADLINE);
}

#[tokio::test]
async fn what_ffmpeg_said_comes_back_as_it_was_said() {
    let stand = Stand::answering(Ok(TrialEnd::Failed {
        exit_code: Some(8),
        log_tail: "Unrecognized option 'crff'.\n".into(),
    }));
    let result = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        worker(),
    )
    .await
    .unwrap();
    assert_eq!(
        result,
        ArgumentsTest {
            passed: false,
            frames: None,
            seconds: None,
            error_output: Some("Unrecognized option 'crff'.\n".into()),
            reason: None,
            argument: None,
            accepted: None,
        }
    );

    let stand = Stand::answering(Ok(TrialEnd::TimedOut {
        log_tail: String::new(),
    }));
    let result = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        worker(),
    )
    .await
    .unwrap();
    assert_eq!(
        result.reason.as_ref().map(StoredReason::code),
        Some(refusal::ArgumentsTestReason::TimedOut.code())
    );
    assert_eq!(result.error_output, None);
    assert!(!result.passed);
}

#[tokio::test]
async fn arguments_the_worker_refused_carry_its_code_and_the_argument() {
    let stand = Stand::answering(Ok(TrialEnd::Refused {
        code: "GUARD_EXPERT_SPELLING".into(),
        detail: "use -c:v".into(),
        argument: Some("-vcodec".into()),
        accepted: Some("-c:v".into()),
    }));
    let result = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        worker(),
    )
    .await
    .unwrap();
    assert_eq!(
        result,
        ArgumentsTest {
            passed: false,
            frames: None,
            seconds: None,
            error_output: None,
            reason: Some(StoredReason::parse("GUARD_EXPERT_SPELLING")),
            argument: Some("-vcodec".into()),
            accepted: Some("-c:v".into()),
        }
    );

    let unable = Stand::answering(Ok(TrialEnd::Refused {
        code: scryer_transcode_link::messages::TRIAL_WORKER_UNABLE.into(),
        detail: "no scratch".into(),
        argument: None,
        accepted: None,
    }));
    let result = test_arguments_on(
        &unable,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        worker(),
    )
    .await
    .unwrap();
    assert_eq!(
        result.reason.as_ref().map(StoredReason::code),
        Some(refusal::ArgumentsTestReason::MachineUnable.code())
    );

    let busy = Stand::answering(Ok(TrialEnd::Refused {
        code: scryer_transcode_link::messages::TRIAL_WORKER_BUSY.into(),
        detail: "busy".into(),
        argument: None,
        accepted: None,
    }));
    let error = test_arguments_on(
        &busy,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        worker(),
    )
    .await
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::ArgumentsTestReason::MachineBusy.code())
    );
}

#[tokio::test]
async fn a_worker_that_did_not_run_the_test_is_refused_with_its_own_code() {
    let cases = [
        (
            TrialUnavailable::UnknownWorker,
            refusal::ArgumentsTestReason::MachineNotFound.code(),
        ),
        (
            TrialUnavailable::NotConnected,
            refusal::ArgumentsTestReason::MachineNotConnected.code(),
        ),
        (
            TrialUnavailable::TooOld,
            refusal::ArgumentsTestReason::MachineTooOld.code(),
        ),
        (
            TrialUnavailable::BusyWithJob,
            refusal::ArgumentsTestReason::MachineBusy.code(),
        ),
        (
            TrialUnavailable::BusyWithTrial,
            refusal::ArgumentsTestReason::MachineTesting.code(),
        ),
        (
            TrialUnavailable::LinkDropped,
            refusal::ArgumentsTestReason::ConnectionLost.code(),
        ),
        (
            TrialUnavailable::DeadlinePassed,
            refusal::ArgumentsTestReason::NoAnswer.code(),
        ),
    ];
    for (unavailable, reason) in cases {
        let stand = Stand::answering(Err(unavailable));
        let error = test_arguments_on(
            &stand,
            &expert(Some("-c:v libsvtav1 -crf 28"), None),
            worker(),
        )
        .await
        .unwrap_err();
        assert_eq!(error.validation_reason(), Some(reason), "{unavailable:?}");
    }
    let stand = Stand::answering(Ok(TrialEnd::Unknown));
    let error = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        worker(),
    )
    .await
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::ArgumentsTestReason::NoAnswer.code())
    );
}

#[tokio::test]
async fn scryer_ffmpeg_is_tested_on_scryers_own_worker() {
    let stand = Stand::answering(Ok(TrialEnd::Passed {
        frames: Some(48),
        out_time_us: Some(2_000_000),
    }));
    let result = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        TestMachine::ScryerFfmpeg,
    )
    .await
    .unwrap();
    assert!(result.passed);
    let asked = stand.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "local");
}

#[tokio::test]
async fn an_ssh_host_is_tested_on_the_worker_scryer_starts_there() {
    let stand = Stand::answering(Ok(TrialEnd::Passed {
        frames: Some(48),
        out_time_us: Some(2_000_000),
    }));
    let result = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        TestMachine::SshHost("host-1".into()),
    )
    .await
    .unwrap();
    assert!(result.passed);
    let asked = stand.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "ssh:host-1");
}

#[tokio::test]
async fn empty_arguments_are_refused_before_any_push() {
    let stand = Stand::answering(Ok(TrialEnd::Unknown));
    for blank in [expert(None, None), expert(Some("  "), Some(""))] {
        let error = test_arguments_on(&stand, &blank, worker())
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(refusal::ArgumentsTestReason::NothingToTest.code())
        );
    }
    let error = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        TestMachine::RemoteWorker(String::new()),
    )
    .await
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::ArgumentsTestReason::MachineNotFound.code())
    );
    // Arguments the guard refuses are refused as writing them is.
    let error = test_arguments_on(
        &stand,
        &expert(Some("-c:v libx265 -i other.mkv"), None),
        worker(),
    )
    .await
    .unwrap_err();
    assert!(error.validation_reason().is_some());
    assert!(stand.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_test_its_user_cancelled_ends_with_that_reason() {
    let stand = Stand::answering(Ok(TrialEnd::Refused {
        code: scryer_transcode_link::messages::TRIAL_CANCELLED.into(),
        detail: "the trial was cancelled".into(),
        argument: None,
        accepted: None,
    }));
    let result = test_arguments_on(
        &stand,
        &expert(Some("-c:v libsvtav1 -crf 28"), None),
        worker(),
    )
    .await
    .expect("a cancelled test is a result");
    assert!(!result.passed);
    assert_eq!(
        result.reason.as_ref().map(StoredReason::code),
        Some(refusal::ArgumentsTestReason::Cancelled.code())
    );
}
