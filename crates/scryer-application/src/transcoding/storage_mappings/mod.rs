//! Storage mappings: "this path prefix as Scryer sees it is the same storage
//! as this path prefix on that executor". An executor that mounts Scryer's
//! media storage can then read a job's source from its own mount instead of
//! over the link.
//!
//! An executor (a remote worker or an SSH host) holds an ordered list of
//! mappings. A source path is translated through the mapping with the
//! longest Scryer prefix that holds it, matched by whole path components
//! ([`path`] has the rules, including case). Nothing here reads or writes a
//! file on media storage except [`mapped_source`], which opens the source
//! read-only to take its content proof.
//!
//! The executor checks the file against the proof before it uses it, and
//! falls back to reading over the link when the file is missing or differs,
//! so a wrong mapping costs a fallback, never a wrong encode.

pub mod path;
pub mod refusal;

use scryer_disk::ContentSample;

use crate::transcoding::executors::ExecutorRef;
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

pub use path::{AbsolutePath, PathProblem, PathStyle};

/// The most mappings one executor may hold.
pub const MAX_MAPPINGS_PER_EXECUTOR: usize = 64;
/// The longest a mapping's path may be, in characters.
pub const MAX_PATH_CHARS: usize = 4096;
/// The longest a proof of a mapped source, which reads 2 MiB of it, is
/// waited for.
const PROOF_LIMIT: std::time::Duration = std::time::Duration::from_secs(60);

/// One mapping, as stored: both prefixes written in their own style, with no
/// trailing separator except on a bare root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageMapping {
    /// The prefix as Scryer sees it.
    pub scryer_prefix: String,
    /// The same storage as the executor sees it.
    pub host_prefix: String,
}

/// A mapping as an operator sent it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StorageMappingInput {
    pub scryer_prefix: String,
    pub host_prefix: String,
}

fn path_refusal(
    reason: refusal::StorageMappingReason,
    message: String,
    index: usize,
    side: refusal::MappingSide,
) -> AppError {
    AppError::validation_refused_with_facts(
        reason.code(),
        message,
        vec![
            RefusalFact::new(refusal::MAPPING_INDEX_FACT, index.to_string()),
            RefusalFact::new(refusal::SIDE_FACT, side.code()),
        ],
    )
}

fn checked_path(text: &str, index: usize, side: refusal::MappingSide) -> AppResult<AbsolutePath> {
    let text = text.trim();
    if text.is_empty() {
        return Err(path_refusal(
            refusal::StorageMappingReason::PathRequired,
            format!("Storage mapping {} needs a {side} path.", index + 1),
            index,
            side,
        ));
    }
    if text.chars().count() > MAX_PATH_CHARS {
        return Err(AppError::validation_refused_with_facts(
            refusal::StorageMappingReason::PathTooLong.code(),
            format!(
                "Storage mapping {}'s {side} path is longer than {MAX_PATH_CHARS} characters.",
                index + 1
            ),
            vec![
                RefusalFact::new(refusal::MAPPING_INDEX_FACT, index.to_string()),
                RefusalFact::new(refusal::SIDE_FACT, side.code()),
                RefusalFact::new(refusal::MAX_PATH_CHARS_FACT, MAX_PATH_CHARS.to_string()),
            ],
        ));
    }
    AbsolutePath::parse(text).map_err(|problem| match problem {
        PathProblem::Empty => path_refusal(
            refusal::StorageMappingReason::PathRequired,
            format!("Storage mapping {} needs a {side} path.", index + 1),
            index,
            side,
        ),
        PathProblem::NotAbsolute => path_refusal(
            refusal::StorageMappingReason::PathNotAbsolute,
            format!(
                "Storage mapping {}'s {side} path must be absolute.",
                index + 1
            ),
            index,
            side,
        ),
        PathProblem::Invalid => path_refusal(
            refusal::StorageMappingReason::PathInvalid,
            format!(
                "Storage mapping {}'s {side} path is not a path that can be mapped.",
                index + 1
            ),
            index,
            side,
        ),
    })
}

/// Check an executor's mappings as sent and write them in their stored form.
/// Refuses too many, an empty, overlong, relative or unusable path, and two
/// mappings with the same Scryer prefix.
pub fn checked_mappings(inputs: Vec<StorageMappingInput>) -> AppResult<Vec<StorageMapping>> {
    if inputs.len() > MAX_MAPPINGS_PER_EXECUTOR {
        return Err(AppError::validation_refused_with_facts(
            refusal::StorageMappingReason::TooMany.code(),
            format!("An executor holds at most {MAX_MAPPINGS_PER_EXECUTOR} storage mappings."),
            vec![RefusalFact::new(
                refusal::MAX_MAPPINGS_FACT,
                MAX_MAPPINGS_PER_EXECUTOR.to_string(),
            )],
        ));
    }
    let mut seen: Vec<AbsolutePath> = Vec::with_capacity(inputs.len());
    let mut out = Vec::with_capacity(inputs.len());
    for (index, input) in inputs.into_iter().enumerate() {
        let scryer = checked_path(&input.scryer_prefix, index, refusal::MappingSide::Scryer)?;
        let host = checked_path(&input.host_prefix, index, refusal::MappingSide::Host)?;
        if seen.iter().any(|earlier| earlier.same_as(&scryer)) {
            return Err(AppError::validation_refused_with_facts(
                refusal::StorageMappingReason::DuplicateScryerPrefix.code(),
                format!(
                    "Storage mapping {} maps a Scryer path another mapping already maps.",
                    index + 1
                ),
                vec![RefusalFact::new(
                    refusal::MAPPING_INDEX_FACT,
                    index.to_string(),
                )],
            ));
        }
        out.push(StorageMapping {
            scryer_prefix: scryer.render(),
            host_prefix: host.render(),
        });
        seen.push(scryer);
    }
    Ok(out)
}

