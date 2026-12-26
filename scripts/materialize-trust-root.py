#!/usr/bin/env python3
"""Fetch and verify the Sigstore trust root that Scryer embeds.

This tool intentionally has no Python package dependencies. CI installs cosign
explicitly, which keeps the provenance path independent of Cargo and makes
every downloaded input visible in the workflow log.
"""

from __future__ import annotations

import argparse
import atexit
import base64
from datetime import datetime, timezone
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from urllib.parse import urlparse
from pathlib import Path
from typing import Any


SIGSTORE_TUF_SOURCE = "https://tuf-repo-cdn.sigstore.dev"
SIGSTORE_TUF_TARGET = "trusted_root.json"
SIGSTORE_TRUST_ROOT_MEDIA_TYPE = (
    "application/vnd.dev.sigstore.trustedroot+json;version=0.1"
)
SIGSTORE_TRUST_ROOT_FILENAME = "sigstore-trusted-root.json"
SIGSTORE_TRUST_ROOT_PROVENANCE_FILENAME = (
    "sigstore-trusted-root.provenance.json"
)
SIGSTORE_TRUST_ROOT_TIMEOUT = "120s"
COSIGN = os.environ.get("SCRYER_COSIGN", "cosign")


def fail(message: str) -> None:
    raise RuntimeError(message)


