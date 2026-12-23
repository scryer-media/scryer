//! Testing an Expert profile's arguments: a very short encode of generated
//! pictures, and a tone when there are audio arguments, on a machine the
//! operator chooses.
//!
//! The machine builds the command as it builds a job's pass, through the
//! same guard, and bounds the encode by frames, output length and wall
//! clock whatever the arguments say. A test reports what ffmpeg said; it
//! does not judge the arguments.
//!
//! Tests run on connected remote workers, on the worker Scryer starts on an
//! SSH host and on Scryer's own worker. A machine that runs a job or another
//! test refuses the test:
//! it neither waits for the job nor interrupts it.

pub mod refusal;

use std::time::Duration;

use async_trait::async_trait;
use scryer_transcode_command::{TrialEnd, TrialSpec};

use super::TranscodeExpert;
use crate::reason_codes::StoredReason;
use crate::transcoding::trials::TrialStop;
pub use crate::transcoding::trials::{TRIAL_DEADLINE, TrialUnavailable};
use crate::{AppError, AppResult, AppUseCase, User};

/// Runs a test on a worker. [`AppUseCase`] is the one in use; tests use a
/// stand-in.
#[async_trait]
pub trait ArgumentsTestRunner: Send + Sync {
    async fn run_trial_on_worker(
        &self,
        worker_id: &str,
        spec: TrialSpec,
        deadline: Duration,
    ) -> AppResult<Result<TrialEnd, TrialUnavailable>>;
}

/// A user's test on this instance: its trial runs under an id and a stop
/// the user's cancel can reach.
struct UserTest<'a> {
    app: &'a AppUseCase,
    trial_id: String,
    stop: TrialStop,
}

#[async_trait]
impl ArgumentsTestRunner for UserTest<'_> {
    async fn run_trial_on_worker(
        &self,
        worker_id: &str,
        spec: TrialSpec,
        deadline: Duration,
    ) -> AppResult<Result<TrialEnd, TrialUnavailable>> {
        self.app
            .run_trial_as(worker_id, &self.trial_id, spec, deadline, &self.stop)
            .await
    }
}

/// Where a test runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestMachine {
    ScryerFfmpeg,
    SshHost(String),
    RemoteWorker(String),
}

/// How a test the machine took ended.
#[derive(Clone, Debug, PartialEq)]
pub struct ArgumentsTest {
    /// ffmpeg exited 0.
    pub passed: bool,
    /// The frames ffmpeg last reported.
    pub frames: Option<u64>,
    /// The output length ffmpeg last reported, in seconds.
    pub seconds: Option<f64>,
    /// The end of ffmpeg's log, for a test that did not pass.
    pub error_output: Option<String>,
    /// Set when the test ended for a reason other than ffmpeg's exit: one of
    /// Scryer's, or as unknown, the code the machine refused the arguments
    /// with (a guard code, say).
    pub reason: Option<StoredReason<refusal::ArgumentsTestReason>>,
    /// The argument the machine refused, when it named one.
    pub argument: Option<String>,
    /// The spelling the machine accepts instead, when it named one.
    pub accepted: Option<String>,
}

impl ArgumentsTest {
    fn failed(reason: Option<StoredReason<refusal::ArgumentsTestReason>>) -> Self {
        Self {
            passed: false,
            frames: None,
            seconds: None,
            error_output: None,
            reason,
            argument: None,
            accepted: None,
        }
    }
}

impl AppUseCase {
    /// Test `expert`'s arguments on `machine`. Takes the permission that
    /// writing them takes.
    pub async fn test_transcode_arguments(
        &self,
        actor: &User,
        expert: &TranscodeExpert,
        machine: TestMachine,
    ) -> AppResult<ArgumentsTest> {
        // Noted before anything is awaited, so a cancel sent right after the
        // test finds it.
        let trial_id = uuid::Uuid::new_v4().to_string();
        let running = self
            .transcode_queue()
            .user_trials
            .begin(&actor.id, &trial_id);
        self.ensure_may_write_expert_arguments(actor).await?;
        let test = UserTest {
            app: self,
            trial_id,
            stop: running.stop().clone(),
        };
        test_arguments_on(&test, expert, machine).await
    }

    /// Stop the actor's test of Expert arguments that has not ended: its
    /// machine stops ffmpeg, and the test ends with
    /// [`refusal::ArgumentsTestReason::Cancelled`]. A test that has not reached its machine yet
    /// ends the same way without running. Returns whether a stop was asked
    /// for; a worker too old to stop a test lets it run to its end.
    pub async fn cancel_transcode_arguments_test(&self, actor: &User) -> AppResult<bool> {
        self.ensure_may_write_expert_arguments(actor).await?;
        let Some(trial_id) = self.transcode_queue().user_trials.ask_to_stop(&actor.id) else {
            return Ok(false);
        };
        // With no machine holding the trial, the stop just asked for is what
        // ends it.
        Ok(self.cancel_trial(&trial_id).unwrap_or(true))
    }
}