/// The executor's path for `source`, Scryer's absolute path to a file:
/// through the mapping with the longest Scryer prefix that holds it, by whole
/// components. `None` when no mapping holds it, when `source` is not an
/// absolute path, or when a name below the prefix cannot be written on the
/// executor's side (a `:` or `\` in a name bound for Windows, say).
pub fn host_path_for(mappings: &[StorageMapping], source: &str) -> Option<String> {
    let source = AbsolutePath::parse(source).ok()?;
    let mut best: Option<(AbsolutePath, AbsolutePath)> = None;
    for mapping in mappings {
        let (Ok(scryer), Ok(host)) = (
            AbsolutePath::parse(&mapping.scryer_prefix),
            AbsolutePath::parse(&mapping.host_prefix),
        ) else {
            continue;
        };
        if source.starts_with(&scryer)
            && best
                .as_ref()
                .is_none_or(|(held, _)| scryer.depth() > held.depth())
        {
            best = Some((scryer, host));
        }
    }
    let (scryer, host) = best?;
    source.rebase(&scryer, &host).map(|path| path.render())
}

/// Why a pass gets no mapped source and reads over the link instead. Each
/// has a stable code ([`refusal::unavailable`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappedSourceUnavailable {
    /// No mapping of the executor holds the source, or its path cannot be
    /// written on the executor's side.
    NoMapping,
    /// Scryer could not open or read the source to take its proof: the
    /// failure's kind, `InvalidInput` for something that is not a regular
    /// file, `Interrupted` for a file that changed while it was read.
    SourceUnreadable(std::io::ErrorKind),
    /// The stored proof's digest is not 64 hex digits.
    ProofMalformed,
}

impl MappedSourceUnavailable {
    pub fn reason(self) -> refusal::unavailable::MappedSourceReason {
        match self {
            Self::NoMapping => refusal::unavailable::MappedSourceReason::NoMapping,
            Self::SourceUnreadable(_) => refusal::unavailable::MappedSourceReason::SourceUnreadable,
            Self::ProofMalformed => refusal::unavailable::MappedSourceReason::ProofMalformed,
        }
    }

    /// The stable code clients read.
    pub fn code(self) -> &'static str {
        self.reason().code()
    }
}

/// A pass's source as a file on the executor's own host, with the content
/// proof the executor checks before it uses the file. The proof is Scryer's
/// sampled content proof ([`scryer_disk::sample_reader`]): the size, how many
/// bytes were sampled, and the BLAKE3 of the first and last windows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MappedSource {
    /// The source's path as the executor sees it, in its own style.
    pub host_path: String,
    pub size_bytes: u64,
    pub sample_bytes: u64,
    /// The BLAKE3 digest, as the 32 bytes the link carries.
    pub sample_blake3: [u8; 32],
}

fn digest_bytes(hex: &str) -> Result<[u8; 32], MappedSourceUnavailable> {
    blake3::Hash::from_hex(hex.trim())
        .map(|hash| *hash.as_bytes())
        .map_err(|_| MappedSourceUnavailable::ProofMalformed)
}

/// Take the content proof of the file at `path` through the disk service's
/// one sampler: one open, a metadata read on the open handle before and
/// after the two window reads of [`scryer_disk::sample_reader`], and no
/// probe of the path. Anything but a regular file is refused, and a file
/// that changed while it was read gives no proof. Blocking.
fn take_proof(path: &std::path::Path) -> Result<ContentSample, MappedSourceUnavailable> {
    match crate::disk::Disk::process().take_sample_or_error_blocking(path) {
        Ok(Some(proof)) => Ok(proof),
        Ok(None) => Err(MappedSourceUnavailable::SourceUnreadable(
            std::io::ErrorKind::Interrupted,
        )),
        Err(error) => Err(MappedSourceUnavailable::SourceUnreadable(error.kind())),
    }
}

