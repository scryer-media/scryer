use std::rc::Rc;

use scryer_image_processing::Rgba8;
use scryer_transcode_bdj::{
    BdjError, DiscTree, EntryKind, Label, Labelled, LimitKind, MenuMap, MenuPath, MenuPlayList,
    Rect, RemoteKey, RunEnd, Usage, WalkFault, WalkStop,
};
use scryer_transcode_menu::Picture;

use super::walking::{FrameDisc, WalkedMenu, compose, keep_walked_blocking, read_map};
use super::*;
use crate::optical::early_menu::tests::with_the_reader::{Fixture, java_fixture, java_frame};
use crate::optical::menu::{OpticalMenuOrigin, OpticalMenuStatus, menu_folder};
use crate::optical::menu_fixture::{java_files, menu_disc};
use crate::optical::test_harness::{IMPORT_ID, stranger};

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0; 4];

fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn image(name: &str, source: Rect, place: Rect) -> Labelled {
    Labelled {
        label: Label::Image {
            name: name.into(),
            source,
        },
        place,
    }
}

fn text(text: &str) -> Labelled {
    Labelled {
        label: Label::Text { text: text.into() },
        place: rect(0, 0, 40, 10),
    }
}

/// An image `width` pixels wide of `pixels`.
fn pixels(width: u16, pixels: &[[u8; 4]]) -> Picture {
    Picture {
        width,
        height: (pixels.len() / usize::from(width)) as u16,
        rgba: pixels.concat(),
    }
}

/// `labels` drawn with every image being `sheet`.
fn drawn(labels: &[Labelled], sheet: &Picture) -> Option<(Picture, (u16, u16))> {
    let sheet =
        Rgba8::from_vec(sheet.width.into(), sheet.height.into(), sheet.rgba.clone()).map(Rc::new);
    compose(labels, &mut |_| sheet.clone())
}

fn path(keys: &[RemoteKey], highlighted: Vec<Labelled>) -> MenuPath {
    MenuPath {
        keys: keys.to_vec(),
        title: 0,
        play_item: None,
        mark: None,
        before: vec![],
        labels: highlighted.clone(),
        highlighted,
    }
}

fn list(playlist: u32, paths: Vec<MenuPath>) -> MenuPlayList {
    MenuPlayList {
        playlist,
        duration_ns: 1,
        paths,
        more_paths: 0,
    }
}

fn map(playlists: Vec<MenuPlayList>) -> MenuMap {
    MenuMap {
        playlists,
        startup: vec![],
        background: vec![],
        unreached: vec![],
        other_titles: vec![],
        faults: vec![],
        stopped: None,
        screens: 1,
        untried: 0,
        tries: 1,
        missing: vec![],
        refused: vec![],
        usage: Usage::default(),
    }
}

/// `map` read with every image file being a red pixel.
fn read(map: &MenuMap) -> Option<WalkedMenu> {
    let file = pixels(1, &[RED]).to_png().unwrap();
    read_map(map, &|| false, &mut |_| Some(file.clone()))
}

/// A worker names the files in upper case; the disc's program does not.
#[test]
fn files_are_found_in_any_case() {
    let mut disc = FrameDisc::default();
    disc.insert("BDMV/JAR/00000.JAR", b"synthetic");
    assert_eq!(
        disc.stat("BDMV/JAR/00000.jar"),
        Some(EntryKind::File { size: 9 })
    );
    assert_eq!(disc.stat("bdmv/jar"), Some(EntryKind::Directory));
    assert_eq!(disc.read("BDMV/JAR/00000.jar").unwrap(), b"synthetic");
    assert_eq!(disc.list("BDMV/jar").len(), 1);
    assert_eq!(disc.stat("BDMV/JAR/00001.jar"), None);
}

