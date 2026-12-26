use super::*;

/// Documents shaped as 0.24.0 and earlier releases wrote them.
const RECORDED_DOCUMENTS: &[&str] = &[
    // Every member, an id conflict, a deciding step and a parse.
    concat!(
        r#"{"candidate":{"source":"synthetic-indexer","source_kind":"torrent_file","guid":"synthetic-guid-1","download_url_present":true,"link_present":false,"external_id_conflicts":[{"kind":"tvdb","expected":"101","actual":"202"}]},"#,
        r#""auto_decision":{"eligible":false,"code":"upgrade_rejected","summary":"existing file is already at or above the candidate","decided_by":"quality_tier"},"#,
        r#""quality_profile_decision":{"allowed":true,"block_codes":[],"release_score":1150,"preference_score":75,"scoring_log":[{"code":"quality_tier","delta":1000,"kind":"score_contribution"},{"code":"synthetic_rule","delta":-25,"kind":"mandatory_rejection"},{"code":"floor","delta":0,"kind":"final_score_rejection"}]},"#,
        r#""parsed":{"raw_title":"Synthetic.Show.S02E07.1080p.WEB-DL.DDP5.1.H.264-SYNTH","normalized_title":"synthetic show","normalized_title_variants":["synthetic show","synthetic show alt"],"year":2026,"quality":"1080p","source":"WebDl","release_group":"SYNTH","disposition":"Parsed","parse_family":"StandardEpisode","parse_confidence":0.8999999761581421,"is_ambiguous":false,"parse_hints":["synthetic hint \"quoted\" é"]}}"#
    ),
    // Nothing known: no quality decision, no parse, every nullable member null.
    concat!(
        r#"{"candidate":{"source":"synthetic-indexer","source_kind":null,"guid":null,"download_url_present":false,"link_present":false,"external_id_conflicts":null},"#,
        r#""auto_decision":{"eligible":null,"code":null,"summary":null,"decided_by":null},"#,
        r#""quality_profile_decision":{"allowed":null,"block_codes":null,"release_score":null,"preference_score":null,"scoring_log":[]},"#,
        r#""parsed":null}"#
    ),
    // Written before the deciding step, scoring entry kinds and id conflicts
    // were recorded; names this release does not know; whole-number and zero
    // confidences.
    concat!(
        r#"{"candidate":{"source":"synthetic-indexer","source_kind":"nzb_url","guid":"g","download_url_present":true,"link_present":true},"#,
        r#""auto_decision":{"eligible":true,"code":"synthetic_retired_code","summary":"synthetic summary"},"#,
        r#""quality_profile_decision":{"allowed":false,"block_codes":["synthetic_block"],"release_score":-40,"preference_score":-2147483648,"scoring_log":[{"code":"quality_tier","delta":2147483647}]},"#,
        r#""parsed":{"raw_title":"Synthetic Film 2026","normalized_title":"synthetic film","normalized_title_variants":[],"year":null,"quality":null,"source":"Web","release_group":null,"disposition":"Unparseable","parse_family":"Episode","parse_confidence":1.0,"is_ambiguous":true,"parse_hints":[]}}"#
    ),
    concat!(
        r#"{"candidate":{"source":"s","source_kind":"magnet_uri","guid":null,"download_url_present":true,"link_present":false,"external_id_conflicts":[{"kind":"anidb","expected":"1","actual":"2"}]},"#,
        r#""auto_decision":{"eligible":false,"code":"pending_delay","summary":"held for the delay profile","decided_by":"synthetic_step"},"#,
        r#""quality_profile_decision":{"allowed":true,"block_codes":[],"release_score":0,"preference_score":0,"scoring_log":[{"code":"c","delta":1,"kind":"synthetic_kind"}]},"#,
        r#""parsed":{"raw_title":"x","normalized_title":"x","normalized_title_variants":["x"],"year":1999,"quality":"2160p","source":"BluRay","release_group":"G","disposition":"Ambiguous","parse_family":"SeasonPack","parse_confidence":0.0,"is_ambiguous":true,"parse_hints":["a","b"]}}"#
    ),
    // A parked external release: the explanation and its announcement.
    concat!(
        r#"{"candidate":{"source":"external","source_kind":"nzb_url","guid":null,"download_url_present":true,"link_present":false,"external_id_conflicts":null},"#,
        r#""auto_decision":{"eligible":false,"code":"pending_delay","summary":"held for the delay profile","decided_by":null},"#,
        r#""quality_profile_decision":{"allowed":null,"block_codes":null,"release_score":null,"preference_score":null,"scoring_log":[]},"#,
        r#""parsed":null,"external_announcement":{"flags":["freeleech","internal"],"tvdb_id":"101","tmdb_id":null,"imdb_id":"tt0000001"}}"#
    ),
    // A parked release's scoring log alone, with and without kinds.
    r#"[{"code":"quality_tier","delta":1000,"kind":"score_contribution"},{"code":"synthetic_rule","delta":-5}]"#,
    "[]",
];

#[test]
fn recorded_documents_read_and_write_back_byte_for_byte() {
    for document in RECORDED_DOCUMENTS {
        let read: ReleaseDecisionExplanation =
            scryer_codec::json::from_str(document).expect("a recorded explanation reads");
        assert_eq!(
            scryer_codec::json::to_string(&read).expect("it writes"),
            *document
        );
    }
}

