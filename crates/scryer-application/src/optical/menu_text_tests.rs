use scryer_domain::OpticalReadPhase;
use scryer_transcode_command::menu_text::MenuLanguage;

use super::*;
use crate::optical::menu::{
    OpticalMenuBackground, OpticalMenuButton, OpticalMenuPage, OpticalMenuRect, OpticalMenuTarget,
    OpticalMenuTargetKind, OpticalMenuTitleButtons, menu_folder, write_index_blocking,
};
use crate::optical::menu_painted::{OpticalMenuWordsPlace, OpticalPaintedWords};
use crate::optical::menu_targets::ResolvedMenuTarget;
use crate::optical::test_harness::{Harness, IMPORT_ID};

const AT: OpticalMenuRect = OpticalMenuRect {
    x: 0,
    y: 0,
    width: 40,
    height: 16,
};

/// A menu of one page with a button for each of `titles`, its words `None`
/// where nothing was read, and one more that leads to none.
fn menu(
    titles: &[(&str, Option<&str>)],
    language: Option<&str>,
    text: OpticalMenuTextRead,
) -> OpticalDiscMenu {
    let words = titles.iter().map(|(_, words)| *words).chain([None]);
    let buttons = (0..)
        .zip(words)
        .map(|(number, words)| OpticalMenuButton {
            number,
            id: 0,
            auto_action: false,
            rect: AT,
            pictures: Vec::new(),
            targets: Vec::new(),
            text: words.map(str::to_owned),
            written: None,
            edge: None,
            depends_on: None,
            painted: Vec::new(),
        })
        .collect();
    let mut menu = OpticalDiscMenu::of(OpticalMenuStatus::Available);
    menu.text = Some(text);
    menu.pages = vec![OpticalMenuPage {
        number: 0,
        id: 0,
        playlist: None,
        menu_titles: Vec::new(),
        passes_on: false,
        width: 1920,
        height: 1080,
        aspect: None,
        wide_fit: None,
        background: OpticalMenuBackground::None,
        still: None,
        buttons,
        language: language.map(str::to_owned),
    }];
    menu.titles = titles
        .iter()
        .zip(0..)
        .map(|((title_id, _), button)| OpticalMenuTitleButtons {
            title_id: (*title_id).into(),
            buttons: vec![OpticalMenuButtonRef { page: 0, button }],
        })
        .collect();
    menu
}

/// Keep `menu` as the menu of the import.
fn keep(harness: &Harness, menu: OpticalDiscMenu) {
    harness.import_folder();
    let menus = menu_folder(harness.scratch(), IMPORT_ID).unwrap();
    std::fs::create_dir_all(menus).unwrap();
    write_index_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, menu).unwrap();
}

/// Keep a menu of `titles` as [`menu`] makes it, of whose text `text` is
/// known.
pub(in crate::optical) fn keep_menu(
    harness: &Harness,
    titles: &[(&str, Option<&str>)],
    language: Option<&str>,
    text: OpticalMenuTextRead,
) {
    keep(harness, menu(titles, language, text));
}

async fn status(harness: &Harness) -> OpticalMenuTextStatus {
    let row = harness.imports.row.lock().unwrap().clone().unwrap();
    harness.app.optical_menu_text(&row).await.0
}

#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn the_kept_menu_says_how_its_text_was_read() {
    let harness = Harness::new(OpticalReadPhase::Reading);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::NotReady);
    for (text, expected) in [
        (OpticalMenuTextRead::Read, OpticalMenuTextStatus::Read),
        (OpticalMenuTextRead::Failed, OpticalMenuTextStatus::Failed),
        (
            OpticalMenuTextRead::NotAttempted,
            OpticalMenuTextStatus::Unavailable,
        ),
    ] {
        keep_menu(&harness, &[("00001", None)], None, text);
        assert_eq!(status(&harness).await, expected);
    }
    // The menu was read, and no button of it is known to play a title.
    keep_menu(&harness, &[], None, OpticalMenuTextRead::Read);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::NoTitles);
    keep_menu(&harness, &[], None, OpticalMenuTextRead::Failed);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::Failed);
}

#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn a_menu_without_pages_has_no_text_to_wait_for() {
    let harness = Harness::new(OpticalReadPhase::Reading);
    for (menu, expected) in [
        (OpticalMenuStatus::Java, OpticalMenuTextStatus::NoMenu),
        (OpticalMenuStatus::None, OpticalMenuTextStatus::NoMenu),
        (OpticalMenuStatus::NotReady, OpticalMenuTextStatus::NotReady),
    ] {
        keep(&harness, OpticalDiscMenu::of(menu));
        assert_eq!(status(&harness).await, expected, "{menu:?}");
    }
    // Nothing more comes once the read ended.
    harness.set_phase(OpticalReadPhase::Ready);
    assert_eq!(status(&harness).await, OpticalMenuTextStatus::NoMenu);
}

#[cfg_attr(unit_test_group = "8", test)]
fn the_text_read_has_the_language_of_the_pages_it_was_read_on() {
    let read = OpticalMenuTextRead::Read;
    let of = |menu: &OpticalDiscMenu| language_read(menu);
    let both = [("00001", Some("一")), ("00002", None)];
    assert_eq!(of(&menu(&both, Some("ja"), read)), MenuLanguage::Ja);
    assert_eq!(of(&menu(&both, None, read)), MenuLanguage::Unknown);
    let mut silent = menu(&[("00001", None)], Some("ja"), read);
    assert_eq!(of(&silent), MenuLanguage::Unknown);
    // Words in the page's frame count as well.
    silent.pages[0].buttons[0].painted = vec![OpticalPaintedWords {
        place: OpticalMenuWordsPlace::Left,
        at: AT,
        text: Some("一".into()),
    }];
    assert_eq!(of(&silent), MenuLanguage::Ja);
    // Without words on a title's button, those that lead to a page count.
    let mut links = menu(&[("00001", None)], Some("ja"), read);
    let link = &mut links.pages[0].buttons[1];
    link.text = Some("一".into());
    assert_eq!(of(&links), MenuLanguage::Unknown);
    links.pages[0].buttons[1].targets = vec![OpticalMenuTarget {
        kind: OpticalMenuTargetKind::Page,
        number: Some(1),
        chapter: None,
        title_set: None,
        audio: None,
        subtitle: None,
        angle: None,
        computed: false,
        by_running: false,
        run: Vec::new(),
        resolved: ResolvedMenuTarget::Page { page: 1 },
    }];
    assert_eq!(of(&links), MenuLanguage::Ja);
}
