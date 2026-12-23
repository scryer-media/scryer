//! Counts the code that still compares facets by hand instead of asking
//! [`facet_definition`](super::definition::facet_definition), and keeps every
//! count from rising.
//!
//! A site is one of these, outside tests and migrations:
//!
//! - `==` or `!=` against a `MediaFacet` variant, or `.contains(..)` of one;
//! - a `matches!` that names a variant;
//! - a match arm, or a `let` pattern, that names a variant;
//! - a list of two or more variants, or of two or more facet names;
//! - any of the first three with a facet's stored name (`"movie"`,
//!   `"series"`, `"anime"`) in place of the variant.
//!
//! The source is read as tokens, so comments and the inside of other strings
//! never count.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// How many sites each part of the source still has. A part is a crate, or a
/// top-level module of `scryer-application`. Code that asks the facet's
/// definition instead lowers a count; nothing may raise one.
const BASELINE: &[(&str, usize)] = &[
    ("scryer", 6),
    ("scryer-application/acquisition", 47),
    ("scryer-application/arr_compat", 1),
    ("scryer-application/catalog", 56),
    ("scryer-application/diagnostics", 1),
    ("scryer-application/discovery", 23),
    ("scryer-application/events", 3),
    ("scryer-application/health", 4),
    ("scryer-application/identity", 3),
    ("scryer-application/import", 57),
    ("scryer-application/indexer_category", 6),
    ("scryer-application/indexer_requests", 1),
    ("scryer-application/integration", 5),
    ("scryer-application/jobs", 3),
    ("scryer-application/library", 61),
    ("scryer-application/lifecycle_rules", 35),
    ("scryer-application/lists", 20),
    ("scryer-application/media", 4),
    ("scryer-application/media_issues", 3),
    ("scryer-application/media_requests", 7),
    ("scryer-application/media_server_signals", 2),
    ("scryer-application/media_servers", 2),
    ("scryer-application/normalize", 2),
    ("scryer-application/notifications", 1),
    ("scryer-application/null_repositories", 2),
    ("scryer-application/overlays", 6),
    ("scryer-application/plugins", 6),
    ("scryer-application/ports", 3),
    ("scryer-application/quality", 8),
    ("scryer-application/rules", 6),
    ("scryer-application/settings", 2),
    ("scryer-application/subtitles", 7),
    ("scryer-application/transcoding", 1),
    ("scryer-application/types", 7),
    ("scryer-domain", 7),
    ("scryer-infrastructure-acquisition", 15),
    ("scryer-infrastructure-library", 14),
    ("scryer-infrastructure-library-search", 5),
    ("scryer-infrastructure-metadata", 3),
    ("scryer-interface", 6),
    ("scryer-interface-import", 17),
    ("scryer-interface-media", 12),
    ("scryer-interface-media-types", 1),
    ("scryer-interface-metadata", 6),
    ("scryer-interface-query", 1),
    ("scryer-nab", 15),
    ("scryer-plugins", 5),
];

/// Source that may name facets directly, and why. With a header, only the
/// item that starts with it.
const ALLOWED: &[(&str, Option<&str>, &str)] = &[
    (
        "scryer-application/src/catalog/facets/",
        None,
        "holds the definitions every other place asks",
    ),
    (
        "scryer-domain/src/lib.rs",
        Some("impl MediaFacet"),
        "is the one conversion between a facet and its stored name",
    ),
    (
        "scryer-application/src/types.rs",
        Some("impl UiSettingsFacet"),
        "converts a settings section to and from its facet",
    ),
    (
        "scryer-interface-media-types/src/types/schema_values.rs",
        Some("impl MediaFacetValue"),
        "converts a facet to and from its GraphQL value",
    ),
    (
        "scryer-interface-media-types/src/types/schema_values.rs",
        Some("impl ContentScopeValue"),
        "converts a facet scope to and from its GraphQL value",
    ),
    (
        "scryer-release-parser/src/",
        None,
        "reads words in release names, which are not facets",
    ),
    (
        "scryer-infrastructure-identity/src/",
        None,
        "reads item kinds as media servers name them, which are not facets",
    ),
    (
        "scryer-application/src/diagnostics/gather.rs",
        Some("const QUALITY_VOCABULARY"),
        "lists words that say nothing private",
    ),
    (
        "scryer-infrastructure-sql/src/sanitized_corpus.rs",
        Some("const SAFE_VALUES"),
        "lists words that say nothing private",
    ),
    (
        "scryer-mock-apis/src/",
        None,
        "stands in for other services in development and tests",
    ),
];

