//! Whether an SSH host is ready for a job, as checks over one session: the
//! probe of its ffmpeg and scratch folder, then the free space in that
//! folder against the floor. Whether the host can open a forward on its
//! loopback is checked last and reported beside the result. It never makes
//! the host not ready: a host without one still runs jobs whose source is
//! mapped there.
//!
//! The dispatcher and an operator's probe run the same checks from this
//! module, so what the settings page shows is what the dispatcher acts on.
//! The dispatcher runs two steps of its own between the probe and the space
//! check: it ends an ffmpeg an earlier Scryer left running and removes run
//! folders left for ended jobs. An operator's probe does neither.
//!
//! The checks write nothing on the host beyond the probe's one empty file,
//! which the probe removes again.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::executor::{ProxySshTranscodeExecutor, SshFfmpegProbe, SshHostSession};
use super::run::{FORWARD_ADDRESS, HostHold, forward_unavailable};
use super::{TranscodeSshHost, host_ops, refusal};
use crate::{AppResult, RefusalFact};

/// The sentence for a probe kept before the readiness checks existed.
pub const NOT_CHECKED_MESSAGE: &str =
    "The readiness checks have not run for this probe. Probe the host again.";

/// What the readiness checks after a passing probe found, kept with the
/// probe.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SshReadinessFacts {
    /// The checks ran. They run only after the probe passed.
    pub checked: bool,
    /// The free bytes in the scratch folder's file system; `None` when they
    /// could not be read.
    pub scratch_free_bytes: Option<u64>,
    /// The free bytes the scratch folder must keep for a run to start.
    pub scratch_floor_bytes: Option<u64>,
    /// The stable code of the check that failed; `None` when all passed.
    pub reason: Option<String>,
    /// The sentence for that failure.
    pub message: Option<String>,
}

/// A host's probe, with the session it ran on.
pub struct ProbedHost {
    pub probe: SshFfmpegProbe,
    pub session: SshHostSession,
}

impl ProbedHost {
    /// The probe's own reason as a code from this area, when it failed.
    pub fn probe_reason(&self) -> Option<&'static str> {
        let reason = self.probe.reason.as_deref()?;
        Some(
            refusal::ALL
                .iter()
                .copied()
                .find(|code| *code == reason)
                .unwrap_or(refusal::CONNECT_FAILED),
        )
    }
}

/// Make a session to the host and probe it. Refuses only what
/// [`ProxySshTranscodeExecutor::session`] refuses; everything after that is
/// the probe's result.
pub async fn probe(
    executor: &ProxySshTranscodeExecutor,
    host: &TranscodeSshHost,
) -> AppResult<ProbedHost> {
    let session = executor.session(host).await?;
    let probe = executor.probe_on(&session, host).await;
    Ok(ProbedHost { probe, session })
}

/// Read the scratch folder's free space against `floor`, record what was
/// found in the probe's readiness facts, and return the hold when the host
/// is not ready. Run only after the probe passed.
pub async fn check_scratch(
    probed: &mut ProbedHost,
    host: &TranscodeSshHost,
    floor: u64,
) -> Option<HostHold> {
    let mut facts = SshReadinessFacts {
        checked: true,
        scratch_floor_bytes: Some(floor),
        ..SshReadinessFacts::default()
    };
    let failure = match host_ops::scratch_space(&probed.session, &host.scratch_dir).await {
        Ok(space) => {
            facts.scratch_free_bytes = Some(space.free_bytes);
            (space.free_bytes < floor).then(|| {
                (
                    refusal::SCRATCH_LOW,
                    format!(
                        "The scratch folder has {} bytes free, below the floor of {floor} bytes.",
                        space.free_bytes
                    ),
                    vec![
                        RefusalFact::new(refusal::FREE_BYTES_FACT, space.free_bytes.to_string()),
                        RefusalFact::new(refusal::FLOOR_BYTES_FACT, floor.to_string()),
                    ],
                )
            })
        }
        Err(error) => Some((error.reason(), error.message(), Vec::new())),
    };
    let hold = failure.map(|(reason, message, fact_list)| {
        facts.reason = Some(reason.to_string());
        facts.message = Some(message);
        HostHold {
            reason,
            facts: fact_list,
            until_probe: true,
        }
    });
    probed.probe.facts.readiness = facts;
    hold
}

/// Whether the host lets Scryer listen on its loopback, within `limit`. The
/// forward is closed again at once; nothing connects to it. `Err` carries
/// why not, with the failure's typed cause; a forward that did not open in
/// time has the cause [`refusal::FORWARD_TIMED_OUT`].
pub async fn check_forward(session: &SshHostSession, limit: Duration) -> Result<(), HostHold> {
    match tokio::time::timeout(limit, session.forward_remote(|_connection| async {})).await {
        Ok(Ok(forward)) => {
            drop(forward);
            Ok(())
        }
        Ok(Err(failure)) => Err(forward_unavailable(&failure)),
        Err(_) => Err(HostHold {
            reason: refusal::FORWARD_UNAVAILABLE,
            facts: vec![
                RefusalFact::new(refusal::FORWARD_CAUSE_FACT, refusal::FORWARD_TIMED_OUT),
                RefusalFact::new(refusal::FORWARD_ADDRESS_FACT, FORWARD_ADDRESS),
                RefusalFact::new(refusal::TIMEOUT_SECONDS_FACT, limit.as_secs().to_string()),
            ],
            until_probe: false,
        }),
    }
}

/// An operator's probe: what the host's readiness checks found, and whether
/// it could open a forward.
pub struct SshHostReadiness {
    /// The probe, with [`SshReadinessFacts`] filled in when it passed.
    pub probe: SshFfmpegProbe,
    /// Whether a forward opened; `None` when the probe failed first.
    pub forward: Option<Result<(), HostHold>>,
}

/// Probe the host and, when the probe passes, check its scratch free space
/// against `floor` and whether it takes a forward. Ends no ffmpeg and
/// removes no run folder.
pub async fn check_readiness(
    executor: &ProxySshTranscodeExecutor,
    host: &TranscodeSshHost,
    floor: u64,
) -> AppResult<SshHostReadiness> {
    let mut probed = probe(executor, host).await?;
    if probed.probe_reason().is_some() {
        return Ok(SshHostReadiness {
            probe: probed.probe,
            forward: None,
        });
    }
    // The forward is checked whatever the space check found: it is a
    // condition of its own and never the host's reason.
    let _hold = check_scratch(&mut probed, host, floor).await;
    let forward = check_forward(&probed.session, executor.limits().timeout).await;
    Ok(SshHostReadiness {
        probe: probed.probe,
        forward: Some(forward),
    })
}
