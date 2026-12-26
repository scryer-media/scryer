use chrono::Utc;
use scryer_domain::EpisodeType;

use super::*;

fn chosen(id: &str, episodes: &[&str]) -> OpticalSelectedTitle {
    OpticalSelectedTitle {
        disc_title_id: id.into(),
        episode_ids: episodes.iter().map(|id| id.to_string()).collect(),
    }
}

fn range(clip: &str, from: f64, to: f64) -> PlayedRange {
    PlayedRange {
        clip: clip.into(),
        in_seconds: from,
        out_seconds: to,
    }
}

fn episode(id: &str, title: &str, season: &str) -> Episode {
    Episode {
        layout: None,
        id: id.into(),
        title_id: title.into(),
        collection_id: None,
        episode_type: EpisodeType::Standard,
        episode_number: Some("1".into()),
        season_number: Some(season.into()),
        episode_label: None,
        title: None,
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

fn reason(result: AppResult<()>) -> Option<&'static str> {
    result.err().and_then(|error| error.validation_reason())
}

/// Three episodes as ranges of one shared clip, a play-all over all three,
/// and a title that plays the first episode again.
fn ranges() -> HashMap<String, Vec<PlayedRange>> {
    HashMap::from([
        ("00801".into(), vec![range("00010", 0.0, 1300.0)]),
        ("00802".into(), vec![range("00010", 1300.0, 2600.0)]),
        ("00803".into(), vec![range("00010", 2600.0, 3900.0)]),
        ("00800".into(), vec![range("00010", 0.0, 3900.0)]),
        ("00901".into(), vec![range("00010", 0.0, 1300.02)]),
    ])
}

#[test]
fn episodes_named_once_each_on_distinct_titles_pass() {
    let titles = [
        chosen("00801", &["e1"]),
        chosen("00802", &["e2", "e3"]),
        chosen("00803", &["e4"]),
    ];
    assert!(
        check_series_assignment(
            &titles,
            &ranges(),
            &HashSet::new(),
            &SeriesPlayAlls::default()
        )
        .is_ok()
    );
}

#[test]
fn a_series_title_without_episodes_is_refused() {
    let titles = [chosen("00801", &["e1"]), chosen("00802", &[])];
    assert_eq!(
        reason(check_series_assignment(
            &titles,
            &ranges(),
            &HashSet::new(),
            &SeriesPlayAlls::default()
        )),
        Some(refusal::OpticalReason::EpisodesRequired.code())
    );
}

#[test]
fn one_episode_on_two_titles_is_refused() {
    let titles = [chosen("00801", &["e1"]), chosen("00802", &["e1"])];
    let error = check_series_assignment(
        &titles,
        &ranges(),
        &HashSet::new(),
        &SeriesPlayAlls::default(),
    )
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::EpisodeChosenTwice.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::list(
            refusal::EPISODE_IDS_FACT,
            vec!["e1".to_string()]
        )]
    );
}

#[test]
fn a_play_all_with_its_episodes_is_refused() {
    let titles = [
        chosen("00800", &["e9"]),
        chosen("00801", &["e1"]),
        chosen("00802", &["e2"]),
    ];
    let error = check_series_assignment(
        &titles,
        &ranges(),
        &HashSet::new(),
        &SeriesPlayAlls::default(),
    )
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::TitlePlayAll.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["00800".to_string()]
        )]
    );
}

#[test]
fn a_play_all_alone_is_not_judged_by_its_length() {
    // Without the titles it plays, nothing shows it is a play-all; Scryer
    // never decides that from a runtime.
    let titles = [chosen("00800", &["e1", "e2", "e3"])];
    assert!(
        check_series_assignment(
            &titles,
            &ranges(),
            &HashSet::new(),
            &SeriesPlayAlls::default()
        )
        .is_ok()
    );
}