def run(*args: str, cwd: Path | None = None) -> str:
    completed = subprocess.run(
        args,
        cwd=cwd,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if completed.returncode:
        fail(f"command failed ({' '.join(args)}):\n{completed.stdout}")
    return completed.stdout


def cosign_version() -> str:
    try:
        version = json.loads(run(COSIGN, "version", "--json"))
    except json.JSONDecodeError as error:
        fail(f"cosign returned malformed version metadata: {error}")
    git_version = version.get("gitVersion")
    if not isinstance(git_version, str) or not git_version.strip():
        fail("cosign version metadata is missing gitVersion")
    return f"cosign {git_version.strip()}"


def current_head_commit(repo_root: Path) -> str:
    commit = os.environ.get("GITHUB_SHA") or run(
        "git", "rev-parse", "HEAD", cwd=repo_root
    ).strip()
    if not re.fullmatch(r"[0-9a-fA-F]{40,64}", commit):
        fail("source commit is not a valid Git object ID")
    return commit.lower()


def decode_trust_root_base64(value: Any, label: str) -> bytes:
    if not isinstance(value, str) or not value:
        fail(f"Sigstore {label} must be non-empty base64")
    try:
        return base64.b64decode(value, validate=True)
    except ValueError as error:
        fail(f"Sigstore {label} is invalid base64: {error}")
    raise AssertionError("unreachable")


def validate_trust_time_range(value: Any, label: str) -> None:
    if not isinstance(value, dict) or not isinstance(value.get("start"), str):
        fail(f"Sigstore {label} has no validity start")
    end_raw = value.get("end")
    if end_raw is not None and not isinstance(end_raw, str):
        fail(f"Sigstore {label} validity end must be an RFC 3339 timestamp")
    try:
        start_raw = value["start"]
        if "T" not in start_raw or (end_raw is not None and "T" not in end_raw):
            raise ValueError("timestamp must contain a date/time separator")
        start = datetime.fromisoformat(start_raw.replace("Z", "+00:00"))
        end = (
            datetime.fromisoformat(end_raw.replace("Z", "+00:00"))
            if isinstance(end_raw, str)
            else None
        )
    except ValueError as error:
        fail(f"Sigstore {label} has an invalid validity timestamp: {error}")
    if start.utcoffset() is None or (end is not None and end.utcoffset() is None):
        fail(f"Sigstore {label} validity timestamp must include a UTC offset")
    if end is not None and end < start:
        fail(f"Sigstore {label} validity ends before it starts")


def validate_der_with_openssl(
    der: bytes, kind: str, label: str, temp_dir: Path, index: int
) -> None:
    path = temp_dir / f"trust-material-{index}.der"
    path.write_bytes(der)
    try:
        if kind == "public-key":
            run(
                "openssl",
                "pkey",
                "-pubin",
                "-inform",
                "DER",
                "-in",
                str(path),
                "-noout",
            )
        elif kind == "certificate":
            run(
                "openssl",
                "x509",
                "-inform",
                "DER",
                "-in",
                str(path),
                "-noout",
            )
        else:
            raise AssertionError(f"unsupported DER validation kind: {kind}")
    except RuntimeError as error:
        fail(f"failed to parse Sigstore {label}: {error}")
    finally:
        path.unlink(missing_ok=True)


def validate_trusted_logs(
    root: dict[str, Any], field: str, label: str, temp_dir: Path, index: int
) -> int:
    logs = root.get(field)
    if not isinstance(logs, list) or not logs:
        fail(f"Sigstore trusted root has no {field}")
    key_ids: set[bytes] = set()
    for log in logs:
        if not isinstance(log, dict):
            fail(f"Sigstore {label} log must be an object")
        log_id = log.get("logId")
        public_key = log.get("publicKey")
        if not isinstance(log_id, dict) or not isinstance(public_key, dict):
            fail(f"Sigstore {label} log is missing its ID or public key")
        key_id = decode_trust_root_base64(log_id.get("keyId"), f"{label} log ID")
        if not key_id:
            fail(f"Sigstore {label} log ID is empty")
        if key_id in key_ids:
            fail(f"Sigstore trusted root contains a duplicate {label} log ID")
        key_ids.add(key_id)
        key_der = decode_trust_root_base64(
            public_key.get("rawBytes"), f"{label} public key"
        )
        validate_der_with_openssl(
            key_der, "public-key", f"{label} public key", temp_dir, index
        )
        index += 1
        validate_trust_time_range(
            public_key.get("validFor"), f"{label} public key"
        )
    return index


def validate_certificate_authorities(
    root: dict[str, Any], field: str, label: str, temp_dir: Path, index: int
) -> int:
    authorities = root.get(field)
    if not isinstance(authorities, list) or not authorities:
        fail(f"Sigstore trusted root has no {field}")
    for authority_index, authority in enumerate(authorities):
        if not isinstance(authority, dict):
            fail(f"Sigstore {label} authority must be an object")
        validate_trust_time_range(
            authority.get("validFor"),
            f"{label} authority {authority_index}",
        )
        chain = authority.get("certChain")
        certificates = chain.get("certificates") if isinstance(chain, dict) else None
        if not isinstance(certificates, list) or not certificates:
            fail(
                f"Sigstore {label} authority {authority_index} has an empty certificate chain"
            )
        for certificate_index, certificate in enumerate(certificates):
            if not isinstance(certificate, dict):
                fail(
                    f"Sigstore {label} authority {authority_index} certificate "
                    f"{certificate_index} must be an object"
                )
            certificate_der = decode_trust_root_base64(
                certificate.get("rawBytes"),
                f"{label} authority {authority_index} certificate {certificate_index}",
            )
            validate_der_with_openssl(
                certificate_der,
                "certificate",
                f"{label} authority {authority_index} certificate {certificate_index}",
                temp_dir,
                index,
            )
            index += 1
    return index


def validate_runtime_trust_root(root: dict[str, Any]) -> None:
    if root.get("mediaType") != SIGSTORE_TRUST_ROOT_MEDIA_TYPE:
        fail("Sigstore trusted root has an unsupported media type")
    with tempfile.TemporaryDirectory(prefix="scryer-trust-validation-") as temporary:
        temp_dir = Path(temporary)
        index = validate_trusted_logs(root, "tlogs", "Rekor", temp_dir, 0)
        index = validate_trusted_logs(root, "ctlogs", "CT", temp_dir, index)
        index = validate_certificate_authorities(
            root,
            "certificateAuthorities",
            "Fulcio",
            temp_dir,
            index,
        )
        validate_certificate_authorities(
            root,
            "timestampAuthorities",
            "timestamp-authority",
            temp_dir,
            index,
        )


def materialize_sigstore_trust_root(
    repo_root: Path, output_dir: Path
) -> Path:
    trust_root_path = output_dir / SIGSTORE_TRUST_ROOT_FILENAME
    run(
        COSIGN,
        "--timeout",
        SIGSTORE_TRUST_ROOT_TIMEOUT,
        "initialize",
    )
    tuf_host = urlparse(SIGSTORE_TUF_SOURCE).hostname
    if not tuf_host:
        fail(f"Sigstore TUF source has no host: {SIGSTORE_TUF_SOURCE}")
    root_cache = Path.home() / ".sigstore/root"
    verified_targets = (
        root_cache / tuf_host / "targets" / SIGSTORE_TUF_TARGET,
        root_cache / "targets" / SIGSTORE_TUF_TARGET,
    )
    verified_target = next(
        (path for path in verified_targets if path.is_file()), None
    )
    if verified_target is None:
        searched = ", ".join(str(path) for path in verified_targets)
        fail(
            "cosign initialize did not materialize the TUF-verified "
            f"{SIGSTORE_TUF_TARGET} target (searched: {searched})"
        )
    shutil.copyfile(verified_target, trust_root_path)
    root_bytes = trust_root_path.read_bytes()
    try:
        root = json.loads(root_bytes)
    except json.JSONDecodeError as error:
        fail(f"Sigstore trusted root is invalid JSON: {error}")
    if not isinstance(root, dict):
        fail("Sigstore trusted root must be a JSON object")
    validate_runtime_trust_root(root)

    sha256 = hashlib.sha256(root_bytes).hexdigest()
    receipt: dict[str, Any] = {
        "schemaVersion": 1,
        "source": SIGSTORE_TUF_SOURCE,
        "target": SIGSTORE_TUF_TARGET,
        "sha256": sha256,
        "retrievedAt": datetime.now(timezone.utc).isoformat(),
        "sigstoreVersion": cosign_version(),
        "sourceCommit": current_head_commit(repo_root),
    }
    for field, environment_name in (
        ("githubRepository", "GITHUB_REPOSITORY"),
        ("githubWorkflowRef", "GITHUB_WORKFLOW_REF"),
        ("githubRunId", "GITHUB_RUN_ID"),
    ):
        value = os.environ.get(environment_name)
        if value:
            receipt[field] = value

    receipt_path = output_dir / SIGSTORE_TRUST_ROOT_PROVENANCE_FILENAME
    receipt_path.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n")
    parsed_receipt = json.loads(receipt_path.read_text())
    if parsed_receipt.get("sha256") != hashlib.sha256(
        trust_root_path.read_bytes()
    ).hexdigest():
        fail("Sigstore trust-root provenance digest mismatch")
    return trust_root_path


def publish_directory(staging_dir: Path, output_dir: Path) -> None:
    backup_dir = output_dir.parent / f".{output_dir.name}.previous-{os.getpid()}"
    if backup_dir.exists():
        fail(f"refusing to overwrite stale materialization backup {backup_dir}")
    had_previous = output_dir.exists()
    if had_previous:
        os.replace(output_dir, backup_dir)
    try:
        os.replace(staging_dir, output_dir)
    except OSError:
        if had_previous:
            os.replace(backup_dir, output_dir)
        raise
    if had_previous:
        shutil.rmtree(backup_dir)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo-root", type=Path, default=Path.cwd())
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()

    repo_root = args.repo_root.resolve()
    final_output_dir = (
        args.output or repo_root / "crates/scryer-plugins/builtins"
    ).resolve()
    final_output_dir.parent.mkdir(parents=True, exist_ok=True)
    staging_parent = Path(
        tempfile.mkdtemp(
            prefix=".trust-root-materializing-", dir=final_output_dir.parent
        )
    )
    atexit.register(shutil.rmtree, staging_parent, ignore_errors=True)
    output_dir = staging_parent / "builtins"
    output_dir.mkdir(parents=True)

    materialize_sigstore_trust_root(repo_root, output_dir)
    publish_directory(output_dir, final_output_dir)
    shutil.rmtree(staging_parent, ignore_errors=True)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, KeyError, ValueError) as error:
        print(f"trust-root materialization failed: {error}", file=sys.stderr)
        raise SystemExit(1)
