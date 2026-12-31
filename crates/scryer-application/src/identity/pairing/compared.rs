//! The waiting room of apps that pair by comparing a code.
//!
//! Nothing in the exchange is trusted until a person has compared the code.
//! The code is a short authentication string over both identity keys and a
//! nonce from each side. The applicant commits to its nonce before it sees
//! Scryer's, so neither side, nor anyone between them, can search for a code
//! that matches. What is granted belongs to the key the code was computed
//! over; binding it to that key is the kind's part.
//!
//! What waits is held in memory only, within the kind's [`RoomLimits`].
//! Expiry is read from the time each call is given; no task runs and nothing
//! is written while pairings wait.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use chrono::{DateTime, Utc};
use scryer_media_auth::Secret;
use scryer_transcode_link::pairing::{Code, code, commitment};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::{PairingBytes, PairingCondition, PairingKind, random_token};

/// A kind of app that pairs by comparing a code.
pub(crate) trait ComparedKind {
    /// Which kind this is. Its commitments and codes are worked out under it.
    const KIND: PairingKind;
    /// The limits of its waiting room.
    const LIMITS: RoomLimits;
    /// What an applicant says about itself. Shown to the administrator; the
    /// engine decides nothing by it.
    type Applicant: Clone + Send;
    /// What an approved applicant is given, once.
    type Grant: Send;
    /// The error the kind's callers read.
    type Refusal;

    /// The kind's own error for a condition of the engine.
    fn refused(condition: PairingCondition) -> Self::Refusal;
}

/// How much a waiting room holds, and for how long. Ceilings only: nothing is
/// set aside for them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RoomLimits {
    /// The most pairings held at once.
    pub(crate) most: usize,
    /// How long a pairing waits for an administrator.
    pub(crate) lifetime: Duration,
    /// How long a decision stays to be collected when the pairing would
    /// expire sooner.
    pub(crate) decision_grace: Duration,
}

/// An applicant's request to pair, once its kind has checked it.
#[derive(Clone, Debug)]
pub(crate) struct Application<A> {
    /// The fingerprint of the applicant's identity key.
    pub(crate) key: PairingBytes,
    /// Its commitment to the nonce it shows later.
    pub(crate) commitment: PairingBytes,
    pub(crate) applicant: A,
}

/// A pairing that began: what the applicant is told.
#[derive(Debug)]
pub struct StartedPairing {
    pub id: String,
    /// What the applicant proves the pairing is its own with.
    pub poll: Secret,
    pub core_key: PairingBytes,
    pub core_nonce: PairingBytes,
    pub expires_in: Duration,
}

/// Where a pairing stands, as its applicant is told.
#[derive(Debug)]
pub enum Outcome<G> {
    Waiting,
    /// Approved, with what the applicant is granted. Said once.
    Approved(G),
    Denied,
    Expired,
}

/// An applicant waiting for an administrator to compare its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Waiting<A> {
    pub(crate) id: String,
    pub(crate) applicant: A,
    /// Six digits, leading zeros kept.
    pub(crate) code: String,
    pub(crate) expires_at: DateTime<Utc>,
}

#[derive(Debug)]
pub(crate) enum Polled<G> {
    Waiting {
        /// When it expires; `None` while it is being decided.
        expires: Option<Instant>,
    },
    Ended(Outcome<G>),
}

enum Stage<G> {
    /// The applicant has not shown the nonce it committed to; nobody sees a
    /// code.
    Committed,
    /// Both sides show the code.
    Waiting {
        code: Code,
    },
    /// An administrator's decision is being carried out.
    Deciding {
        code: Code,
    },
    Approved {
        grant: G,
    },
    Denied,
}

/// One place in the room. Only this module sees into it.
pub(crate) struct Pairing<K: ComparedKind> {
    id: String,
    poll: Secret,
    application: Application<K::Applicant>,
    core_key: PairingBytes,
    core_nonce: PairingBytes,
    stage: Stage<K::Grant>,
    expires: Instant,
    expires_at: DateTime<Utc>,
}

impl<K: ComparedKind> Pairing<K> {
    /// One being decided does not expire under the decision.
    fn expired(&self, now: Instant) -> bool {
        self.expires <= now && !matches!(self.stage, Stage::Deciding { .. })
    }
}

/// The six digits of `code`, without the space it is shown with.
pub(crate) fn digits(code: Code) -> String {
    code.to_string()
        .chars()
        .filter(char::is_ascii_digit)
        .collect()
}

/// The pairings of one kind that wait, and the change signal of the list of
/// them.
pub(crate) struct WaitingRoom<K: ComparedKind> {
    limits: RoomLimits,
    held: Mutex<Vec<Pairing<K>>>,
    changed: tokio::sync::watch::Sender<u64>,
}

impl<K: ComparedKind> Default for WaitingRoom<K> {
    /// A room with the kind's own limits.
    fn default() -> Self {
        Self::new(K::LIMITS)
    }
}

