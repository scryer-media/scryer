//! Selects which unit-test group a test build compiles.
//!
//! The crate's unit tests are too large to compile in one piece on a hosted
//! CI runner, so every test module belongs to a numbered group. A build with
//! `SCRYER_UNIT_TEST_GROUP` unset compiles all of them, which is what a local
//! `cargo nextest run` does. CI builds one group per runner.

use std::process::ExitCode;

/// Number of unit-test groups. CI reads this line to fan the groups out, so
/// a group that exists here always has a runner.
const UNIT_TEST_GROUPS: u32 = 9;

const GROUP_VARIABLE: &str = "SCRYER_UNIT_TEST_GROUP";

/// The groups one build compiles.
enum Selection {
    /// No group was named: every test module is compiled.
    All,
    /// Only this group's modules, and the shared modules they lean on.
    One(u32),
    /// No test module at all; what is left must hold no test.
    None,
}

fn selection() -> Result<Selection, String> {
    let Some(value) = std::env::var_os(GROUP_VARIABLE) else {
        return Ok(Selection::All);
    };
    let value = value.to_string_lossy();
    if value.is_empty() {
        return Ok(Selection::All);
    }
    if value == "none" {
        return Ok(Selection::None);
    }
    match value.parse::<u32>() {
        Ok(group) if (1..=UNIT_TEST_GROUPS).contains(&group) => Ok(Selection::One(group)),
        _ => Err(format!(
            "{GROUP_VARIABLE} must be unset, \"none\" or a group from 1 to {UNIT_TEST_GROUPS}"
        )),
    }
}

fn main() -> ExitCode {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed={GROUP_VARIABLE}");
    let values = (1..=UNIT_TEST_GROUPS)
        .map(|group| format!("\"{group}\""))
        .collect::<Vec<_>>()
        .join(", ");
    println!("cargo::rustc-check-cfg=cfg(unit_test_group, values({values}))");
    println!("cargo::rustc-check-cfg=cfg(unit_test_group_partial)");
    let selected = match selection() {
        Ok(selected) => selected,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    match selected {
        Selection::All => {
            for group in 1..=UNIT_TEST_GROUPS {
                println!("cargo::rustc-cfg=unit_test_group=\"{group}\"");
            }
        }
        Selection::One(group) => {
            println!("cargo::rustc-cfg=unit_test_group=\"{group}\"");
            println!("cargo::rustc-cfg=unit_test_group_partial");
        }
        Selection::None => println!("cargo::rustc-cfg=unit_test_group_partial"),
    }
    ExitCode::SUCCESS
}
