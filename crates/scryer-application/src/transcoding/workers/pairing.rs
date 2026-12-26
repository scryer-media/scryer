//! Pairing a waiting worker with Scryer by comparing a code.
//!
//! A desktop worker that knows only Scryer's web address asks to pair. Both
//! sides then show the same six digits, and an administrator who sees them
//! match approves the worker here. Approval registers the worker the way
//! every worker is registered and hands the waiting one its enrolment string.
//!
//! The exchange, what waits and what a decision does to it are the pairing
//! engine's, [`crate::identity::pairing`]. What is the worker's own is here:
//! what it says about itself, the reasons it is refused with, and what
//! approval grants. The enrolment issued is bound to the key the code was
//! computed over: no other key can use it.
//!
//! At most [`MAX_PAIRINGS`] workers wait, each for [`PAIRING_LIFETIME`].

use std::net::IpAddr;
use std::time::Duration;

use chrono::{DateTime, Utc};
use scryer_media_auth::Secret;
pub use scryer_transcode_link::pairing::PAIRING_PROTOCOL;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tracing::info;

use super::listener::LinkHost;
use super::{MAX_NAME_CHARS, TranscodeWorkerView};
use crate::identity::pairing::compared::{
    Application, ComparedKind, RoomLimits, Waiting, WaitingRoom,
};
use crate::identity::pairing::{Outcome, PairingCondition, PairingKind};
pub use crate::identity::pairing::{PairingBytes, StartedPairing};
use crate::{AppError, AppResult, AppUseCase, User};

/// The most pairings held at once.
pub const MAX_PAIRINGS: usize = 8;
/// How long a pairing waits for an administrator.
pub const PAIRING_LIFETIME: Duration = Duration::from_secs(5 * 60);
/// The longest one wait for a decision is held.
pub const PAIRING_WAIT: Duration = Duration::from_secs(25);
/// The longest version text a worker may send, in characters.
pub const MAX_VERSION_CHARS: usize = 32;
/// How long a decision stays for the worker to collect when the pairing
/// would expire sooner: longer than one wait, so a reply lost on the way does
/// not lose an approval made in the last moments.
const DECISION_GRACE: Duration = Duration::from_secs(30);

/// What the configuration events of an approval and a denial name.
const AUDIT_RESOURCE: &str = "transcode_worker_pairing";

crate::reason_codes! {
    /// Why a request about a pairing was refused.
    pub enum PairingReason {
        /// Transcoding is off, or Scryer's worker link does not listen, so no
        /// worker could connect.
        Disabled => "TRANSCODE_PAIRING_DISABLED",
        /// As many pairings wait as may.
        Busy => "TRANSCODE_PAIRING_BUSY",
        /// One address asked to pair too often.
        RateLimited => "TRANSCODE_PAIRING_RATE_LIMITED",
        /// The worker speaks a version of the exchange this build does not.
        UnsupportedProtocol => "TRANSCODE_PAIRING_UNSUPPORTED_PROTOCOL",
        /// The request is not one the exchange knows.
        Malformed => "TRANSCODE_PAIRING_MALFORMED",
        /// No such pairing: unknown, used, expired, or asked for with the
        /// wrong secret. Which of them is never said.
        NotFound => "TRANSCODE_PAIRING_NOT_FOUND",
        /// The nonce is not the one the worker committed to. The pairing is
        /// gone.
        CommitmentMismatch => "TRANSCODE_PAIRING_COMMITMENT_MISMATCH",
        /// The waiting worker's key already belongs to a registered worker,
        /// which has to be removed first. Said to administrators only.
        AlreadyRegistered => "TRANSCODE_PAIRING_ALREADY_REGISTERED",
        /// The worker reached Scryer at a host Scryer does not accept, so it
        /// could not be told where to connect.
        HostRefused => "TRANSCODE_PAIRING_HOST_REFUSED",
    }
}

impl PairingReason {
    /// The sentence shown beside the code.
    pub fn message(self) -> &'static str {
        match self {
            Self::Disabled => {
                "Pairing is not available: transcoding is turned off here, or Scryer does not listen for workers."
            }
            Self::Busy => "Too many workers are waiting to pair. Try again in a few minutes.",
            Self::RateLimited => {
                "Too many pairing requests came from this address. Try again in a few minutes."
            }
            Self::UnsupportedProtocol => {
                "This version of Scryer does not support this pairing request."
            }
            Self::Malformed => "The pairing request could not be read.",
            Self::NotFound => "This pairing request is not waiting any more.",
            Self::CommitmentMismatch => {
                "The pairing request does not match how it began, so it was dropped."
            }
            Self::AlreadyRegistered => {
                "This worker's key already belongs to a registered worker. Remove that worker first."
            }
            Self::HostRefused => {
                "Scryer does not accept this address. Use one its administrator allows."
            }
        }
    }

    /// The refusal this reason makes.
    pub fn refusal(self) -> AppError {
        match self {
            Self::NotFound => AppError::not_found_reason(self.code(), self.message()),
            Self::Disabled
            | Self::Busy
            | Self::RateLimited
            | Self::UnsupportedProtocol
            | Self::Malformed
            | Self::CommitmentMismatch
            | Self::AlreadyRegistered
            | Self::HostRefused => AppError::validation_refused(self.code(), self.message()),
        }
    }
}