/// Each image's own part of its sheet, where the menu has it, in a picture
/// of the part of the screen they cover together.
#[test]
fn a_highlighted_item_is_cut_from_the_screen() {
    let sheet = pixels(2, &[RED, BLUE]);
    let labels = [
        image("sheet.png", rect(1, 0, 1, 1), rect(501, 300, 1, 1)),
        text("not drawn"),
        image("sheet.png", rect(0, 0, 1, 1), rect(500, 300, 1, 1)),
    ];
    assert_eq!(
        drawn(&labels, &sheet),
        Some((pixels(2, &[RED, BLUE]), (500, 300)))
    );
    // Scaled as the menu scales it.
    let scaled = [image("sheet.png", rect(0, 0, 2, 1), rect(10, 10, 4, 2))];
    let row = [RED, RED, BLUE, BLUE];
    assert_eq!(
        drawn(&scaled, &sheet),
        Some((pixels(4, &[row, row].concat()), (10, 10)))
    );
}

/// What an image leaves empty around an item is not part of its picture.
#[test]
fn the_empty_rim_of_an_image_is_cut_away() {
    let sheet = pixels(3, &[CLEAR, CLEAR, CLEAR, CLEAR, RED, CLEAR]);
    let whole = [image("overlay.png", rect(0, 0, 3, 2), rect(0, 0, 3, 2))];
    assert_eq!(drawn(&whole, &sheet), Some((pixels(1, &[RED]), (1, 1))));
}

#[test]
fn a_half_clear_pixel_is_mixed_with_the_one_under_it() {
    let sheet = pixels(2, &[RED, [0, 0, 255, 128]]);
    let at = rect(0, 0, 1, 1);
    let labels = [
        image("sheet.png", rect(0, 0, 1, 1), at),
        image("sheet.png", rect(1, 0, 1, 1), at),
    ];
    assert_eq!(
        drawn(&labels, &sheet),
        Some((pixels(1, &[[127, 0, 128, 255]]), (0, 0)))
    );
}

#[test]
fn an_item_that_shows_no_image_has_no_picture() {
    let at = rect(5, 5, 1, 1);
    let clear = [image("sheet.png", rect(0, 0, 1, 1), at)];
    assert_eq!(drawn(&clear, &pixels(1, &[CLEAR])), None);
    for labels in [
        vec![],
        vec![text("Synthetic")],
        // Outside its image, off the screen, and of no size.
        vec![image("sheet.png", rect(7, 7, 1, 1), at)],
        vec![image("sheet.png", rect(0, 0, 1, 1), rect(-9, 0, 2, 2))],
        vec![image(
            "sheet.png",
            rect(0, 0, 1, 1),
            rect(i32::MAX, 0, i32::MAX, 2),
        )],
        vec![image("sheet.png", rect(0, 0, 0, 1), at)],
    ] {
        assert_eq!(drawn(&labels, &pixels(1, &[RED])), None, "{labels:?}");
    }
    // One the disc's program made itself has no file.
    let labels = [image("image-0", rect(0, 0, 1, 1), at)];
    assert_eq!(compose(&labels, &mut |_| None), None);
}

/// The archive an image is in is opened for it once, found or not.
#[test]
fn each_image_is_asked_for_once() {
    let at = rect(0, 0, 1, 1);
    let lists = (0..3)
        .map(|n| {
            let labels = vec![image("sheet.png", at, at), image("image-0", at, at)];
            list(n, vec![path(&[RemoteKey::Enter], labels)])
        })
        .collect();
    let file = pixels(1, &[RED]).to_png().unwrap();
    let mut asked = Vec::new();
    let walked = read_map(&map(lists), &|| false, &mut |name| {
        asked.push(name.to_owned());
        (name == "sheet.png").then(|| file.clone())
    })
    .unwrap();
    assert_eq!(asked, ["sheet.png", "image-0"]);
    assert_eq!(walked.pictures.len(), 3);
}

