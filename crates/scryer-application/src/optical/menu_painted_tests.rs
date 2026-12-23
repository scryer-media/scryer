use OpticalMenuWordsPlace as Place;

use super::*;
use crate::optical::menu::{OpticalMenuBackground, OpticalMenuButton};

const SIZE: (u16, u16) = (720, 480);

fn rect(x: u16, y: u16, width: u16, height: u16) -> OpticalMenuRect {
    OpticalMenuRect {
        x,
        y,
        width,
        height,
    }
}

fn edges(rect: OpticalMenuRect) -> Edges {
    Edges {
        left: rect.x.into(),
        top: rect.y.into(),
        right: (rect.x + rect.width).into(),
        bottom: (rect.y + rect.height).into(),
    }
}

/// The area at `place` of the button `index`.
fn at(rects: &[OpticalMenuRect], index: usize, place: Place) -> Option<OpticalMenuRect> {
    areas(SIZE, rects, index)
        .into_iter()
        .find(|(found, _)| *found == place)
        .map(|(_, rect)| rect)
}

/// A page of `rects` drawn over a frame, no button with words of its own.
fn page(rects: &[OpticalMenuRect]) -> OpticalMenuPage {
    let mut page = OpticalMenuPage {
        number: 0,
        id: 0,
        playlist: None,
        menu_titles: Vec::new(),
        passes_on: false,
        width: SIZE.0,
        height: SIZE.1,
        background: Some(OpticalMenuBackground {
            clip: "VIDEO_TS/VTS_01_0.VOB#0-1".into(),
            time_seconds: 0.0,
        }),
        composites: Vec::new(),
        buttons: rects
            .iter()
            .zip(0..)
            .map(|(rect, number)| OpticalMenuButton {
                number,
                id: 0,
                auto_action: false,
                rect: *rect,
                pictures: Vec::new(),
                targets: Vec::new(),
                text: None,
                painted: Vec::new(),
            })
            .collect(),
        language: None,
    };
    page.look_behind(&vec![true; rects.len()]);
    page
}

fn read_at(page: &mut OpticalMenuPage, button: usize, place: Place, text: &str) {
    page.buttons[button]
        .painted
        .iter_mut()
        .find(|painted| painted.place == place)
        .unwrap()
        .text = Some(text.into());
}

/// Rows of a list with two buttons to the right of each row's words.
fn list_of_pairs() -> Vec<OpticalMenuRect> {
    [100, 140, 180, 260]
        .into_iter()
        .flat_map(|y| [rect(440, y, 100, 32), rect(550, y, 100, 32)])
        .collect()
}

#[test]
fn a_picture_with_nothing_or_one_plain_box_on_it_shows_no_words() {
    let picture = |cells: &str| -> Vec<u8> {
        cells
            .bytes()
            .flat_map(|cell| match cell {
                b'#' => [9, 9, 9, 128],
                b'o' => [200, 9, 9, 255],
                b'-' => [7, 7, 7, 8],
                _ => [0; 4],
            })
            .collect()
    };
    for (cells, none) in [
        ("............", true),
        ("############", true),
        (".##..##.....", true),
        ("-##--##-----", true),
        (".##..#......", false),
        ("#.#.#.#.#.#.", false),
        (".#o..#o.....", false),
    ] {
        assert_eq!(shows_no_words(4, &picture(cells)), none, "{cells}");
    }
    assert!(shows_no_words(0, &[]));
}

#[test]
fn both_buttons_of_a_row_are_given_the_words_they_stand_beside() {
    let rects = list_of_pairs();
    let first = Some(rect(0, 100, 440, 32));
    assert_eq!(at(&rects, 0, Place::Left), first);
    assert_eq!(
        at(&rects, 1, Place::Left),
        first,
        "past its neighbour, which no words fit before"
    );
    assert_eq!(at(&rects, 0, Place::Right), None, "70 pixels are no line");
    // The rows are tight, but for the space over the last one.
    assert_eq!(at(&rects, 2, Place::LeftAndAbove), None);
    assert_eq!(
        at(&rects, 6, Place::LeftAndAbove),
        Some(rect(0, 228, 440, 64))
    );
    assert_eq!(
        at(&rects, 7, Place::LeftAndAbove),
        Some(rect(0, 228, 440, 64))
    );
}

