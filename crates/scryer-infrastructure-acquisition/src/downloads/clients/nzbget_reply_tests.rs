//! Single-pass decoding of NZBGet `history` replies: alternative field
//! spellings, identity checks, and the newest-N selection.

use super::reply::{Element, Entry, Field, HistorySelection, lenient_i64};
use super::{RpcMethod, decode_nzbget_history, decode_rpc_result};
use scryer_application::AppError;

fn reply(result: &str) -> String {
    format!(r#"{{"version":"1.1","id":1,"result":{result}}}"#)
}

fn entry_json(id: i64, history_time: Option<i64>) -> String {
    match history_time {
        Some(time) => format!(
            r#"{{"NZBID":{id},"Name":"Sample.Show.S01E{id:02}","Status":"SUCCESS/ALL","HistoryTime":{time}}}"#
        ),
        None => {
            format!(r#"{{"NZBID":{id},"Name":"Sample.Show.S01E{id:02}","Status":"SUCCESS/ALL"}}"#)
        }
    }
}

fn listing(entries: &[String]) -> String {
    reply(&format!("[{}]", entries.join(",")))
}

fn ids(entries: &[Entry<'_>]) -> Vec<i64> {
    entries
        .iter()
        .map(|entry| {
            lenient_i64(
                entry
                    .get(Field::NzbId)
                    .or_else(|| entry.get(Field::NzbIdCamel)),
            )
            .unwrap()
        })
        .collect()
}

fn repository_message(error: AppError) -> String {
    match error {
        AppError::Repository(message) => message,
        other => panic!("expected a repository error, got {other:?}"),
    }
}

fn tied_history() -> String {
    listing(&[
        entry_json(1, Some(100)),
        entry_json(2, Some(300)),
        entry_json(3, Some(200)),
        entry_json(4, Some(300)),
        entry_json(5, Some(200)),
        entry_json(6, None),
        entry_json(7, Some(50)),
    ])
}

#[test]
fn whole_history_is_newest_first_with_ties_in_reply_order() {
    let body = tied_history();
    let entries = decode_nzbget_history(&body, HistorySelection::All).unwrap();
    assert_eq!(ids(&entries), vec![2, 4, 3, 5, 1, 7, 6]);
}

#[test]
fn newest_selection_keeps_the_newest_with_ties_in_reply_order() {
    let body = tied_history();
    let entries = decode_nzbget_history(&body, HistorySelection::Newest(3)).unwrap();
    assert_eq!(ids(&entries), vec![2, 4, 3]);

    let entries = decode_nzbget_history(&body, HistorySelection::Newest(4)).unwrap();
    assert_eq!(ids(&entries), vec![2, 4, 3, 5]);

    let entries = decode_nzbget_history(&body, HistorySelection::Newest(0)).unwrap();
    assert!(entries.is_empty());

    let entries = decode_nzbget_history(&body, HistorySelection::Newest(50)).unwrap();
    assert_eq!(ids(&entries), vec![2, 4, 3, 5, 1, 7, 6]);
}

#[test]
fn newest_selection_over_a_history_far_larger_than_the_limit() {
    // Times rise with the id except every tenth entry, which shares the time
    // of the entry before it, so the window crosses ties.
    let entries: Vec<String> = (1..=5_000)
        .map(|id| {
            let time = if id % 10 == 0 { id - 1 } else { id };
            entry_json(id, Some(1_700_000_000 + time))
        })
        .collect();
    let body = listing(&entries);

    let kept = decode_nzbget_history(&body, HistorySelection::Newest(100)).unwrap();
    let mut expected: Vec<i64> = (4_901..=5_000).rev().collect();
    // 5000, 4990, ... share the time of 4999, 4989, ... and come later in the
    // reply, so each pair is kept in reply order.
    for position in (0..100).step_by(10) {
        expected.swap(position, position + 1);
    }
    assert_eq!(ids(&kept), expected);
}

#[test]
fn history_time_falls_back_to_time_and_accepts_numeric_text() {
    let body = listing(&[
        r#"{"NZBID":1,"time":500}"#.to_string(),
        r#"{"NZBID":2,"HistoryTime":" 700 "}"#.to_string(),
        r#"{"NZBID":3,"HistoryTime":600,"time":900}"#.to_string(),
        r#"{"NZBID":4,"HistoryTime":1.5}"#.to_string(),
    ]);
    let entries = decode_nzbget_history(&body, HistorySelection::All).unwrap();
    assert_eq!(ids(&entries), vec![2, 3, 1, 4]);
}

#[test]
fn job_selection_keeps_only_the_matching_entry() {
    let body = tied_history();
    let entries = decode_nzbget_history(&body, HistorySelection::Job(5)).unwrap();
    assert_eq!(ids(&entries), vec![5]);
    let entries = decode_nzbget_history(&body, HistorySelection::Job(99)).unwrap();
    assert!(entries.is_empty());
}

#[test]
fn camel_case_job_id_is_accepted_and_agreeing_spellings_pass() {
    let body = listing(&[
        r#"{"nzbId":11,"name":"Sample.Movie.2001"}"#.to_string(),
        r#"{"NZBID":12,"nzbId":12,"Name":"Sample.Movie.2002"}"#.to_string(),
    ]);
    let entries = decode_nzbget_history(&body, HistorySelection::All).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[0].str_field(Field::Name, Field::NameCamel),
        Some("Sample.Movie.2001")
    );
    assert_eq!(
        entries[1].str_field(Field::Name, Field::NameCamel),
        Some("Sample.Movie.2002")
    );
}

#[test]
fn disagreeing_job_id_spellings_refuse_the_listing() {
    let body = listing(&[r#"{"NZBID":12,"nzbId":13}"#.to_string()]);
    let error = decode_nzbget_history(&body, HistorySelection::Newest(10)).unwrap_err();
    assert_eq!(
        repository_message(error),
        "NZBGet listing contains conflicting job identities"
    );
}

#[test]
fn invalid_and_duplicate_job_ids_refuse_the_listing() {
    for entry in [
        r#"{"NZBID":0}"#,
        r#"{"NZBID":"12"}"#,
        r#"{"Name":"x"}"#,
        r#"{"NZBID":1.0}"#,
    ] {
        let body = listing(&[entry.to_string()]);
        let error = decode_nzbget_history(&body, HistorySelection::All).unwrap_err();
        assert_eq!(
            repository_message(error),
            "NZBGet listing contains an invalid job identity",
            "{entry}"
        );
    }

    let body = listing(&[
        entry_json(1, Some(1)),
        entry_json(2, Some(2)),
        entry_json(1, Some(3)),
    ]);
    let error = decode_nzbget_history(&body, HistorySelection::Newest(1)).unwrap_err();
    assert_eq!(
        repository_message(error),
        "NZBGet listing contains duplicate job identities"
    );
}

#[test]
fn a_non_object_entry_outranks_an_earlier_identity_defect() {
    let body = listing(&[r#"{"NZBID":0}"#.to_string(), "7".to_string()]);
    let error = decode_nzbget_history(&body, HistorySelection::All).unwrap_err();
    assert_eq!(repository_message(error), "invalid NZBGet history entry");
}

#[test]
fn duplicate_keys_keep_the_last_value() {
    let entry = Entry::from_json(r#"{"NZBID":1,"Name":"first","Name":"second"}"#);
    assert_eq!(
        entry.str_field(Field::Name, Field::NameCamel),
        Some("second")
    );
}

#[test]
fn history_result_shapes() {
    let empty = reply("[]");
    let entries = decode_nzbget_history(&empty, HistorySelection::All).unwrap();
    assert!(entries.is_empty());

    let wrapped = reply(&format!(r#"{{"History":[{}]}}"#, entry_json(3, Some(1))));
    let entries = decode_nzbget_history(&wrapped, HistorySelection::All).unwrap();
    assert_eq!(ids(&entries), vec![3]);

    let lower = reply(&format!(r#"{{"history":[{}]}}"#, entry_json(4, Some(1))));
    let entries = decode_nzbget_history(&lower, HistorySelection::All).unwrap();
    assert_eq!(ids(&entries), vec![4]);

    for result in [r#""text""#, "{}", r#"{"History":"x"}"#] {
        let error = decode_nzbget_history(&reply(result), HistorySelection::All).unwrap_err();
        assert_eq!(
            repository_message(error),
            "invalid NZBGet history response",
            "{result}"
        );
    }
}

#[test]
fn error_and_missing_result_replies() {
    let fault = r#"{"version":"1.1","id":1,"error":{"code":-32601,"message":"Invalid procedure"}}"#;
    let error = decode_nzbget_history(fault, HistorySelection::All).unwrap_err();
    assert!(super::is_nzbget_invalid_procedure_error(&error));

    let null_fault = r#"{"version":"1.1","id":1,"error":null,"result":[]}"#;
    assert!(decode_nzbget_history(null_fault, HistorySelection::All).is_err());

    let missing = r#"{"version":"1.1","id":1}"#;
    let error = decode_rpc_result::<Element<'_>>(missing, RpcMethod::Status).unwrap_err();
    assert_eq!(
        repository_message(error),
        "nzbget rpc call status missing result"
    );

    assert!(decode_rpc_result::<Element<'_>>("not json", RpcMethod::Status).is_err());
    assert!(decode_rpc_result::<Element<'_>>("", RpcMethod::Status).is_err());
}

#[test]
fn history_reads_and_decodes_far_past_the_queue_listing_bound() {
    let codec_default = scryer_codec::json::Limits::DEFAULT.max_bytes;
    assert_eq!(RpcMethod::History.reply_limit(), 1024 * 1024 * 1024);
    assert!(RpcMethod::History.reply_limit() > codec_default);
    for method in [RpcMethod::ListGroups, RpcMethod::PostQueue] {
        assert_eq!(method.reply_limit(), codec_default, "{method}");
    }
    for method in [
        RpcMethod::Version,
        RpcMethod::Config,
        RpcMethod::Status,
        RpcMethod::EditQueue,
    ] {
        assert_eq!(method.reply_limit(), 32 * 1024 * 1024, "{method}");
    }
}

/// Peak heap a history decode holds beyond its reply body, in bytes.
fn decode_peak(body: &str, selection: HistorySelection) -> usize {
    let base = crate::test_alloc::reset_peak();
    let kept = decode_nzbget_history(body, selection).unwrap().len();
    let peak = crate::test_alloc::peak();
    assert!(kept <= 10);
    peak.saturating_sub(base)
}

#[test]
fn history_selection_holds_flat_memory_as_the_history_grows() {
    let history = |count: i64| {
        let entries: Vec<String> = (1..=count)
            .map(|id| entry_json(id, Some(1_700_000_000 + id)))
            .collect();
        listing(&entries)
    };
    let small = history(2_000);
    let large = history(40_000);
    assert!(large.len() > small.len() * 15);

    // The one thing the decode keeps per entry is the job id, four bytes in
    // a hash set that may be mid-resize: allow 16 bytes per added entry. A
    // decoded entry is hundreds of bytes, so holding rows would blow this.
    let added_entries = 40_000 - 2_000;
    let per_entry_allowance = 16;
    assert!(large.len() / 40_000 > per_entry_allowance * 8);
    for selection in [HistorySelection::Newest(10), HistorySelection::Job(1_500)] {
        let small_peak = decode_peak(&small, selection);
        let large_peak = decode_peak(&large, selection);
        assert!(
            large_peak <= small_peak + added_entries * per_entry_allowance,
            "{selection:?}: {small_peak} bytes for 2,000 entries, {large_peak} for 40,000"
        );
    }
}