#[test]
fn two_titles_that_play_the_same_are_refused() {
    let titles = [chosen("00801", &["e1"]), chosen("00901", &["e2"])];
    let error = check_series_assignment(
        &titles,
        &ranges(),
        &HashSet::new(),
        &SeriesPlayAlls::default(),
    )
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::TitleDuplicate.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["00901".to_string(), "00801".to_string()]
        )]
    );
}

#[test]
fn assigned_episodes_must_be_the_titles_and_share_a_season() {
    let episodes = [
        episode("e1", "show", "1"),
        episode("e2", "show", "1"),
        episode("e3", "show", "2"),
        episode("x1", "other", "1"),
    ];
    assert!(check_assigned_episodes("show", &[chosen("00801", &["e1", "e2"])], &episodes).is_ok());
    assert_eq!(
        reason(check_assigned_episodes(
            "show",
            &[chosen("00801", &["x1"])],
            &episodes
        )),
        Some(refusal::OpticalReason::EpisodeNotInTitle.code())
    );
    assert_eq!(
        reason(check_assigned_episodes(
            "show",
            &[chosen("00801", &["gone"])],
            &episodes
        )),
        Some(refusal::OpticalReason::EpisodeNotInTitle.code())
    );
    assert_eq!(
        reason(check_assigned_episodes(
            "show",
            &[chosen("00801", &["e2", "e3"])],
            &episodes
        )),
        Some(refusal::OpticalReason::EpisodeSeasonsMixed.code())
    );
}

#[test]
fn a_film_title_carries_no_episodes() {
    assert!(check_film_assignment(&[chosen("00800", &[])]).is_ok());
    assert_eq!(
        reason(check_film_assignment(&[chosen("00800", &["e1"])])),
        Some(refusal::OpticalReason::SelectionInvalid.code())
    );
}

#[test]
fn a_title_the_disc_lists_the_parts_of_is_chosen_alone() {
    // The disc reader lists 00801..00803 as the items of 00800.
    let play_alls = HashSet::from(["00800"]);
    let check = |titles: &[OpticalSelectedTitle]| {
        reason(check_series_assignment(
            titles,
            &ranges(),
            &play_alls,
            &SeriesPlayAlls::default(),
        ))
    };
    // One long episode the disc also lists in parts.
    assert_eq!(check(&[chosen("00800", &["e1"])]), None);
    assert_eq!(
        check(&[chosen("00800", &["e1", "e2"]), chosen("00803", &["e3"])]),
        Some(refusal::OpticalReason::TitlePlayAll.code())
    );
    // Chosen on purpose for all its episodes, as one file.
    assert_eq!(check(&[chosen("00800", &["e1", "e2", "e3"])]), None);
    // Its parts on their own.
    assert_eq!(
        check(&[chosen("00801", &["e1"]), chosen("00802", &["e2"])]),
        None
    );
}

#[test]
fn a_possible_play_all_is_chosen_alone() {
    // The series list finds that 00800 plays two of its titles; the disc
    // reader itself lists it as no title's whole.
    let listed = SeriesPlayAlls {
        possible: HashSet::from(["00800"]),
        ..Default::default()
    };
    let check = |titles: &[OpticalSelectedTitle]| {
        check_series_assignment(titles, &ranges(), &HashSet::new(), &listed)
    };
    // One long episode, or both episodes as one file.
    assert!(check(&[chosen("00800", &["e1"])]).is_ok());
    assert!(check(&[chosen("00800", &["e1", "e2"])]).is_ok());
    // With one title it plays, that title's episode would be in both files.
    let error = check(&[chosen("00800", &["e1"]), chosen("00802", &["e2"])]).unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::TitlePlayAll.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["00800".to_string()]
        )]
    );
}