const VARIANTS: [&str; 3] = ["Movie", "Series", "Anime"];
const NAMES: [&str; 3] = ["movie", "series", "anime"];

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Ident(String),
    Text(String),
    /// Punctuation; `::`, `==`, `!=` and `=>` are one token each.
    Sign(&'static str),
    Other,
}

#[derive(Clone, Debug)]
struct Token {
    kind: Kind,
    line: usize,
}

impl Token {
    fn is(&self, sign: &str) -> bool {
        matches!(&self.kind, Kind::Sign(found) if *found == sign)
    }

    fn is_word(&self, word: &str) -> bool {
        matches!(&self.kind, Kind::Ident(found) if found == word)
    }

    fn is_open(&self) -> bool {
        self.is("(") || self.is("[") || self.is("{")
    }

    fn is_close(&self) -> bool {
        self.is(")") || self.is("]") || self.is("}")
    }
}

const SIGNS: [&str; 24] = [
    "::", "==", "!=", "=>", "<=", ">=", "(", ")", "[", "]", "{", "}", ",", ";", "=", "&", "*", "#",
    "!", "|", ".", ":", "<", ">",
];

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

/// Reads source into tokens, leaving comments out.
fn tokens(source: &str) -> Vec<Token> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    let mut line = 1;
    while at < bytes.len() {
        let start = at;
        let kind = match bytes[at] {
            byte if byte.is_ascii_whitespace() => {
                at += 1;
                None
            }
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                at = source[at..].find('\n').map_or(bytes.len(), |end| at + end);
                None
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                let mut depth = 1;
                at += 2;
                while at < bytes.len() && depth > 0 {
                    if bytes[at..].starts_with(b"/*") {
                        depth += 1;
                        at += 2;
                    } else if bytes[at..].starts_with(b"*/") {
                        depth -= 1;
                        at += 2;
                    } else {
                        at += 1;
                    }
                }
                None
            }
            b'"' => {
                at += 1;
                let text = at;
                while at < bytes.len() && bytes[at] != b'"' {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                let text = source.get(text..at).unwrap_or_default().to_string();
                at += 1;
                Some(Kind::Text(text))
            }
            b'\'' => {
                // A character, or a lifetime such as `'static`.
                if bytes.get(at + 1) == Some(&b'\\') {
                    at += 3;
                    while at < bytes.len() && bytes[at] != b'\'' {
                        at += 1;
                    }
                    at += 1;
                } else if let Some(character) = source[at + 1..].chars().next()
                    && source[at + 1 + character.len_utf8()..].starts_with('\'')
                {
                    at += character.len_utf8() + 2;
                } else {
                    at += 1;
                }
                Some(Kind::Other)
            }
            byte if is_word_byte(byte) => {
                while at < bytes.len() && is_word_byte(bytes[at]) {
                    at += 1;
                }
                let word = &source[start..at];
                let hashes = bytes[at..].iter().take_while(|byte| **byte == b'#').count();
                if matches!(word, "r" | "br" | "cr") && bytes.get(at + hashes) == Some(&b'"') {
                    let text = at + hashes + 1;
                    let closing = format!("\"{}", "#".repeat(hashes));
                    let end = source[text..]
                        .find(&closing)
                        .map_or(bytes.len(), |end| text + end);
                    at = (end + closing.len()).min(bytes.len());
                    Some(Kind::Text(source[text..end].to_string()))
                } else {
                    Some(Kind::Ident(word.to_string()))
                }
            }
            _ => {
                let sign = SIGNS
                    .into_iter()
                    .find(|sign| bytes[at..].starts_with(sign.as_bytes()));
                at += sign.map_or(1, str::len);
                Some(sign.map_or(Kind::Other, Kind::Sign))
            }
        };
        at = at.min(bytes.len());
        if let Some(kind) = kind {
            out.push(Token { kind, line });
        }
        line += bytes[start..at]
            .iter()
            .filter(|byte| **byte == b'\n')
            .count();
    }
    out
}

