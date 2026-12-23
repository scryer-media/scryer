use super::*;
use crate::optical::menu::{
    OpticalMenuButton, OpticalMenuButtonRef, OpticalMenuPage, OpticalMenuRect, OpticalMenuStatus,
    OpticalMenuTitleButtons,
};
use crate::optical::suggestions::tests::catalog_episode;

fn series(titles: &[&str]) -> Vec<Episode> {
    titles
        .iter()
        .zip(1..)
        .map(|(title, number)| catalog_episode(1, number, Some(title)))
        .collect()
}

/// The number of the episode `text` names among `titles`, counted from one.
fn named(text: &str, titles: &[&str]) -> Option<u32> {
    let episodes = series(titles);
    match Titles::stored(&episodes).named_by(&Form::of(text)) {
        Named::One(episode) => whole_number(episode.episode_number.as_deref()),
        Named::None | Named::Torn => None,
    }
}

const KAIJU: [&str; 6] = [
    "The Man Who Became a Kaiju",
    "The Kaiju Who Defeats Kaiju",
    "Revenge Match",
    "Fortitude 9.8",
    "Joining Up",
    "Sagamihara Neutralization Operation at Daybreak",
];

#[test]
fn each_button_of_a_menu_names_its_episode() {
    let read = [
        "01. The Man Who Became a Kaiju",
        "02. The Kaiju Who Defeats Kaiju",
        "03. Revenge Match",
        "04. Fortitude 9.8",
        // The full stop is read as a comma.
        "05, Joining Up!",
        "06. Sagamihara Neutralization Operation at Daybreak",
    ];
    for (text, number) in read.into_iter().zip(1..) {
        assert_eq!(named(text, &KAIJU), Some(number), "{text}");
    }
    assert_eq!(named("REVENGE  MATCH", &KAIJU), Some(3), "without a number");
    assert_eq!(
        named("Episode 11: Revenge Match", &KAIJU),
        Some(3),
        "a number that is not the episode's does not count against the title"
    );
}

#[test]
fn small_reading_errors_are_allowed_for() {
    assert_eq!(named("03. Rcvenge Mateh", &KAIJU), Some(3), "two of twelve");
    assert_eq!(named("03. Rcvenqe Mateh", &KAIJU), None, "three of twelve");
    assert_eq!(
        named(
            "06. Sagarnihara Neutralizatlon 0peration at Daybreak",
            &KAIJU
        ),
        None,
        "a digit is never an error to allow for"
    );
    assert_eq!(
        named(
            "06. Sagarnihara Neutralizatlon Operation at Daybreak",
            &KAIJU
        ),
        Some(6)
    );
    assert_eq!(named("04. Fortitude 9.6", &KAIJU), None, "another number");
    assert_eq!(named("Dawm", &["Dawn", "Noon"]), None, "too short for any");
}

#[test]
fn a_number_an_empty_text_or_a_letter_names_nothing() {
    for text in [
        "",
        "  ",
        "05",
        "05.",
        "Episode 5",
        "Ep. 05",
        "第5話",
        "제5화",
        "J",
        "?!",
    ] {
        assert_eq!(named(text, &KAIJU), None, "{text:?}");
    }
    let numbered = ["Episode 1", "Episode 2", "3", "第4話"];
    for text in ["01. Episode 1", "Episode 2", "3", "第4話"] {
        assert_eq!(named(text, &numbered), None, "{text:?}");
    }
    for text in ["Play All", "Setup", "Scene Selection"] {
        assert_eq!(named(text, &KAIJU), None, "{text:?}");
    }
}

#[test]
fn of_two_near_identical_titles_only_a_clear_one_is_named() {
    let near = ["The Last Harbour Lamp", "The Lost Harbour Lamp"];
    assert_eq!(named("1. The Last Harbour Lamp", &near), Some(1));
    assert_eq!(named("2. The Lost Harbour Lamp", &near), Some(2));
    assert_eq!(
        named("1. The Lust Harbour Lamp", &near),
        None,
        "equally close to both, and the number does not decide"
    );
    // One edit from the first and two from the second.
    assert_eq!(named("The Last Harbonr Lamp", &near), None);
    assert_eq!(named("1. The Last Harbonr Lamp", &near), Some(1));
    assert_eq!(named("2. The Last Harbonr Lamp", &near), None);
    let same = ["Homecoming", "Homecoming"];
    assert_eq!(named("1. Homecoming", &same), None);
}

