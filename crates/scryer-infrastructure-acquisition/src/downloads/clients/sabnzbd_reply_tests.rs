//! Typed decoding of SABnzbd queue and history replies: the shapes compatible
//! backends send, the leniency each field keeps, and the identity checks.

use super::reply::{
    SabJobStatus, SabListing, SabMode, SabPriority, SabReply, SabReplyKey, SabSlotElement,
    SabStatusFlag, reply_matches_mode, reply_reports_empty_removal,
};
use super::{
    SABNZBD_MAX_LISTING_REPLY_BYTES, SABNZBD_MAX_REPLY_BYTES, SabApiResponseEvaluation,
    SabnzbdDownloadClient, completed_downloads_from_sab_slots, evaluate_sab_api_response,
    extract_sabnzbd_release_name, history_queue_item_from_sab_slot, queue_item_from_sab_slot,
    sab_reply_limit, sab_retry_outcome,
};
use reqwest::StatusCode;
use scryer_application::{AppError, DownloadClientRetryOutcome};
use scryer_domain::DownloadQueueState;

fn listing(body: &str) -> SabListing {
    scryer_codec::json::from_str(body).expect("listing decodes")
}

fn slot(body: &str) -> SabSlotElement {
    scryer_codec::json::from_str(body).expect("slot decodes")
}

fn ids(slots: &[SabSlotElement]) -> Vec<Option<&str>> {
    slots.iter().map(SabSlotElement::nzo_id).collect()
}

fn repository_message(error: AppError) -> String {
    match error {
        AppError::Repository(message) => message,
        other => panic!("expected a repository error, got {other:?}"),
    }
}