#[test]
fn recorded_names_read_into_their_values_and_unknown_names_are_kept() {
    let ReleaseDecisionExplanation::Release(full) =
        scryer_codec::json::from_str(RECORDED_DOCUMENTS[0]).unwrap()
    else {
        panic!("an object is a release explanation");
    };
    let candidate = full.candidate.as_ref().unwrap();
    assert_eq!(
        candidate.source_kind,
        Some(Some(Recorded::Known(DownloadSourceKind::TorrentFile)))
    );
    assert_eq!(
        candidate.external_id_conflicts.clone().flatten().unwrap()[0].kind,
        Recorded::Known(ExternalIdKind::Tvdb)
    );
    let auto = full.auto_decision.as_ref().unwrap();
    assert_eq!(
        auto.code,
        Some(Some(Recorded::Known(
            ReleaseAutoDecisionCode::UpgradeRejected
        )))
    );
    let parsed = full.parsed.clone().flatten().unwrap();
    assert_eq!(
        parsed.source,
        Some(Some(Recorded::Known(
            scryer_release_parser::ReleaseSource::WebDl
        )))
    );
    assert_eq!(
        parsed.parse_family,
        Some(Recorded::Known(
            scryer_release_parser::ParseFamily::StandardEpisode
        ))
    );
    assert_eq!(parsed.parse_confidence, Some(f64::from(0.9_f32)));

    let ReleaseDecisionExplanation::Release(old) =
        scryer_codec::json::from_str(RECORDED_DOCUMENTS[2]).unwrap()
    else {
        panic!("an object is a release explanation");
    };
    assert_eq!(old.candidate.as_ref().unwrap().external_id_conflicts, None);
    assert_eq!(old.auto_decision.as_ref().unwrap().decided_by, None);
    assert_eq!(
        old.auto_decision.as_ref().unwrap().code,
        Some(Some(Recorded::Unrecognized(
            "synthetic_retired_code".into()
        )))
    );
    let parsed = old.parsed.clone().flatten().unwrap();
    assert_eq!(
        parsed.source,
        Some(Some(Recorded::Unrecognized("Web".into())))
    );
    assert_eq!(
        parsed.parse_family,
        Some(Recorded::Unrecognized("Episode".into()))
    );
}

#[test]
fn the_deciding_step_reads_as_it_always_did() {
    let decided_by = |document: &str| {
        scryer_codec::json::from_str::<ReleaseDecisionExplanation>(document)
            .unwrap()
            .decided_by()
    };
    assert_eq!(
        decided_by(RECORDED_DOCUMENTS[0]),
        Some(ReleaseDecidingStep::Gate(crate::DecisionGate::QualityTier))
    );
    assert_eq!(decided_by(RECORDED_DOCUMENTS[1]), None);
    assert_eq!(decided_by(RECORDED_DOCUMENTS[2]), None);
    assert_eq!(decided_by(RECORDED_DOCUMENTS[3]), None);
    assert_eq!(decided_by(RECORDED_DOCUMENTS[5]), None);
    assert_eq!(
        decided_by(r#"{"auto_decision":{"decided_by":" SCORE "}}"#),
        Some(ReleaseDecidingStep::Score)
    );
}

#[test]
fn partial_documents_keep_exactly_their_members() {
    for document in [
        "{}",
        r#"{"auto_decision":{"decided_by":"quality_tier"}}"#,
        r#"{"candidate":{"guid":"g"},"parsed":null}"#,
        r#"{"quality_profile_decision":{"scoring_log":[]}}"#,
    ] {
        let read: ReleaseDecisionExplanation = scryer_codec::json::from_str(document).unwrap();
        assert_eq!(scryer_codec::json::to_string(&read).unwrap(), document);
    }
}

#[test]
fn documents_of_another_shape_do_not_read() {
    for document in [
        "1",
        "\"text\"",
        "null",
        r#"{"auto_decision":{"decided_by":7}}"#,
        r#"{"candidate":{"source":1}}"#,
        r#"[{"code":"x"}]"#,
        r#"[1,2]"#,
        r#"{"z":1}"#,
        r#"{"candidate":{"source":"s","extra":1}}"#,
        r#"{"$serde_json::private::RawValue":"{}"}"#,
    ] {
        assert!(
            scryer_codec::json::from_str::<ReleaseDecisionExplanation>(document).is_err(),
            "{document}"
        );
    }
}

#[test]
fn an_announcement_joins_a_release_explanation_only() {
    let announcement = RecordedAnnouncement {
        flags: Some(vec!["internal".into()]),
        tvdb_id: Some(None),
        tmdb_id: Some(Some("7".into())),
        imdb_id: Some(None),
    };
    let release: ReleaseDecisionExplanation = scryer_codec::json::from_str("{}").unwrap();
    assert_eq!(
        scryer_codec::json::to_string(&release.with_announcement(announcement.clone())).unwrap(),
        r#"{"external_announcement":{"flags":["internal"],"tvdb_id":null,"tmdb_id":"7","imdb_id":null}}"#
    );
    let log = ReleaseDecisionExplanation::ScoringLog(vec![]);
    assert_eq!(log.clone().with_announcement(announcement), log);
}
