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
            painted: Vec::new(),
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
        code: crate::transcoding::jobs::refusal::PassEndCode::Pass(
            scryer_transcode_link::messages::PassEnd::Unknown,
        ),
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

/// A disc whose navigation files say its menu is a Java program has no text
/// to wait for, before anything of its menu is kept.
#[tokio::test]
async fn a_java_menu_has_no_text_to_wait_for() {
    use crate::optical::early_menu::tests::with_the_reader::fixture;
    use crate::optical::menu_fixture::{java_files, menu_disc};
    for (files, expected) in [
        (java_files(), OpticalMenuTextStatus::NoMenu),
        (menu_disc(8, 4), OpticalMenuTextStatus::NotReady),
    ] {
        let f = fixture(&files, false, Ok(Vec::new()));
        assert_eq!(status(&f.harness).await, expected);
    }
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

/// Words painted into the frame a DVD menu's page is drawn over.
mod painted {
    use super::*;
    use crate::optical::early_menu::tests::with_the_reader::{Fixture, fixture, frame_of, put};
    use crate::optical::folder::TREE_FOLDER;
    use crate::optical::menu::OpticalMenuBackground;
    use crate::optical::menu_fixture::{DVD_MENU, dvd_menu, dvd_menu_disc};
    use crate::optical::menu_painted::OpticalMenuWordsPlace as Place;
    use crate::optical::test_harness::{piece, read_job};
    use scryer_domain::OpticalMenuFetch;
    use std::path::PathBuf;

    const PICTURES_ALONE: &str = "worker-pictures-alone";
    /// The clip of every page here: the second and third sectors of the
    /// menu's file, and of what is fetched ahead of it.
    const SECTOR: u64 = 2048;

    fn rect(x: u16, y: u16, width: u16, height: u16) -> OpticalMenuRect {
        OpticalMenuRect {
            x,
            y,
            width,
            height,
        }
    }

    /// A DVD whose disc is here when `whole`, with workers that read text.
    fn dvd(whole: bool) -> Fixture {
        let disc = dvd_menu_disc(8, 4);
        let answer = Ok::<_, OpticalMenuFetch>(frame_of(DVD_MENU, dvd_menu(8)));
        let mut f = fixture(&disc, true, answer);
        let link = f.harness.link.clone();
        link.menu_text_workers.lock().unwrap().push(WORKER.into());
        if whole {
            f.harness.app.services.config.transcode_worker_connections = link;
            f.harness.set_phase(OpticalReadPhase::Ready);
            let tree = f.harness.import_folder().join(TREE_FOLDER);
            for (path, bytes) in &disc {
                put(&tree, path, bytes);
            }
        }
        f
    }

    /// The kept menu made one of a list: two rows of two buttons, each pair
    /// after its row's words, and `more` pages like it over the same clip.
    /// None of the first page's buttons has a picture, but for the last.
    fn keep_list(harness: &Harness, more: u32, background: bool) {
        keep_menu(harness, &["00800"], None);
        let mut menu = OpticalDiscMenu::clone(
            &cached_menu_blocking(&harness.previews(), harness.scratch(), IMPORT_ID)
                .unwrap()
                .unwrap(),
        );
        let mut page = menu.pages.remove(0);
        let worded = page.buttons.remove(0);
        let rects = [
            rect(440, 100, 100, 32),
            rect(550, 100, 100, 32),
            rect(440, 140, 100, 32),
            rect(550, 140, 100, 32),
            rect(300, 300, 40, 16),
        ];
        (page.width, page.height) = (720, 480);
        page.background = background.then(|| OpticalMenuBackground {
            clip: format!("{DVD_MENU}#0-1"),
            time_seconds: 0.5,
        });
        page.buttons = rects
            .iter()
            .zip(0..)
            .map(|(rect, number)| OpticalMenuButton {
                number,
                rect: *rect,
                pictures: Vec::new(),
                ..worded.clone()
            })
            .collect();
        page.buttons[4].pictures = worded.pictures.clone();
        page.look_behind(&[true, true, true, true, false]);
        menu.pages = (0..=more)
            .map(|number| {
                let mut page = page.clone();
                page.number = number;
                page
            })
            .collect();
        let led = |page| (0..5).map(move |button| OpticalMenuButtonRef { page, button });
        menu.titles[0].buttons = (0..=more).flat_map(led).collect();
        write_index_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, menu).unwrap();
    }

    fn kept(harness: &Harness) -> OpticalDiscMenu {
        let menu = cached_menu_blocking(&OpticalPreviews::default(), harness.scratch(), IMPORT_ID);
        OpticalDiscMenu::clone(&menu.unwrap().unwrap())
    }

    fn text_at(menu: &OpticalDiscMenu, page: usize, button: usize, place: Place) -> Option<&str> {
        let painted = &menu.pages[page].buttons[button].painted;
        let found = painted.iter().find(|painted| painted.place == place);
        found.and_then(|painted| painted.text.as_deref())
    }

    #[tokio::test]
    async fn a_pages_frame_is_read_where_its_wordless_buttons_stand() {
        let f = dvd(true);
        let harness = &f.harness;
        keep_list(harness, 1, true);
        assert_eq!(status(harness).await, OpticalMenuTextStatus::Reading);
        let start = started(harness);
        assert!(start.spec.validate().is_ok(), "{:?}", start.spec);
        let asked = start.spec.menu_text.clone().unwrap();
        // The worded button of each page is read from its own picture.
        assert_eq!(asked.pictures, 2);
        assert_eq!(asked.frames.len(), 2);
        let tree = harness.import_folder().join(TREE_FOLDER);
        let TranscodeSource::Extents(extents) = &start.source else {
            panic!("a clip and a reel");
        };
        let [clip, reel] = extents.as_slice() else {
            panic!("two pages share one clip: {extents:?}");
        };
        assert_eq!(clip.path, tree.join(DVD_MENU));
        assert_eq!((clip.offset, clip.length), (0, 2 * SECTOR));
        assert_eq!(asked.reel_at, clip.length);
        assert_eq!(std::fs::metadata(&reel.path).unwrap().len(), reel.length);
        for frame in &asked.frames {
            assert_eq!((frame.at, frame.time_ms), (0, 500));
            assert_eq!((frame.width, frame.height), (720, 480));
            let row = frame
                .areas
                .iter()
                .filter(|area| (area.x, area.y) == (0, 100));
            assert_eq!(
                row.filter(|area| area.height == 32).count(),
                1,
                "the words two buttons share are read once"
            );
        }

        // What an area says goes to every button it was read for.
        let mut texts = vec![read("Resume"), PictureText::Empty];
        for (page, frame) in asked.frames.iter().enumerate() {
            texts.extend(frame.areas.iter().map(|area| {
                if (area.x, area.y, area.height) == (0, 100, 32) {
                    read(&format!("row of page {page}"))
                } else {
                    PictureText::Failed
                }
            }));
        }
        end_pass(harness, TranscodePassOutcome::Done, Some(texts)).await;
        assert_eq!(status(harness).await, OpticalMenuTextStatus::Read);
        let menu = kept(harness);
        for button in 0..2 {
            assert_eq!(
                text_at(&menu, 0, button, Place::Left),
                Some("row of page 0")
            );
            assert_eq!(
                text_at(&menu, 1, button, Place::Left),
                Some("row of page 1")
            );
            assert_eq!(menu.pages[0].buttons[button].text, None);
        }
        assert_eq!(text_at(&menu, 0, 2, Place::Left), None);
        assert_eq!(menu.pages[0].buttons[4].text.as_deref(), Some("Resume"));
        assert_eq!(
            menu.pages[0].painted_areas()[0],
            Some(rect(0, 100, 440, 32)),
            "and its picture is cut from that area"
        );
        assert!(!reel.path.exists());
        assert!(clip.path.exists());
    }

    #[tokio::test]
    async fn a_worker_that_reads_pictures_alone_is_asked_for_nothing_else() {
        let f = dvd(true);
        let harness = &f.harness;
        let alone = &harness.link.picture_only_workers;
        *alone.lock().unwrap() = vec![WORKER.into(), PICTURES_ALONE.into()];
        keep_list(harness, 0, true);
        // A page with nothing but painted words has nothing for it, and is
        // not kept as read or as failed.
        let mut menu = kept(harness);
        menu.titles[0].buttons.truncate(4);
        let all = kept(harness);
        write_index_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, menu).unwrap();
        assert_eq!(status(harness).await, OpticalMenuTextStatus::Unavailable);
        assert_eq!(kept(harness).text, None);
        assert!(harness.link.started.lock().unwrap().is_empty());
        // The picture of the worded button is read all the same.
        write_index_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, all).unwrap();
        assert_eq!(status(harness).await, OpticalMenuTextStatus::Reading);
        let start = started(harness);
        let asked = start.spec.menu_text.unwrap();
        assert_eq!((asked.pictures, asked.frames.len()), (1, 0));
        assert!(matches!(start.source, TranscodeSource::File { .. }));
    }

    #[tokio::test]
    async fn frames_go_to_the_worker_that_reads_them() {
        let f = dvd(true);
        let harness = &f.harness;
        harness
            .link
            .menu_text_workers
            .lock()
            .unwrap()
            .insert(0, PICTURES_ALONE.into());
        harness
            .link
            .picture_only_workers
            .lock()
            .unwrap()
            .push(PICTURES_ALONE.into());
        keep_list(harness, 0, true);
        assert_eq!(status(harness).await, OpticalMenuTextStatus::Reading);
        assert_eq!(harness.link.started.lock().unwrap()[0].0, WORKER);
    }

    #[tokio::test]
    async fn a_page_with_no_words_and_no_frame_ends_read_without_any() {
        let f = dvd(true);
        let harness = &f.harness;
        keep_list(harness, 0, false);
        let mut menu = kept(harness);
        menu.titles[0].buttons.truncate(4);
        write_index_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, menu).unwrap();
        assert_eq!(status(harness).await, OpticalMenuTextStatus::Read);
        assert_eq!(kept(harness).text, Some(OpticalMenuTextRead::Read));
        assert!(harness.link.started.lock().unwrap().is_empty());
    }

    /// The clips a job reads, before its reel.
    fn clips(harness: &Harness) -> Vec<(PathBuf, u64, u64)> {
        let TranscodeSource::Extents(mut extents) = started(harness).source else {
            panic!("clips and a reel");
        };
        extents.pop();
        extents
            .into_iter()
            .map(|extent| (extent.path, extent.offset, extent.length))
            .collect()
    }

    #[tokio::test]
    async fn the_clip_fetched_ahead_is_read_before_the_disc_is_here() {
        // Neither the disc nor its menu's clip is here.
        let mut none = dvd(false);
        none.harness.set_phase(OpticalReadPhase::Reading);
        none.harness
            .app
            .services
            .config
            .transcode_worker_connections = none.harness.link.clone();
        keep_list(&none.harness, 0, true);
        assert_eq!(status(&none.harness).await, OpticalMenuTextStatus::NotReady);
        assert_eq!(kept(&none.harness).text, None);

        let mut f = dvd(false);
        f.fetch().await;
        f.harness.app.services.config.transcode_worker_connections = f.harness.link.clone();
        f.harness.set_phase(OpticalReadPhase::Reading);
        // The fetch drew the disc's own menu.
        keep_list(&f.harness, 0, true);
        assert_eq!(status(&f.harness).await, OpticalMenuTextStatus::Reading);
        let read_from = clips(&f.harness);
        let [(path, offset, length)] = read_from.as_slice() else {
            panic!("one clip: {read_from:?}");
        };
        assert_eq!(*length, 2 * SECTOR);
        let bytes = std::fs::read(path).unwrap();
        let from = *offset as usize;
        assert_eq!(bytes[from..from + *length as usize], dvd_menu(8));
        assert!(
            f.harness.previews().reads_menu_clips(IMPORT_ID),
            "the clips stay while they are read"
        );
        let worker = started(&f.harness).spec.menu_text.unwrap();
        let count = usize::from(worker.pictures) + worker.frames[0].areas.len();
        end_pass(
            &f.harness,
            TranscodePassOutcome::Done,
            Some(vec![PictureText::Empty; count]),
        )
        .await;
        assert!(!f.harness.previews().reads_menu_clips(IMPORT_ID));
        assert_eq!(kept(&f.harness).text, Some(OpticalMenuTextRead::Read));
    }

    /// The end of a read moves the files it delivered. A pass that was
    /// reading them fails for that, which says nothing of the menu.
    #[tokio::test]
    async fn a_pass_whose_files_the_reads_end_moved_is_asked_for_again() {
        let mut f = dvd(false);
        f.harness.app.services.config.transcode_worker_connections = f.harness.link.clone();
        keep_list(&f.harness, 0, true);
        let listing =
            crate::optical::folder::read_listing_blocking(f.harness.scratch(), IMPORT_ID).unwrap();
        let streams: Vec<(&str, u64)> = listing
            .streams()
            .map(|file| (file.path.as_str(), file.length))
            .collect();
        let menu = streams.iter().position(|(path, _)| *path == DVD_MENU);
        let menu = menu.unwrap() as u32;
        let delivered = f.harness.import_folder().join("delivered");
        std::fs::write(&delivered, dvd_menu(8)).unwrap();
        let mut job = read_job(&streams);
        job.ledger.pieces.push(piece(menu, &delivered, 2 * SECTOR));
        f.harness.set_phase(OpticalReadPhase::Reading);
        f.harness.start_read(&job).await;
        assert_eq!(status(&f.harness).await, OpticalMenuTextStatus::Reading);
        assert_eq!(clips(&f.harness), [(delivered, 0, 2 * SECTOR)]);
        job.optical.as_mut().unwrap().placement =
            Some(crate::transcoding::jobs::OpticalPlacement::Moving);
        f.harness.store_read(&job).await;
        end_pass(&f.harness, TranscodePassOutcome::Failed, None).await;
        assert_eq!(kept(&f.harness).text, None);
    }
}
