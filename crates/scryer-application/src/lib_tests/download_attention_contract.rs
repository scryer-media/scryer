//! A download's attention reason travels as a plain string, because a download
//! client may add codes of its own. The web still knows every code Scryer
//! gives; these tests hold its lists to the server's.

use std::collections::BTreeSet;

const WEB_LISTS: &str =
    include_str!("../../../../apps/scryer-web/lib/constants/download-attention-reasons.ts");

/// The strings of one exported list in the web's constants.
fn web_list(name: &str) -> BTreeSet<&'static str> {
    let (_, rest) = WEB_LISTS
        .split_once(&format!("export const {name} = ["))
        .unwrap_or_else(|| panic!("the web has no {name}"));
    let (body, _) = rest.split_once("] as const").expect("the list ends");
    let codes: Vec<&str> = body.split('"').skip(1).step_by(2).collect();
    let distinct: BTreeSet<&str> = codes.iter().copied().collect();
    assert_eq!(codes.len(), distinct.len(), "{name} repeats a code");
    distinct
}

fn assert_same(name: &str, server: impl IntoIterator<Item = &'static str>) {
    let server: BTreeSet<&str> = server.into_iter().collect();
    let web = web_list(name);
    let missing: Vec<_> = server.difference(&web).collect();
    let extra: Vec<_> = web.difference(&server).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "{name}: missing on the web {missing:?}, unknown to the server {extra:?}"
    );
}

#[test]
fn the_web_knows_every_reason_the_server_lists() {
    let listed = |codes: &'static [&'static str]| codes.iter().copied();
    assert_same(
        "IMPORT_ATTENTION_REASON_CODES",
        listed(crate::error_reasons::import::ALL),
    );
    assert_same(
        "ARCHIVE_EXTRACTION_ATTENTION_REASON_CODES",
        listed(crate::error_reasons::archive_extraction::ALL),
    );
    assert_same(
        "DOWNLOAD_FAILURE_ATTENTION_REASON_CODES",
        listed(crate::error_reasons::download_failure::ALL),
    );
    assert_same(
        "HTTP_RELEASE_ATTENTION_REASON_CODES",
        listed(crate::http_release_refusal::ALL),
    );
    assert_same(
        "TORBOX_ATTENTION_REASON_CODES",
        listed(crate::torbox_refusal::ALL),
    );
    assert_same(
        "PASSWORD_ATTENTION_REASON_CODES",
        [
            scryer_domain::DownloadPasswordFailure::Required.reason_code(),
            scryer_domain::DownloadPasswordFailure::PasswordOrCorruption.reason_code(),
            crate::DOWNLOAD_PASSWORD_RETRY_REASON,
        ],
    );
}

/// An import result with no reason of its own is sent as its error code.
#[test]
fn the_web_knows_every_import_result_code() {
    let mut codes: BTreeSet<String> = scryer_domain::ImportErrorCode::ALL
        .into_iter()
        .map(|code| format!("IMPORT_{}", code.as_str().to_ascii_uppercase()))
        .collect();
    codes.insert("IMPORT_FAILED".to_string());
    codes.extend(
        crate::ImportExpiryReason::ALL
            .iter()
            .map(|reason| reason.as_str().to_string()),
    );
    // The codes that are import refusals too are in that list.
    codes.retain(|code| !crate::error_reasons::import::ALL.contains(&code.as_str()));
    let web: BTreeSet<String> = web_list("IMPORT_RESULT_ATTENTION_REASON_CODES")
        .into_iter()
        .map(str::to_string)
        .collect();
    assert_eq!(web, codes);
}

/// Only some media conditions hold an import, so the web lists a part of them.
#[test]
fn the_webs_media_reasons_are_the_servers() {
    for code in web_list("MEDIA_ATTENTION_REASON_CODES") {
        assert!(crate::error_reasons::media::ALL.contains(&code), "{code}");
    }
}
