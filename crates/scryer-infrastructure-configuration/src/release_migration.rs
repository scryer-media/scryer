//! The SQLite migration of release 0.23.4, read by section for store tests
//! that build only the tables they use.

/// The migration, one section per schema change in the order made.
const RELEASE_0_23_4: &str = include_str!("../../scryer/src/db/migrations/0377_release_0_23_4.sql");

/// The SQLite migration that lets a transcode job's subject be a disc
/// import, applied after every transcode job section above.
pub(crate) const TRANSCODE_DISC_JOBS: &str =
    include_str!("../../scryer/src/db/migrations/0380_transcode_disc_jobs.sql");

/// The statements of the `transcode_profiles` section, which build the
/// transcode profile tables.
pub(crate) fn transcode_profile_statements() -> impl Iterator<Item = &'static str> {
    section("transcode_profiles")
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
}

/// The SQL of the section named `name` (the text after `-- section: `), up
/// to the next section.
pub(crate) fn section(name: &str) -> &'static str {
    let marker = format!("\n-- section: {name}\n");
    let start = RELEASE_0_23_4
        .find(&marker)
        .unwrap_or_else(|| panic!("the 0.23.4 migration has no section {name}"))
        + marker.len();
    let rest = &RELEASE_0_23_4[start..];
    let end = rest
        .find("\n-- section: ")
        .map_or(rest.len(), |end| end + 1);
    &rest[..end]
}

#[test]
fn a_section_ends_where_the_next_begins() {
    let profiles = section("transcode_profiles");
    assert!(profiles.contains("CREATE TABLE"));
    assert!(!profiles.contains("-- section:"));
    assert!(!section("transcode_job_rule_choice").contains("-- section:"));
}
