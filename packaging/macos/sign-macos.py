"""Sign a macOS bundle and its disk image on an ephemeral CI runner."""

import base64
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import secrets
import shlex
import shutil
import subprocess
import sys
import tempfile
import uuid

TEAM = "C66DYXXZXU"
ORG = "Scryer Media LLC"
PRODUCT = "scryer"
APP = Path("dist/app") / (PRODUCT.capitalize() + ".app")
TOOLS = Path("packaging/macos")


def run(*args, data=None):
    # Avoid exceptions containing argv (including the import password).
    result = subprocess.run(args, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode:
        if args[0] in ("codesign", "spctl", "xcrun") and args[1] != "notarytool":
            print(result.stderr.decode(errors="replace")[:1500], file=sys.stderr)
        raise SystemExit(f"{args[0]} {args[1]} failed ({result.returncode})")
    return result.stdout


def check_subject(subject):
    expected = {
        "UID": TEAM, "OU": TEAM, "O": ORG, "C": "US",
        "CN": f"Developer ID Application: {ORG} ({TEAM})",
    }
    fields = subject.removeprefix("subject=").strip().split(",")
    if sorted(fields) != sorted(f"{k}={v}" for k, v in expected.items()):
        raise SystemExit("Unexpected Developer ID subject or extra personal fields")


def identity(chain):
    label = f"Developer ID Application: {ORG} ({TEAM})"
    valid = run("security", "find-identity", "-v", "-p", "codesigning", chain).decode()
    matches = re.findall(r'^\s*\d+\) ([A-F0-9]{40}) "([^"]+)"', valid, re.M)
    if len(matches) != 1 or matches[0][1] != label:
        raise SystemExit("Expected exactly one valid organization Developer ID Application identity")
    fingerprint = matches[0][0]
    pem = run("security", "find-certificate", "-c", label, "-p", chain)
    der = run("openssl", "x509", "-outform", "DER", data=pem)
    if hashlib.sha1(der).hexdigest().upper() != fingerprint:
        raise SystemExit("Certificate fingerprint mismatch")
    run("openssl", "x509", "-noout", "-checkend", "0", data=pem)
    subject = run("openssl", "x509", "-noout", "-subject", "-nameopt", "RFC2253", data=pem).decode().splitlines()[0]
    check_subject(subject)
    details = run("openssl", "x509", "-text", "-noout", data=pem)
    if b"@" in details or b"Subject Alternative Name" in details:
        raise SystemExit("Unexpected certificate contact information")
    return fingerprint


def privacy(app):
    for path in app.rglob("*"):
        if path.is_symlink() or path.suffix.lower() in {".key", ".pem", ".p8", ".p12", ".pfx"}:
            raise SystemExit("Unexpected link or credential file in app")
        if not path.is_file():
            continue
        if not path.stat().st_size:
            continue
        executable = path.parent.name == "MacOS"
        kind = "executable" if executable else "resource"
        # Scan across buffer boundaries without copying a whole executable.
        with path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
            linuxbrew = Path("/home") / "linuxbrew" / ".linuxbrew"
            prefix = os.fsencode(linuxbrew) + b"/"
            for match in re.finditer(rb"(?:/Users|/home)/(?!runner/|Shared/)[\w.-]+/", data):
                # application-updater embeds this system installation prefix.
                if executable and data[match.start():match.start() + len(prefix)] == prefix:
                    print("Found the updater Linuxbrew installation prefix", flush=True)
                    continue
                # An x86_64 build compares that prefix as two overlapping
                # 16-byte constants, its first and its last 16 bytes, kept
                # side by side.
                start = match.start()
                head, tail = prefix[:16], prefix[-16:]
                if executable and data[start:start + 16] == head and tail in (
                        data[max(start - 16, 0):start], data[start + 16:start + 32]):
                    print("Found the updater Linuxbrew installation prefix, split", flush=True)
                    continue
                raise SystemExit(f"Possible home path in {kind} (value suppressed)")
            if re.search(rb"-----BEGIN (?:[A-Z]+ )?PRIVATE KEY-----\s+[A-Za-z0-9+/]{32}", data):
                raise SystemExit(f"Possible private key in {kind} (value suppressed)")
            if path.suffix == ".plist" and re.search(rb"[\w.+-]+@[\w.-]+\.\w+", data):
                raise SystemExit("Possible email address in property list (value suppressed)")


def notarize(dmg, auth):
    tool = ["xcrun", "notarytool"]
    response = subprocess.run([*tool, "submit", dmg, *auth, "--wait", "--timeout", "45m",
                               "--output-format", "json"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if not response.stdout:
        raise SystemExit("Notary submission failed before a response was available")
    result = json.loads(response.stdout)
    submission = str(uuid.UUID(result["id"]))
    print(f"Apple submission {submission}", flush=True)
    if response.returncode or result.get("status") != "Accepted":
        log = json.loads(run(*tool, "log", submission, *auth))
        for issue in (log.get("issues") or [])[:20]:
            print("Apple issue", issue.get("code"), issue.get("severity"), issue.get("docUrl"))
        raise SystemExit("Apple did not accept the disk image")
    print("Apple accepted the disk image", flush=True)


def package(chain, fingerprint, auth, portable, dmg):
    print("Scanning application for private data.", flush=True)
    privacy(APP)
    print("Privacy checks passed. Signing executables and bundle.", flush=True)
    server = APP / "Contents/MacOS" / PRODUCT
    tray = server.with_name(PRODUCT + "-tray")
    sign = ["codesign", "--keychain", chain, "--sign", fingerprint, "--force", "--timestamp"]
    binary = [*sign, "--options", "runtime", "--identifier", f"media.{PRODUCT}.app"]
    run(*binary, "--entitlements", TOOLS / "server-entitlements.plist", server)
    run(*binary, tray)
    run(*binary, APP)
    run("codesign", "--verify", "--deep", "--strict", APP)
    # Ship the exact server Apple scans inside the DMG, including its timestamp.
    shutil.copyfile(server, portable)
    run("codesign", "--verify", "--strict", portable)
    print("Bundle and server signatures verified. Building disk image.", flush=True)
    run(TOOLS / "build-dmg.sh", "--app", APP, "--output", dmg)
    run(*sign, dmg)
    run("codesign", "--verify", dmg)
    print("Disk image signature verified. Submitting to Apple and waiting for notarization.", flush=True)
    notarize(dmg, auth)
    for item in (dmg, APP):
        run("xcrun", "stapler", "staple", item)
        run("xcrun", "stapler", "validate", item)
    print("Both tickets stapled and validated. Checking Gatekeeper.", flush=True)
    run("spctl", "--assess", "--type", "open", "--context", "context:primary-signature", dmg)
    run("spctl", "--assess", "--type", "execute", APP)
    run("codesign", "--verify", "--deep", "--strict", APP)
    print("Stapling, signatures and Gatekeeper checks passed")


def main(directory):
    names = ["SIGNING_CERT_P12", "SIGNING_CERT_PASSWORD", "NOTARY_KEY", "NOTARY_KEY_ID", "NOTARY_ISSUER"]
    values = [os.environ.pop("APPLE_" + name, "") for name in names]
    if not all(values):
        raise SystemExit("All five Apple signing and notarization secrets are required")
    p12, password, key, key_id, issuer = values
    cert = directory / "identity.p12"
    private = directory / "AuthKey.p8"
    cert.write_bytes(base64.b64decode(p12))
    private.write_bytes(base64.b64decode(key))
    auth = ["--key", private, "--key-id", key_id, "--issuer", issuer]
    chain = directory / "build.keychain-db"
    token = secrets.token_hex(32)
    original = shlex.split(run("security", "list-keychains", "-d", "user").decode())
    run("security", "create-keychain", "-p", token, chain)
    try:
        run("security", "list-keychains", "-d", "user", "-s", chain, *original)
        run("security", "unlock-keychain", "-p", token, chain)
        run("security", "import", cert, "-k", chain, "-P", password, "-T", "/usr/bin/codesign")
        run("security", "set-key-partition-list", "-S", "apple-tool:,apple:", "-s", "-k", token, chain)
        fingerprint = identity(chain)
        run("xcrun", "notarytool", "history", *auth, "--output-format", "json")
        print("Developer ID and notary authentication verified", flush=True)
        if sys.argv[1:] != ["credentials"]:
            portable, dmg = map(Path, sys.argv[1:])
            package(chain, fingerprint, auth, portable, dmg)
    finally:
        try:
            run("security", "list-keychains", "-d", "user", "-s", *original)
        finally:
            run("security", "delete-keychain", chain)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as scratch:
        main(Path(scratch))