#[test]
fn slots_come_from_the_section_array_its_slots_or_the_top_level() {
    let mut bare = listing(r#"{"queue":[{"nzo_id":"a"}]}"#);
    assert_eq!(
        ids(&bare.take_slots(SabMode::Queue).expect("slots")),
        [Some("a")]
    );

    let mut nested = listing(r#"{"history":{"slots":[{"nzo_id":"b"}]},"slots":[]}"#);
    assert_eq!(
        ids(&nested.take_slots(SabMode::History).expect("slots")),
        [Some("b")]
    );

    let mut top = listing(r#"{"queue":{"paused":false},"slots":[{"nzo_id":"c"}]}"#);
    assert_eq!(
        ids(&top.take_slots(SabMode::Queue).expect("slots")),
        [Some("c")]
    );

    // A section whose `slots` is not an array falls back to the top level.
    let mut odd = listing(r#"{"queue":{"slots":{"x":1}},"slots":[{"nzo_id":"d"}]}"#);
    assert_eq!(
        ids(&odd.take_slots(SabMode::Queue).expect("slots")),
        [Some("d")]
    );

    let mut none = listing(r#"{"queue":{"slots":null}}"#);
    assert_eq!(none.take_slots(SabMode::Queue), None);
    let mut other_section = listing(r#"{"history":[{"nzo_id":"e"}]}"#);
    assert_eq!(other_section.take_slots(SabMode::Queue), None);
}

#[test]
fn non_object_slots_are_kept_for_identity_checks_and_skipped_by_mappers() {
    let mut reply = listing(r#"{"queue":{"slots":[7,"x",null,[1],{"nzo_id":"a"}]}}"#);
    let slots = reply.take_slots(SabMode::Queue).expect("slots");
    assert_eq!(ids(&slots), [None, None, None, None, Some("a")]);
    assert!(queue_item_from_sab_slot(&slots[0], false).is_none());
    assert!(history_queue_item_from_sab_slot(&slots[1]).is_none());
}

#[test]
fn queue_totals_and_pause_are_read_only_from_a_queue_object() {
    let reply = listing(r#"{"queue":{"paused":true,"noofslots_total":"3","slots":[]}}"#);
    assert_eq!(reply.queue_paused(), Some(true));
    assert_eq!(
        super::lenient_i64(reply.queue_total()),
        Some(3),
        "a total sent as a string still counts"
    );

    let text_pause = listing(r#"{"queue":{"paused":"true","noofslots_total":2.0}}"#);
    assert_eq!(text_pause.queue_paused(), None, "only a boolean pauses");
    assert_eq!(super::lenient_i64(text_pause.queue_total()), None);

    let array = listing(r#"{"queue":[],"paused":true,"noofslots_total":9}"#);
    assert_eq!(array.queue_paused(), None);
    assert_eq!(array.queue_total(), None);
}

#[test]
fn queue_percentage_keeps_its_leniency() {
    let percent = |value: &str| {
        let element = slot(&format!(
            r#"{{"nzo_id":"a","status":"Downloading","percentage":{value}}}"#
        ));
        queue_item_from_sab_slot(&element, false)
            .expect("row")
            .progress_percent
    };
    assert_eq!(percent(r#""42""#), 42);
    assert_eq!(percent("42"), 42);
    assert_eq!(percent(r#""""#), 0, "an empty string reads as 0");
    assert_eq!(percent(r#"" 42""#), 0, "a padded string does not parse");
    assert_eq!(percent(r#""abc""#), 0);
    assert_eq!(percent("42.5"), 0, "a fractional number reads as 0");
    assert_eq!(percent("-1"), 0);
    assert_eq!(percent("300"), 44, "a number past 255 truncates as before");
    assert_eq!(percent("null"), 0);
    assert_eq!(percent("true"), 0);

    let missing = slot(r#"{"nzo_id":"a","status":"Downloading"}"#);
    assert_eq!(
        queue_item_from_sab_slot(&missing, false)
            .expect("row")
            .progress_percent,
        0
    );
}

#[test]
fn queue_size_and_time_left_keep_their_leniency() {
    let row = |fields: &str| {
        let element = slot(&format!(r#"{{"nzo_id":"a",{fields}}}"#));
        queue_item_from_sab_slot(&element, false).expect("row")
    };
    assert_eq!(row(r#""mb":"1.5""#).size_bytes, Some(1_572_864));
    assert_eq!(row(r#""mb":" 2 ""#).size_bytes, Some(2_097_152));
    assert_eq!(row(r#""mb":3"#).size_bytes, Some(3_145_728));
    assert_eq!(row(r#""mb":0"#).size_bytes, Some(0));
    assert_eq!(row(r#""mb":"-4""#).size_bytes, Some(0));
    assert_eq!(row(r#""mb":"lots""#).size_bytes, None);
    assert_eq!(row(r#""mb":null"#).size_bytes, None);
    assert_eq!(row(r#""status":"Queued""#).size_bytes, None);

    assert_eq!(row(r#""timeleft":"0:01:05""#).remaining_seconds, Some(65));
    assert_eq!(row(r#""timeleft":65"#).remaining_seconds, None);
}

#[test]
fn a_queue_slot_with_missing_fields_reads_with_defaults() {
    let element = slot(r#"{"nzo_id":"a"}"#);
    let item = queue_item_from_sab_slot(&element, false).expect("row");
    assert_eq!(item.title_name, "Unnamed download");
    assert_eq!(item.state, DownloadQueueState::Queued);
    assert_eq!(item.category, None);
    assert_eq!(item.size_bytes, None);
    assert_eq!(item.remaining_seconds, None);
    assert!(!item.attention_required);
    assert_eq!(item.attention_reason, None);

    assert!(queue_item_from_sab_slot(&slot(r#"{"filename":"x"}"#), false).is_none());
    assert!(queue_item_from_sab_slot(&slot(r#"{"nzo_id":7}"#), false).is_none());
}

#[test]
fn queue_rows_carry_encryption_and_post_processing_stages() {
    let encrypted =
        slot(r#"{"nzo_id":"a","filename":"ENCRYPTED / Sample.Release","status":"Downloading"}"#);
    let item = queue_item_from_sab_slot(&encrypted, false).expect("row");
    assert_eq!(item.title_name, "Sample.Release");
    assert!(item.attention_required);
    assert_eq!(item.attention_reason.as_deref(), Some("ENCRYPTED"));
    assert_eq!(item.post_processing_stage, None);

    for (status, stage) in [
        ("Moving", Some("MOVING")),
        ("running", Some("EXECUTING_SCRIPT")),
        ("Downloading", None),
    ] {
        let element = slot(&format!(r#"{{"nzo_id":"a","status":"{status}"}}"#));
        let item = queue_item_from_sab_slot(&element, false).expect("row");
        assert_eq!(item.attention_reason.as_deref(), stage, "{status}");
        assert!(!item.attention_required);
        assert_eq!(
            item.post_processing_stage.is_some(),
            stage.is_some(),
            "{status}"
        );
    }

    // Stages are only reported for rows that read as downloading.
    let verifying = slot(r#"{"nzo_id":"a","status":"Verifying"}"#);
    let item = queue_item_from_sab_slot(&verifying, false).expect("row");
    assert_eq!(item.state, DownloadQueueState::Verifying);
    assert_eq!(item.attention_reason, None);
}

#[test]
fn a_global_pause_stops_download_phases_except_forced_jobs() {
    let state = |status: &str, priority: &str| {
        let element = slot(&format!(
            r#"{{"nzo_id":"a","status":"{status}","priority":"{priority}"}}"#
        ));
        queue_item_from_sab_slot(&element, true).expect("row").state
    };
    assert_eq!(state("Downloading", "Normal"), DownloadQueueState::Paused);
    assert_eq!(state("queued", "High"), DownloadQueueState::Paused);
    assert_eq!(
        state("Downloading", " FORCE "),
        DownloadQueueState::Downloading
    );
    assert_eq!(
        state("Extracting", "Normal"),
        DownloadQueueState::Extracting
    );
}

#[test]
fn history_numbers_sent_as_strings_still_read() {
    let element = slot(
        r#"{"nzo_id":"h","name":"Sample","status":"Completed","completed":"1700000000",
            "bytes":" 1234 ","time_added":5}"#,
    );
    let item = history_queue_item_from_sab_slot(&element).expect("row");
    assert_eq!(item.state, DownloadQueueState::Completed);
    assert_eq!(item.progress_percent, 100);
    assert_eq!(item.last_updated_at.as_deref(), Some("1700000000"));
    assert_eq!(item.size_bytes, Some(1234));
    assert_eq!(item.queued_at.as_deref(), Some("5"));

    let fractional = slot(r#"{"nzo_id":"h","status":"Completed","bytes":12.5}"#);
    assert_eq!(
        history_queue_item_from_sab_slot(&fractional)
            .expect("row")
            .size_bytes,
        None
    );
}

#[test]
fn completed_rows_read_destination_category_and_release_name() {
    let slots = [
        slot(
            r#"{"nzo_id":"a","status":"Completed","storage":"/downloads/a","path":"/ignored",
                "cat":"*","category":"tv","nzb_name":" Sample.Release.nzb. ","name":"A"}"#,
        ),
        slot(r#"{"nzo_id":"b","status":"Completed","path":"/downloads/b","category":" tv "}"#),
        slot(r#"{"nzo_id":"c","status":"Completed","storage":""}"#),
        slot(r#"{"nzo_id":"d","status":"Failed","storage":"/downloads/d"}"#),
    ];
    let completed = completed_downloads_from_sab_slots(&slots, None);
    let rows: Vec<_> = completed
        .iter()
        .map(|row| {
            (
                row.download_client_item_id.as_str(),
                row.dest_dir.as_str(),
                row.category.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("a", "/downloads/a", None),
            ("b", "/downloads/b", Some("tv"))
        ],
        "`cat` wins over `category` when present, even as `*`"
    );

    let SabSlotElement::Object(fields) = &slots[0] else {
        panic!("object slot");
    };
    assert_eq!(
        extract_sabnzbd_release_name(fields).as_deref(),
        Some("Sample.Release")
    );
}

#[test]
fn history_identity_is_checked_before_any_row_is_used() {
    let invalid = |body: &str| {
        repository_message(
            SabnzbdDownloadClient::history_slots_from_response(listing(body)).expect_err("refused"),
        )
    };
    assert_eq!(
        invalid(r#"{"status":true}"#),
        "invalid SABnzbd history response"
    );
    assert_eq!(
        invalid(r#"{"history":{"slots":[{"nzo_id":""}]}}"#),
        "SABnzbd history contains an invalid job identity"
    );
    assert_eq!(
        invalid(r#"{"history":{"slots":[{"nzo_id":"a"},7]}}"#),
        "SABnzbd history contains an invalid job identity"
    );
    assert_eq!(
        invalid(r#"{"history":{"slots":[{"nzo_id":"a"},{"nzo_id":"a"}]}}"#),
        "duplicate nzo_id in SABnzbd history response"
    );

    let slots = SabnzbdDownloadClient::history_slots_from_response(listing(
        r#"{"history":{"slots":[{"nzo_id":"a","nzo_id":"b"},{"nzo_id":"a"}]}}"#,
    ))
    .expect("the last of a repeated key wins");
    assert_eq!(ids(&slots), [Some("b"), Some("a")]);
}

#[test]
fn listing_replies_match_their_mode_by_the_keys_present() {
    assert!(reply_matches_mode(
        SabMode::Queue,
        &listing(r#"{"queue":null}"#)
    ));
    assert!(reply_matches_mode(
        SabMode::History,
        &listing(r#"{"slots":7}"#)
    ));
    assert!(reply_matches_mode(
        SabMode::History,
        &listing(r#"{"status":"TRUE"}"#)
    ));
    assert!(!reply_matches_mode(
        SabMode::Queue,
        &listing(r#"{"status":"ok"}"#)
    ));
    assert!(!reply_matches_mode(
        SabMode::Queue,
        &listing(r#"{"history":[]}"#)
    ));
    assert!(!reply_matches_mode(SabMode::Queue, &listing("[1,2]")));
    assert!(reply_matches_mode(
        SabMode::Version,
        &listing(r#"{"version":"4.4.0"}"#)
    ));
    assert!(reply_matches_mode(
        SabMode::GetConfig,
        &listing(r#"{"status":false}"#)
    ));
    assert!(reply_matches_mode(
        SabMode::FullStatus,
        &listing(r#"{"status":{}}"#)
    ));
    assert!(reply_matches_mode(
        SabMode::AddFile,
        &listing(r#"{"nzo_ids":"x"}"#)
    ));
    assert!(reply_matches_mode(SabMode::GetCats, &listing("{}")));

    let reply = listing(r#"{"status":"False","nzo_ids":[],"message":7}"#);
    assert_eq!(reply.status(), SabStatusFlag::False);
    assert!(reply.has(SabReplyKey::NzoIds));
    assert_eq!(
        reply.error_message(),
        None,
        "a non-string message is no error"
    );
    assert!(reply_reports_empty_removal(&reply));

    let reply = listing(r#"{"status":false,"error":7,"message":"queue is paused"}"#);
    assert_eq!(reply.error_message(), Some("queue is paused"));
    assert!(!reply_reports_empty_removal(&reply));
}

#[test]
fn a_listing_reply_decodes_typed_through_the_api_evaluator() {
    let outcome = evaluate_sab_api_response::<SabListing>(
        "sabnzbd api",
        SabMode::Queue,
        StatusCode::OK,
        r#"{"queue":{"slots":[{"nzo_id":"a","filename":"Sample","unknown":{"deep":[1,2]}}]}}"#,
    );
    let SabApiResponseEvaluation::Success(mut reply) = outcome else {
        panic!("expected success");
    };
    let slots = reply.take_slots(SabMode::Queue).expect("slots");
    assert_eq!(ids(&slots), [Some("a")]);

    let refused = evaluate_sab_api_response::<SabListing>(
        "sabnzbd api",
        SabMode::History,
        StatusCode::OK,
        r#"{"status":false,"error":"queue is paused"}"#,
    );
    assert!(matches!(refused, SabApiResponseEvaluation::Failure(_)));
}

#[test]
fn job_statuses_and_priorities_read_without_regard_to_case() {
    assert_eq!(
        SabJobStatus::from_wire("quickcheck"),
        SabJobStatus::QuickCheck
    );
    assert_eq!(
        SabJobStatus::from_wire("DownLoading"),
        SabJobStatus::Downloading
    );
    assert_eq!(SabJobStatus::from_wire(""), SabJobStatus::Missing);
    assert_eq!(
        SabJobStatus::from_wire(" Completed"),
        SabJobStatus::Unrecognized
    );
    assert_eq!(
        SabJobStatus::from_wire("FutureStatus"),
        SabJobStatus::Unrecognized
    );

    assert_eq!(SabPriority::from_wire(Some("Very High")).value(), 1);
    assert_eq!(SabPriority::from_wire(Some(" force ")).value(), 2);
    assert_eq!(SabPriority::from_wire(Some("normal")).value(), 0);
    assert_eq!(SabPriority::from_wire(Some("very low")).value(), -1);
    assert_eq!(SabPriority::from_wire(Some("")).value(), -1);
    assert_eq!(SabPriority::from_wire(Some("urgent")).value(), -1);
    assert_eq!(SabPriority::from_wire(None).value(), -1);
}

#[test]
fn modes_keep_their_wire_strings_and_reply_limits() {
    let modes = [
        (SabMode::Version, "version", SABNZBD_MAX_REPLY_BYTES),
        (SabMode::Queue, "queue", SABNZBD_MAX_LISTING_REPLY_BYTES),
        (SabMode::History, "history", SABNZBD_MAX_LISTING_REPLY_BYTES),
        (SabMode::GetConfig, "get_config", SABNZBD_MAX_REPLY_BYTES),
        (SabMode::FullStatus, "fullstatus", SABNZBD_MAX_REPLY_BYTES),
        (SabMode::GetCats, "get_cats", SABNZBD_MAX_REPLY_BYTES),
        (SabMode::Retry, "retry", SABNZBD_MAX_REPLY_BYTES),
        (SabMode::AddFile, "addfile", SABNZBD_MAX_REPLY_BYTES),
    ];
    for (mode, wire, limit) in modes {
        assert_eq!(mode.wire(), wire);
        assert_eq!(sab_reply_limit(mode), limit, "{wire}");
    }
}

#[test]
fn a_retry_reply_that_is_not_utf8_is_uncertain() {
    assert_eq!(
        sab_retry_outcome(br#"{"status":true,"nzo_id":"SABnzbd_nzo_1"}"#),
        DownloadClientRetryOutcome::Accepted {
            item_id: "SABnzbd_nzo_1".into()
        }
    );
    assert_eq!(
        sab_retry_outcome(br#"{"status":false}"#),
        DownloadClientRetryOutcome::Refused
    );
    assert_eq!(
        sab_retry_outcome(b"{\"status\":true,\"nzo_id\":\"SABnzbd_nzo_\xff\"}"),
        DownloadClientRetryOutcome::Uncertain
    );
    assert_eq!(
        sab_retry_outcome(b"{\"status\":false,\"error\":\"\xfe\"}"),
        DownloadClientRetryOutcome::Uncertain
    );
}

#[test]
fn reply_text_replaces_invalid_utf8_and_keeps_valid_text() {
    assert_eq!(super::super::reply_text(b"caf\xc3\xa9".to_vec()), "café");
    assert_eq!(super::super::reply_text(b"caf\xe9".to_vec()), "caf\u{fffd}");
    assert_eq!(
        super::super::reply_text(b"\xef\xbb\xbf{}".to_vec()),
        "\u{feff}{}",
        "a byte-order mark is kept, as reqwest's text() kept it"
    );
}

#[test]
fn a_release_name_ending_in_a_multibyte_character_keeps_its_name() {
    assert_eq!(
        super::strip_sab_nzb_extension("a\u{20ac}\u{20ac}"),
        "a\u{20ac}\u{20ac}"
    );
    assert_eq!(super::strip_sab_nzb_extension("Sample.NZB"), "Sample");
    assert_eq!(super::strip_sab_nzb_extension(".nzb"), ".nzb");
}
