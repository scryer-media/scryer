use scryer_domain::OpticalReadPhase;
use scryer_transcode_command::{PassKind, menu_text::MenuLanguage};
use scryer_transcode_menu::Picture;

use super::*;
use crate::optical::menu::{
    OpticalMenuButton, OpticalMenuButtonState, OpticalMenuPage, OpticalMenuPicture,
    OpticalMenuRect, OpticalMenuTitleButtons, picture_file_name,
};
use crate::optical::previews::OpticalPreviewStart;
use crate::optical::test_harness::{Harness, IMPORT_ID};
use crate::transcoding::jobs::{TranscodePassEnd, TranscodePassOutcome, TranscodeSource};

pub(in crate::optical) const WORKER: &str = "worker-menu-text";

const SIZE: (u16, u16) = (40, 16);

pub(in crate::optical) fn read(text: &str) -> PictureText {
    PictureText::Read { text: text.into() }
}

/// Keep a drawn menu of one page with a button for each of `titles`, and
/// one more that leads to none.
pub(in crate::optical) fn keep_menu(harness: &Harness, titles: &[&str], language: Option<&str>) {
    harness.import_folder();
    let menus = menu_folder(harness.scratch(), IMPORT_ID).unwrap();
    std::fs::create_dir_all(&menus).unwrap();
    // A light bar on a clear ground.
    let rgba = (0..usize::from(SIZE.0) * usize::from(SIZE.1))
        .flat_map(|pixel| {
            let lit = (200..400).contains(&pixel);
            if lit { [255; 4] } else { [0; 4] }
        })
        .collect();
    let picture = Picture {
        width: SIZE.0,
        height: SIZE.1,
        rgba,
    }
    .to_png()
    .unwrap();
    let at = OpticalMenuRect {
        x: 0,
        y: 0,
        width: SIZE.0,
        height: SIZE.1,
    };
    let mut menu = OpticalDiscMenu::of(OpticalMenuStatus::Available);
    let mut buttons = Vec::new();
    for index in 0..=titles.len() as u32 {
        // The last button has no picture of its normal state.
        let state = if index == titles.len() as u32 - 1 {
            OpticalMenuButtonState::Selected
        } else {
            OpticalMenuButtonState::Normal
        };
        std::fs::write(
            menus.join(picture_file_name(0, Some(index), state)),
            &picture,
        )
        .unwrap();
        buttons.push(OpticalMenuButton {
            number: index,
            id: 0,
            auto_action: false,
            rect: at,
            pictures: vec![OpticalMenuPicture {
                page: 0,
                button: Some(index),
                state,
                at,
            }],
            targets: Vec::new(),
            text: None,
        });
    }
    menu.pages = vec![OpticalMenuPage {
        number: 0,
        id: 0,
        playlist: None,
        menu_titles: Vec::new(),
        passes_on: false,
        width: 1920,
        height: 1080,
        background: None,
        composites: Vec::new(),
        buttons,
        language: language.map(str::to_owned),
    }];
    menu.titles = titles
        .iter()
        .zip(0..)
        .map(|(title_id, button)| OpticalMenuTitleButtons {
            title_id: (*title_id).into(),
            buttons: vec![OpticalMenuButtonRef { page: 0, button }],
        })
        .collect();
    write_index_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, menu).unwrap();
}

/// The job pushed last.
fn started(harness: &Harness) -> OpticalPreviewStart {
    harness
        .link
        .started
        .lock()
        .unwrap()
        .last()
        .unwrap()
        .1
        .clone()
}

/// End the job pushed last as the worker's report would.
pub(in crate::optical) async fn end_pass(
    harness: &Harness,
    outcome: TranscodePassOutcome,
    menu_text: Option<Vec<PictureText>>,
) {
    let job = started(harness).job_id;
    let end = TranscodePassEnd {
        title: None,
        phases: Vec::new(),
        outcome,
        code: "PASS".into(),
        facts: vec![],
        guard: None,
        detail: String::new(),
        source: None,
        attachments: None,
        carried: None,
        guard_filter: None,
        guard_stream: None,
        exit_code: None,
        ran: None,
        fields_found: None,
        menu_text,
    };
    harness
        .app
        .optical_preview_pass_ended(WORKER, &job, &end)
        .await;
}

fn harness() -> Harness {
    let harness = Harness::new(OpticalReadPhase::Ready);
    harness
        .link
        .menu_text_workers
        .lock()
        .unwrap()
        .push(WORKER.into());
    harness
}

async fn status(harness: &Harness) -> OpticalMenuTextStatus {
    harness.app.optical_menu_text(IMPORT_ID).await.0
}

/// The texts kept with the first page's buttons, as the file on disk has
/// them.
fn stored(harness: &Harness) -> (Option<OpticalMenuTextRead>, Vec<Option<String>>) {
    let menu = cached_menu_blocking(&OpticalPreviews::default(), harness.scratch(), IMPORT_ID)
        .unwrap()
        .unwrap();
    let texts = menu.pages[0]
        .buttons
        .iter()
        .map(|button| button.text.clone())
        .collect();
    (menu.text, texts)
}