/// The shortest way a remote control has, its picture and its text; an item
/// only reached by another key is left out.
#[test]
fn each_item_keeps_its_shortest_way() {
    let item = image("item.png", rect(0, 0, 1, 1), rect(3, 4, 1, 1));
    let walked = read(&map(vec![
        list(
            800,
            vec![
                path(&[RemoteKey::Digit(3), RemoteKey::Enter], vec![item.clone()]),
                path(
                    &[RemoteKey::Down, RemoteKey::Enter],
                    vec![item, text(" Synthetic One "), text(" ")],
                ),
                path(
                    &[RemoteKey::Down, RemoteKey::Down, RemoteKey::Enter],
                    vec![],
                ),
            ],
        ),
        list(801, vec![path(&[RemoteKey::Popup], vec![])]),
        list(802, vec![path(&[RemoteKey::Red], vec![])]),
    ]))
    .unwrap();
    assert_eq!(walked.menu.state, OpticalJavaMenuState::Complete);
    let [first, second] = walked.menu.items.as_slice() else {
        panic!("{:?}", walked.menu.items);
    };
    assert_eq!(first.playlist, 800);
    assert_eq!(
        first.keys,
        [OpticalRemoteKey::Down, OpticalRemoteKey::Enter]
    );
    assert_eq!(
        first.picture,
        Some(OpticalJavaPicture {
            x: 3,
            y: 4,
            width: 1,
            height: 1
        })
    );
    assert_eq!(first.texts, ["Synthetic One"]);
    assert_eq!((second.playlist, second.picture), (801, None));
    assert_eq!(walked.pictures.len(), 1);
    assert_eq!(walked.pictures[0].0, 800);
}

#[test]
fn how_a_walk_ended_is_typed() {
    let found = || map(vec![list(1, vec![path(&[RemoteKey::Enter], vec![])])]);
    for (stopped, expected) in [
        (WalkStop::Depth, OpticalJavaMenuStop::Depth),
        (WalkStop::Screens, OpticalJavaMenuStop::Screens),
        (WalkStop::Instructions, OpticalJavaMenuStop::Instructions),
    ] {
        let mut map = found();
        map.stopped = Some(stopped);
        let menu = read(&map).unwrap().menu;
        assert_eq!(menu.state, OpticalJavaMenuState::Partial(expected));
        assert_eq!(menu.items.len(), 1);
    }
    let mut cancelled = found();
    cancelled.stopped = Some(WalkStop::Cancelled);
    assert!(read(&cancelled).is_none());

    let fault = |keys: &[RemoteKey], end| WalkFault {
        keys: keys.to_vec(),
        end,
    };
    let limit = || {
        RunEnd::Failed(BdjError::Limit {
            which: LimitKind::HeapBytes,
        })
    };
    for (faults, expected) in [
        (
            vec![fault(&[], RunEnd::Finished)],
            OpticalJavaMenuState::Failed(OpticalJavaMenuFault::ProgramEnded),
        ),
        (
            vec![fault(&[], limit())],
            OpticalJavaMenuState::Failed(OpticalJavaMenuFault::LimitReached),
        ),
        // One key ended a run; the menu itself was there.
        (
            vec![fault(&[RemoteKey::Enter], limit())],
            OpticalJavaMenuState::Complete,
        ),
    ] {
        let mut map = map(vec![]);
        map.faults = faults;
        assert_eq!(read(&map).unwrap().menu.state, expected);
    }
}

#[test]
fn a_menu_that_plays_everything_is_bounded() {
    let lists = (0..2_000)
        .map(|n| list(n, vec![path(&[RemoteKey::Enter], vec![])]))
        .collect();
    assert_eq!(read(&map(lists)).unwrap().menu.items.len(), MAX_JAVA_ITEMS);
}

/// [`menu_disc`] with a Java menu.
fn disc() -> Vec<(&'static str, Vec<u8>)> {
    let mut disc = menu_disc(8, 4);
    disc[0] = java_files().swap_remove(0);
    disc
}