impl<K: ComparedKind> WaitingRoom<K> {
    fn new(limits: RoomLimits) -> Self {
        Self {
            limits,
            held: Mutex::new(Vec::new()),
            changed: tokio::sync::watch::Sender::default(),
        }
    }

    fn held(&self) -> MutexGuard<'_, Vec<Pairing<K>>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What is held, for a kind's tests to count.
    #[cfg(test)]
    pub(crate) fn lock(&self) -> MutexGuard<'_, Vec<Pairing<K>>> {
        self.held()
    }

    fn note_changed(&self) {
        self.changed
            .send_modify(|version| *version = version.wrapping_add(1));
    }

    /// A count that grows when [`Self::waiting`] may answer differently, and
    /// when an applicant that waits has to look again. A pairing expiring
    /// changes nothing: each one listed says when it does.
    pub(crate) fn subscribe(&self) -> tokio::sync::watch::Receiver<u64> {
        self.changed.subscribe()
    }

    /// An applicant that starts again takes the place of its earlier pairing,
    /// so one key never waits twice. One whose approval is being made or
    /// waits to be collected is left alone.
    pub(crate) fn start(
        &self,
        application: impl Into<Application<K::Applicant>>,
        core_key: PairingBytes,
        now: Instant,
        wall: DateTime<Utc>,
    ) -> Result<StartedPairing, K::Refusal> {
        let application = application.into();
        let id = random_token().map_err(K::refused)?;
        let poll = Secret::new(random_token().map_err(K::refused)?);
        let core_nonce = PairingBytes::random().map_err(K::refused)?;
        let mut held = self.held();
        let mut replaced_shown = false;
        held.retain(|pairing| {
            if pairing.expired(now) {
                return false;
            }
            if pairing.application.key != application.key {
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
        if held.len() >= self.limits.most {
            // A denial nobody collected gives way; an approval does not.
            let Some(denied) = held
                .iter()
                .position(|pairing| matches!(pairing.stage, Stage::Denied))
            else {
                return Err(K::refused(PairingCondition::Busy));
            };
            held.remove(denied);
        }
        held.push(Pairing {
            id: id.clone(),
            poll: poll.clone(),
            application,
            core_key,
            core_nonce,
            stage: Stage::Committed,
            expires: now + self.limits.lifetime,
            expires_at: wall + self.limits.lifetime,
        });
        Ok(StartedPairing {
            id,
            poll,
            core_key,
            core_nonce,
            expires_in: self.limits.lifetime,
        })
    }

    /// Where in `held` the pairing `id` is, when `poll` is its secret.
    fn position(held: &[Pairing<K>], id: &str, poll: &str) -> Result<usize, K::Refusal> {
        held.iter()
            .position(|pairing| pairing.id == id && pairing.poll.matches(poll))
            .ok_or_else(|| K::refused(PairingCondition::NotFound))
    }

    /// Take the nonce the applicant committed to. From here on both sides
    /// show the code.
    pub(crate) fn reveal(
        &self,
        id: &str,
        poll: &str,
        nonce: PairingBytes,
        now: Instant,
    ) -> Result<(), K::Refusal> {
        let mut held = self.held();
        let at = Self::position(&held, id, poll)?;
        let Some(pairing) = held.get_mut(at) else {
            return Err(K::refused(PairingCondition::NotFound));
        };
        if pairing.expired(now) {
            held.remove(at);
            return Err(K::refused(PairingCondition::NotFound));
        }
        let application = &pairing.application;
        // `blake3::Hash` compares in constant time.
        let shown =
            blake3::Hash::from_bytes(commitment(K::KIND.into(), &application.key.0, &nonce.0));
        if shown != application.commitment.0 {
            held.remove(at);
            drop(held);
            self.note_changed();
            tracing::debug!(kind = %K::KIND, "dropped a pairing whose nonce is not the one committed to");
            return Err(K::refused(PairingCondition::CommitmentMismatch));
        }
        match pairing.stage {
            Stage::Committed => {
                let code = code(
                    K::KIND.into(),
                    &application.key.0,
                    &pairing.core_key.0,
                    &nonce.0,
                    &pairing.core_nonce.0,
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
    pub(crate) fn poll(
        &self,
        id: &str,
        poll: &str,
        now: Instant,
    ) -> Result<Polled<K::Grant>, K::Refusal> {
        let mut held = self.held();
        let at = Self::position(&held, id, poll)?;
        let Some(pairing) = held.get(at) else {
            return Err(K::refused(PairingCondition::NotFound));
        };
        if pairing.expired(now) {
            held.remove(at);
            return Ok(Polled::Ended(Outcome::Expired));
        }
        match pairing.stage {
            Stage::Committed | Stage::Waiting { .. } => Ok(Polled::Waiting {
                expires: Some(pairing.expires),
            }),
            Stage::Deciding { .. } => Ok(Polled::Waiting { expires: None }),
            Stage::Approved { .. } | Stage::Denied => {
                Ok(Polled::Ended(match held.remove(at).stage {
                    Stage::Approved { grant } => Outcome::Approved(grant),
                    Stage::Denied => Outcome::Denied,
                    Stage::Committed | Stage::Waiting { .. } | Stage::Deciding { .. } => {
                        Outcome::Waiting
                    }
                }))
            }
        }
    }

    /// Wait up to `hold` for the pairing to be decided or to expire. Ends as
    /// still waiting when `shutdown` is cancelled. Dropping the wait loses
    /// nothing: an end is taken only in the step that returns it.
    pub(crate) async fn wait(
        &self,
        id: &str,
        poll: &str,
        hold: Duration,
        shutdown: &CancellationToken,
        clock: impl Fn() -> Instant,
    ) -> Result<Outcome<K::Grant>, K::Refusal> {
        let mut changed = self.subscribe();
        let until = clock() + hold;
        loop {
            changed.borrow_and_update();
            let now = clock();
            let wake = match self.poll(id, poll, now)? {
                Polled::Ended(outcome) => return Ok(outcome),
                Polled::Waiting { expires } => expires.map_or(until, |expires| expires.min(until)),
            };
            if now >= until {
                return Ok(Outcome::Waiting);
            }
            tokio::select! {
                () = shutdown.cancelled() => return Ok(Outcome::Waiting),
                () = tokio::time::sleep_until(wake) => {}
                more = changed.changed() => {
                    if more.is_err() {
                        return Ok(Outcome::Waiting);
                    }
                }
            }
        }
    }

    /// The applicants whose code an administrator can compare, oldest first.
    pub(crate) fn waiting(&self, now: Instant) -> Vec<Waiting<K::Applicant>> {
        self.held()
            .iter()
            .filter(|pairing| !pairing.expired(now))
            .filter_map(|pairing| {
                let (Stage::Waiting { code } | Stage::Deciding { code }) = pairing.stage else {
                    return None;
                };
                Some(Waiting {
                    id: pairing.id.clone(),
                    applicant: pairing.application.applicant.clone(),
                    code: digits(code),
                    expires_at: pairing.expires_at,
                })
            })
            .collect()
    }

    /// Take a waiting pairing to decide it. Nobody else can until the
    /// decision is made or dropped.
    pub(crate) fn decide(&self, id: &str, now: Instant) -> Result<Decision<'_, K>, K::Refusal> {
        let mut held = self.held();
        let pairing = held
            .iter_mut()
            .find(|pairing| pairing.id == id && !pairing.expired(now))
            .ok_or_else(|| K::refused(PairingCondition::NotFound))?;
        let Stage::Waiting { code } = pairing.stage else {
            return Err(K::refused(PairingCondition::NotFound));
        };
        pairing.stage = Stage::Deciding { code };
        Ok(Decision {
            room: self,
            id: pairing.id.clone(),
            key: pairing.application.key,
            core_key: pairing.core_key,
            applicant: pairing.application.applicant.clone(),
        })
    }

    /// Put a decision that was not made back.
    fn undecide(&self, id: &str) {
        let mut held = self.held();
        let Some(pairing) = held.iter_mut().find(|pairing| pairing.id == id) else {
            return;
        };
        if let Stage::Deciding { code } = pairing.stage {
            pairing.stage = Stage::Waiting { code };
            drop(held);
            self.note_changed();
        }
    }

    fn end(&self, id: &str, stage: Stage<K::Grant>, now: Instant) {
        if let Some(pairing) = self.held().iter_mut().find(|pairing| pairing.id == id) {
            pairing.stage = stage;
            pairing.expires = pairing.expires.max(now + self.limits.decision_grace);
        }
        self.note_changed();
    }
}

/// A pairing taken to be decided. Dropped without a decision, such as when
/// what approval does could not be done, it waits again.
pub(crate) struct Decision<'a, K: ComparedKind> {
    room: &'a WaitingRoom<K>,
    id: String,
    /// The applicant's key, which the compared code covers.
    pub(crate) key: PairingBytes,
    /// Scryer's key when the pairing began, which the code covers too.
    pub(crate) core_key: PairingBytes,
    pub(crate) applicant: K::Applicant,
}

impl<K: ComparedKind> Decision<'_, K> {
    pub(crate) fn approve(self, grant: K::Grant, now: Instant) {
        self.room.end(&self.id, Stage::Approved { grant }, now);
    }

    pub(crate) fn deny(self, now: Instant) {
        self.room.end(&self.id, Stage::Denied, now);
    }
}

impl<K: ComparedKind> Drop for Decision<'_, K> {
    fn drop(&mut self) {
        // Does nothing once a decision was made: only one being decided is
        // put back.
        self.room.undecide(&self.id);
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests;
