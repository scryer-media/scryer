import copy
import unittest
from unittest.mock import patch

from pathlib import Path
import re

from windows_ci import (APPLICATION, APPLICATION_TESTS_BY_GROUP, WINDOWS_TESTS, filterset,
                        lane_tests, main, modes, validate_inventory)


def inventory(tests=WINDOWS_TESTS):
    return {"rust-suites": {
        package: {"package-name": package, "testcases": {
            f"tests::{name}": {"filter-match": {"status": "matches"},
                               "ignored": name == "credential_manager_round_trip"}
            for name in names
        }} for package, names in tests.items()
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
        ), patch("windows_ci.json.loads", return_value=inventory(lane_tests("tests"))), patch(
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
            self.assertIn(filterset(lane_tests("tests")), command)
            self.assertNotIn(APPLICATION, command)
        for call in run.call_args_list:
            self.assertTrue(call.kwargs["check"])
            self.assertNotIn("SCRYER_UNIT_TEST_GROUP", call.kwargs["env"])

    def test_every_windows_test_runs_in_exactly_one_lane(self):
        ran = [(package, name) for mode in modes() if mode != "clippy"
               for package, names in lane_tests(mode).items() for name in names]
        self.assertEqual(len(ran), len(set(ran)))
        self.assertEqual(set(ran), {(package, name) for package, names in WINDOWS_TESTS.items()
                                    for name in names})

    def test_an_application_lane_builds_only_its_group(self):
        for group, names in APPLICATION_TESTS_BY_GROUP.items():
            tests = {APPLICATION: names}
            with patch("sys.argv", ["windows_ci.py", f"tests-application-{group}"]), patch(
                "sys.platform", "win32"
            ), patch("windows_ci.Path"), patch(
                "windows_ci.json.loads", return_value=inventory(tests)
            ), patch("windows_ci.subprocess.run") as run:
                main()
            self.assertEqual(len(run.call_args_list), 3)
            for call in run.call_args_list:
                command = call.args[0]
                self.assertEqual([command[index + 1] for index, value in enumerate(command)
                                  if value == "-p"], [APPLICATION])
                self.assertNotIn("--bins", command)
                self.assertEqual(call.kwargs["env"]["SCRYER_UNIT_TEST_GROUP"], str(group))
                self.assertTrue(call.kwargs["check"])

    def test_a_test_its_group_does_not_build_is_rejected(self):
        # A test whose module moved to another group is not built in this one.
        group, names = next((group, names) for group, names in APPLICATION_TESTS_BY_GROUP.items()
                            if len(names) > 1)
        with self.assertRaisesRegex(ValueError, "Missing"):
            validate_inventory(inventory({APPLICATION: names[1:]}), {APPLICATION: names})

    def test_the_workflow_runs_every_lane(self):
        workflow = (Path(__file__).resolve().parents[1] / "workflows" / "scryer.yml").read_text()
        listed = re.search(r"(?m)^        mode: \[(clippy, tests[^\]]*)\]$", workflow)
        self.assertEqual([mode.strip() for mode in listed.group(1).split(",")], modes())

    def test_application_groups_exist(self):
        build = (Path(__file__).resolve().parents[2] / "crates" / APPLICATION / "build.rs").read_text()
        groups = int(re.search(r"const UNIT_TEST_GROUPS: u32 = (\d+);", build).group(1))
        for group in APPLICATION_TESTS_BY_GROUP:
            self.assertIn(group, range(1, groups + 1))

    def test_non_windows_host_is_rejected(self):
        with patch("sys.argv", ["windows_ci.py", "tests"]), patch("sys.platform", "darwin"):
            with self.assertRaisesRegex(SystemExit, "natively on Windows"):
                main()


if __name__ == "__main__":
    unittest.main()