/// For each bracket, the place of its partner; for anything else, its own.
fn partners(tokens: &[Token]) -> Vec<usize> {
    let mut partners = (0..tokens.len()).collect::<Vec<_>>();
    let mut open = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        if token.is_open() {
            open.push(at);
        } else if token.is_close()
            && let Some(start) = open.pop()
        {
            partners[start] = at;
            partners[at] = start;
        }
    }
    partners
}

struct File {
    tokens: Vec<Token>,
    /// Out-of-line test modules this file declares, as (name, path attribute).
    test_modules: Vec<(String, Option<String>)>,
}

/// Whether the attribute in `tokens` compiles its item only for tests.
fn is_test_cfg(tokens: &[Token]) -> bool {
    tokens.first().is_some_and(|token| token.is_word("cfg"))
        && tokens.iter().any(|token| token.is_word("test"))
        && !tokens.iter().any(|token| token.is_word("not"))
}

/// The file's tokens without the items compiled only for tests.
fn product_code(source: &str) -> File {
    let all = tokens(source);
    let partner = partners(&all);
    let mut kept = Vec::with_capacity(all.len());
    let mut test_modules = Vec::new();
    let mut at = 0;
    while at < all.len() {
        let inner = at + 1 < all.len() && all[at].is("#") && all[at + 1].is("!");
        let bracket = at + 1 + usize::from(inner);
        let is_attribute = all[at].is("#") && all.get(bracket).is_some_and(|next| next.is("["));
        if !is_attribute || !is_test_cfg(&all[bracket + 1..partner[bracket]]) {
            kept.push(all[at].clone());
            at += 1;
            continue;
        }
        if inner {
            // The whole file is test code.
            return File {
                tokens: Vec::new(),
                test_modules,
            };
        }
        let mut next = partner[bracket] + 1;
        let mut path = None;
        while next + 1 < all.len() && all[next].is("#") && all[next + 1].is("[") {
            if all[next + 2].is_word("path")
                && let Kind::Text(text) = &all[next + 4].kind
            {
                path = Some(text.clone());
            }
            next = partner[next + 1] + 1;
        }
        let item = next;
        // The item ends with its block, or with the sign that closes it.
        loop {
            match all.get(next) {
                None => break,
                Some(token) if token.is("{") => {
                    next = partner[next] + 1;
                    break;
                }
                Some(token) if token.is(";") || token.is(",") => {
                    next += 1;
                    break;
                }
                Some(token) if token.is_close() => break,
                Some(token) if token.is_open() => next = partner[next] + 1,
                Some(_) => next += 1,
            }
        }
        let words = &all[item..next];
        if words.last().is_some_and(|token| token.is(";"))
            && let Some(module) = words.iter().position(|token| token.is_word("mod"))
            && let Some(Kind::Ident(name)) = words.get(module + 1).map(|token| &token.kind)
        {
            test_modules.push((name.clone(), path));
        }
        at = next;
    }
    File {
        tokens: kept,
        test_modules,
    }
}

