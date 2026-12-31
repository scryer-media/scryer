//! Keeps identity in one place: fails when code outside the identity module
//! reads stored permissions, builds an administrator, reads permission masks,
//! builds an authorization by hand, authenticates a credential, or records a
//! caller kind. Tests and migrations are exempt.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};

use regex::Regex;

/// What only the identity module may do, and how to spot it in source.
const RULES: &[(&str, &str)] = &[
    ("reads stored permissions", r"\.identity\s*\.access\b"),
    ("reads stored permissions", r"\bpermission_sets_for_users\("),
    ("builds an authorization", r"\bbuild_authorization\("),
    ("builds an authorization", r"\bUserAuthorization\s*\{"),
    (
        "builds an administrator",
        r"\bUserAuthorization::full_admin\(",
    ),
    ("builds an administrator", r"\bUser::new_admin\("),
    ("builds an administrator", r"\bUser::with_password_hash\("),
    (
        "reads permission masks",
        r"\bauthorization\s*\.(app|libraries|default_library)\b",
    ),
    (
        "authenticates a credential",
        r"\bauthenticate_token_with_claims\(",
    ),
    ("authenticates a credential", r"\bauthenticate_token\("),
    ("authenticates a credential", r"\bauthenticate_api_key\("),
    (
        "authenticates a credential",
        r"\bauthenticate_indexer_client\(",
    ),
    ("records a caller kind", r"\.set_caller\("),
    (
        "sets a caller's identity fields",
        r"\bauthorization\s*\.(caller|actor_capabilities|loaded)\s*=[^=]",
    ),
    ("admits a caller", r"\badmit_caller\("),
    (
        "reads permission masks",
        r"\bauthorization_for_actor\([^)]*\)\s*\.await\?\s*\.(app|libraries|default_library)\b",
    ),
    (
        "builds Scryer's caller",
        r"\bUser::system_execution_actor\(",
    ),
    (
        "builds an administrator",
        r"\badministrator_authorization\(",
    ),
    (
        "reads permission masks",
        r"\.(app_permissions|into_named_library_permissions)\(\)",
    ),
    (
        "changes access without the guard",
        r"\bAccessRepository::apply_access_change\(",
    ),
    (
        "changes access without the guard",
        r"\baccess\s*\.apply_access_change\(",
    ),
    ("sets an API key's limit", r"\bset_key_limit\("),
    ("sets an API key's limit", r"\bapply_key_limit\("),
    ("reads an API key's limit", r"\bcaller\s*\.limit\b"),
    (
        "marks a single sign-on caller",
        r"\bsingle_sign_on_person\(",
    ),
    (
        "marks a single sign-on caller",
        r"\bCallerAuthentication::SingleSignOnSession\b",
    ),
    (
        "changes access without the guard",
        r"\bAccessChange::(SyncOidcMemberships|SetOidcGroupMappings|DeleteOidcProvider)\b",
    ),
    (
        "handles a single sign-on flow",
        r"\.oidc\s*\.(keep_flow|take_flow|keep_ticket|take_ticket|keep_code|take_code|remember_logout_token)\(",
    ),
];

/// Files outside the module that may do one thing on the list, and why.
const ALLOWED: &[(&str, &str)] = &[
    // The users mapper turns a user's permissions into the API's lists.
    (
        "scryer-interface-media/src/mappers/identity.rs",
        r"\.(app_permissions|into_named_library_permissions)\(\)",
    ),
];

/// Source that may do all of the above: the identity module, the domain
/// types it uses, and the identity store.
const OWNERS: &[&str] = &[
    "scryer-application/src/identity/",
    "scryer-domain/src/",
    "scryer-infrastructure-identity/src/",
];

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates directory")
        .to_path_buf()
}

fn is_exempt(relative: &str) -> bool {
    OWNERS.iter().any(|owner| relative.starts_with(owner))
        || relative.contains("/tests/")
        || relative.contains("/lib_tests/")
        || relative.contains("migrations")
        || relative.ends_with("_tests.rs")
        || relative.ends_with("/tests.rs")
}

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            out.push(path);
        }
    }
}

