//! Pairing a waiting worker with Scryer by comparing a code.
//!
//! A desktop worker that knows only Scryer's web address asks to pair. Both
//! sides then show the same six digits, and an administrator who sees them
//! match approves the worker here. Approval registers the worker the way
//! every worker is registered and hands the waiting one its enrolment string.
//!
//! The caller has no session and the address may be plain HTTP, so nothing in
//! the exchange is trusted until a person has compared the code. The code is
//! a short authentication string over both identity keys and a nonce from
//! each side. The worker commits to its nonce before it sees Scryer's, so
//! neither side, nor anyone between them, can search for a code that matches.
//! The enrolment issued is bound to the key the code was computed over: no
//! other key can use it.
//!
//! What waits is held in memory only, at most [`MAX_PAIRINGS`], each for
//! [`PAIRING_LIFETIME`]. Expiry is read from the clock on access; no task
//! runs and nothing is written while pairings wait.

use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, Utc};
use scryer_oauth::Secret;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tracing::info;

use super::listener::LinkHost;
use super::{MAX_NAME_CHARS, TranscodeWorkerView};
use crate::{AppError, AppResult, AppUseCase, User};

/// The version of the pairing exchange this build speaks.
pub const PAIRING_PROTOCOL: u32 = 1;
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

const COMMITMENT_CONTEXT: &str = "scryer transcode pairing v1 commitment";
const CODE_CONTEXT: &str = "scryer transcode pairing v1 code";
const CODE_MODULUS: u64 = 1_000_000;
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

/// A 32-byte value of the exchange: a key fingerprint, a nonce or a
/// commitment. Written as 64 hex digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairingBytes([u8; 32]);

impl PairingBytes {
    /// Exactly 64 hex digits, in either case.
    pub fn parse(hex: &str) -> Option<Self> {
        blake3::Hash::from_hex(hex)
            .ok()
            .map(|hash| Self(*hash.as_bytes()))
    }

    /// Lower-case hex, as key fingerprints are stored.
    pub fn to_hex(self) -> String {
        crate::helpers::to_hex(&self.0)
    }

    fn random() -> AppResult<Self> {
        random_bytes().map(Self)
    }
}

fn random_bytes() -> AppResult<[u8; 32]> {
    let mut bytes = [0u8; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| AppError::Repository("could not generate pairing randomness".to_string()))?;
    Ok(bytes)
}

fn random_token() -> AppResult<String> {
    random_bytes().map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
}

/// What a worker commits to before it sees Scryer's nonce.
fn commitment(worker_key: PairingBytes, worker_nonce: PairingBytes) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new_derive_key(COMMITMENT_CONTEXT);
    hasher.update(&worker_key.0);
    hasher.update(&worker_nonce.0);
    hasher.finalize()
}

