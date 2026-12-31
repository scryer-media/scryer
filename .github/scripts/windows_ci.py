"""Native Windows validation; the test lane runs only Windows-gated tests."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys


# These tests are gated by cfg(windows), either individually or by their module,
# or run everywhere and take a Windows-only path there (hard-link staging, file
# numbers from a handle, folder opens, NTFS times, path spellings and prefixes).
# Keep the interactive Credential Manager round trip ignored as declared in Rust.
APPLICATION = "scryer-application"

# The scryer-application unit tests compile one group at a time (see that
# crate's build.rs): all of them in one piece, beside the plain library the
# other packages need, ran the 16 GB runner out of memory. Each test is listed
# under the group its module belongs to, and each group has its own runner.
APPLICATION_TESTS_BY_GROUP = {
    2: [
        "windows_disk_space_query_smoke_test",
    ],
    4: [
        "source_root_containment_accepts_windows_case_and_separator_variants",
        "current_is_windows_on_windows",
    ],
    6: [
        "a_real_second_link_is_a_second_link",
        "an_alias_of_the_only_entry_is_never_a_second_link",
        "a_linked_file_reached_by_an_unlisted_spelling_is_one_entry",
        "another_case_of_a_linked_name_is_one_entry",
        "no_copy_placement_refuses_a_self_move_without_removing_the_file",
        "same_filesystem_placement_resumes_after_crash_before_verification_journal",
        "an_existing_destination_is_compared_with_the_file_a_linked_source_names",
        "a_linked_source_with_a_copy_is_cleaned_up_by_the_file_it_names",
        "no_copy_cleanup_preserves_source_if_survivor_was_replaced",
        "same_filesystem_moves_keep_the_no_copy_fast_path",
        "a_hard_link_placement_persists_no_content_hashes",
        "recovery_detects_source_replacement_even_with_identical_content",
        "recovery_hash_search_requires_one_match_and_excludes_recycle_and_staging",
        "recovery_missing_source_requires_full_content_proof",
        "recovery_rejects_hardlinked_destination",
        "recovery_verifies_content_and_preserves_both_files_on_mismatch",
        "reconcile_writes_the_same_rows_from_one_listing_as_from_per_file_reads",
        "folders_are_one_only_as_the_reads_or_the_spelling_say",
    ],
}

WINDOWS_TESTS = {
    APPLICATION: [name for names in APPLICATION_TESTS_BY_GROUP.values() for name in names],
    "scryer-disk": [
        "non_utf8_windows_paths_round_trip",
        "unix_paths_decode_lossily_on_windows",
        "a_windows_cross_device_move_unlinks_a_read_only_source",
        "a_windows_exclusive_rename_refuses_an_occupied_destination",
        "a_windows_exclusive_rename_moves_to_a_free_name",
        "a_windows_read_only_file_moves_without_a_staging_leftover",
        "windows_reads_a_volume_and_a_file_number_from_one_handle",
        "windows_volumes_are_shared_only_with_one_prefix_and_one_known_serial",
        "windows_two_names_on_one_drive_share_a_volume_and_a_move_renames",
        "a_handle_reads_the_times_std_reads",
        "one_handle_reads_what_std_reads_and_the_file_number_besides",
        "a_link_reads_as_itself_unfollowed_and_as_its_target_followed",
        "a_file_held_without_sharing_reads_from_its_folder_listing",
        "a_name_that_cannot_be_followed_reads_as_itself",
        "a_reparse_point_that_is_not_a_link_reads_as_a_file",
        "a_reopened_handle_holds_the_same_file_only_by_a_known_number",
        "a_no_follow_read_keeps_a_plain_file_and_refuses_a_folder",
        "windows_a_held_copy_refuses_a_reparse_point_at_its_name",
        "windows_a_no_follow_read_opens_a_file_and_refuses_a_file_symlink",
        "a_handle_that_does_not_follow_links_refuses_them_and_non_files",
        "a_claimed_move_that_fails_says_what_it_left_at_the_reserved_name",
        "failures_are_classified_once_into_typed_refusals",
        "a_true_link_is_proven_and_kept",
        "a_link_numbered_apart_from_the_read_seen_is_proven_by_its_content",
        "an_unproven_link_is_removed_before_its_fallback_copy_lands",
        "a_link_whose_new_name_is_the_file_seen_is_proven",
        "a_label_writes_a_time_on_either_side_of_the_epoch",
        "folder_identity_normalizes_separators_and_trailing_separators",
        "folder_path_candidates_all_match_the_folder_they_came_from",
        "folder_path_candidates_cover_the_spellings_of_one_folder",
        "a_stored_or_volume_only_mark_never_proves_a_link",
        "a_replacing_move_refuses_another_kind_at_the_destination",
        "a_volume_is_asked_once_it_answers_and_now_and_then_until_it_does",
        "a_volume_that_did_not_answer_never_replaces_an_answer_written_meanwhile",
    ],
    "scryer-infrastructure-library": [
        "rename_path_key_folds_case_and_separators_on_windows",
        "windows_plain_media_file_path_lookup_normalizes_case_and_separators",
    ],
    "scryer-infrastructure-datastore": [
        "credential_manager_round_trip",
        "desktop_profile_uses_dedicated_credential_namespace",
    ],
    "scryer": [
        "ctrl_w_is_the_letter_w",
        "default_wasmtime_cache_uses_local_app_data",
        "desktop_profile_is_isolated_from_legacy_portable_state",
        "every_menu_command_has_its_own_id",
        "every_tray_callback_event_is_distinct",
        "the_app_window_class_is_not_the_tray_class",
        "the_callback_anchor_is_signed",
        "the_flyout_timers_do_not_collide",
        "tray_mutex_is_global_but_scoped_to_one_windows_user",
    ],
}


APPLICATION_MODE = "tests-application-"


def modes():
    """Every lane: the workflow's matrix lists exactly these."""
    return ["clippy", "tests", *(f"{APPLICATION_MODE}{group}" for group in APPLICATION_TESTS_BY_GROUP)]