#[test]
fn a_title_within_another_is_not_it() {
    let nested = ["The Lantern", "The Lantern Returns"];
    assert_eq!(named("The Lantern", &nested), Some(1));
    assert_eq!(named("The Lantern Returns", &nested), Some(2));
    assert_eq!(named("Lantern", &nested), None);
    assert_eq!(named("The Lantern Returns Home", &nested), None);
}

#[test]
fn a_title_that_starts_with_a_number_is_compared_whole_too() {
    let titles = ["12 Quiet Hours", "Quiet Harbour"];
    assert_eq!(named("12 Quiet Hours", &titles), Some(1));
    assert_eq!(named("01. 12 Quiet Hours", &titles), Some(1));
    assert_eq!(named("9th Gate", &["Gate House", "9th Gate"]), Some(2));
}

#[test]
fn other_scripts_are_matched_the_same_way() {
    let japanese = ["春が来た朝", "港の灯り", "帰り道"];
    assert_eq!(named("第1話「春が来た朝」", &japanese), Some(1));
    assert_eq!(named("第二話 港の灯り", &japanese), Some(2));
    assert_eq!(
        named("０３．帰り道", &japanese),
        Some(3),
        "full-width digits"
    );
    let korean = ["봄이 온다", "항구의 불빛"];
    assert_eq!(named("제2화 항구의 불빛", &korean), Some(2));
    let russian = ["Огни старой гавани", "Дорога домой"];
    assert_eq!(named("Серия 1. ОГНИ СТАРОЙ ГАВАНИ", &russian), Some(1));
    // The same letters in another Unicode form.
    assert_eq!(
        named("Cafe\u{301} Lumie\u{300}re", &["Café Lumière"]),
        Some(1)
    );
}

/// A menu with one button for each of `texts`, on one page, and the titles
/// they lead to.
fn menu(buttons: &[(&str, &str)]) -> OpticalDiscMenu {
    let mut menu = OpticalDiscMenu::of(OpticalMenuStatus::Available);
    let mut page = OpticalMenuPage {
        number: 0,
        id: 0,
        playlist: None,
        menu_titles: Vec::new(),
        passes_on: false,
        width: 1920,
        height: 1080,
        background: None,
        composites: Vec::new(),
        buttons: Vec::new(),
        language: None,
    };
    for ((title_id, text), number) in buttons.iter().zip(0..) {
        page.buttons.push(OpticalMenuButton {
            number,
            id: 0,
            auto_action: false,
            rect: OpticalMenuRect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            },
            pictures: Vec::new(),
            targets: Vec::new(),
            text: Some((*text).to_owned()),
            painted: Vec::new(),
        });
        let at = OpticalMenuButtonRef {
            page: 0,
            button: number,
        };
        match menu
            .titles
            .iter_mut()
            .find(|title| title.title_id == *title_id)
        {
            Some(title) => title.buttons.push(at),
            None => menu.titles.push(OpticalMenuTitleButtons {
                title_id: (*title_id).to_owned(),
                buttons: vec![at],
            }),
        }
    }
    menu.pages.push(page);
    menu
}

fn placed(buttons: &[(&str, &str)]) -> Vec<(String, String)> {
    let menu = menu(buttons);
    let named = button_episodes(&menu, &series(&KAIJU), &[]);
    let mut placed: Vec<_> = episodes_by_title(&menu, &named).into_iter().collect();
    placed.sort();
    placed
}

fn pair(title: &str, episode: &str) -> (String, String) {
    (title.into(), episode.into())
}

#[test]
fn a_titles_buttons_must_agree() {
    assert_eq!(
        placed(&[
            ("00800", "03. Revenge Match"),
            // Another button of the same title that names no episode, and
            // one that names the same.
            ("00800", "Resume"),
            ("00800", "Revenge Match"),
            ("00801", "04. Fortitude 9.8"),
            ("00801", "05. Joining Up"),
        ]),
        [pair("00800", "episode-1-3")]
    );
}

#[test]
fn an_episode_two_titles_name_goes_to_neither() {
    assert_eq!(
        placed(&[
            ("00800", "03. Revenge Match"),
            ("00801", "03. Revenge Match"),
            ("00802", "05. Joining Up"),
        ]),
        [pair("00802", "episode-1-5")]
    );
}

/// What the text names with `stored` titles and `translated` names.
fn in_two(text: &str, stored: &[&str], translated: &[&str]) -> Vec<(String, String)> {
    let names: Vec<_> = translated
        .iter()
        .zip(1..)
        .map(|(text, number)| crate::optical::episode_names::tests::name((0, 0), 1, number, text))
        .collect();
    let menu = menu(&[("00800", text)]);
    let named = button_episodes(&menu, &series(stored), &names);
    episodes_by_title(&menu, &named).into_iter().collect()
}

