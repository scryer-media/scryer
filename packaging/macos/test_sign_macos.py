"""Offline signing policy tests. No keychain, network or operator data."""

import importlib.util
import io
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("sign_macos", Path(__file__).with_name("sign-macos.py"))
sign = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sign)


class SigningPolicy(unittest.TestCase):
    def test_organization_only(self):
        subject = (f"subject=UID={sign.TEAM},CN=Developer ID Application: {sign.ORG} ({sign.TEAM}),"
                   f"OU={sign.TEAM},O={sign.ORG},C=US")
        sign.check_subject(subject)
        for invalid in (subject.replace(sign.TEAM, "OTHERTEAM1"),
                        subject.replace(sign.ORG, "Other"),
                        subject + ",emailAddress=operator@example.invalid",
                        subject + ",GN=operator"):
            with self.assertRaises(SystemExit):
                sign.check_subject(invalid)

    def test_missing_credential_stops_before_import(self):
        with patch.dict(sign.os.environ, {}, clear=True), patch.object(sign, "run") as run:
            with self.assertRaises(SystemExit):
                sign.main(None)
            run.assert_not_called()

    def test_updater_prefix_does_not_exempt_other_home_paths(self):
        with tempfile.TemporaryDirectory() as directory:
            app = Path(directory)
            server = app / "MacOS" / sign.PRODUCT
            server.parent.mkdir()
            brew_home = Path("/home") / "linuxbrew"
            prefix = (brew_home / ".linuxbrew").as_posix().encode() + b"/"
            server.write_bytes(b"x" * (1024 * 1024 - 16) + prefix)
            sign.privacy(app)
            for other in (str(brew_home / "Documents").encode() + b"/", prefix[:-1] + b"-other/",
                          b"/Users/example/.linuxbrew/",
                          str(Path("/home") / "example" / "src").encode() + b"/"):
                server.write_bytes(prefix + b"\0" + other)
                with self.assertRaises(SystemExit):
                    sign.privacy(app)
            # The two overlapping 16-byte halves an x86_64 build compares.
            head, tail = prefix[:16], prefix[-16:]
            for split in (tail + head, head + tail):
                server.write_bytes(b"\0" + split + b"--upgrade-helper\0")
                sign.privacy(app)
            for other in (head + b"Documents/", tail + head + b"Documents/" + head,
                          b"brew/.linuxbrew-" + head):
                server.write_bytes(other)
                with self.assertRaises(SystemExit):
                    sign.privacy(app)
            server.write_bytes(b"")
            (app / "resource").write_bytes(prefix)
            with self.assertRaises(SystemExit):
                sign.privacy(app)

    def test_credential_files_and_embedded_data(self):
        with tempfile.TemporaryDirectory() as directory:
            app = Path(directory)
            (app / "server").write_bytes(b"safe binary")
            sign.privacy(app)
            for name, content in [
                ("key.p8", b""),
                ("key.p12", b""),
                ("Info.plist", b"operator@example.invalid"),
                ("binary", b"x" * (1024 * 1024 - 3) + str(Path("/Users") / "example" / "src" / "app").encode()),
                ("material", b"-----BEGIN PRIVATE KEY-----\n" + b"x" * 64),
            ]:
                path = app / name
                path.write_bytes(content)
                with self.assertRaises(SystemExit) as error:
                    sign.privacy(app)
                self.assertNotIn("example", str(error.exception))
                path.unlink()

    def test_notarization_requires_explicit_acceptance(self):
        submission = "00000000-0000-4000-8000-000000000001"
        for status, exitcode in [("Accepted", 0), ("Invalid", 0), ("In Progress", 1), ("Accepted", 1)]:
            response = json.dumps({"id": submission, "status": status}).encode()
            result = subprocess.CompletedProcess([], exitcode, stdout=response, stderr=b"")
            output = io.StringIO()
            with patch.object(subprocess, "run", return_value=result), \
                    patch.object(sign, "run", return_value=b'{"issues":[]}') as log, \
                    redirect_stdout(output):
                if status == "Accepted" and exitcode == 0:
                    sign.notarize("fixture.dmg", [])
                    log.assert_not_called()
                else:
                    with self.assertRaises(SystemExit):
                        sign.notarize("fixture.dmg", [])
                    log.assert_called_once_with("xcrun", "notarytool", "log", submission)
                self.assertIn(submission, output.getvalue())


if __name__ == "__main__":
    unittest.main()