/// The six digits both sides show. Every input is 32 bytes, so no two sets of
/// inputs run together into the same text.
fn pairing_code(
    worker_key: PairingBytes,
    core_key: PairingBytes,
    worker_nonce: PairingBytes,
    core_nonce: PairingBytes,
) -> String {
    let mut hasher = blake3::Hasher::new_derive_key(CODE_CONTEXT);
    for part in [worker_key, core_key, worker_nonce, core_nonce] {
        hasher.update(&part.0);
    }
    let digest = hasher.finalize();
    let mut head = [0u8; 8];
    for (to, from) in head.iter_mut().zip(digest.as_bytes()) {
        *to = *from;
    }
    format!("{:06}", u64::from_be_bytes(head) % CODE_MODULUS)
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

/// A pairing that began: what the worker is told.
#[derive(Debug)]
pub struct StartedPairing {
    pub id: String,
    /// What the worker proves the pairing is its own with.
    pub poll: Secret,
    pub core_key: PairingBytes,
    pub core_nonce: PairingBytes,
    pub expires_in: Duration,
}

/// Where a pairing stands, as its worker is told.
#[derive(Debug)]
pub enum PairingOutcome {
    Waiting,
    /// Approved, with the enrolment string. Said once.
    Approved(Secret),
    Denied,
    Expired,
}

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

#[derive(Debug)]
enum Stage {
    /// The worker has not shown the nonce it committed to; nobody sees a code.
    Committed,
    /// Both sides show the code.
    Waiting {
        code: String,
    },
    /// An administrator's decision is being carried out.
    Deciding {
        code: String,
    },
    Approved {
        enrolment: Secret,
    },
    Denied,
}

#[derive(Debug)]
struct Pairing {
    id: String,
    poll: Secret,
    request: PairingRequest,
    core_key: PairingBytes,
    core_nonce: PairingBytes,
    stage: Stage,
    expires: Instant,
    expires_at: DateTime<Utc>,
}

impl Pairing {
    /// One being decided does not expire under the decision.
    fn expired(&self, now: Instant) -> bool {
        self.expires <= now && !matches!(self.stage, Stage::Deciding { .. })
    }

    fn decided(&mut self, stage: Stage, now: Instant) {
        self.stage = stage;
        self.expires = self.expires.max(now + DECISION_GRACE);
    }
}

/// The pairings that wait, and the change signal of the list of them.
#[derive(Default)]
pub(crate) struct Pairings {
    held: Mutex<Vec<Pairing>>,
    changed: tokio::sync::watch::Sender<u64>,
}

impl Pairings {
    fn lock(&self) -> MutexGuard<'_, Vec<Pairing>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn note_changed(&self) {
        self.changed
            .send_modify(|version| *version = version.wrapping_add(1));
    }

    pub(crate) fn subscribe(&self) -> tokio::sync::watch::Receiver<u64> {
        self.changed.subscribe()
    }

    /// A worker that starts again takes the place of its earlier pairing, so
    /// one worker never waits twice. One whose approval is being made or
    /// waits to be collected is left alone.
    fn start(
        &self,
        request: PairingRequest,
        core_key: PairingBytes,
        now: Instant,
        wall: DateTime<Utc>,
    ) -> AppResult<StartedPairing> {
        let id = random_token()?;
        let poll = Secret::new(random_token()?);
        let core_nonce = PairingBytes::random()?;
        let mut held = self.lock();
        let mut replaced_shown = false;
        held.retain(|pairing| {
            if pairing.expired(now) {
                return false;
            }
            if pairing.request.worker_key != request.worker_key {
                return true;
            }
            match pairing.stage {
                Stage::Committed | Stage::Denied => false,
                Stage::Waiting { .. } => {
                    replaced_shown = true;
                    false
                }
                Stage::Deciding { .. } | Stage::Approved { .. } => true,
            }
        });
        if replaced_shown {
            self.note_changed();
        }
        if held.len() >= MAX_PAIRINGS {
            // A denial nobody collected gives way; an approval does not.
            let Some(denied) = held
                .iter()
                .position(|pairing| matches!(pairing.stage, Stage::Denied))
            else {
                return Err(PairingReason::Busy.refusal());
            };
            held.remove(denied);
        }
        held.push(Pairing {
            id: id.clone(),
            poll: poll.clone(),
            request,
            core_key,
            core_nonce,
            stage: Stage::Committed,
            expires: now + PAIRING_LIFETIME,
            expires_at: wall + PAIRING_LIFETIME,
        });
        Ok(StartedPairing {
            id,
            poll,
            core_key,
            core_nonce,
            expires_in: PAIRING_LIFETIME,
        })
    }

    /// Where in `held` the pairing `id` is, when `poll` is its secret.
    fn position(held: &[Pairing], id: &str, poll: &str) -> AppResult<usize> {
        held.iter()
            .position(|pairing| pairing.id == id && pairing.poll.matches(poll))
            .ok_or_else(|| PairingReason::NotFound.refusal())
    }

    fn reveal(
        &self,
        id: &str,
        poll: &str,
        worker_nonce: PairingBytes,
        now: Instant,
    ) -> AppResult<()> {
        let mut held = self.lock();
        let at = Self::position(&held, id, poll)?;
        let Some(pairing) = held.get_mut(at) else {
            return Err(PairingReason::NotFound.refusal());
        };
        if pairing.expired(now) {
            held.remove(at);
            return Err(PairingReason::NotFound.refusal());
        }
        let request = &pairing.request;
        // `blake3::Hash` compares in constant time.
        if commitment(request.worker_key, worker_nonce) != request.commitment.0 {
            held.remove(at);
            drop(held);
            self.note_changed();
            return Err(PairingReason::CommitmentMismatch.refusal());
        }
        match pairing.stage {
            Stage::Committed => {
                let code = pairing_code(
                    request.worker_key,
                    pairing.core_key,
                    worker_nonce,
                    pairing.core_nonce,
                );
                pairing.stage = Stage::Waiting { code };
                drop(held);
                self.note_changed();
                Ok(())
            }
            // The same nonce again: the answer to the first was lost.
            Stage::Waiting { .. }
            | Stage::Deciding { .. }
            | Stage::Approved { .. }
            | Stage::Denied => Ok(()),
        }
    }

    /// Where the pairing stands. Its end is said once: the pairing is then
    /// gone.
    fn poll(&self, id: &str, poll: &str, now: Instant) -> AppResult<Polled> {
        let mut held = self.lock();
        let at = Self::position(&held, id, poll)?;
        let Some(pairing) = held.get(at) else {
            return Err(PairingReason::NotFound.refusal());
        };
        if pairing.expired(now) {
            held.remove(at);
            return Ok(Polled::Ended(PairingOutcome::Expired));
        }
        match pairing.stage {
            Stage::Committed | Stage::Waiting { .. } => Ok(Polled::Waiting {
                expires: Some(pairing.expires),
            }),
            Stage::Deciding { .. } => Ok(Polled::Waiting { expires: None }),
            Stage::Approved { .. } | Stage::Denied => {
                Ok(Polled::Ended(match held.remove(at).stage {
                    Stage::Approved { enrolment } => PairingOutcome::Approved(enrolment),
                    Stage::Denied => PairingOutcome::Denied,
                    Stage::Committed | Stage::Waiting { .. } | Stage::Deciding { .. } => {
                        PairingOutcome::Waiting
                    }
                }))
            }
        }
    }

    /// The workers whose code an administrator can compare, oldest first.
    fn waiting(&self, now: Instant) -> Vec<WaitingPairing> {
        self.lock()
            .iter()
            .filter(|pairing| !pairing.expired(now))
            .filter_map(|pairing| {
                let (Stage::Waiting { code } | Stage::Deciding { code }) = &pairing.stage else {
                    return None;
                };
                let request = &pairing.request;
                Some(WaitingPairing {
                    id: pairing.id.clone(),
                    name: (!request.name.is_empty()).then(|| request.name.clone()),
                    platform: request.platform,
                    version: request.version.clone(),
                    address: request.address,
                    code: code.clone(),
                    expires_at: pairing.expires_at,
                })
            })
            .collect()
    }

    /// Take a waiting pairing to decide it. Nobody else can until the
    /// decision is made or dropped.
    fn decide(&self, id: &str, now: Instant) -> AppResult<Decision<'_>> {
        let mut held = self.lock();
        let pairing = held
            .iter_mut()
            .find(|pairing| pairing.id == id && !pairing.expired(now))
            .ok_or_else(|| PairingReason::NotFound.refusal())?;
        let Stage::Waiting { code } = &pairing.stage else {
            return Err(PairingReason::NotFound.refusal());
        };
        pairing.stage = Stage::Deciding { code: code.clone() };
        Ok(Decision {
            pairings: self,
            id: pairing.id.clone(),
            worker_key: pairing.request.worker_key,
            core_key: pairing.core_key,
            name: pairing.request.name.clone(),
            reached_by: pairing.request.reached_by.clone(),
        })
    }

    /// Put a decision that was not made back.
    fn undecide(&self, id: &str) {
        let mut held = self.lock();
        let Some(pairing) = held.iter_mut().find(|pairing| pairing.id == id) else {
            return;
        };
        if let Stage::Deciding { code } = &pairing.stage {
            pairing.stage = Stage::Waiting { code: code.clone() };
            drop(held);
            self.note_changed();
        }
    }

    fn end(&self, id: &str, stage: Stage, now: Instant) {
        if let Some(pairing) = self.lock().iter_mut().find(|pairing| pairing.id == id) {
            pairing.decided(stage, now);
        }
        self.note_changed();
    }
}