/// What kind of machine the waiting worker says it runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairingPlatform {
    Windows,
    Macos,
    Linux,
}

impl PairingPlatform {
    /// The platform a wire value names; `None` for one this build does not
    /// know.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "windows" => Some(Self::Windows),
            "macos" => Some(Self::Macos),
            "linux" => Some(Self::Linux),
            _ => None,
        }
    }
}

/// A worker's request to pair, as it arrived, already decoded.
#[derive(Clone, Debug)]
pub struct PairingRequest {
    pub protocol: u32,
    /// What the worker calls itself; empty when it has no name.
    pub name: String,
    pub platform: PairingPlatform,
    pub version: String,
    /// The fingerprint of the worker's link identity key.
    pub worker_key: PairingBytes,
    pub commitment: PairingBytes,
    /// Where the request came from. Shown to the administrator, and decides
    /// nothing.
    pub address: Option<IpAddr>,
    /// The host the worker reached Scryer at, where it is told to connect
    /// when the environment names no address.
    pub reached_by: Option<LinkHost>,
}

/// Where a pairing stands, as its worker is told. Approved, it carries the
/// enrolment string.
pub type PairingOutcome = Outcome<Secret>;

/// A worker waiting for an administrator to compare its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingPairing {
    pub id: String,
    /// What the worker calls itself; `None` when it sent no name.
    pub name: Option<String>,
    pub platform: PairingPlatform,
    pub version: String,
    pub address: Option<IpAddr>,
    /// Six digits, leading zeros kept.
    pub code: String,
    pub expires_at: DateTime<Utc>,
}

impl From<Waiting<WaitingWorker>> for WaitingPairing {
    fn from(waiting: Waiting<WaitingWorker>) -> Self {
        let worker = waiting.applicant;
        Self {
            id: waiting.id,
            name: (!worker.name.is_empty()).then_some(worker.name),
            platform: worker.platform,
            version: worker.version,
            address: worker.address,
            code: waiting.code,
            expires_at: waiting.expires_at,
        }
    }
}

/// What a waiting worker says about itself, and how it reached Scryer.
#[derive(Clone, Debug)]
pub(crate) struct WaitingWorker {
    name: String,
    platform: PairingPlatform,
    version: String,
    address: Option<IpAddr>,
    reached_by: Option<LinkHost>,
}

impl From<PairingRequest> for Application<WaitingWorker> {
    fn from(request: PairingRequest) -> Self {
        let PairingRequest {
            protocol: _,
            name,
            platform,
            version,
            worker_key,
            commitment,
            address,
            reached_by,
        } = request;
        Self {
            key: worker_key,
            commitment,
            applicant: WaitingWorker {
                name,
                platform,
                version,
                address,
                reached_by,
            },
        }
    }
}

/// The transcode worker as a kind of thing that pairs. It is granted its
/// enrolment string.
pub(crate) enum WorkerPairing {}

impl ComparedKind for WorkerPairing {
    const KIND: PairingKind = PairingKind::TranscodeWorker;
    const LIMITS: RoomLimits = RoomLimits {
        most: MAX_PAIRINGS,
        lifetime: PAIRING_LIFETIME,
        decision_grace: DECISION_GRACE,
    };
    type Applicant = WaitingWorker;
    type Grant = Secret;
    type Refusal = AppError;

    fn refused(condition: PairingCondition) -> AppError {
        match condition {
            PairingCondition::Busy => PairingReason::Busy.refusal(),
            // A worker types no code, so the last two are never met.
            PairingCondition::NotFound
            | PairingCondition::WrongCode
            | PairingCondition::Paused { .. } => PairingReason::NotFound.refusal(),
            PairingCondition::CommitmentMismatch => PairingReason::CommitmentMismatch.refusal(),
            PairingCondition::NoRandomness => {
                AppError::Repository("could not generate pairing randomness".to_string())
            }
        }
    }
}

/// The workers that wait to pair.
pub(crate) type Pairings = WaitingRoom<WorkerPairing>;

/// A request whose texts are ones the exchange allows, trimmed.
fn checked_request(mut request: PairingRequest) -> AppResult<PairingRequest> {
    if request.protocol != PAIRING_PROTOCOL {
        return Err(PairingReason::UnsupportedProtocol.refusal());
    }
    let readable =
        |text: &str, max: usize| text.chars().count() <= max && !text.chars().any(char::is_control);
    if !readable(&request.name, MAX_NAME_CHARS) || !readable(&request.version, MAX_VERSION_CHARS) {
        return Err(PairingReason::Malformed.refusal());
    }
    request.name = request.name.trim().to_string();
    request.version = request.version.trim().to_string();
    Ok(request)
}

