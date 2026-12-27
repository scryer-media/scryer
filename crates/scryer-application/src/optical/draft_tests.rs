use super::*;
use OpticalDraftOrigin::{Operator, Suggested};
use OpticalDraftTitleState::{Chosen, Cleared, Removed, Undecided};

fn title(
    id: &str,
    state: OpticalDraftTitleState,
    origin: OpticalDraftOrigin,
    episodes: &[&str],
) -> OpticalDraftTitle {
    OpticalDraftTitle {
        disc_title_id: id.into(),
        state,
        origin,
        asked_for: false,
        episode_ids: episodes.iter().map(|id| (*id).to_owned()).collect(),
    }
}

fn edit(id: &str, state: OpticalDraftTitleState, episodes: &[&str]) -> OpticalDraftTitleEdit {
    OpticalDraftTitleEdit {
        disc_title_id: id.into(),
        state,
        episode_ids: episodes.iter().map(|id| (*id).to_owned()).collect(),
        asked_for: None,
    }
}

fn named(id: &str, episodes: &[&str]) -> OpticalSelectedTitle {
    OpticalSelectedTitle {
        disc_title_id: id.into(),
        episode_ids: episodes.iter().map(|id| (*id).to_owned()).collect(),
    }
}

#[test]
fn a_suggestion_fills_in_only_what_the_operator_left_open() {
    let kept = [
        title("chosen", Chosen, Operator, &["e1"]),
        title("cleared", Cleared, Operator, &[]),
        title("guessed", Chosen, Suggested, &["e2"]),
        title("put-back", Undecided, Operator, &[]),
        title("removed", Removed, Operator, &[]),
    ];
    let (changed, _) = edited(
        &kept,
        Suggested,
        &[
            edit("chosen", Chosen, &["e7"]),
            edit("cleared", Chosen, &["e8"]),
            edit("guessed", Chosen, &["e3"]),
            // The operator gave this episode to another title.
            edit("new", Chosen, &["e1"]),
            edit("put-back", Chosen, &["e4"]),
            edit("removed", Chosen, &["e5"]),
        ],
    );
    assert_eq!(
        changed,
        [
            title("guessed", Chosen, Suggested, &["e3"]),
            title("put-back", Chosen, Suggested, &["e4"]),
        ]
    );
}

#[test]
fn suggested_titles_may_trade_their_episodes() {
    let kept = [
        title("a", Chosen, Suggested, &["e1"]),
        title("b", Chosen, Suggested, &["e2"]),
    ];
    let trade = [edit("a", Chosen, &["e2"]), edit("b", Chosen, &["e1"])];
    let (changed, count) = edited(&kept, Suggested, &trade);
    assert_eq!(
        changed,
        [
            title("a", Chosen, Suggested, &["e2"]),
            title("b", Chosen, Suggested, &["e1"]),
        ]
    );
    assert_eq!(count, 2);
}

#[test]
fn the_operator_decides_over_a_suggestion() {
    let kept = [
        title("a", Chosen, Suggested, &["e1"]),
        title("b", Chosen, Suggested, &["e2", "e3"]),
        title("c", Chosen, Operator, &["e4"]),
    ];
    // Episodes given to one title leave the titles suggestions gave them to,
    // not the one the operator did.
    let (changed, _) = edited(&kept, Operator, &[edit("d", Chosen, &["e1", "e2", "e4"])]);
    assert_eq!(
        changed,
        [
            title("a", Undecided, Suggested, &[]),
            title("b", Chosen, Suggested, &["e3"]),
            title("d", Chosen, Operator, &["e1", "e2", "e4"]),
        ]
    );
    let (changed, _) = edited(&kept, Operator, &[edit("a", Removed, &[])]);
    assert_eq!(changed, [title("a", Removed, Operator, &[])]);
}

#[test]
fn an_edit_that_changes_nothing_writes_nothing() {
    let mut asked = title("a", Chosen, Operator, &["e1"]);
    asked.asked_for = true;
    let kept = [asked.clone()];
    // Whether it was asked for stays unless it is said.
    assert!(
        edited(&kept, Operator, &[edit("a", Chosen, &["e1"])])
            .0
            .is_empty()
    );
    // A title nothing is kept of is undecided already.
    assert!(
        edited(&kept, Operator, &[edit("b", Undecided, &[])])
            .0
            .is_empty()
    );
    let listed = OpticalDraftTitleEdit {
        asked_for: Some(true),
        ..edit("b", Undecided, &[])
    };
    assert_eq!(edited(&kept, Operator, &[listed]).0.len(), 1);
}

