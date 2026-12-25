use super::*;
use scryer_domain::{ImportStatus, ImportType};

fn record(payload: &str, result: Option<&str>) -> ImportRecord {
    ImportRecord {
        id: "import-1".into(),
        source_client_id: Some("client-1".into()),
        source_system: "nzbget".into(),
        source_ref: "job-1".into(),
        import_type: ImportType::MovieDownload,
        status: ImportStatus::Pending,
        payload_json: payload.into(),
        result_json: result.map(str::to_string),
        download_id: None,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        started_at: None,
        finished_at: None,
        created_at: "2026-01-01T00:00:00Z".into(),
        updated_at: "2026-01-01T00:00:00Z".into(),
    }
}

#[test]
fn reasons_round_trip_and_stay_apart_from_the_import_area() {
    for reason in ImportExpiryReason::ALL {
        assert_eq!(ImportExpiryReason::parse(reason.as_str()), Some(*reason));
        assert!(reason.as_str().starts_with("IMPORT_"));
        assert!(!crate::error_reasons::import::ALL.contains(&reason.as_str()));
    }
    assert_eq!(ImportExpiryReason::parse("IMPORT_SOMETHING_ELSE"), None);
}

#[test]
fn an_import_that_waits_on_something_is_held() {
    let unsettled = format!(r#"{{"{}":[]}}"#, crate::LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY);
    let library_holds = format!(r#"{{"{}":true}}"#, crate::LIBRARY_HOLDS_PAYLOAD_KEY);
    let disc_wait = format!(
        r#"{{"reason_code":"{}"}}"#,
        crate::error_reasons::disc::DiscImportReason::RemuxQueued.code()
    );
    for (case, payload, result) in [
        ("unreadable payload", "not json", None),
        ("unreadable result", "{}", Some("not json")),
        ("unsettled library file", unsettled.as_str(), None),
        ("library holds the download", library_holds.as_str(), None),
        (
            "reconciliation",
            "{}",
            Some(r#"{"needs_reconciliation":true}"#),
        ),
        (
            "source cleanup",
            "{}",
            Some(r#"{"source_cleanup_failed":true}"#),
        ),
        ("disc copy", "{}", Some(disc_wait.as_str())),
    ] {
        assert!(import_is_held(&record(payload, result)), "{case}");
    }
    assert!(!import_is_held(&record("{}", None)));
    assert!(!import_is_held(&record(
        "{}",
        Some(r#"{"error_message":"share offline"}"#)
    )));
}

#[test]
fn an_expired_result_keeps_the_last_attempt_and_names_the_reason() {
    let now = Utc::now();
    let reason = ImportExpiryReason::DownloadNoLongerTracked;
    let first = expired_result(&record(r#"{"title_id":"title-1"}"#, None), reason, now);
    assert_eq!(first.decision, ImportDecision::Failed);
    assert_eq!(first.title_id.as_deref(), Some("title-1"));
    assert_eq!(first.reason_code.as_deref(), Some(reason.as_str()));

    let mut attempted = first.clone();
    attempted.reason_code = None;
    attempted.error_message = Some("share offline".into());
    attempted.source_path = "/downloads/job".into();
    let stored = serde_json::to_string(&attempted).unwrap();
    let again = expired_result(&record("{}", Some(&stored)), reason, now);
    assert_eq!(again.source_path, "/downloads/job");
    assert_eq!(again.title_id.as_deref(), Some("title-1"));
    assert!(again.error_message.unwrap().ends_with("share offline"));
    assert_eq!(again.reason_code.as_deref(), Some(reason.as_str()));
}

#[test]
fn a_client_must_have_answered_after_the_retention_cutoff() {
    let now = Utc::now();
    for days in [1, 2, 90] {
        let cutoffs = ImportExpiryCutoffs::new(now, days);
        assert_eq!(cutoffs.untouched_since, now - Duration::days(days));
        assert!(cutoffs.client_answered_since > cutoffs.untouched_since);
        assert!(cutoffs.client_answered_since < now);
    }
}