impl AppUseCase {
    /// Scryer's link key, which a pairing's code covers, while a worker can
    /// be paired: transcoding is on and the link listens for workers.
    async fn pairing_core_key(&self) -> AppResult<PairingBytes> {
        if !self.transcoding_turned_on().await? {
            return Err(PairingReason::Disabled.refusal());
        }
        self.services
            .config
            .transcode_worker_connections
            .enrolment_fingerprint()
            .as_deref()
            .and_then(PairingBytes::parse)
            .ok_or_else(|| PairingReason::Disabled.refusal())
    }

    /// Begin a pairing. The caller has no session: all this gives it is a
    /// place in a short queue.
    pub async fn start_transcode_worker_pairing(
        &self,
        request: PairingRequest,
    ) -> AppResult<StartedPairing> {
        let core_key = self.pairing_core_key().await?;
        if self
            .services
            .config
            .transcode_worker_connections
            .link_address(request.reached_by.as_ref())
            .is_none()
        {
            return Err(PairingReason::HostRefused.refusal());
        }
        self.transcode_queue().pairings.start(
            checked_request(request)?,
            core_key,
            Instant::now(),
            Utc::now(),
        )
    }

    /// Take the nonce the worker committed to. From here on both sides show
    /// the code.
    pub async fn reveal_transcode_worker_pairing(
        &self,
        id: &str,
        poll: &str,
        worker_nonce: PairingBytes,
    ) -> AppResult<()> {
        self.pairing_core_key().await?;
        self.transcode_queue()
            .pairings
            .reveal(id, poll, worker_nonce, Instant::now())
    }

    /// Wait up to [`PAIRING_WAIT`] for the pairing to be decided or to
    /// expire. Ends as still waiting when `shutdown` is cancelled. Dropping
    /// the wait loses nothing: an end is taken only in the step that returns
    /// it.
    pub async fn wait_for_transcode_worker_pairing(
        &self,
        id: &str,
        poll: &str,
        shutdown: &CancellationToken,
    ) -> AppResult<PairingOutcome> {
        self.pairing_core_key().await?;
        self.transcode_queue()
            .pairings
            .wait(id, poll, PAIRING_WAIT, shutdown, Instant::now)
            .await
    }

    /// The workers waiting for an administrator, at most [`MAX_PAIRINGS`],
    /// oldest first.
    pub async fn list_transcode_worker_pairings(
        &self,
        actor: &User,
    ) -> AppResult<Vec<WaitingPairing>> {
        self.require_transcode_worker_admin(actor).await?;
        Ok(self
            .transcode_queue()
            .pairings
            .waiting(Instant::now())
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// Changes to what [`Self::list_transcode_worker_pairings`] shows, as a
    /// count that grows. A pairing expiring changes nothing: each one listed
    /// says when it does.
    pub async fn subscribe_transcode_worker_pairings(
        &self,
        actor: &User,
    ) -> AppResult<tokio::sync::watch::Receiver<u64>> {
        self.require_transcode_worker_admin(actor).await?;
        Ok(self.transcode_queue().pairings.subscribe())
    }

    /// Approve a waiting worker: register it under `name`, or under the name
    /// it sent, and leave its enrolment string for it to collect. The string
    /// works for the key the compared code covers and for no other. Refused,
    /// for a name already taken for one, the worker goes on waiting.
    pub async fn approve_transcode_worker_pairing(
        &self,
        actor: &User,
        id: &str,
        name: Option<&str>,
    ) -> AppResult<TranscodeWorkerView> {
        self.require_transcode_worker_admin(actor).await?;
        let core_key = self.pairing_core_key().await?;
        let queue = self.transcode_queue();
        let decision = queue.pairings.decide(id, Instant::now())?;
        if decision.core_key != core_key {
            return Err(PairingReason::NotFound.refusal());
        }
        let worker_key = decision.key.to_hex();
        if self
            .services
            .config
            .transcode_workers
            .get_by_key_fingerprint(&worker_key)
            .await?
            .is_some()
        {
            return Err(PairingReason::AlreadyRegistered.refusal());
        }
        let registered = self
            .register_worker_awaiting_key(
                name.unwrap_or(&decision.applicant.name),
                Some(worker_key),
                decision.applicant.reached_by.as_ref(),
            )
            .await?;
        let enrolment = registered
            .enrolment_string
            .ok_or_else(|| PairingReason::Disabled.refusal())?;
        decision.approve(Secret::new(enrolment), Instant::now());
        let worker = registered.worker;
        info!(user_id = %actor.id, worker_id = %worker.worker.id, "approved a waiting transcode worker");
        self.emit_configuration_changed_event(
            actor,
            AUDIT_RESOURCE.to_string(),
            Some(worker.worker.id.clone()),
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        Ok(worker)
    }

    /// Turn a waiting worker away.
    pub async fn deny_transcode_worker_pairing(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_transcode_worker_admin(actor).await?;
        self.transcode_queue()
            .pairings
            .decide(id, Instant::now())?
            .deny(Instant::now());
        info!(user_id = %actor.id, "denied a waiting transcode worker");
        self.emit_configuration_changed_event(
            actor,
            AUDIT_RESOURCE.to_string(),
            None,
            scryer_domain::ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