/// The path prefixes that hold the test modules `relative` declares.
fn test_module_paths(relative: &str, modules: &[(String, Option<String>)]) -> Vec<String> {
    let (folder, file) = relative.rsplit_once('/').unwrap_or(("", relative));
    let stem = file.trim_end_matches(".rs");
    let own = if matches!(stem, "mod" | "lib" | "main") {
        folder.to_string()
    } else {
        format!("{folder}/{stem}")
    };
    modules
        .iter()
        .flat_map(|(name, path)| match path {
            Some(path) => {
                let mut parts = folder.split('/').collect::<Vec<_>>();
                for part in path.split('/') {
                    match part {
                        "." => {}
                        ".." => {
                            parts.pop();
                        }
                        part => parts.push(part),
                    }
                }
                let file = parts.join("/");
                let folder = format!("{}/", file.trim_end_matches(".rs"));
                [file, folder]
            }
            None => [format!("{own}/{name}.rs"), format!("{own}/{name}/")],
        })
        .collect()
}

struct Site {
    line: usize,
    what: &'static str,
}

struct Scan<'a> {
    tokens: &'a [Token],
    partner: Vec<usize>,
}

impl Scan<'_> {
    fn is(&self, at: usize, sign: &str) -> bool {
        self.tokens.get(at).is_some_and(|token| token.is(sign))
    }

    fn is_word(&self, at: usize, word: &str) -> bool {
        self.tokens.get(at).is_some_and(|token| token.is_word(word))
    }

    /// Whether the token is the name of a `MediaFacet` variant after its enum.
    fn is_variant(&self, at: usize) -> bool {
        at >= 2
            && self.is(at - 1, "::")
            && self.is_word(at - 2, "MediaFacet")
            && VARIANTS.iter().any(|variant| self.is_word(at, variant))
    }

    fn is_name(&self, at: usize) -> bool {
        matches!(self.tokens.get(at).map(|token| &token.kind), Some(Kind::Text(text)) if NAMES.contains(&text.as_str()))
    }

    fn has_variant(&self, mut range: Range<usize>) -> bool {
        range.any(|at| self.is_variant(at))
    }

    fn has_name(&self, mut range: Range<usize>) -> bool {
        range.any(|at| self.is_name(at))
    }

    /// What the value starting at `at` is, past references, `Some(` and the
    /// path in front of the enum.
    fn value_after(&self, mut at: usize) -> Option<&'static str> {
        loop {
            if self.is(at, "&") || self.is(at, "*") {
                at += 1;
            } else if self.is_word(at, "Some") && self.is(at + 1, "(") {
                at += 2;
            } else if self.is(at + 1, "::") && !self.is_variant(at + 2) {
                at += 2;
            } else {
                break;
            }
        }
        if self.is_variant(at + 2) {
            Some("comparison")
        } else {
            self.is_name(at).then_some("comparison with a name")
        }
    }

    /// What the value ending just before `at` is, past the end of a `Some(..)`.
    fn value_before(&self, at: usize) -> Option<&'static str> {
        let mut last = at.checked_sub(1)?;
        if self.is(last, ")") {
            last = last.checked_sub(1)?;
        }
        if self.is_variant(last) {
            Some("comparison")
        } else {
            self.is_name(last).then_some("comparison with a name")
        }
    }

    /// The pattern of the match arm whose `=>` is at `arrow`, without a guard.
    fn arm_pattern(&self, arrow: usize) -> Range<usize> {
        let mut start = arrow;
        while start > 0 {
            let before = &self.tokens[start - 1];
            let skips = before.is(")")
                || before.is("]")
                // A struct pattern; any other block is the arm before this one.
                || before.is("}")
                    && (self.is(start, "=>") || self.is(start, "|") || self.is_word(start, "if"));
            if skips && self.partner[start - 1] < start - 1 {
                start = self.partner[start - 1];
            } else if before.is_open() || before.is_close() || before.is(",") || before.is(";") {
                break;
            } else {
                start -= 1;
            }
        }
        let end = (start..arrow)
            .find(|at| self.is_word(*at, "if"))
            .unwrap_or(arrow);
        start..end
    }

    fn sites(&self) -> Vec<Site> {
        let mut found = Vec::new();
        let mut counted_until = 0;
        for at in 0..self.tokens.len() {
            let what = if at < counted_until {
                None
            } else if self.is_word(at, "matches") && self.is(at + 1, "!") && self.is(at + 2, "(") {
                let end = self.partner[at + 2];
                let what = if self.has_variant(at..end) {
                    Some("matches!")
                } else {
                    self.has_name(at..end).then_some("matches! on a name")
                };
                if what.is_some() {
                    counted_until = end;
                }
                what
            } else if self.is(at, "==") || self.is(at, "!=") {
                self.value_after(at + 1).or_else(|| self.value_before(at))
            } else if self.is_word(at, "contains") && self.is(at + 1, "(") {
                self.value_after(at + 2)
                    .filter(|what| *what == "comparison")
            } else if self.is_word(at, "eq_ignore_ascii_case") && self.is(at + 1, "(") {
                self.value_after(at + 2)
            } else if self.is(at, "[") {
                self.list_at(at)
            } else if self.is(at, "=>") {
                self.pattern_of(self.arm_pattern(at))
            } else if self.is_word(at, "let") {
                self.let_pattern(at)
            } else {
                None
            };
            if let Some(what) = what {
                found.push(Site {
                    line: self.tokens[at].line,
                    what,
                });
            }
        }
        found
    }

    fn pattern_of(&self, pattern: Range<usize>) -> Option<&'static str> {
        if self.has_variant(pattern.clone()) {
            Some("pattern")
        } else {
            self.has_name(pattern).then_some("pattern on a name")
        }
    }

    fn let_pattern(&self, at: usize) -> Option<&'static str> {
        let mut end = at + 1;
        while end < self.tokens.len()
            && !self.is(end, "=")
            && !self.is(end, ";")
            && !self.is(end, "{")
        {
            end = self.partner[end].max(end) + 1;
        }
        self.pattern_of(at + 1..end)
    }

    fn list_at(&self, at: usize) -> Option<&'static str> {
        let end = self.partner[at];
        // The innermost list counts, not one around it.
        if end <= at || (at + 1..end).any(|inner| self.is(inner, "[")) {
            return None;
        }
        let count = |test: &dyn Fn(usize) -> bool| (at..end).filter(|at| test(*at)).count();
        if count(&|at| self.is_variant(at)) >= 2 {
            Some("list")
        } else {
            (count(&|at| self.is_name(at)) >= 2).then_some("list of names")
        }
    }
}