/// The mapped source for a pass that reads `scryer_path` on an executor with
/// `mappings`, or why it reads over the link instead.
///
/// `stored` is the content proof the catalog already holds for this exact
/// file, when the caller has one taken with [`scryer_disk::sample_reader`];
/// it is used as it is and the file is not opened. Otherwise the proof is
/// taken now, off the async runtime: one open, two metadata reads on the open
/// handle and two reads of at most 1 MiB, with no `stat` or `lstat` of the
/// path. The executor checks the proof against the file it opens, so a stale
/// stored proof costs a fallback to the link, not a wrong read.
///
/// Nothing on media storage is written.
pub async fn mapped_source(
    mappings: &[StorageMapping],
    scryer_path: &str,
    stored: Option<ContentSample>,
) -> Result<MappedSource, MappedSourceUnavailable> {
    let host_path =
        host_path_for(mappings, scryer_path).ok_or(MappedSourceUnavailable::NoMapping)?;
    let proof = match stored {
        Some(proof) => proof,
        None => {
            let path = std::path::PathBuf::from(scryer_path);
            tokio::task::spawn_blocking(move || take_proof(&path))
                .await
                .map_err(|_| {
                    MappedSourceUnavailable::SourceUnreadable(std::io::ErrorKind::Other)
                })??
        }
    };
    Ok(MappedSource {
        host_path,
        size_bytes: proof.size_bytes,
        sample_bytes: proof.sample_bytes,
        sample_blake3: digest_bytes(&proof.sample_blake3)?,
    })
}

/// The outcome of [`mapped_source`], waited for at most [`PROOF_LIMIT`]. Past
/// it the source is read over the link, so a share that hangs holds neither
/// the dispatcher nor a comparison.
pub(crate) async fn within_proof_limit(
    proof: impl Future<Output = Result<MappedSource, MappedSourceUnavailable>>,
) -> Result<MappedSource, MappedSourceUnavailable> {
    tokio::time::timeout(PROOF_LIMIT, proof)
        .await
        .unwrap_or(Err(MappedSourceUnavailable::SourceUnreadable(
            std::io::ErrorKind::TimedOut,
        )))
}

impl AppUseCase {
    /// Workers are managed under catalog settings, as the worker list is; an
    /// SSH host names a proxy configuration, which is a system setting, and
    /// the local ffmpeg runs on Scryer's own machine.
    pub(crate) async fn require_transcode_executor_admin(
        &self,
        actor: &User,
        executor: &ExecutorRef,
    ) -> AppResult<()> {
        let permission = match executor {
            ExecutorRef::Worker(_) => scryer_domain::AppPermission::ManageCatalogSettings,
            ExecutorRef::SshHost(_) | ExecutorRef::LocalFfmpeg => {
                scryer_domain::AppPermission::ManageSystemSettings
            }
        };
        self.require_app_permission(actor, permission).await
    }

    /// Refuse an executor that does not exist, with its own area's code.
    pub(super) async fn require_transcode_executor(&self, executor: &ExecutorRef) -> AppResult<()> {
        match executor {
            ExecutorRef::Worker(id) => {
                self.services
                    .config
                    .transcode_workers
                    .get(id)
                    .await?
                    .ok_or_else(|| crate::transcoding::workers::not_found(id))?;
            }
            ExecutorRef::SshHost(id) => {
                self.services
                    .config
                    .transcode_executors
                    .get_ssh_host(id)
                    .await?
                    .ok_or_else(|| crate::transcoding::ssh_hosts::not_found(id))?;
            }
            ExecutorRef::LocalFfmpeg => {
                return Err(crate::transcoding::local_ffmpeg::no_storage_mappings());
            }
        }
        Ok(())
    }

    /// An executor's storage mappings, in the order they were saved.
    pub async fn transcode_storage_mappings(
        &self,
        actor: &User,
        executor: &ExecutorRef,
    ) -> AppResult<Vec<StorageMapping>> {
        self.require_transcode_executor_admin(actor, executor)
            .await?;
        self.require_transcode_executor(executor).await?;
        self.transcode_storage_mappings_for(executor).await
    }

    /// An executor's storage mappings without an actor, for building a pass.
    pub async fn transcode_storage_mappings_for(
        &self,
        executor: &ExecutorRef,
    ) -> AppResult<Vec<StorageMapping>> {
        self.services
            .config
            .transcode_executors
            .storage_mappings(executor)
            .await
    }

    /// Replace all of an executor's storage mappings with `inputs`; an empty
    /// list removes them.
    pub async fn set_transcode_storage_mappings(
        &self,
        actor: &User,
        executor: &ExecutorRef,
        inputs: Vec<StorageMappingInput>,
    ) -> AppResult<Vec<StorageMapping>> {
        self.require_transcode_executor_admin(actor, executor)
            .await?;
        let mappings = checked_mappings(inputs)?;
        self.require_transcode_executor(executor).await?;
        // While the host turned transcoding off, a save may only remove
        // mappings: every one it keeps is already stored.
        if self.transcoding_disabled_by_environment() {
            let stored = self.transcode_storage_mappings_for(executor).await?;
            if !mappings.iter().all(|mapping| stored.contains(mapping)) {
                self.ensure_transcoding_allowed()?;
            }
        }
        self.services
            .config
            .transcode_executors
            .replace_storage_mappings(executor, mappings.clone())
            .await?;
        tracing::info!(
            executor_kind = executor.kind_str(),
            executor_id = executor.id(),
            mappings = mappings.len(),
            "saved transcode storage mappings"
        );
        Ok(mappings)
    }
}

#[cfg(test)]
mod tests;
