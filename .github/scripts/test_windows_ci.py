import copy
import unittest
from unittest.mock import patch

from windows_ci import WINDOWS_TESTS, filterset, main, validate_inventory


def inventory():
    return {"rust-suites": {
        package: {"package-name": package, "testcases": {
            f"tests::{name}": {"filter-match": {"status": "matches"},
                               "ignored": name == "credential_manager_round_trip"}
            for name in names
        }} for package, names in WINDOWS_TESTS.items()
    }}


class WindowsCiTests(unittest.TestCase):
    def test_complete_windows_inventory_is_accepted(self):
        validate_inventory(inventory())

    def test_missing_windows_test_is_rejected(self):
        data = inventory()
        data["rust-suites"].pop("scryer")
        with self.assertRaisesRegex(ValueError, "Missing"):
            validate_inventory(data)

    def test_unrelated_selected_test_is_rejected(self):
        data = inventory()
        data["rust-suites"]["scryer"]["testcases"]["tests::unrelated"] = {
            "filter-match": {"status": "matches"}, "ignored": False,
        }
        with self.assertRaisesRegex(ValueError, "Unexpected"):
            validate_inventory(data)

    def test_duplicate_test_is_rejected(self):
        data = inventory()
        data["rust-suites"]["duplicate"] = copy.deepcopy(data["rust-suites"]["scryer"])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            validate_inventory(data)

    def test_ignoring_a_regression_is_rejected(self):
        data = inventory()
        test = next(iter(data["rust-suites"]["scryer"]["testcases"].values()))
        test["ignored"] = True
        with self.assertRaisesRegex(ValueError, "ignored status"):
            validate_inventory(data)

    def test_filter_is_scoped_to_windows_tests(self):
        expression = filterset()
        for package, names in WINDOWS_TESTS.items():
            self.assertIn(f"package(={package})", expression)
            for name in names:
                self.assertIn(name, expression)
        self.assertNotIn("all()", expression)

    def test_clippy_is_native_and_strict(self):
        with patch("sys.argv", ["windows_ci.py", "clippy"]), patch("sys.platform", "win32"), patch(
            "windows_ci.subprocess.run"
        ) as run:
            main()
        command = run.call_args.args[0]
        self.assertEqual(command[-3:], ["--", "-D", "warnings"])
        self.assertIn("x86_64-pc-windows-msvc", command)
        self.assertIn("--all-targets", command)
        self.assertIn("--all-features", command)
        excluded = {command[index + 1] for index, value in enumerate(command) if value == "--exclude"}
        self.assertEqual(excluded, {
            "xtask", "xtask-release", "xtask-migrations", "xtask-support",
            "xtask-trust-root", "scryer-launcher",
        })
        self.assertTrue(run.call_args.kwargs["check"])

    def test_library_tests_build_before_the_binaries_with_the_same_selection(self):
        with patch("sys.argv", ["windows_ci.py", "tests"]), patch("sys.platform", "win32"), patch(
            "windows_ci.Path"
        ), patch("windows_ci.json.loads", return_value=inventory()), patch(
            "windows_ci.subprocess.run"
        ) as run:
            main()
        libraries, listing, tests = [call.args[0] for call in run.call_args_list]
        self.assertEqual(libraries[:2], ["cargo", "test"])
        self.assertIn("--no-run", libraries)
        self.assertNotIn("--bins", libraries)
        shared = libraries[2:libraries.index("--lib")]
        for command in (listing, tests):
            self.assertEqual(command[3:3 + len(shared)], shared)
            self.assertIn("--lib", command)
            self.assertIn("--bins", command)
            self.assertIn(filterset(), command)
        for call in run.call_args_list:
            self.assertTrue(call.kwargs["check"])

    def test_non_windows_host_is_rejected(self):
        with patch("sys.argv", ["windows_ci.py", "tests"]), patch("sys.platform", "darwin"):
            with self.assertRaisesRegex(SystemExit, "natively on Windows"):
                main()


if __name__ == "__main__":
    unittest.main()