/// A disc whose Java menu was run: an item for its episode, with a picture,
/// one for a playlist the disc does not have, and one without a picture.
fn kept() -> Fixture {
    let f = java_fixture(&disc(), java_frame(&disc()));
    let item = || image("item.png", rect(0, 0, 1, 1), rect(3, 4, 1, 1));
    let walked = read(&map(vec![
        list(2, vec![path(&[RemoteKey::Up], vec![])]),
        list(10, vec![path(&[RemoteKey::Enter], vec![item()])]),
        list(77, vec![path(&[RemoteKey::Left], vec![item()])]),
    ]))
    .unwrap();
    keep_walked_blocking(
        &f.harness.previews(),
        f.harness.scratch(),
        IMPORT_ID,
        walked,
    )
    .unwrap();
    f
}

fn title_of(java: &OpticalJavaMenu, playlist: u32) -> Option<&str> {
    java.items
        .iter()
        .find(|item| item.playlist == playlist)?
        .title_id
        .as_deref()
}

/// An item belongs to the title of its playlist's number and to no other,
/// and stays with the menu when the read's own files are read for it.
#[tokio::test]
async fn items_belong_to_the_titles_of_their_playlists_through_the_read() {
    let f = kept();
    // As the index file holds it.
    f.harness.previews().menus.forget(IMPORT_ID);
    let before = f.menu().await;
    assert_eq!(before.status, OpticalMenuStatus::Java);
    assert_eq!(before.origin, Some(OpticalMenuOrigin::LibraryFetch));
    let java = before.java.unwrap();
    assert_eq!(title_of(&java, 10), Some("00010"));
    assert_eq!(title_of(&java, 77), None);
    let picture = menu_folder(f.harness.scratch(), IMPORT_ID)
        .unwrap()
        .join(java_picture_file_name(10));
    assert!(picture.exists());

    f.read_ends(&disc());
    let after = f.menu().await;
    assert_eq!(after.origin, Some(OpticalMenuOrigin::FullRead));
    assert_eq!(after.java, Some(java));
    assert!(picture.exists());
}

#[tokio::test]
async fn a_menu_the_read_found_otherwise_keeps_nothing_of_a_run() {
    let f = java_fixture(&disc(), java_frame(&disc()));
    let previews = f.harness.previews();
    let folder = menu_folder(f.harness.scratch(), IMPORT_ID).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    let none = crate::optical::menu::OpticalDiscMenu::of(OpticalMenuStatus::None);
    crate::optical::menu::write_index_blocking(
        &previews,
        f.harness.scratch(),
        IMPORT_ID,
        none.clone(),
    )
    .unwrap();
    let walked = read(&map(vec![])).unwrap();
    keep_walked_blocking(&previews, f.harness.scratch(), IMPORT_ID, walked).unwrap();
    assert_eq!(f.menu().await, none);
}

/// An item's picture is given to who may see the import, and only for an
/// item that has one.
#[tokio::test]
async fn an_items_picture_is_only_for_who_may_see_the_import() {
    let f = kept();
    let app = &f.harness.app;
    let admin = &f.harness.admin;
    let png = app
        .optical_java_menu_picture(admin, IMPORT_ID, 10)
        .await
        .unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    let denied = app
        .optical_java_menu_picture(&stranger(), IMPORT_ID, 10)
        .await
        .unwrap_err();
    assert_eq!(
        denied.reason(),
        Some(crate::error_reasons::integration::LIBRARY_ACCESS_DENIED)
    );
    let other = app
        .optical_java_menu_picture(admin, "another-import", 10)
        .await
        .unwrap_err();
    assert_eq!(other.reason(), Some(OpticalReason::ImportNotFound.code()));
    for playlist in [2, 11] {
        let missing = app
            .optical_java_menu_picture(admin, IMPORT_ID, playlist)
            .await
            .unwrap_err();
        assert_eq!(
            missing.reason(),
            Some(OpticalReason::MenuPictureNotFound.code())
        );
    }
}