#[test]
fn a_marker_before_its_words_is_given_the_rest_of_the_row() {
    let rects = [rect(60, 100, 30, 30), rect(60, 150, 30, 30)];
    assert_eq!(at(&rects, 1, Place::Right), Some(rect(90, 150, 630, 30)));
    // In two columns, the row ends at the next column's marker.
    let columns = [rect(20, 100, 30, 30), rect(380, 100, 30, 30)];
    assert_eq!(at(&columns, 0, Place::Right), Some(rect(50, 100, 330, 30)));
    assert_eq!(at(&columns, 1, Place::Right), Some(rect(410, 100, 310, 30)));
}

#[test]
fn a_picture_with_a_caption_is_given_the_bands_over_and_under_it() {
    // Three stills side by side, two rows of them.
    let rects: Vec<_> = [60, 270]
        .into_iter()
        .flat_map(|y| [20, 260, 500].map(|x| rect(x, y, 200, 120)))
        .collect();
    assert_eq!(at(&rects, 1, Place::Below), Some(rect(260, 180, 200, 90)));
    assert_eq!(at(&rects, 4, Place::Above), Some(rect(260, 180, 200, 90)));
    assert_eq!(at(&rects, 4, Place::Below), Some(rect(260, 390, 200, 90)));
    assert_eq!(at(&rects, 1, Place::Left), None);
    // The areas of one button never reach into another.
    for index in 0..rects.len() {
        for (place, area) in areas(SIZE, &rects, index) {
            for (other, rect) in rects.iter().enumerate() {
                assert!(
                    other == index || !edges(area).meets(edges(*rect)),
                    "{place:?} of {index} reaches {other}"
                );
            }
        }
    }
}

#[test]
fn every_area_lies_on_the_page_whatever_the_buttons_are() {
    let odd = [
        rect(0, 0, 0, 0),
        rect(719, 479, 50, 50),
        rect(0, 0, u16::MAX, u16::MAX),
        rect(u16::MAX, u16::MAX, 1, 1),
        rect(100, 100, 40, 1),
        rect(100, 100, 40, 1),
        rect(700, 100, 40, 200),
    ];
    for index in 0..=odd.len() {
        for (place, area) in areas(SIZE, &odd, index) {
            assert!(area.width > 0 && area.height > 0, "{place:?} of {index}");
            assert!(area.x + area.width <= SIZE.0 && area.y + area.height <= SIZE.1);
        }
    }
    assert!(areas(SIZE, &odd, 0).is_empty());
    assert!(areas((0, 0), &odd, 1).is_empty());
}

#[test]
fn only_a_wordless_button_on_a_frame_is_looked_behind() {
    let rects = list_of_pairs();
    let mut drawn = page(&rects);
    drawn
        .buttons
        .iter_mut()
        .for_each(|button| button.painted.clear());
    drawn.look_behind(&[false, true]);
    let looked: Vec<bool> = drawn
        .buttons
        .iter()
        .map(|button| !button.painted.is_empty())
        .collect();
    assert_eq!(looked[..3], [false, true, false]);
    assert_eq!(drawn.painted_areas()[0], None);
    drawn.buttons[1].painted.clear();
    drawn.background = None;
    drawn.look_behind(&[true, true]);
    assert!(drawn.buttons.iter().all(|button| button.painted.is_empty()));
}

/// The area whose words tell a button is the one its picture is cut from.
#[test]
fn a_button_is_shown_by_the_area_its_words_were_read_in() {
    let rects = list_of_pairs();
    let mut drawn = page(&rects);
    let own = at(&rects, 0, Place::OnButton);
    assert_eq!(drawn.painted_areas()[0], own, "nothing is read yet");
    for row in 0..4 {
        for (button, text) in [(row * 2, "PART A"), (row * 2 + 1, "Part B.")] {
            read_at(&mut drawn, button, Place::OnButton, text);
            read_at(&mut drawn, button, Place::Left, "3. Revenge Match");
        }
    }
    let row = Some(rect(0, 100, 440, 32));
    assert_eq!(drawn.painted_areas()[..2], [row, row]);
    // Words no other button has tell it by themselves.
    read_at(&mut drawn, 0, Place::OnButton, "Main menu");
    assert_eq!(drawn.painted_areas()[..2], [own, row]);
}