fn files(harness: &Harness) -> Vec<String> {
    let mut names: Vec<String> =
        std::fs::read_dir(menu_folder(harness.scratch(), IMPORT_ID).unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
    names.sort();
    names
}

#[tokio::test]
async fn the_buttons_that_lead_to_titles_are_read_once_and_kept_with_the_menu() {
    let harness = harness();
    keep_menu(&harness, &["00800", "00801", "00802"], Some("ja"));
    let before = files(&harness);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
    let start = started(&harness);
    assert!(start.spec.validate().is_ok());
    assert_eq!(start.spec.kind, PassKind::MenuText);
    let asked = start.spec.menu_text.unwrap();
    assert_eq!(
        (asked.pictures, asked.language),
        (3, MenuLanguage::Ja),
        "not the button that leads to no title"
    );
    assert_eq!(start.output_budget, 0);
    let TranscodeSource::File { path, size } = &start.source else {
        panic!("a reel is a file");
    };
    assert_eq!(std::fs::metadata(path).unwrap().len(), *size);

    // Asked again, the same job runs; it is no preview of the import.
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
    assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    assert!(
        harness
            .app
            .optical_previews(&harness.admin, IMPORT_ID)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(harness.imports.previews.lock().unwrap().is_empty());

    let long = "x".repeat(scryer_transcode_command::menu_text::MAX_MENU_TEXT + 1);
    end_pass(
        &harness,
        TranscodePassOutcome::Done,
        Some(vec![
            read("03. Revenge Match"),
            PictureText::Empty,
            read(&long),
        ]),
    )
    .await;
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Read);
    assert_eq!(
        stored(&harness),
        (
            Some(OpticalMenuTextRead::Read),
            vec![Some("03. Revenge Match".into()), None, None, None]
        ),
        "text past its bound is not kept"
    );
    assert_eq!(files(&harness), before, "only the reel went");
    assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    assert_eq!(harness.imports.previews.lock().unwrap().len(), 0);
}

#[tokio::test]
async fn a_failed_reading_is_kept_and_not_asked_for_again() {
    let done_wrong = Some(vec![read("one text for two pictures")]);
    for (outcome, texts) in [
        (TranscodePassOutcome::Failed, None),
        (TranscodePassOutcome::Refused, None),
        (TranscodePassOutcome::Done, None),
        (TranscodePassOutcome::Done, done_wrong),
    ] {
        let harness = harness();
        keep_menu(&harness, &["00800", "00801"], None);
        let before = files(&harness);
        assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
        assert_eq!(
            started(&harness).spec.menu_text.unwrap().language,
            MenuLanguage::Unknown
        );
        end_pass(&harness, outcome, texts).await;
        assert_eq!(status(&harness).await, OpticalMenuTextStatus::Failed);
        assert_eq!(
            stored(&harness),
            (Some(OpticalMenuTextRead::Failed), vec![None, None, None])
        );
        assert_eq!(files(&harness), before);
        assert_eq!(harness.link.started.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn a_worker_that_goes_away_leaves_the_text_to_be_asked_for_again() {
    let harness = harness();
    keep_menu(&harness, &["00800"], None);
    let before = files(&harness);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
    harness.link.menu_text_workers.lock().unwrap().clear();
    harness.app.dispatch_optical_previews().await;
    assert_eq!(files(&harness), before);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Unavailable);
    // Its late report finds nothing to keep.
    end_pass(
        &harness,
        TranscodePassOutcome::Done,
        Some(vec![read("late")]),
    )
    .await;
    assert_eq!(stored(&harness), (None, vec![None, None]));

    harness
        .link
        .menu_text_workers
        .lock()
        .unwrap()
        .push(WORKER.into());
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
    end_pass(&harness, TranscodePassOutcome::Cancelled, None).await;
    assert_eq!(stored(&harness).0, None);
    assert_eq!(files(&harness), before);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
    assert_eq!(harness.link.started.lock().unwrap().len(), 3);
}

#[tokio::test]
async fn a_menu_drawn_again_in_another_language_does_not_take_the_old_ones_text() {
    let harness = harness();
    keep_menu(&harness, &["00800"], None);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
    let previews = harness.previews();
    let mut menu = OpticalDiscMenu::clone(
        &cached_menu_blocking(&previews, harness.scratch(), IMPORT_ID)
            .unwrap()
            .unwrap(),
    );
    menu.language = Some("de".into());
    write_index_blocking(&previews, harness.scratch(), IMPORT_ID, menu).unwrap();
    end_pass(
        &harness,
        TranscodePassOutcome::Done,
        Some(vec![read("old")]),
    )
    .await;
    assert_eq!(stored(&harness), (None, vec![None, None]));
}

#[tokio::test]
async fn nothing_is_read_of_a_disc_without_title_buttons_or_a_closed_import() {
    let harness = harness();
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::NotReady);
    let mut menu = OpticalDiscMenu::of(OpticalMenuStatus::Java);
    for state in [OpticalMenuStatus::Java, OpticalMenuStatus::Available] {
        harness.import_folder();
        std::fs::create_dir_all(menu_folder(harness.scratch(), IMPORT_ID).unwrap()).unwrap();
        menu.status = state;
        write_index_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            menu.clone(),
        )
        .unwrap();
        assert_eq!(status(&harness).await, OpticalMenuTextStatus::NoMenu);
    }
    keep_menu(&harness, &["00800"], None);
    harness.imports.row.lock().unwrap().as_mut().unwrap().state =
        scryer_domain::OpticalImportState::Cancelled;
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::NotReady);
    assert!(harness.link.started.lock().unwrap().is_empty());
}

/// One of a worker's two uses of the resource runs at a time, and each goes
/// only to a worker that does it.
#[tokio::test]
async fn menu_text_waits_for_a_worker_that_reads_it() {
    let harness = harness();
    harness
        .link
        .workers
        .lock()
        .unwrap()
        .push("worker-previews".into());
    keep_menu(&harness, &["00800"], None);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Reading);
    assert_eq!(harness.link.started.lock().unwrap()[0].0, WORKER);
}