/// The length of a block body up to and including its closing brace, given
/// the text just after the opening brace. Braces inside strings, character
/// literals and comments do not count.
fn block_length(body: &str) -> usize {
    let bytes = body.as_bytes();
    let mut depth = 1_usize;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return at + 1;
                }
            }
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                at = body[at..].find('\n').map_or(bytes.len(), |end| at + end);
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = body[at + 2..]
                    .find("*/")
                    .map_or(bytes.len(), |end| at + 2 + end + 1);
            }
            b'r' if matches!(bytes.get(at + 1), Some(b'"' | b'#'))
                && (at == 0 || !bytes[at - 1].is_ascii_alphanumeric() && bytes[at - 1] != b'_') =>
            {
                let hashes = bytes[at + 1..]
                    .iter()
                    .take_while(|byte| **byte == b'#')
                    .count();
                if bytes.get(at + 1 + hashes) == Some(&b'"') {
                    let closing = format!("\"{}", "#".repeat(hashes));
                    let start = at + 2 + hashes;
                    at = body[start..]
                        .find(&closing)
                        .map_or(bytes.len(), |end| start + end + closing.len() - 1);
                }
            }
            b'"' => {
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' {
                    if bytes[at] == b'\\' {
                        at += 1;
                    }
                    at += 1;
                }
            }
            b'\'' => {
                // A character literal, not a lifetime: 'x' or '\n'.
                if bytes.get(at + 1) == Some(&b'\\') {
                    at = body[at + 2..]
                        .find('\'')
                        .map_or(bytes.len(), |end| at + 2 + end);
                } else if bytes.get(at + 2) == Some(&b'\'') {
                    at += 2;
                } else if let Some(character) = body[at + 1..].chars().next()
                    && body[at + 1 + character.len_utf8()..].starts_with('\'')
                {
                    at += character.len_utf8() + 1;
                }
            }
            _ => {}
        }
        at += 1;
    }
    bytes.len()
}

/// The source with every test module removed: one gated on `test` alone, or
/// on `test` and a unit test group.
fn without_test_modules(source: &str, test_module: &Regex) -> String {
    let mut kept = String::with_capacity(source.len());
    let mut position = 0;
    for found in test_module.find_iter(source) {
        if found.start() < position {
            continue;
        }
        kept.push_str(&source[position..found.start()]);
        let end = found.end() + block_length(&source[found.end()..]);
        position = end;
    }
    kept.push_str(&source[position..]);
    kept
}

fn violations() -> Vec<String> {
    let rules: Vec<(&str, &str, Regex)> = RULES
        .iter()
        .map(|(what, pattern)| (*what, *pattern, Regex::new(pattern).expect("rule pattern")))
        .collect();
    let test_module = Regex::new(
        r"#\[cfg\((?:test|all\(test,[^\]]*\))\)\](?:\s*//[^\n]*|\s*#\[[^\]]*\])*\s*(?:pub(?:\(crate\))?\s+)?mod\s+\w+\s*\{",
    )
    .expect("test module pattern");
    let crates = crates_dir();
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(&crates) else {
        panic!("cannot read {}", crates.display());
    };
    for entry in entries.flatten() {
        let mut sources = Vec::new();
        rust_sources(&entry.path().join("src"), &mut sources);
        for path in sources {
            let relative = path
                .strip_prefix(&crates)
                .expect("under crates")
                .to_string_lossy()
                .replace('\\', "/");
            if is_exempt(&relative) {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("read source");
            let source = without_test_modules(&source, &test_module);
            // Rules match across line breaks, so a chained `authorization`
            // split over lines is still seen.
            for (what, pattern, rule) in &rules {
                if ALLOWED
                    .iter()
                    .any(|(file, allowed)| *file == relative && allowed == pattern)
                {
                    continue;
                }
                for hit in rule.find_iter(&source) {
                    let line_start = source[..hit.start()].rfind('\n').map_or(0, |at| at + 1);
                    let line_end = source[hit.start()..]
                        .find('\n')
                        .map_or(source.len(), |at| hit.start() + at);
                    let line = source[line_start..line_end].trim();
                    if line.starts_with("//") {
                        continue;
                    }
                    let line_number = source[..hit.start()].matches('\n').count() + 1;
                    found.push(format!("{relative}:{line_number}: {what}: {line}"));
                }
            }
        }
    }
    found
}

#[test]
fn only_the_identity_module_decides_who_is_calling_and_what_they_may_do() {
    let found = violations();
    assert!(
        found.is_empty(),
        "identity work outside the identity module; use its functions instead:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_check_sees_a_mask_read_and_skips_test_modules() {
    let test_module = Regex::new(
        r"#\[cfg\((?:test|all\(test,[^\]]*\))\)\](?:\s*//[^\n]*|\s*#\[[^\]]*\])*\s*(?:pub(?:\(crate\))?\s+)?mod\s+\w+\s*\{",
    )
    .expect("test module pattern");
    let source = "fn a(u: &User) -> bool { u.authorization.app.is_empty() }\n\
                  #[cfg(test)]\n#[allow(unused)]\nmod tests { fn b() { User::new_admin(\"x\"); } }\n";
    let kept = without_test_modules(source, &test_module);
    assert!(kept.contains("authorization.app"));
    assert!(!kept.contains("new_admin"));
    let grouped = "fn a() {}\n#[cfg(all(test, unit_test_group = \"4\"))]\n\
                   mod tests { fn b() { User::new_admin(\"x\"); } }\n";
    assert!(!without_test_modules(grouped, &test_module).contains("new_admin"));
    let mask = Regex::new(
        RULES
            .iter()
            .find(|(what, _)| *what == "reads permission masks")
            .expect("mask rule")
            .1,
    )
    .expect("mask rule");
    assert!(mask.is_match("authorization\n        .libraries"));
}