#[test]
fn a_play_all_the_series_list_does_not_offer_is_never_chosen() {
    // The list marks 00800 a play-all: two or more of its items are offered
    // titles of their own.
    let listed = SeriesPlayAlls {
        sure: HashSet::from(["00800"]),
        ..Default::default()
    };
    let check = |titles: &[OpticalSelectedTitle]| {
        check_series_assignment(titles, &ranges(), &HashSet::from(["00800"]), &listed)
    };
    let error = check(&[chosen("00800", &["e1", "e2", "e3"])]).unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::TitlePlayAll.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["00800".to_string()]
        )]
    );
    assert!(check(&[chosen("00801", &["e1"]), chosen("00803", &["e3"])]).is_ok());
}

#[test]
fn a_title_the_reader_could_not_describe_is_refused_by_name() {
    let unsupported = HashSet::from(["00805", "00806"]);
    assert!(
        check_supported_titles(
            &[chosen("00801", &["e1"]), chosen("00802", &[])],
            &unsupported
        )
        .is_ok()
    );
    let error = check_supported_titles(
        &[
            chosen("00806", &["e2"]),
            chosen("00801", &["e1"]),
            chosen("00805", &[]),
        ],
        &unsupported,
    )
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::TitleUnsupported.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["00805".to_string(), "00806".to_string()]
        )]
    );
}

fn check(titles: &[OpticalSelectedTitle], ranges: &HashMap<String, Vec<PlayedRange>>) -> AppError {
    check_series_assignment(titles, ranges, &HashSet::new(), &SeriesPlayAlls::default())
        .unwrap_err()
}

fn named_titles(error: &AppError) -> &[RefusalFact] {
    error.refusal_facts()
}

#[test]
fn two_runs_of_chapters_that_share_a_chapter_are_refused() {
    let titles = [
        chosen("1.1-5", &["e1"]),
        chosen("1.6-10", &["e2"]),
        chosen("1.8-12", &["e3"]),
        chosen("1.13-15", &["e4"]),
        // The same chapters of another title.
        chosen("2.6-10", &["e5"]),
    ];
    let error = check(&titles, &HashMap::new());
    assert_eq!(error.validation_reason(), Some("OPTICAL_PIECES_OVERLAP"));
    assert_eq!(
        named_titles(&error),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["1.6-10".to_string(), "1.8-12".to_string()]
        )]
    );
    // One run inside another, with a third after both.
    let titles = [
        chosen("1.1-10", &["e1"]),
        chosen("1.2-3", &["e2"]),
        chosen("1.9-12", &["e3"]),
    ];
    assert_eq!(
        named_titles(&check(&titles, &HashMap::new())),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            ["1.1-10", "1.2-3", "1.9-12"].map(String::from).to_vec()
        )]
    );
}

#[test]
fn a_title_beside_a_run_of_its_own_chapters_is_refused() {
    let cell = |first: u32| range(&format!("VTS_01_TITLE.VOB#{first}"), 0.0, 282.0);
    let ranges = HashMap::from([
        ("1".to_string(), (1..=10).map(cell).collect::<Vec<_>>()),
        ("1.6-10".to_string(), (6..=10).map(cell).collect()),
    ]);
    let titles = [chosen("1", &["e1"]), chosen("1.6-10", &["e2"])];
    let error = check_series_assignment(
        &titles,
        &ranges,
        &HashSet::from(["1"]),
        &SeriesPlayAlls::default(),
    )
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::TitlePlayAll.code())
    );
    assert_eq!(
        named_titles(&error),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["1".to_string()]
        )]
    );
    // Either alone is a fair choice.
    for title in titles {
        assert!(
            check_series_assignment(
                &[title],
                &ranges,
                &HashSet::from(["1"]),
                &SeriesPlayAlls::default()
            )
            .is_ok()
        );
    }
}

#[test]
fn a_film_is_no_run_of_a_titles_chapters() {
    let error = check_film_assignment(&[chosen("1", &[]), chosen("1.1-5", &[])]).unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::SelectionInvalid.code())
    );
    assert_eq!(
        named_titles(&error),
        [RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["1.1-5".to_string()]
        )]
    );
}
