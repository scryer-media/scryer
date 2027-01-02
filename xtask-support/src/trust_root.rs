//! The Sigstore trust root `scryer-application` embeds at compile time.
//!
//! The two files are never committed. `xtask-trust-root` fetches them; this
//! module says where they live and whether the pair on disk is usable.

use crate::{TaskContext, ok, run_checked, step};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
// The receipt records the root's digest as SHA-256.
#[allow(clippy::disallowed_types)]
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

pub const DIRECTORY: &str = "crates/scryer-plugins/builtins";
pub const ROOT_FILENAME: &str = "sigstore-trusted-root.json";
pub const PROVENANCE_FILENAME: &str = "sigstore-trusted-root.provenance.json";
pub const SOURCE: &str = "https://tuf-repo-cdn.sigstore.dev";
pub const TARGET: &str = "trusted_root.json";
pub const PROVENANCE_SCHEMA_VERSION: u32 = 1;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Provenance {
    schema_version: u32,
    source: String,
    target: String,
    sha256: String,
}

#[allow(clippy::disallowed_types)]
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The SHA-256 of the root in `directory`, once its receipt vouches for it.
pub fn verified_digest(directory: &Path) -> Result<String> {
    let read = |name: &str| {
        let path = directory.join(name);
        fs::read(&path).with_context(|| format!("failed to read {}", path.display()))
    };
    let actual = sha256_hex(&read(ROOT_FILENAME)?);
    let receipt: Provenance = serde_json::from_slice(&read(PROVENANCE_FILENAME)?)
        .context("failed to parse Sigstore trust-root provenance receipt")?;
    if receipt.schema_version != PROVENANCE_SCHEMA_VERSION {
        bail!(
            "unsupported Sigstore trust-root provenance schema {}",
            receipt.schema_version
        );
    }
    if receipt.source != SOURCE {
        bail!(
            "unexpected Sigstore trust-root provenance source '{}'",
            receipt.source
        );
    }
    if receipt.target != TARGET {
        bail!(
            "unexpected Sigstore trust-root provenance target '{}'",
            receipt.target
        );
    }
    if receipt.sha256 != actual {
        bail!(
            "Sigstore trust-root provenance digest mismatch: expected {}, got {actual}",
            receipt.sha256
        );
    }
    Ok(actual)
}

/// Fetches a fresh root. A failed fetch is an error, never a reason to go on
/// with the root already on disk.
pub fn materialize(ctx: &TaskContext) -> Result<String> {
    let mut command = ctx.command_in("cargo", &ctx.repo_root);
    command
        .args(["run", "--locked", "-p", "xtask-trust-root", "--"])
        .arg("--repo-root")
        .arg(&ctx.repo_root);
    run_checked(&mut command).context("failed to materialize the Sigstore trust root")?;
    verified_digest(&ctx.path(DIRECTORY))
}

/// Makes sure the files are there before anything compiles `scryer-application`.
pub fn ensure(ctx: &TaskContext) -> Result<()> {
    if let Err(reason) = verified_digest(&ctx.path(DIRECTORY)) {
        step(format!("Sigstore trust root is not usable ({reason:#})"));
        materialize(ctx)?;
    }
    ok("Sigstore trust root is present");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_pair(directory: &Path, field: &str, value: serde_json::Value) {
        let mut receipt = serde_json::json!({
            "schemaVersion": PROVENANCE_SCHEMA_VERSION,
            "source": SOURCE,
            "target": TARGET,
            "sha256": sha256_hex(b"root"),
        });
        receipt[field] = value;
        fs::write(directory.join(ROOT_FILENAME), b"root").unwrap();
        fs::write(directory.join(PROVENANCE_FILENAME), receipt.to_string()).unwrap();
    }

    #[test]
    fn a_receipt_must_match_the_root_beside_it() {
        let temp = tempfile::tempdir().unwrap();
        verified_digest(temp.path()).unwrap_err();

        write_pair(temp.path(), "target", TARGET.into());
        assert_eq!(verified_digest(temp.path()).unwrap(), sha256_hex(b"root"));

        for (field, value) in [
            ("schemaVersion", 2.into()),
            ("source", "https://example.invalid".into()),
            ("target", "other.json".into()),
            ("sha256", "0".repeat(64).into()),
        ] {
            write_pair(temp.path(), field, value);
            assert!(verified_digest(temp.path()).is_err(), "{field}");
        }
    }
}