#[derive(Debug)]
enum Polled {
    Waiting {
        /// When it expires; `None` while it is being decided.
        expires: Option<Instant>,
    },
    Ended(PairingOutcome),
}

/// A pairing taken to be decided. Dropped without a decision, such as when
/// the worker could not be registered under its name, it waits again.
struct Decision<'a> {
    pairings: &'a Pairings,
    id: String,
    worker_key: PairingBytes,
    core_key: PairingBytes,
    name: String,
    reached_by: Option<LinkHost>,
}

impl Decision<'_> {
    fn approve(self, enrolment: Secret, now: Instant) {
        self.pairings
            .end(&self.id, Stage::Approved { enrolment }, now);
    }

    fn deny(self, now: Instant) {
        self.pairings.end(&self.id, Stage::Denied, now);
    }
}

impl Drop for Decision<'_> {
    fn drop(&mut self) {
        // Does nothing once a decision was made: only one being decided is
        // put back.
        self.pairings.undecide(&self.id);
    }
}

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
        let pairings = &self.transcode_queue().pairings;
        let mut changed = pairings.subscribe();
        let until = Instant::now() + PAIRING_WAIT;
        loop {
            changed.borrow_and_update();
            let now = Instant::now();
            let wake = match pairings.poll(id, poll, now)? {
                Polled::Ended(outcome) => return Ok(outcome),
                Polled::Waiting { expires } => expires.map_or(until, |expires| expires.min(until)),
            };
            if now >= until {
                return Ok(PairingOutcome::Waiting);
            }
            tokio::select! {
                () = shutdown.cancelled() => return Ok(PairingOutcome::Waiting),
                () = tokio::time::sleep_until(wake) => {}
                more = changed.changed() => {
                    if more.is_err() {
                        return Ok(PairingOutcome::Waiting);
                    }
                }
            }
        }
    }

    /// The workers waiting for an administrator, at most [`MAX_PAIRINGS`],
    /// oldest first.
    pub async fn list_transcode_worker_pairings(
        &self,
        actor: &User,
    ) -> AppResult<Vec<WaitingPairing>> {
        self.require_transcode_worker_admin(actor).await?;
        Ok(self.transcode_queue().pairings.waiting(Instant::now()))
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
        let worker_key = decision.worker_key.to_hex();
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
                name.unwrap_or(&decision.name),
                Some(worker_key),
                decision.reached_by.as_ref(),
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
