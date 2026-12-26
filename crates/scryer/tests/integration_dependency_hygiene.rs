// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

const FORBIDDEN_ARCHIVE_CORE_DEPENDENCIES: &[&str] = &["sevenz-rust2", "unrar-rs", "zip"];
const FORBIDDEN_BUILTIN_ARCHIVE_PLUGIN_NAMES: &[&str] =
    &["archive-extraction", "archive_extraction"];

#[test]
fn archive_restricted_crates_stay_out_of_scryer_dependency_graph() {
    let cargo_lock = include_str!("../../../Cargo.lock");
    let mut present = Vec::new();

    for package_name in FORBIDDEN_ARCHIVE_CORE_DEPENDENCIES {
        let needle = format!("name = \"{package_name}\"");
        if cargo_lock.lines().any(|line| line.trim() == needle) {
            present.push(*package_name);
        }
    }

    assert!(
        present.is_empty(),
        "RAR/ZIP/7z archive extraction must stay behind the optional archive plugin; \
         remove these exact packages from Scryer core before merging: {present:?}"
    );
}

/// The build inputs beside the plugins crate: the Sigstore trust root and its
/// receipt. Plugins are installed at run time and none of them ship in the build.
const EXPECTED_BUILD_INPUTS: &[&str] = &[
    "sigstore-trusted-root.json",
    "sigstore-trusted-root.provenance.json",
];

fn build_input_names() -> Vec<String> {
    let directory =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../scryer-plugins/builtins");
    let entries = std::fs::read_dir(&directory).unwrap_or_else(|error| {
        panic!(
            "failed to read {}: {error}; `cargo xtask trust-root` creates it",
            directory.display()
        )
    });
    let mut names = entries
        .map(|entry| {
            entry
                .expect("build input directory entry should be readable")
                .file_name()
                .to_string_lossy()
                .to_lowercase()
        })
        .collect::<Vec<_>>();
    names.sort_unstable();
    names
}

#[test]
fn archive_extraction_plugin_is_not_bundled_as_builtin() {
    let forbidden = build_input_names()
        .into_iter()
        .filter(|file_name| {
            FORBIDDEN_BUILTIN_ARCHIVE_PLUGIN_NAMES
                .iter()
                .any(|name| file_name.contains(name))
        })
        .collect::<Vec<_>>();

    assert!(
        forbidden.is_empty(),
        "archive extraction must remain an optional user-installed plugin, not a Scryer builtin: \
         {forbidden:?}"
    );
}

#[test]
fn only_the_trust_root_is_bundled() {
    assert_eq!(
        build_input_names(),
        EXPECTED_BUILD_INPUTS,
        "the build bundles the Sigstore trust root and no plugin artifact; \
         `cargo xtask trust-root` replaces the directory with that pair"
    );
}