fn sites(tokens: &[Token]) -> Vec<Site> {
    Scan {
        tokens,
        partner: partners(tokens),
    }
    .sites()
}

/// `tokens` without the item that starts with `header`, from its header to the
/// end of its block or list, or `None` when the file has no such item.
fn without_block(tokens: &[Token], header: &str) -> Option<Vec<Token>> {
    let header = self::tokens(header);
    let start = tokens.windows(header.len()).position(|window| {
        window
            .iter()
            .zip(&header)
            .all(|(token, wanted)| token.kind == wanted.kind)
    })?;
    let partner = partners(tokens);
    // A constant's list follows its `=`; the brackets before that are its type.
    let value = (start..tokens.len())
        .find(|at| tokens[*at].is("{") || tokens[*at].is("=") || tokens[*at].is(";"))?;
    let open = (value..tokens.len()).find(|at| tokens[*at].is("{") || tokens[*at].is("["))?;
    let end = partner[open];
    Some([&tokens[..start], &tokens[end..]].concat())
}

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates directory")
        .to_path_buf()
}

fn is_test_or_migration(relative: &str) -> bool {
    relative.contains("/tests/")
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

/// The part of the source a file is counted under.
fn part_of(relative: &str) -> String {
    let (name, rest) = relative.split_once("/src/").unwrap_or((relative, ""));
    if name != "scryer-application" {
        return name.to_string();
    }
    let module = rest.split('/').next().unwrap_or_default();
    format!("{name}/{}", module.trim_end_matches(".rs"))
}

/// Every site by part, as `file:line: what`.
fn census() -> BTreeMap<String, Vec<String>> {
    let crates = crates_dir();
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(&crates).expect("read crates").flatten() {
        rust_sources(&entry.path().join("src"), &mut paths);
    }
    let mut files = BTreeMap::new();
    let mut test_paths = BTreeSet::new();
    for path in paths {
        let relative = path
            .strip_prefix(&crates)
            .expect("under crates")
            .to_string_lossy()
            .replace('\\', "/");
        if is_test_or_migration(&relative) {
            continue;
        }
        let file = product_code(&std::fs::read_to_string(&path).expect("read source"));
        test_paths.extend(test_module_paths(&relative, &file.test_modules));
        files.insert(relative, file.tokens);
    }
    files.retain(|relative, _| {
        !test_paths.contains(relative)
            && !relative
                .match_indices('/')
                .any(|(at, _)| test_paths.contains(&relative[..=at]))
    });
    for (path, header, _) in ALLOWED {
        match header {
            Some(header) => {
                let tokens = files.get_mut(*path).expect("an allowed file exists");
                *tokens = without_block(tokens, header)
                    .unwrap_or_else(|| panic!("{path} has no `{header}`; update ALLOWED"));
            }
            None => {
                let before = files.len();
                files.retain(|relative, _| !relative.starts_with(path));
                assert!(
                    files.len() < before,
                    "{path} holds no source; update ALLOWED"
                );
            }
        }
    }
    let mut found = BTreeMap::<String, Vec<String>>::new();
    for (relative, tokens) in &files {
        for site in sites(tokens) {
            found
                .entry(part_of(relative))
                .or_default()
                .push(format!("{relative}:{}: {}", site.line, site.what));
        }
    }
    found
}

#[test]
fn facets_are_compared_by_hand_no_more_than_before() {
    let found = census();
    let baseline = BASELINE.iter().copied().collect::<BTreeMap<_, _>>();
    let parts = baseline
        .keys()
        .copied()
        .chain(found.keys().map(String::as_str))
        .collect::<BTreeSet<_>>();
    let mut problems = Vec::new();
    for part in parts {
        let sites = found.get(part).map_or(&[][..], Vec::as_slice);
        let allowed = baseline.get(part).copied().unwrap_or_default();
        if sites.len() > allowed {
            problems.push(format!(
                "{part} compares facets by hand in {} places, {allowed} before. Ask \
                 facet_definition(..) instead; add a field there if no question fits:\n  {}",
                sites.len(),
                sites.join("\n  ")
            ));
        } else if sites.len() < allowed {
            problems.push(format!(
                "{part} is down to {} places from {allowed}. Lower its BASELINE to {} so the \
                 count cannot rise again.",
                sites.len(),
                sites.len()
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The kinds of site in `source`, in order.
fn kinds(source: &str) -> Vec<&'static str> {
    sites(&product_code(source).tokens)
        .into_iter()
        .map(|site| site.what)
        .collect()
}

#[test]
fn the_census_sees_each_way_to_compare_a_facet() {
    for (source, expected) in [
        ("if t.facet == MediaFacet::Movie {}", "comparison"),
        ("x != Some(&scryer_domain::MediaFacet::Anime)", "comparison"),
        ("MediaFacet::Series == facet", "comparison"),
        ("f == MediaFacet::Movie.as_str()", "comparison"),
        ("kinds.contains(&MediaFacet::Anime)", "comparison"),
        (
            "matches!(f, MediaFacet::Series | MediaFacet::Anime)",
            "matches!",
        ),
        ("match f { MediaFacet::Movie => 1, _ => 2 }", "pattern"),
        (
            "match f { A => { x } MediaFacet::Movie | MediaFacet::Anime => 1 }",
            "pattern",
        ),
        (
            "match f { K { facet: MediaFacet::Movie, .. } => 1, _ => 2 }",
            "pattern",
        ),
        ("if let Some(MediaFacet::Movie) = f {}", "pattern"),
        ("[MediaFacet::Movie, MediaFacet::Series]", "list"),
        ("x == \"movie\"", "comparison with a name"),
        ("x.as_deref() != Some(\"anime\")", "comparison with a name"),
        (
            "x.eq_ignore_ascii_case(\"anime\")",
            "comparison with a name",
        ),
        ("matches!(x, \"series\" | \"anime\")", "matches! on a name"),
        (
            "match x { Some(\"movie\") => 1, _ => 2 }",
            "pattern on a name",
        ),
        ("[\"movie\", \"series\"]", "list of names"),
    ] {
        assert_eq!(kinds(source), [expected], "{source}");
    }
}

#[test]
fn the_census_counts_only_product_code_that_decides_on_a_facet() {
    for source in [
        "// if facet == MediaFacet::Movie {}",
        "/* outer /* inner */ facet == MediaFacet::Movie */",
        "let help = \"facet == MediaFacet::Movie\";",
        "let help = r#\"say \"movie\" == MediaFacet::Movie\"#;",
        "let title = Title { facet: MediaFacet::Movie };",
        "match kind { Kind::Film => MediaFacet::Movie, Kind::Show => MediaFacet::Series }",
        "matches!(f, OtherFacet::Movie)",
        "let quote = '\"'; let name = \"movie\";",
        "#[cfg(test)] mod tests { fn a() { f == MediaFacet::Movie } }",
        "#[cfg(test)] #[allow(unused)] fn a() -> bool { f == MediaFacet::Movie }",
        "#[cfg(any(test, feature = \"x\"))] use a::b; ",
        "#![cfg(test)] fn a() { f == MediaFacet::Movie }",
    ] {
        assert_eq!(kinds(source), Vec::<&str>::new(), "{source}");
    }
    assert_eq!(
        kinds("#[cfg(not(test))] fn a() { f == MediaFacet::Movie }"),
        ["comparison"]
    );
    assert_eq!(
        kinds("#[cfg(test)] fn a() {} fn b() { f == MediaFacet::Movie }"),
        ["comparison"]
    );
}

#[test]
fn the_census_leaves_out_test_files_named_by_their_module() {
    let file = product_code(
        "#[cfg(test)] mod checks; #[cfg(test)] #[path = \"../shared/cases.rs\"] mod cases; mod real;",
    );
    assert_eq!(
        test_module_paths("scryer-a/src/b/c.rs", &file.test_modules),
        [
            "scryer-a/src/b/c/checks.rs",
            "scryer-a/src/b/c/checks/",
            "scryer-a/src/shared/cases.rs",
            "scryer-a/src/shared/cases/"
        ]
    );
}

#[test]
fn an_allowed_block_is_left_out_and_the_rest_of_its_file_is_not() {
    let tokens = product_code(
        "impl MediaFacet { fn a(&self) -> bool { self == MediaFacet::Movie } } \
         fn b() -> bool { f == MediaFacet::Movie }",
    )
    .tokens;
    assert_eq!(sites(&tokens).len(), 2);
    let rest = without_block(&tokens, "impl MediaFacet").expect("the block is there");
    assert_eq!(sites(&rest).len(), 1);
    assert!(without_block(&tokens, "impl OtherFacet").is_none());

    let words = product_code("const WORDS: &[&str] = &[\"movie\", \"anime\"]; fn b() {}").tokens;
    assert_eq!(sites(&words).len(), 1);
    let rest = without_block(&words, "const WORDS").expect("the list is there");
    assert!(sites(&rest).is_empty());
}