/// Test `expert` on `machine` through `runner`. The caller has checked the
/// permission.
pub async fn test_arguments_on(
    runner: &dyn ArgumentsTestRunner,
    expert: &TranscodeExpert,
    machine: TestMachine,
) -> AppResult<ArgumentsTest> {
    // Blank texts copy their side, as they do when the profile is saved.
    let mut expert = expert.clone();
    super::trim_optional(&mut expert.video_arguments);
    super::trim_optional(&mut expert.audio_arguments);
    let spec = TrialSpec {
        video_arguments: expert.video()?,
        audio_arguments: expert.audio()?,
    };
    if spec.video_arguments.is_empty() && spec.audio_arguments.is_empty() {
        return Err(AppError::validation_refused(
            refusal::ArgumentsTestReason::NothingToTest.code(),
            "Neither the video nor the audio has arguments to test.",
        ));
    }
    let worker_id = match machine {
        TestMachine::RemoteWorker(worker_id) => worker_id,
        // Scryer's own ffmpeg runs as its own worker.
        TestMachine::ScryerFfmpeg => {
            crate::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID.to_string()
        }
        // An SSH host runs the worker Scryer starts there.
        TestMachine::SshHost(host_id) if host_id.is_empty() => String::new(),
        TestMachine::SshHost(host_id) => crate::transcoding::ssh_workers::executor_id(&host_id),
    };
    if worker_id.is_empty() {
        return Err(unavailable_refusal(TrialUnavailable::UnknownWorker));
    }
    match runner
        .run_trial_on_worker(&worker_id, spec, TRIAL_DEADLINE)
        .await?
    {
        Ok(end) => test_result(end),
        Err(unavailable) => Err(unavailable_refusal(unavailable)),
    }
}

/// A worker that did not run the test, as its refusal.
pub fn unavailable_refusal(unavailable: TrialUnavailable) -> AppError {
    let (reason, message) = match unavailable {
        TrialUnavailable::UnknownWorker => (
            refusal::ArgumentsTestReason::MachineNotFound.code(),
            "No worker has that id.",
        ),
        TrialUnavailable::NotConnected => (
            refusal::ArgumentsTestReason::MachineNotConnected.code(),
            "The worker is not connected.",
        ),
        TrialUnavailable::TooOld => (
            refusal::ArgumentsTestReason::MachineTooOld.code(),
            "The worker's version does not run tests.",
        ),
        TrialUnavailable::BusyWithJob => (
            refusal::ArgumentsTestReason::MachineBusy.code(),
            "The worker is running a transcode job.",
        ),
        TrialUnavailable::BusyWithTrial => (
            refusal::ArgumentsTestReason::MachineTesting.code(),
            "The worker is running another test.",
        ),
        TrialUnavailable::LinkDropped => (
            refusal::ArgumentsTestReason::ConnectionLost.code(),
            "The worker's connection ended before it answered.",
        ),
        TrialUnavailable::DeadlinePassed => (
            refusal::ArgumentsTestReason::NoAnswer.code(),
            "The worker did not say how the test ended in time.",
        ),
    };
    AppError::validation_refused(reason, message)
}

/// How a test the worker took ended, as the client is told it. A run of
/// ffmpeg is a result whatever ffmpeg said, and so are arguments the
/// worker refused, with the worker's code.
pub fn test_result(end: TrialEnd) -> AppResult<ArgumentsTest> {
    use scryer_transcode_link::messages::{
        TRIAL_CANCELLED, TRIAL_WORKER_BUSY, TRIAL_WORKER_UNABLE,
    };
    let log = |tail: String| Some(tail).filter(|tail| !tail.is_empty());
    Ok(match end {
        TrialEnd::Passed {
            frames,
            out_time_us,
        } => ArgumentsTest {
            passed: true,
            frames,
            seconds: out_time_us
                .filter(|us| *us >= 0)
                .map(|us| us as f64 / 1_000_000.0),
            error_output: None,
            reason: None,
            argument: None,
            accepted: None,
        },
        TrialEnd::Failed { log_tail, .. } => ArgumentsTest {
            error_output: log(log_tail),
            ..ArgumentsTest::failed(None)
        },
        TrialEnd::TimedOut { log_tail } => ArgumentsTest {
            error_output: log(log_tail),
            ..ArgumentsTest::failed(Some(refusal::ArgumentsTestReason::TimedOut.into()))
        },
        // The worker took a job between the check and the push.
        TrialEnd::Refused { code, .. } if code == TRIAL_WORKER_BUSY => {
            return Err(unavailable_refusal(TrialUnavailable::BusyWithJob));
        }
        TrialEnd::Refused { code, .. } if code == TRIAL_WORKER_UNABLE => {
            ArgumentsTest::failed(Some(refusal::ArgumentsTestReason::MachineUnable.into()))
        }
        TrialEnd::Refused { code, .. } if code == TRIAL_CANCELLED => {
            ArgumentsTest::failed(Some(refusal::ArgumentsTestReason::Cancelled.into()))
        }
        TrialEnd::Refused {
            code,
            argument,
            accepted,
            ..
        } => ArgumentsTest {
            argument,
            accepted,
            ..ArgumentsTest::failed(Some(StoredReason::parse(&code)))
        },
        TrialEnd::Unknown => {
            return Err(unavailable_refusal(TrialUnavailable::DeadlinePassed));
        }
    })
}

#[cfg(test)]
mod tests;
