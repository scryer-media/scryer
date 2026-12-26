use OpticalMenuWordsPlace as Place;

use super::*;
use crate::optical::menu::{OpticalMenuBackground, OpticalMenuButton};

fn rect(x: u16, y: u16, width: u16, height: u16) -> OpticalMenuRect {
    OpticalMenuRect {
        x,
        y,
        width,
        height,
    }
}

/// Rows of a list with two buttons to the right of each row's words, each
/// looked for on it and to its left, where nothing was read yet.
fn list_of_pairs() -> OpticalMenuPage {
    let rects = [100, 140, 180, 260]
        .into_iter()
        .flat_map(|y| [rect(440, y, 100, 32), rect(550, y, 100, 32)]);
    OpticalMenuPage {
        number: 0,
        id: 0,
        playlist: None,
        menu_titles: Vec::new(),
        passes_on: false,
        width: 720,
        height: 480,
        aspect: None,
        wide_fit: None,
        background: OpticalMenuBackground::Included,
        still: None,
        buttons: rects
            .zip(0..)
            .map(|(at, number)| OpticalMenuButton {
                number,
                id: 0,
                auto_action: false,
                rect: at,
                pictures: Vec::new(),
                targets: Vec::new(),
                text: None,
                written: None,
                edge: None,
                depends_on: None,
                painted: [(Place::OnButton, at), (Place::Left, rect(0, at.y, 440, 32))]
                    .map(|(place, at)| OpticalPaintedWords {
                        place,
                        at,
                        text: None,
                    })
                    .to_vec(),
            })
            .collect(),
        language: None,
    }
}

fn read_at(page: &mut OpticalMenuPage, button: usize, place: Place, text: &str) {
    page.buttons[button]
        .painted
        .iter_mut()
        .find(|painted| painted.place == place)
        .unwrap()
        .text = Some(text.into());
}

/// The words beside a button show it only where its own do not tell it from
/// the page's others.
#[test]
fn a_button_is_shown_by_the_words_that_tell_it() {
    let mut page = list_of_pairs();
    assert_eq!(page.words_beside(), [None; 8], "nothing is read");
    for row in 0..4 {
        for (button, text) in [(row * 2, "PART A"), (row * 2 + 1, "Part B.")] {
            read_at(&mut page, button, Place::OnButton, text);
            read_at(&mut page, button, Place::Left, "3. Revenge Match");
        }
    }
    let row = Some(rect(0, 100, 440, 32));
    assert_eq!(page.words_beside()[..2], [row, row]);
    // Words no other button has tell it by themselves, in the frame or on
    // its own picture.
    read_at(&mut page, 0, Place::OnButton, "Main menu");
    assert_eq!(page.words_beside()[..2], [None, row]);
    page.buttons[1].text = Some("Extras".into());
    assert_eq!(page.words_beside()[..2], [None, None]);
    // Marks without a letter are no words.
    read_at(&mut page, 2, Place::Left, "...");
    assert_eq!(page.words_beside()[2], None);
}
