//! Pairing something with this instance: one engine, two proofs.
//!
//! What wants to pair has no session, and may reach Scryer over plain HTTP,
//! so a person has to vouch for it. They do that by one of two proofs, and
//! which one a thing uses follows from what it is:
//!
//! - **A compared code**, for an app with an identity key of its own. The app
//!   and Scryer each work out the same six digits and show them; an
//!   administrator who sees them match approves the app. Nothing secret is
//!   shown or typed, and what approval grants is bound to the app's key. This
//!   is `compared`.
//! - **A typed code**, for a plain browser, which has no key. Scryer's own
//!   screen shows a secret code and the browser proves it can see that screen
//!   by entering it. No kind uses this proof yet; it belongs in this module.
//!
//! The engine holds what waits, for how long, and what becomes of a decision.
//! It knows nothing of what is pairing. Each [`PairingKind`] supplies that:
//!
//! - what an applicant says about itself, shown to the administrator;
//! - what it is given, once, when it is approved;
//! - how many may wait, and how long;
//! - its own reason code for each [`PairingCondition`] the engine refuses
//!   with. The engine has no codes or sentences of its own.
//!
//! What approval does, such as registering a worker, and who may approve are
//! the kind's use cases. Nothing here is kept on disk: a restart withdraws
//! every pairing that waits.

pub(crate) mod compared;

use std::fmt;

use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use scryer_codec::base64::URL_SAFE_NO_PAD;
use scryer_transcode_link::pairing::Kind;

pub use compared::{Outcome, StartedPairing};

/// The kinds of thing that pair with an instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PairingKind {
    /// A machine that encodes for Scryer over the worker link.
    TranscodeWorker,
}

impl fmt::Display for PairingKind {
    /// The kind as logs name it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TranscodeWorker => "transcode_worker",
        })
    }
}

impl From<PairingKind> for Kind {
    /// The kind whose labels its commitments and codes are hashed under.
    fn from(kind: PairingKind) -> Self {
        match kind {
            PairingKind::TranscodeWorker => Self::TranscodeWorker,
        }
    }
}

/// Why the engine did not do what it was asked. A kind turns each into the
/// error its own callers read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairingCondition {
    /// As many pairings wait as may.
    Busy,
    /// No such pairing: unknown, used, expired, already being decided, or
    /// asked for with the wrong secret. Which of them is never said.
    NotFound,
    /// The nonce is not the one the applicant committed to. The pairing is
    /// gone.
    CommitmentMismatch,
    /// The system gave no randomness, so no pairing could begin.
    NoRandomness,
}

/// A 32-byte value of the exchange: a key fingerprint, a nonce or a
/// commitment. Written as 64 hex digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairingBytes(pub(crate) [u8; 32]);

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

    fn random() -> Result<Self, PairingCondition> {
        random_bytes().map(Self)
    }
}

fn random_bytes() -> Result<[u8; 32], PairingCondition> {
    let mut bytes = [0u8; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| PairingCondition::NoRandomness)?;
    Ok(bytes)
}

fn random_token() -> Result<String, PairingCondition> {
    random_bytes().map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
}