#[test]
fn a_text_is_matched_in_the_menus_language_and_the_stored_one() {
    let stored = ["Spring Morning", "Harbour Lights"];
    let japanese = ["春が来た朝", "港の灯り"];
    let second = [pair("00800", "episode-1-2")];
    assert_eq!(in_two("第2話 港の灯り", &stored, &japanese), second);
    assert_eq!(in_two("02. Harbour Lights", &stored, &japanese), second);
    assert_eq!(in_two("第2話 港の灯り", &stored, &[]), []);
    // The same names served again change nothing.
    assert_eq!(in_two("02. Harbour Lights", &stored, &stored), second);
}

#[test]
fn a_text_the_two_lists_disagree_on_or_are_torn_over_names_nothing() {
    let stored = ["Homecoming", "Harbour Lights"];
    // Each list names another episode.
    assert_eq!(
        in_two("Homecoming", &stored, &["Departure", "Homecoming"]),
        []
    );
    // One names an episode, the other has two of the name.
    assert_eq!(
        in_two("Homecoming", &stored, &["Homecoming", "Homecoming"]),
        []
    );
    // Two of a name in the menu's language alone.
    assert_eq!(in_two("1. 帰り道", &stored, &["帰り道", "帰り道"]), []);
}

type Readings<'a> = &'a [(OpticalMenuWordsPlace, &'a str)];

/// The number of the episode each button of a page names, for buttons whose
/// words were read in several places of the page's frame.
fn painted(buttons: &[Readings<'_>]) -> Vec<Option<u32>> {
    let titles: Vec<String> = (0..buttons.len()).map(|at| format!("{at}")).collect();
    let all: Vec<_> = titles.iter().map(|title| (title.as_str(), "")).collect();
    let mut menu = menu(&all);
    let rect = menu.pages[0].buttons[0].rect;
    for (button, readings) in menu.pages[0].buttons.iter_mut().zip(buttons) {
        button.text = None;
        button.painted = readings
            .iter()
            .map(
                |(place, text)| crate::optical::menu_painted::OpticalPaintedWords {
                    place: *place,
                    at: rect,
                    text: Some((*text).to_owned()),
                },
            )
            .collect();
    }
    let named = button_episodes(&menu, &series(&KAIJU), &[]);
    (0..buttons.len() as u32)
        .map(|button| {
            let episode = named.get(&(0, button))?;
            episode.rsplit('-').next()?.parse().ok()
        })
        .collect()
}

#[test]
fn both_buttons_of_a_row_name_the_episode_beside_them() {
    use OpticalMenuWordsPlace::{Left, LeftAndAbove, OnButton};
    assert_eq!(
        painted(&[
            &[(OnButton, "PART A"), (Left, "03. REVENGE MATCH")],
            &[(OnButton, "PART B"), (Left, "03. REVENGE MATCH")],
            &[(OnButton, "PART A"), (Left, "05. JOINING UP")],
            &[(OnButton, "PART B"), (Left, "05. JOINING UP")],
            // A title of two lines, its second beside the button.
            &[
                (Left, "WHO DEFEATS KAIJU"),
                (LeftAndAbove, "02. THE KAIJU WHO DEFEATS KAIJU"),
            ],
        ]),
        [Some(3), Some(3), Some(5), Some(5), Some(2)]
    );
}

/// Captions of a grid stand over one row of pictures and under the other.
#[test]
fn the_side_that_serves_the_pages_buttons_is_the_words_side() {
    use OpticalMenuWordsPlace::{Above, Below};
    assert_eq!(
        painted(&[
            &[(Below, "Revenge Match")],
            &[(Below, "Joining Up")],
            &[(Above, "Revenge Match"), (Below, "Fortitude 9.8")],
            // Its own caption was not read: the one over it is another's.
            &[(Above, "Joining Up")],
        ]),
        [Some(3), Some(5), Some(4), None]
    );
}

#[test]
fn places_that_name_different_episodes_as_often_name_none() {
    use OpticalMenuWordsPlace::{Left, OnButton, Right};
    assert_eq!(
        painted(&[&[(Left, "Revenge Match"), (Right, "Joining Up")]]),
        [None]
    );
    assert_eq!(
        painted(&[&[(OnButton, "Joining Up"), (Right, "Joining Up")]]),
        [Some(5)]
    );
}
