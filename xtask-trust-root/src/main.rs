//! Fetches the Sigstore trust root Scryer embeds and writes it with its receipt.
//!
//! Kept free of Scryer's own crates: `scryer-application` embeds these files at
//! compile time, so whatever fetches them must build in a fresh clone first.

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use chrono::{DateTime, Utc};
use rustls_pki_types::CertificateDer;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use toml::Value as TomlValue;
use x509_cert::{Certificate, der::Decode};
use xtask_support::{TaskContext, ok, run_capture, step, trust_root};

const FETCH_TIMEOUT: Duration = Duration::from_mins(2);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SigstoreTrustRootProvenance {
    schema_version: u32,
    source: String,
    target: String,
    sha256: String,
    retrieved_at: String,
    sigstore_version: String,
    source_commit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    github_repository: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    github_workflow_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    github_run_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrustedRootDocument {
    media_type: String,
    certificate_authorities: Vec<CertificateAuthority>,
    timestamp_authorities: Vec<CertificateAuthority>,
    tlogs: Vec<TrustedLog>,
    ctlogs: Vec<TrustedLog>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CertificateAuthority {
    cert_chain: CertificateChain,
    valid_for: TimeRange,
}

#[derive(Debug, Deserialize)]
struct CertificateChain {
    certificates: Vec<RootCertificate>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RootCertificate {
    raw_bytes: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrustedLog {
    log_id: LogId,
    public_key: PublicKey,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogId {
    key_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PublicKey {
    raw_bytes: String,
    valid_for: TimeRange,
}

#[derive(Debug, Deserialize)]
struct TimeRange {
    start: String,
    #[serde(default)]
    end: Option<String>,
}

fn decode_trust_base64(value: &str, label: &str) -> Result<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(value)
        .with_context(|| format!("failed to decode Sigstore {label}"))
}

fn validate_time_range(range: &TimeRange, label: &str) -> Result<()> {
    let start = DateTime::parse_from_rfc3339(&range.start)
        .with_context(|| format!("invalid Sigstore {label} validity start"))?;
    if let Some(end) = range.end.as_deref() {
        let end = DateTime::parse_from_rfc3339(end)
            .with_context(|| format!("invalid Sigstore {label} validity end"))?;
        if end < start {
            bail!("Sigstore {label} validity ends before it starts");
        }
    }
    Ok(())
}

fn validate_trusted_logs(logs: &[TrustedLog], label: &str) -> Result<()> {
    if logs.is_empty() {
        bail!("Sigstore {label} trust root is empty");
    }
    let mut key_ids = BTreeSet::new();
    for log in logs {
        let key_id = decode_trust_base64(&log.log_id.key_id, &format!("{label} log ID"))?;
        if key_id.is_empty() {
            bail!("Sigstore {label} log ID is empty");
        }
        if !key_ids.insert(key_id) {
            bail!("Sigstore trust root contains a duplicate {label} log ID");
        }
        let key_der =
            decode_trust_base64(&log.public_key.raw_bytes, &format!("{label} public key"))?;
        validate_public_key(&key_der)
            .with_context(|| format!("failed to parse Sigstore {label} public key"))?;
        validate_time_range(&log.public_key.valid_for, &format!("{label} public key"))?;
    }
    Ok(())
}

/// A log key must be a SubjectPublicKeyInfo of a type the verifier can use:
/// ECDSA, RSA or Ed25519.
fn validate_public_key(key_der: &[u8]) -> Result<()> {
    const SUPPORTED_KEY_ALGORITHMS: [&str; 3] = [
        "1.2.840.10045.2.1",    // id-ecPublicKey
        "1.2.840.113549.1.1.1", // rsaEncryption
        "1.3.101.112",          // id-Ed25519
    ];
    let spki = x509_cert::spki::SubjectPublicKeyInfoOwned::from_der(key_der)
        .map_err(|error| anyhow!("not a SubjectPublicKeyInfo: {error}"))?;
    let algorithm = spki.algorithm.oid.to_string();
    if !SUPPORTED_KEY_ALGORITHMS.contains(&algorithm.as_str()) {
        bail!("unsupported public key algorithm {algorithm}");
    }
    Ok(())
}

fn validate_certificate_authorities(
    authorities: &[CertificateAuthority],
    label: &str,
) -> Result<()> {
    if authorities.is_empty() {
        bail!("Sigstore {label} trust root is empty");
    }
    for (authority_index, authority) in authorities.iter().enumerate() {
        validate_time_range(
            &authority.valid_for,
            &format!("{label} authority {authority_index}"),
        )?;
        let mut certificate_ders = Vec::new();
        for (certificate_index, certificate) in authority.cert_chain.certificates.iter().enumerate()
        {
            let der = decode_trust_base64(
                &certificate.raw_bytes,
                &format!("{label} authority {authority_index} certificate {certificate_index}"),
            )?;
            Certificate::from_der(&der).with_context(|| {
                format!(
                    "failed to parse Sigstore {label} authority {authority_index} certificate {certificate_index}"
                )
            })?;
            certificate_ders.push(der);
        }
        let anchor_der = certificate_ders.last().ok_or_else(|| {
            anyhow!("Sigstore {label} authority {authority_index} has an empty certificate chain")
        })?;
        webpki::anchor_from_trusted_cert(&CertificateDer::from(anchor_der.as_slice()))
            .with_context(|| {
                format!("failed to parse Sigstore {label} authority {authority_index} anchor")
            })?;
    }
    Ok(())
}

fn validate_runtime_sigstore_trust_root_document(raw: &[u8]) -> Result<()> {
    let root: TrustedRootDocument = serde_json::from_slice(raw)
        .context("failed to parse materialized Sigstore trusted_root.json")?;
    if !root
        .media_type
        .starts_with("application/vnd.dev.sigstore.trustedroot")
    {
        bail!(
            "unsupported Sigstore trusted-root media type '{}'",
            root.media_type
        );
    }
    validate_trusted_logs(&root.tlogs, "Rekor")?;
    validate_trusted_logs(&root.ctlogs, "CT")?;
    validate_certificate_authorities(&root.certificate_authorities, "Fulcio")?;
    validate_certificate_authorities(&root.timestamp_authorities, "timestamp-authority")?;
    Ok(())
}

fn resolved_cargo_package_version(ctx: &TaskContext, package_name: &str) -> Result<String> {
    let lock_path = ctx.path("Cargo.lock");
    let lock: TomlValue = toml::from_str(
        &fs::read_to_string(&lock_path)
            .with_context(|| format!("failed to read {}", lock_path.display()))?,
    )
    .with_context(|| format!("failed to parse {}", lock_path.display()))?;
    let versions = lock
        .get("package")
        .and_then(TomlValue::as_array)
        .into_iter()
        .flatten()
        .filter(|package| package.get("name").and_then(TomlValue::as_str) == Some(package_name))
        .filter_map(|package| package.get("version").and_then(TomlValue::as_str))
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    if versions.len() != 1 {
        bail!(
            "expected exactly one resolved {package_name} version in {}, found {:?}",
            lock_path.display(),
            versions
        );
    }
    Ok(versions.into_iter().next().expect("one version checked"))
}

/// The checkout to write into. Passed by the caller, because a build cache can
/// carry another worktree's compile-time root.
fn repo_root_argument() -> Result<PathBuf> {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(flag), Some(root), None) if flag == "--repo-root" => Ok(PathBuf::from(root)),
        _ => bail!("usage: xtask-trust-root --repo-root <checkout>"),
    }
}

fn main() -> Result<()> {
    let ctx = TaskContext::with_repo_root(repo_root_argument()?);
    step("Materializing TUF-verified Sigstore trust root");

    // artifact-trust verifies and refreshes on Tokio, and reaches the network
    // through a rustls client that expects the process to have picked its
    // crypto provider.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let root_bytes = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to build Sigstore verification runtime")?
        .block_on(async {
            tokio::time::timeout(
                FETCH_TIMEOUT,
                artifact_trust::refresh_sigstore_trusted_root(),
            )
            .await
        })
        .map_err(|_| {
            anyhow!(
                "timed out after {} seconds loading the Sigstore trust root",
                FETCH_TIMEOUT.as_secs()
            )
        })?
        .map_err(|error| anyhow!("failed to load Sigstore trust root: {error}"))?;
    validate_runtime_sigstore_trust_root_document(&root_bytes)?;

    let sha256 = trust_root::sha256_hex(&root_bytes);
    let mut rev_parse = ctx.command_in("git", &ctx.repo_root);
    rev_parse.args(["rev-parse", "HEAD"]);
    let provenance = SigstoreTrustRootProvenance {
        schema_version: trust_root::PROVENANCE_SCHEMA_VERSION,
        source: trust_root::SOURCE.to_string(),
        target: trust_root::TARGET.to_string(),
        sha256: sha256.clone(),
        retrieved_at: Utc::now().to_rfc3339(),
        sigstore_version: format!(
            "artifact-trust {}",
            resolved_cargo_package_version(&ctx, "artifact-trust")?
        ),
        source_commit: run_capture(&mut rev_parse)?.trim().to_string(),
        github_repository: std::env::var("GITHUB_REPOSITORY").ok(),
        github_workflow_ref: std::env::var("GITHUB_WORKFLOW_REF").ok(),
        github_run_id: std::env::var("GITHUB_RUN_ID").ok(),
    };

    publish(
        &ctx.path(trust_root::DIRECTORY),
        &root_bytes,
        (serde_json::to_string_pretty(&provenance)? + "\n").as_bytes(),
    )?;
    ok(format!("Materialized Sigstore trust root sha256:{sha256}"));
    Ok(())
}

/// Swaps in a directory that holds the root and its receipt and nothing else.
/// Both files are written and checked beside it first, so a failure leaves the
/// previous pair whole.
fn publish(output_dir: &Path, root: &[u8], provenance: &[u8]) -> Result<()> {
    let parent = output_dir
        .parent()
        .ok_or_else(|| anyhow!("trust root output has no parent: {}", output_dir.display()))?;
    fs::create_dir_all(parent)?;
    let staging = tempfile::Builder::new()
        .prefix(".trust-root-materializing-")
        .tempdir_in(parent)
        .context("failed to create trust root staging directory")?;
    let staged = staging.path().join("staged");
    fs::create_dir(&staged)?;
    fs::write(staged.join(trust_root::ROOT_FILENAME), root)
        .context("failed to write the Sigstore trust root")?;
    fs::write(staged.join(trust_root::PROVENANCE_FILENAME), provenance)
        .context("failed to write the Sigstore trust root receipt")?;
    trust_root::verified_digest(&staged)?;

    let previous = staging.path().join("previous");
    let had_previous = output_dir.exists();
    if had_previous {
        fs::rename(output_dir, &previous)
            .with_context(|| format!("failed to set aside {}", output_dir.display()))?;
    }
    if let Err(activate_error) = fs::rename(&staged, output_dir) {
        if had_previous && let Err(restore_error) = fs::rename(&previous, output_dir) {
            bail!(
                "failed to activate the trust root ({activate_error}) and failed to restore the previous one ({restore_error})"
            );
        }
        return Err(activate_error)
            .with_context(|| format!("failed to activate {}", output_dir.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn materialized_root() -> Vec<u8> {
        fs::read(
            TaskContext::new()
                .path(trust_root::DIRECTORY)
                .join(trust_root::ROOT_FILENAME),
        )
        .expect("read materialized Sigstore trust root")
    }

    fn receipt(root: &[u8]) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "schemaVersion": trust_root::PROVENANCE_SCHEMA_VERSION,
            "source": trust_root::SOURCE,
            "target": trust_root::TARGET,
            "sha256": trust_root::sha256_hex(root),
        }))
        .unwrap()
    }

    #[test]
    fn materialized_trust_root_matches_runtime_requirements() {
        validate_runtime_sigstore_trust_root_document(&materialized_root())
            .expect("materialized root should satisfy runtime requirements");
    }

    #[test]
    fn trust_root_rejects_missing_ct_and_timestamp_material() {
        let root = materialized_root();
        for field in ["ctlogs", "timestampAuthorities"] {
            let mut document: serde_json::Value = serde_json::from_slice(&root).unwrap();
            document[field] = serde_json::Value::Array(Vec::new());
            let error = validate_runtime_sigstore_trust_root_document(
                &serde_json::to_vec(&document).unwrap(),
            )
            .unwrap_err();
            assert!(
                error.to_string().contains("trust root is empty"),
                "unexpected error for {field}: {error:#}"
            );
        }
    }

    #[test]
    fn sigstore_provenance_uses_the_resolved_lockfile_version() {
        resolved_cargo_package_version(&TaskContext::new(), "artifact-trust")
            .expect("resolve artifact-trust from Cargo.lock");
    }

    #[test]
    fn publish_replaces_the_directory_with_the_verified_pair() {
        let temp = tempfile::tempdir().unwrap();
        let output = temp.path().join("builtins");
        fs::create_dir(&output).unwrap();
        fs::write(output.join("newznab_indexer.wasm.zst"), b"stale").unwrap();

        publish(&output, b"root", &receipt(b"root")).unwrap();

        let mut names = fs::read_dir(&output)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(
            names,
            [trust_root::ROOT_FILENAME, trust_root::PROVENANCE_FILENAME]
        );
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[test]
    fn publish_keeps_the_previous_pair_when_the_receipt_does_not_match() {
        let temp = tempfile::tempdir().unwrap();
        let output = temp.path().join("builtins");
        publish(&output, b"root", &receipt(b"root")).unwrap();

        publish(&output, b"other", &receipt(b"root")).unwrap_err();

        assert_eq!(
            fs::read(output.join(trust_root::ROOT_FILENAME)).unwrap(),
            b"root"
        );
    }
}