#[test]
fn edits_of_the_wrong_shape_are_refused() {
    let long = "x".repeat(MAX_ID + 1);
    for (origin, edits) in [
        (
            Operator,
            vec![edit("a", Chosen, &[]), edit("a", Cleared, &[])],
        ),
        (Operator, vec![edit("", Chosen, &[])]),
        (Operator, vec![edit(&long, Chosen, &[])]),
        (Operator, vec![edit("a", Chosen, &["e1", "e1"])]),
        (Operator, vec![edit("a", Cleared, &["e1"])]),
        (Suggested, vec![edit("a", Cleared, &[])]),
        (Suggested, vec![edit("a", Removed, &[])]),
    ] {
        let error = check_edits(origin, &edits).expect_err("the wrong shape");
        assert_eq!(
            error.validation_reason(),
            Some(refusal::OpticalReason::SelectionInvalid.code()),
            "{edits:?}"
        );
    }
    let many: Vec<_> = (0..=MAX_DRAFT_TITLES)
        .map(|n| edit(&n.to_string(), Chosen, &[]))
        .collect();
    assert_eq!(
        check_edits(Operator, &many)
            .expect_err("too many")
            .validation_reason(),
        Some(refusal::OpticalReason::SelectionTooLarge.code())
    );
    assert!(check_edits(Suggested, &[edit("a", Chosen, &["e1"])]).is_ok());
}

#[test]
fn what_is_picked_follows_what_was_started() {
    let kept = [
        title("a", Chosen, Suggested, &["e1"]),
        title("b", Chosen, Suggested, &["e2"]),
        title("c", Chosen, Operator, &["e3"]),
        title("d", Removed, Operator, &[]),
    ];
    let changed = matched_to(&kept, &[named("a", &["e1"]), named("b", &["e4"])]);
    assert_eq!(
        changed,
        [
            title("b", Chosen, Operator, &["e4"]),
            title("c", Undecided, Operator, &[]),
        ]
    );
}

#[test]
fn a_removed_title_is_in_no_start() {
    let draft = OpticalDraft {
        titles: vec![
            title("a", Chosen, Operator, &["e1"]),
            title("b", Removed, Operator, &[]),
            title("c", Cleared, Operator, &[]),
        ],
        ..OpticalDraft::default()
    };
    assert_eq!(chosen_titles(&draft), [named("a", &["e1"])]);
    let left = without_removed(&draft, vec![named("a", &["e1"]), named("b", &["e2"])]);
    assert_eq!(left.expect("one is left"), [named("a", &["e1"])]);
    let error = without_removed(&draft, vec![named("b", &[])]).expect_err("none is left");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::SelectionInvalid.code())
    );
    assert!(
        without_removed(&draft, vec![])
            .expect("none named")
            .is_empty()
    );
}

#[test]
fn splits_are_kept_in_order_and_each_title_once() {
    let split = |id: &str, first: &[u32]| OpticalTitlePieces {
        title_id: id.into(),
        first_chapters: first.to_vec(),
        last_chapter: None,
    };
    let kept = kept_pieces(vec![split("b", &[5, 1]), split("a", &[])]).expect("splits");
    let shape: Vec<_> = kept
        .iter()
        .map(|title| {
            (
                title.disc_title_id.as_str(),
                title.first_chapters.as_slice(),
            )
        })
        .collect();
    assert_eq!(shape, [("a", &[][..]), ("b", &[1, 5][..])]);
    for wrong in [
        vec![split("a", &[0, 3])],
        vec![split("a", &[3, 3])],
        vec![split("a", &[1]), split("a", &[2])],
        vec![split("", &[1])],
    ] {
        assert!(kept_pieces(wrong.clone()).is_err(), "{wrong:?}");
    }
}

#[test]
fn the_library_title_is_picked_only_before_the_read() {
    let mut row = OpticalImport::navigating(
        "disc".into(),
        "operator".into(),
        "worker".into(),
        "tray".into(),
        Utc::now(),
    );
    assert!(takes_target(&row));
    row.read_phase = OpticalReadPhase::Queued;
    assert!(!takes_target(&row));
    row.read_phase = OpticalReadPhase::None;
    row.start_waiting = Some(scryer_domain::OpticalStartWaiting {
        by: "operator".into(),
        at: Utc::now(),
        mode: None,
    });
    assert!(!takes_target(&row));
}
