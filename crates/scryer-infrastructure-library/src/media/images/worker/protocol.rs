//! Messages carried in worker frames.
//!
//! The server and the worker are the same binary, so the protocol version
//! only has to change when a message's meaning changes within one build line;
//! the build id in the handshake rejects a worker from a different build.

use serde::{Deserialize, Serialize};

/// Bumped whenever a message below changes shape or meaning.
pub const PROTOCOL_VERSION: u32 = 1;

/// Identifies the build on both sides of the handshake.
pub(crate) fn build_id() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

// Worker to server.
pub(crate) const KIND_HELLO: u8 = 1;
pub(crate) const KIND_STARTED: u8 = 2;
pub(crate) const KIND_DONE: u8 = 3;
pub(crate) const KIND_REFUSED: u8 = 4;
pub(crate) const KIND_DROPPED: u8 = 5;
// Server to worker.
pub(crate) const KIND_JOB: u8 = 16;
pub(crate) const KIND_CANCEL: u8 = 17;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Hello {
    pub protocol_version: u32,
    pub build_id: String,
    pub pid: u32,
}

/// `Started`, `Dropped` and `Cancel` carry only the job id.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct JobRef {
    pub job_id: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Done {
    pub job_id: u64,
    pub meta: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Refused {
    pub job_id: u64,
    /// One of this crate's reason codes, or `None` for a failure no client
    /// acts on.
    pub reason: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct JobHeader {
    pub job_id: u64,
    pub spec: JobSpec,
}

/// The work a job asks for. Its inputs travel as the frame's blobs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JobSpec {
    /// Length and BLAKE3 digest of one input.
    Digest,
}

impl JobSpec {
    /// Stable bytes that distinguish one kind of work from another in the
    /// poison memo.
    pub(crate) fn memo_tag(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
}