def lane_tests(mode):
    """The tests one test lane runs, by package."""
    if mode == "tests":
        return {package: names for package, names in WINDOWS_TESTS.items() if package != APPLICATION}
    return {APPLICATION: APPLICATION_TESTS_BY_GROUP[int(mode.removeprefix(APPLICATION_MODE))]}


def filterset(tests=None):
    return " | ".join(
        f"(package(={package}) & test(/::({ '|'.join(names) })$/))"
        for package, names in (WINDOWS_TESTS if tests is None else tests).items()
    )


def validate_inventory(inventory, tests=None):
    tests = WINDOWS_TESTS if tests is None else tests
    expected = {(package, name) for package, names in tests.items() for name in names}
    selected = set()
    for suite in inventory["rust-suites"].values():
        for name, test in suite["testcases"].items():
            if test["filter-match"]["status"] != "matches":
                continue
            identity = (suite["package-name"], name.rsplit("::", 1)[-1])
            if identity in selected or identity not in expected:
                raise ValueError(f"Unexpected or duplicate Windows test: {identity}")
            interactive = identity == ("scryer-infrastructure-datastore", "credential_manager_round_trip")
            if test["ignored"] != interactive:
                raise ValueError(f"Unexpected ignored status for Windows test: {identity}")
            selected.add(identity)
    if selected != expected:
        raise ValueError(f"Missing Windows tests: {sorted(expected - selected)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=modes())
    args = parser.parse_args()
    if sys.platform != "win32":
        raise SystemExit("Windows validation must run natively on Windows")
    target = ["--locked", "--target", "x86_64-pc-windows-msvc"]
    if args.mode == "clippy":
        # The Unix launcher is built and tested by the Linux launcher lanes.
        excluded = [value for package in ["xtask", "xtask-release", "xtask-migrations", "xtask-support",
                                          "xtask-trust-root", "scryer-launcher"]
                    for value in ["--exclude", package]]
        subprocess.run(["cargo", "clippy", *target, "--workspace", *excluded,
                        "--all-targets", "--all-features", "--keep-going", "--", "-D", "warnings"],
                       check=True)
    else:
        tests = lane_tests(args.mode)
        environment = dict(os.environ)
        targets = ["--lib", "--bins"]
        if APPLICATION in tests:
            environment["SCRYER_UNIT_TEST_GROUP"] = args.mode.removeprefix(APPLICATION_MODE)
            targets = ["--lib"]
        packages = [value for package in tests for value in ["-p", package]]
        build = [*target, *packages, "--all-features"]
        # Build the library tests before the binaries' tests: compiling the
        # scryer binary's tests beside them ran the 16 GB runner out of memory.
        # The packages and features match, so the listing reuses this build.
        subprocess.run(["cargo", "test", *build, "--lib", "--no-run", "--timings"],
                       env=environment, check=True)
        selection = [*build, *targets, "-E", filterset(tests)]
        with Path("windows-test-inventory.json").open("w") as handle:
            subprocess.run(["cargo", "nextest", "list", *selection, "--timings",
                            "--run-ignored", "all", "--message-format", "json"],
                           stdout=handle, env=environment, check=True)
        validate_inventory(json.loads(Path("windows-test-inventory.json").read_text()), tests)
        subprocess.run(["cargo", "nextest", "run", *selection,
                        "--no-fail-fast", "--no-tests", "fail"], env=environment, check=True)

if __name__ == "__main__":
    main()
