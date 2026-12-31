use scryer_domain::OpticalSelectedTitle;
use scryer_media_types::{DiscMetadata, DiscSegment, DiscTitle};
use scryer_transcode_command::menu_text::MenuArea;
use scryer_transcode_link::menu_pages::{
    self, DependsOn, DiscLanguage, DrawnButton, DrawnPage, DrawnTarget, DrawnTargetKind,
    MenuHasher, MenuPagesFacts, MenuPagesKind, MenuPagesSource, MenuReading, PageAspect,
    PageBackground, PageLinks, ReadingPlace, ReadingResult, WideFit,
};

use super::receiving::{Kept, Weighed, keep_blocking, menu_of, text_read, weigh};
use super::*;
use crate::optical::early_menu::FetchedMenu;
use crate::optical::early_menu::tests::with_the_reader::{Fixture, fixture, java_disc};
use crate::optical::menu::{
    OpticalDiscMenu, OpticalMenuAspect, OpticalMenuBackground, OpticalMenuButtonRef,
    OpticalMenuButtonState, OpticalMenuDependsOn, OpticalMenuEdge, OpticalMenuOrigin,
    OpticalMenuPage, OpticalMenuPictureFile, OpticalMenuRect, OpticalMenuStatus, OpticalMenuTarget,
    OpticalMenuTargetKind, OpticalMenuTextRead, OpticalMenuWideFit, menu_folder,
};
use crate::optical::menu_fixture::menu_disc;
use crate::optical::menu_painted::OpticalMenuWordsPlace;
use crate::optical::menu_targets::ResolvedMenuTarget;
use crate::optical::refusal::OpticalReason;
use crate::optical::test_harness::{IMPORT_ID, stranger};

const WIDTH: u16 = 100;
const HEIGHT: u16 = 60;

fn riff(name: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut file = b"RIFF\0\0\0\0WEBP".to_vec();
    file.extend(name);
    file.extend((body.len() as u32).to_le_bytes());
    file.extend(body);
    file.extend(vec![0; body.len() % 2]);
    let length = (file.len() - 8) as u32;
    file[4..8].copy_from_slice(&length.to_le_bytes());
    file
}

/// A file with a lossless WebP's header and `extra` bytes that are no image:
/// nothing here decodes one.
pub(in crate::optical) fn lossless(width: u16, height: u16, extra: &[u8]) -> Vec<u8> {
    let size = u32::from(width - 1) | (u32::from(height - 1) << 14);
    riff(b"VP8L", &[&[0x2f][..], &size.to_le_bytes(), extra].concat())
}

/// As [`lossless`], a lossy one's.
pub(in crate::optical) fn lossy(width: u16, height: u16, extra: &[u8]) -> Vec<u8> {
    let head = [0, 0, 0, 0x9d, 0x01, 0x2a];
    riff(
        b"VP8 ",
        &[
            &head[..],
            &width.to_le_bytes(),
            &height.to_le_bytes(),
            extra,
        ]
        .concat(),
    )
}

pub(in crate::optical) fn area(x: u16, y: u16, width: u16, height: u16) -> Option<MenuArea> {
    Some(MenuArea {
        x,
        y,
        width,
        height,
    })
}

pub(in crate::optical) fn play(playlist: u32) -> DrawnTarget {
    DrawnTarget::new(DrawnTargetKind::Playlist, Some(playlist))
}

fn to(kind: DrawnTargetKind, number: u32) -> DrawnTarget {
    DrawnTarget::new(kind, Some(number))
}

fn at_startup(playlist: u32) -> DrawnTarget {
    DrawnTarget {
        at_startup: true,
        ..play(playlist)
    }
}

fn behind_menu(playlist: u32) -> DrawnTarget {
    DrawnTarget {
        behind_menu: true,
        ..play(playlist)
    }
}

/// A button in the row `row` of its page that leads to `targets`.
pub(in crate::optical) fn button(row: u16, targets: &[DrawnTarget]) -> DrawnButton {
    DrawnButton {
        area: area(10, 5 + 20 * row, 30, 10),
        id: Some(row + 1),
        targets: targets.to_vec(),
        ..Default::default()
    }
}

pub(in crate::optical) fn page(buttons: Vec<DrawnButton>) -> DrawnPage {
    DrawnPage {
        width: WIDTH,
        height: HEIGHT,
        id: Some(0),
        buttons,
        ..Default::default()
    }
}

/// What a menu of `pages` says of itself, all of it there.
pub(in crate::optical) fn facts(
    kind: MenuPagesKind,
    source: MenuPagesSource,
    pages: Vec<DrawnPage>,
) -> MenuPagesFacts {
    MenuPagesFacts {
        kind,
        state: OpticalMenuPagesState::Complete,
        source,
        language: DiscLanguage::new("en"),
        menu_hash: MenuHasher::new(kind).part("menu", b"synthetic").finish(),
        pages,
    }
}

/// The frame a worker sends of `facts`, and what its report says with it.
pub(in crate::optical) fn sent(facts: &MenuPagesFacts, pictures: &[Vec<u8>]) -> FetchedMenu {
    FetchedMenu {
        state: Some(facts.state.clone()),
        pages: Some(menu_pages::encode(facts, pictures).unwrap().into()),
        cause: None,
    }
}

/// `pages` as a menu of the kind `kind` on the disc `disc`, and its items
/// without a place, by way of the frame.
fn received(
    kind: MenuPagesKind,
    pages: Vec<DrawnPage>,
    disc: &DiscMetadata,
) -> (OpticalDiscMenu, usize) {
    let frame = sent(&facts(kind, MenuPagesSource::FinishedRead, pages), &[]).pages;
    menu_of(&menu_pages::decode(&frame.unwrap()).unwrap(), disc).unwrap()
}

/// A disc whose titles are the playlists 10 to 19.
fn disc_of_episodes() -> DiscMetadata {
    DiscMetadata {
        disc_type: "bluray".into(),
        titles: (10..20)
            .map(|n| DiscTitle {
                id: format!("{n:05}"),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// `pages` as the Java menu of that disc, and its items without a place.
fn java_pages(pages: Vec<DrawnPage>) -> (Vec<OpticalMenuPage>, usize) {
    let (menu, unplaced) = received(MenuPagesKind::Java, pages, &disc_of_episodes());
    (menu.pages, unplaced)
}

fn titles(ids: &[&str], play_all: bool) -> ResolvedMenuTarget {
    ResolvedMenuTarget::Titles {
        title_ids: ids.iter().map(|id| id.to_string()).collect(),
        chapter: None,
        play_all,
    }
}

/// What the buttons of one page of `items` of a Java menu lead to, before a
/// second page with nothing on it.
fn leads(items: Vec<DrawnButton>) -> Vec<Vec<ResolvedMenuTarget>> {
    let (pages, _) = java_pages(vec![page(items), page(vec![])]);
    pages[0]
        .buttons
        .iter()
        .map(|button| {
            button
                .targets
                .iter()
                .map(|target| target.resolved.clone())
                .collect()
        })
        .collect()
}

/// As [`leads`] of a page with one item.
fn lead(item: DrawnButton) -> Vec<ResolvedMenuTarget> {
    leads(vec![item]).swap_remove(0)
}

const UNRESOLVED: ResolvedMenuTarget = ResolvedMenuTarget::Unresolved;

#[cfg_attr(unit_test_group = "8", test)]
fn one_play_is_its_title_and_several_are_a_run() {
    assert_eq!(lead(button(0, &[play(10)])), [titles(&["00010"], false)]);
    assert_eq!(
        lead(button(0, &[play(10), play(11), play(10)])),
        [titles(&["00010", "00011"], true)]
    );
    assert_eq!(lead(button(0, &[])), []);
}

/// A playlist the disc does not list is none of its titles, and a run it is
/// in is refused whole: what is left of it is not what the item plays.
#[cfg_attr(unit_test_group = "8", test)]
fn what_the_disc_does_not_list_assigns_nothing() {
    for plays in [
        vec![play(77)],
        vec![play(77), play(10)],
        vec![play(10), play(77)],
    ] {
        assert_eq!(lead(button(0, &plays)), [UNRESOLVED], "{plays:?}");
    }
}

/// Several plays from inside one title are parts of it, not the title.
#[cfg_attr(unit_test_group = "8", test)]
fn a_run_of_parts_of_one_title_assigns_nothing() {
    let from = |mark| DrawnTarget {
        mark: Some(mark),
        ..play(10)
    };
    assert_eq!(lead(button(0, &[from(3), from(7)])), [UNRESOLVED]);
    assert_eq!(
        lead(button(0, &[play(10), play(10)])),
        [titles(&["00010"], false)]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn what_the_disc_plays_by_itself_is_no_part_of_an_items_run() {
    for own in [at_startup(77), behind_menu(12)] {
        assert_eq!(
            lead(button(0, &[own, play(10)])),
            [titles(&["00010"], false)]
        );
        assert_eq!(
            lead(button(0, &[own, play(10), play(11)])),
            [titles(&["00010", "00011"], true)]
        );
    }
    // Nothing else is left, so it is what the item is chosen for.
    assert_eq!(
        lead(button(0, &[at_startup(10)])),
        [titles(&["00010"], false)]
    );
    assert_eq!(
        lead(button(0, &[at_startup(10), behind_menu(11)])),
        [titles(&["00010", "00011"], true)]
    );
}

/// An item that lands on another page opens it, whatever plays on the way.
/// One that lands on its own page is no way to it.
#[cfg_attr(unit_test_group = "8", test)]
fn an_item_that_opens_a_page_assigns_nothing() {
    let opens = |page, plays: &[DrawnTarget]| DrawnButton {
        page: Some(page),
        ..button(0, plays)
    };
    for plays in [
        vec![],
        vec![behind_menu(12)],
        vec![play(10)],
        vec![play(10), play(11)],
    ] {
        assert_eq!(
            lead(opens(1, &plays)),
            [ResolvedMenuTarget::Page { page: 1 }],
            "{plays:?}"
        );
    }
    assert_eq!(lead(opens(0, &[play(10)])), [titles(&["00010"], false)]);
    assert_eq!(lead(opens(0, &[])), []);
}

/// A page whose items play one playlist does not say which is its title, by
/// the worker's word or by what is left of their plays.
#[cfg_attr(unit_test_group = "8", test)]
fn items_of_one_playlist_assign_nothing() {
    let told = |row| DrawnButton {
        playlist_repeated: true,
        ..button(row, &[play(10)])
    };
    assert_eq!(
        leads(vec![told(0), told(1), button(2, &[play(11)])]),
        [[UNRESOLVED], [UNRESOLVED], [titles(&["00011"], false)]]
    );
    assert_eq!(
        leads(vec![
            button(0, &[at_startup(77), play(10)]),
            button(1, &[play(10)]),
        ]),
        [[UNRESOLVED], [UNRESOLVED]]
    );
    // A run that has it is another thing than it alone.
    assert_eq!(
        leads(vec![
            button(0, &[play(10)]),
            button(1, &[play(10), play(11)])
        ]),
        [
            [titles(&["00010"], false)],
            [titles(&["00010", "00011"], true)]
        ]
    );
}

/// One playlist with other streams or another angle selected is another
/// choice, whatever the worker says of the playlist alone.
#[cfg_attr(unit_test_group = "8", test)]
fn items_of_one_playlist_with_other_selections_are_choices_of_their_own() {
    let told = |row, play: DrawnTarget| DrawnButton {
        playlist_repeated: true,
        ..button(row, &[play])
    };
    let audio = |number| DrawnTarget {
        audio: Some(number),
        ..play(10)
    };
    let subtitle = DrawnTarget {
        subtitle: Some(2),
        ..play(10)
    };
    let angle = |number| DrawnTarget {
        angle: Some(number),
        ..play(10)
    };
    let first = vec![told(0, play(10)), told(1, audio(1)), told(2, audio(2))];
    let second = vec![told(0, subtitle), told(1, angle(1)), told(2, angle(2))];
    let (pages, _) = java_pages(vec![page(first), page(second)]);
    let selected: Vec<_> = pages
        .iter()
        .flat_map(|page| &page.buttons)
        .flat_map(|button| &button.targets)
        .map(|target| {
            assert_eq!(target.resolved, titles(&["00010"], false));
            (target.audio, target.subtitle, target.angle)
        })
        .collect();
    assert_eq!(
        selected,
        [
            (None, None, None),
            (Some(1), None, None),
            (Some(2), None, None),
            (None, Some(2), None),
            (None, None, Some(1)),
            (None, None, Some(2)),
        ]
    );

    // The same choice twice is still none, and leaves another one alone.
    assert_eq!(
        leads(vec![
            told(0, angle(2)),
            told(1, angle(2)),
            told(2, audio(1))
        ]),
        [[UNRESOLVED], [UNRESOLVED], [titles(&["00010"], false)]]
    );
    // The worker's word stands where the page shows no other item of it.
    assert_eq!(lead(told(0, audio(1))), [UNRESOLVED]);
}

/// Of plays in turn the last selection counts, and it is kept with the menu.
#[cfg_attr(unit_test_group = "8", test)]
fn a_runs_selection_is_the_last_one_and_is_kept() {
    let first = DrawnTarget {
        audio: Some(1),
        subtitle: Some(4),
        ..play(10)
    };
    let second = DrawnTarget {
        audio: Some(3),
        angle: Some(2),
        ..play(11)
    };
    let (menu, _) = received(
        MenuPagesKind::Java,
        vec![page(vec![button(0, &[first, second])]), page(vec![])],
        &disc_of_episodes(),
    );
    let target = &menu.pages[0].buttons[0].targets[0];
    assert_eq!(
        (target.audio, target.subtitle, target.angle),
        (Some(3), Some(4), Some(2))
    );
    let kept = serde_json::to_vec(target).expect("written");
    assert_eq!(
        serde_json::from_slice::<OpticalMenuTarget>(&kept).expect("read"),
        *target
    );
    // A menu kept before there was an angle names none.
    let mut before = serde_json::to_value(target).expect("written");
    before.as_object_mut().expect("an object").remove("angle");
    let read: OpticalMenuTarget = serde_json::from_value(before).expect("read");
    assert_eq!((read.audio, read.angle), (Some(3), None));
}

#[cfg_attr(unit_test_group = "8", test)]
fn an_item_without_a_place_has_no_button() {
    let nowhere = DrawnButton {
        area: None,
        ..button(0, &[play(10)])
    };
    let (pages, unplaced) = java_pages(vec![page(vec![nowhere, button(1, &[play(11)])])]);
    assert_eq!(unplaced, 1);
    assert_eq!(pages[0].buttons.len(), 1);
    assert_eq!(pages[0].buttons[0].number, 0);
    assert_eq!(pages[0].buttons[0].rect.y, 25);
}

/// The ways over a page's edges are buttons at them, on the page and on no
/// item, without a picture.
#[cfg_attr(unit_test_group = "8", test)]
fn the_ways_over_an_edge_are_buttons_at_it() {
    let mut first = page(vec![button(0, &[play(10)]), button(1, &[play(11)])]);
    first.links = PageLinks {
        left: Some(1),
        right: Some(1),
        top: Some(1),
        bottom: Some(1),
    };
    // Something wide lies where the way over the right edge would go.
    first.buttons.push(DrawnButton {
        area: area(60, 25, 40, 10),
        ..Default::default()
    });
    let mut second = page(vec![]);
    second.links.left = Some(1);
    let (pages, _) = java_pages(vec![first, second]);
    let (items, ways) = pages[0].buttons.split_at(3);
    assert_eq!(
        ways.iter().map(|way| way.edge.unwrap()).collect::<Vec<_>>(),
        [
            OpticalMenuEdge::Left,
            OpticalMenuEdge::Right,
            OpticalMenuEdge::Top,
            OpticalMenuEdge::Bottom,
        ]
    );
    for way in ways {
        assert!(way.pictures.is_empty());
        assert_eq!(
            way.targets[0].resolved,
            ResolvedMenuTarget::Page { page: 1 }
        );
        let at = way.rect;
        assert!(at.x + at.width <= WIDTH && at.y + at.height <= HEIGHT);
        for item in items {
            let zone = item.rect;
            assert!(
                at.x + at.width <= zone.x
                    || zone.x + zone.width <= at.x
                    || at.y + at.height <= zone.y
                    || zone.y + zone.height <= at.y,
                "{at:?} {zone:?}"
            );
        }
    }
    assert_eq!(ways[0].rect.x, 0);
    assert_eq!(ways[1].rect.x + ways[1].rect.width, WIDTH);
    assert_eq!(ways[2].rect.y, 0);
    assert_eq!(ways[3].rect.y + ways[3].rect.height, HEIGHT);
    for (number, button) in (0..).zip(&pages[0].buttons) {
        assert_eq!(button.number, number);
    }
    assert!(pages[1].buttons.is_empty(), "a page is no way to itself");
}

fn reading(place: ReadingPlace, area: Option<MenuArea>, result: ReadingResult) -> MenuReading {
    MenuReading {
        place,
        area,
        result,
    }
}

fn words(text: &str) -> ReadingResult {
    ReadingResult::Read { text: text.into() }
}

/// What was read of a button's picture is its text, what was read around it
/// in the page's frame is there with its place, and what the program wrote
/// is neither.
#[cfg_attr(unit_test_group = "8", test)]
fn what_was_read_reaches_the_button_it_is_of() {
    let read = DrawnButton {
        readings: vec![
            reading(ReadingPlace::Picture, None, words("Synthetic One")),
            reading(ReadingPlace::Left, area(0, 5, 10, 10), words("Row One")),
            reading(
                ReadingPlace::RightAndBelow,
                area(40, 5, 60, 20),
                ReadingResult::Nothing,
            ),
        ],
        ..button(0, &[play(10)])
    };
    let written = DrawnButton {
        written: Some("Synthetic Two".into()),
        readings: vec![reading(
            ReadingPlace::Picture,
            None,
            ReadingResult::NotAttempted,
        )],
        ..button(1, &[play(11)])
    };
    for kind in [MenuPagesKind::Hdmv, MenuPagesKind::Dvd, MenuPagesKind::Java] {
        let (menu, _) = received(
            kind,
            vec![page(vec![read.clone(), written.clone()])],
            &disc_of_episodes(),
        );
        let [first, second] = menu.pages[0].buttons.as_slice() else {
            panic!("two buttons");
        };
        assert_eq!(first.text.as_deref(), Some("Synthetic One"));
        assert_eq!(first.written, None);
        let around: Vec<_> = first
            .painted
            .iter()
            .map(|painted| (painted.place, painted.at.width, painted.text.as_deref()))
            .collect();
        assert_eq!(
            around,
            [
                (OpticalMenuWordsPlace::Left, 10, Some("Row One")),
                (OpticalMenuWordsPlace::RightAndBelow, 60, None),
            ]
        );
        assert_eq!(
            (second.text.as_deref(), second.written.as_deref()),
            (None, Some("Synthetic Two"))
        );
        assert!(second.painted.is_empty());
        assert_eq!(menu.text, Some(OpticalMenuTextRead::Read));
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn how_the_reading_went_is_told_by_the_buttons_that_needed_it() {
    let of = |result| DrawnButton {
        readings: vec![reading(ReadingPlace::Picture, None, result)],
        ..button(0, &[])
    };
    let read = || of(words("Synthetic"));
    let left = || of(ReadingResult::NotAttempted);
    let failed = || of(ReadingResult::Failed);
    let written = DrawnButton {
        written: Some("Synthetic".into()),
        ..left()
    };
    let unseen = button(0, &[]);
    for (buttons, expected) in [
        (vec![read(), left(), failed()], OpticalMenuTextRead::Read),
        (vec![of(ReadingResult::Nothing)], OpticalMenuTextRead::Read),
        (vec![written.clone(), unseen], OpticalMenuTextRead::Read),
        (vec![failed(), left()], OpticalMenuTextRead::Failed),
        (vec![left(), written], OpticalMenuTextRead::NotAttempted),
    ] {
        assert_eq!(text_read(&[page(buttons)]), expected);
    }
}

fn resolved(menu: &OpticalDiscMenu, page: usize, button: usize) -> Vec<ResolvedMenuTarget> {
    menu.pages[page].buttons[button]
        .targets
        .iter()
        .map(|target| target.resolved.clone())
        .collect()
}

/// The playlist `number`, which the index title `title` plays.
fn titled(number: u32, title: u32) -> DrawnTarget {
    DrawnTarget {
        title: Some(title),
        ..play(number)
    }
}

/// A title with a pop-up menu of its own is still a title: a button of the
/// main menu that leads to it plays it, whether or not the pop-up's pages
/// came.
#[cfg_attr(unit_test_group = "8", test)]
fn a_button_to_a_title_with_a_pop_up_menu_leads_to_the_title() {
    // Index title 3 plays playlist 10.
    let top = DrawnPage {
        titles: vec![0],
        playlist: Some(0),
        ..page(vec![button(0, &[titled(10, 3)])])
    };
    let mut pop_up = DrawnPage {
        id: Some(1),
        titles: vec![3],
        playlist: Some(10),
        pop_up: true,
        ..page(vec![button(0, &[])])
    };
    let leads_to = |pages| {
        let (menu, _) = received(MenuPagesKind::Hdmv, pages, &disc_of_episodes());
        resolved(&menu, 0, 0)
    };
    let title = [titles(&["00010"], false)];
    assert_eq!(leads_to(vec![top.clone()]), title);
    assert_eq!(leads_to(vec![top.clone(), pop_up.clone()]), title);
    // The same pages always on show are a menu the button opens.
    pop_up.pop_up = false;
    assert_eq!(
        leads_to(vec![top, pop_up]),
        [ResolvedMenuTarget::Page { page: 1 }]
    );
}

/// A page is named by the disc's id for it, whatever its place among those
/// that came.
#[cfg_attr(unit_test_group = "8", test)]
fn a_page_is_found_by_its_id_and_not_by_its_number() {
    let first = DrawnPage {
        id: Some(5),
        ..page(vec![
            button(0, &[to(DrawnTargetKind::Page, 9)]),
            button(1, &[to(DrawnTargetKind::Page, 1)]),
        ])
    };
    let second = DrawnPage {
        id: Some(9),
        ..page(vec![button(0, &[to(DrawnTargetKind::Page, 5)])])
    };
    let (menu, _) = received(
        MenuPagesKind::Hdmv,
        vec![first, second],
        &disc_of_episodes(),
    );
    assert_eq!(
        resolved(&menu, 0, 0),
        [ResolvedMenuTarget::Page { page: 1 }]
    );
    assert_eq!(resolved(&menu, 0, 1), [UNRESOLVED]);
    assert_eq!(
        resolved(&menu, 1, 0),
        [ResolvedMenuTarget::Page { page: 0 }]
    );
    let ids: Vec<u8> = menu.pages.iter().map(|page| page.id).collect();
    assert_eq!(ids, [5, 9]);
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_menu_whose_page_has_no_id_is_refused_unless_a_program_drew_it() {
    let pages = vec![DrawnPage {
        id: None,
        ..page(vec![])
    }];
    for (kind, taken) in [
        (MenuPagesKind::Hdmv, false),
        (MenuPagesKind::Dvd, false),
        (MenuPagesKind::Java, true),
    ] {
        let facts = facts(kind, MenuPagesSource::FinishedRead, pages.clone());
        let frame = sent(&facts, &[]).pages.unwrap();
        let menu = menu_of(&menu_pages::decode(&frame).unwrap(), &disc_of_episodes());
        assert_eq!(menu.is_some(), taken, "{kind:?}");
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_title_that_plays_menu_pages_leads_to_its_first_page_with_a_choice() {
    let title = |number| [to(DrawnTargetKind::Title, number)];
    let top = DrawnPage {
        titles: vec![0],
        playlist: Some(0),
        ..page(vec![button(0, &title(7))])
    };
    // Title 7 shows a page that passes straight on, then its real one.
    let extras = DrawnPage {
        id: Some(2),
        titles: vec![7],
        playlist: Some(6),
        ..page(vec![button(0, &title(0))])
    };
    let passing = DrawnPage {
        id: Some(1),
        buttons: vec![DrawnButton {
            auto_action: true,
            ..button(0, &[])
        }],
        ..extras.clone()
    };
    let (menu, _) = received(
        MenuPagesKind::Hdmv,
        vec![top, passing, extras],
        &DiscMetadata::default(),
    );
    assert_eq!(
        resolved(&menu, 0, 0),
        [ResolvedMenuTarget::Page { page: 2 }]
    );
    assert_eq!(
        resolved(&menu, 2, 0),
        [ResolvedMenuTarget::Page { page: 0 }]
    );
    let passes_on: Vec<bool> = menu.pages.iter().map(|page| page.passes_on).collect();
    assert_eq!(passes_on, [false, true, false]);
    assert!(menu.pages[1].buttons[0].auto_action);
    assert_eq!(
        (menu.pages[1].playlist, menu.pages[1].menu_titles.clone()),
        (Some(6), vec![7])
    );
}

/// Two episodes, an extra, and a play-all playlist of both episodes.
fn disc_with_a_play_all() -> DiscMetadata {
    let title = |id: &str, clips: &[&str]| DiscTitle {
        id: id.into(),
        segments: clips
            .iter()
            .map(|clip| DiscSegment {
                path: format!("BDMV/STREAM/{clip}.m2ts"),
                in_seconds: 0.0,
                out_seconds: 1200.0,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    DiscMetadata {
        disc_type: "bluray".into(),
        titles: vec![
            title("00001", &["00011"]),
            title("00002", &["00012"]),
            title("00003", &["00013"]),
            title("00004", &["00011", "00012"]),
        ],
        ..Default::default()
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn episode_play_all_and_auto_page_buttons_lead_to_their_titles() {
    let run = |number, title, place| DrawnTarget {
        sequence: Some(place),
        ..titled(number, title)
    };
    let computed = |target| DrawnTarget {
        computed: true,
        ..target
    };
    let area = area(10, 5, 30, 10);
    let led = |id: u16, targets: &[DrawnTarget]| DrawnButton {
        area,
        id: Some(id),
        ..button(0, targets)
    };
    let episodes = DrawnPage {
        titles: vec![1],
        playlist: Some(0),
        ..page(vec![
            led(1, &[titled(1, 2)]),
            led(2, &[titled(2, 3)]),
            // Play all as a run of the episodes' titles, back to the menu.
            led(3, &[run(1, 2, 0), run(2, 3, 1), run(0, 1, 2)]),
            // Play all as one playlist of both episodes.
            led(4, &[titled(4, 5)]),
            // Through a page that passes straight on.
            led(5, &[to(DrawnTargetKind::Page, 1)]),
            // A title the disc computes.
            led(
                6,
                &[computed(DrawnTarget::new(DrawnTargetKind::Title, None))],
            ),
            // A run with a member the disc computes.
            led(7, &[run(1, 2, 0), computed(run(2, 3, 1))]),
            // What this build does not know leaves all of a button open.
            led(8, &[titled(1, 2), to(DrawnTargetKind::Unknown, 1)]),
            // The worker sends none when there were too many.
            led(9, &[]),
        ])
    };
    let passing = DrawnPage {
        id: Some(1),
        buttons: vec![DrawnButton {
            auto_action: true,
            ..led(1, &[titled(3, 4)])
        }],
        ..episodes.clone()
    };
    let (menu, _) = received(
        MenuPagesKind::Hdmv,
        vec![episodes, passing],
        &disc_with_a_play_all(),
    );
    let led_to: Vec<_> = (0..9).map(|button| resolved(&menu, 0, button)).collect();
    assert_eq!(
        led_to,
        [
            vec![titles(&["00001"], false)],
            vec![titles(&["00002"], false)],
            vec![titles(&["00001", "00002"], true)],
            vec![titles(&["00001", "00002"], true)],
            vec![titles(&["00003"], false)],
            vec![UNRESOLVED],
            vec![UNRESOLVED],
            vec![UNRESOLVED],
            vec![],
        ]
    );
    assert_eq!(menu.pages[0].buttons[2].targets[0].run, [1, 2]);
    // Each episode is offered by its own button only, never by a play all.
    let leading = |id: &str| {
        menu.titles
            .iter()
            .find(|title| title.title_id == id)
            .map(|title| title.buttons.clone())
            .unwrap_or_default()
    };
    let at = |page, button| OpticalMenuButtonRef { page, button };
    assert_eq!(leading("00001"), [at(0, 0)]);
    assert_eq!(leading("00002"), [at(0, 1)]);
    assert_eq!(leading("00003"), [at(0, 4), at(1, 0)]);
    assert_eq!(leading("00004"), []);
}

/// The shape a page is shown in is kept as the worker names it, and one this
/// build does not know is as none.
#[cfg_attr(unit_test_group = "8", test)]
fn a_dvd_page_keeps_the_shape_it_is_shown_in() {
    let shaped = |aspect, wide_fit| DrawnPage {
        aspect,
        wide_fit,
        ..page(vec![])
    };
    let (menu, _) = received(
        MenuPagesKind::Dvd,
        vec![
            shaped(Some(PageAspect::Wide), Some(WideFit::PanScanOrLetterbox)),
            shaped(Some(PageAspect::Standard), None),
            shaped(Some(PageAspect::Unknown), Some(WideFit::Unknown)),
            shaped(None, None),
        ],
        &DiscMetadata {
            disc_type: "dvd".into(),
            ..Default::default()
        },
    );
    let shapes: Vec<_> = menu
        .pages
        .iter()
        .map(|page| (page.aspect, page.wide_fit))
        .collect();
    assert_eq!(
        shapes,
        [
            (
                Some(OpticalMenuAspect::Wide),
                Some(OpticalMenuWideFit::PanScanOrLetterbox)
            ),
            (Some(OpticalMenuAspect::Standard), None),
            (None, None),
            (None, None),
        ]
    );
    let kept = serde_json::to_value(&menu).expect("a menu");
    assert_eq!(kept["pages"][0]["aspect"], "wide");
    assert!(kept["pages"][3].get("aspect").is_none());
    let read: OpticalDiscMenu = serde_json::from_value(kept).expect("the menu kept");
    assert_eq!(read, menu);
}

/// A target found by running a button's commands is a target like any other.
/// A button whose outcome hangs on something says on what and leads nowhere,
/// also when a target beside it is not marked as computed.
#[cfg_attr(unit_test_group = "8", test)]
fn a_button_whose_outcome_is_not_settled_says_why_and_assigns_nothing() {
    let disc = DiscMetadata {
        disc_type: "dvd".into(),
        titles: vec![DiscTitle {
            id: "1".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let title = to(DrawnTargetKind::Title, 1);
    let ran = DrawnTarget {
        by_running: true,
        ..title
    };
    let open = |row, depends_on| DrawnButton {
        depends_on: Some(depends_on),
        ..button(row, &[title])
    };
    let (menu, _) = received(
        MenuPagesKind::Dvd,
        vec![page(vec![
            button(0, &[ran]),
            open(1, DependsOn::Before),
            open(2, DependsOn::Unknown),
        ])],
        &disc,
    );
    let buttons = &menu.pages[0].buttons;
    assert!(buttons[0].targets[0].by_running);
    assert_eq!(buttons[0].depends_on, None);
    assert_eq!(resolved(&menu, 0, 0), [titles(&["1"], false)]);
    for (at, depends_on) in [
        (1, OpticalMenuDependsOn::Before),
        (2, OpticalMenuDependsOn::Unknown),
    ] {
        assert_eq!(buttons[at].depends_on, Some(depends_on));
        assert_eq!(resolved(&menu, 0, at), [ResolvedMenuTarget::Unresolved]);
    }
    let settled: Vec<_> = menu
        .titles
        .iter()
        .flat_map(|title| &title.buttons)
        .collect();
    assert_eq!(settled, [&OpticalMenuButtonRef { page: 0, button: 0 }]);
}

/// What a DVD's commands say of a target is kept with it, and its titles
/// are named by their numbers.
#[cfg_attr(unit_test_group = "8", test)]
fn a_dvds_buttons_lead_to_its_titles_chapters_and_menus() {
    let disc = DiscMetadata {
        disc_type: "dvd".into(),
        titles: ["1", "2"]
            .map(|id| DiscTitle {
                id: id.into(),
                ..Default::default()
            })
            .to_vec(),
        ..Default::default()
    };
    let chapter = DrawnTarget {
        chapter: Some(6),
        title_set: Some(1),
        audio: Some(2),
        subtitle: Some(3),
        ..to(DrawnTargetKind::Chapter, 1)
    };
    let pages = vec![DrawnPage {
        width: 720,
        height: 480,
        ..page(vec![
            button(0, &[to(DrawnTargetKind::Title, 2)]),
            button(1, &[chapter]),
            button(2, &[to(DrawnTargetKind::Menu, 3)]),
            button(3, &[to(DrawnTargetKind::Title, 7)]),
        ])
    }];
    let (menu, _) = received(MenuPagesKind::Dvd, pages, &disc);
    assert_eq!(resolved(&menu, 0, 0), [titles(&["2"], false)]);
    assert_eq!(
        menu.pages[0].buttons[1].targets,
        [OpticalMenuTarget {
            kind: OpticalMenuTargetKind::Chapter,
            number: Some(1),
            chapter: Some(6),
            title_set: Some(1),
            audio: Some(2),
            subtitle: Some(3),
            angle: None,
            computed: false,
            by_running: false,
            run: vec![],
            resolved: ResolvedMenuTarget::Titles {
                title_ids: vec!["1".into()],
                chapter: Some(6),
                play_all: false,
            },
        }]
    );
    assert_eq!(resolved(&menu, 0, 2), [ResolvedMenuTarget::Menu]);
    assert_eq!(resolved(&menu, 0, 3), [UNRESOLVED]);
}

/// A menu as it is kept: `pages` pages, `missing` of them without their
/// frame, asked for in English.
fn weighable(
    origin: OpticalMenuOrigin,
    hash: &str,
    pages: usize,
    missing: usize,
) -> OpticalDiscMenu {
    let (mut menu, _) = received(
        MenuPagesKind::Hdmv,
        vec![page(vec![]); pages],
        &DiscMetadata::default(),
    );
    for page in menu.pages.iter_mut().take(missing) {
        page.background = OpticalMenuBackground::Missing;
    }
    menu.origin = Some(origin);
    menu.menu_hash = Some(hash.into());
    menu.asked_language = Some("en".into());
    menu
}

#[cfg_attr(unit_test_group = "8", test)]
fn which_menu_stays_when_another_comes() {
    use OpticalMenuOrigin::{FullRead, LibraryFetch, PartialRead};
    use Weighed::{Confirm, Leave, Take};
    let cut_short = |menu: OpticalDiscMenu| OpticalDiscMenu {
        pages_state: Some(OpticalMenuPagesState::Partial(
            OpticalMenuPagesPartial::PageLimit,
        )),
        ..menu
    };
    let in_french = |menu: OpticalDiscMenu| OpticalDiscMenu {
        asked_language: Some("fr".into()),
        ..menu
    };
    let failed = || OpticalDiscMenu {
        pages_state: Some(OpticalMenuPagesState::Failed(
            OpticalMenuPagesFault::LimitReached,
        )),
        ..OpticalDiscMenu::of(OpticalMenuStatus::NotReady)
    };
    let kept = |hash| weighable(PartialRead, hash, 3, 0);
    let table = [
        ("the first", None, kept("a"), Take),
        ("pages over a failure", Some(failed()), kept("a"), Take),
        ("a later failure", Some(failed()), failed(), Take),
        ("a failure over pages", Some(kept("a")), failed(), Leave),
        ("the same again", Some(kept("a")), kept("a"), Leave),
        (
            "the same, later",
            Some(kept("a")),
            weighable(FullRead, "a", 3, 0),
            Confirm,
        ),
        (
            "the same, earlier",
            Some(kept("a")),
            weighable(LibraryFetch, "a", 3, 0),
            Leave,
        ),
        (
            "the rest of one cut short",
            Some(cut_short(kept("a"))),
            weighable(FullRead, "a", 3, 0),
            Take,
        ),
        (
            "the same cut short, later",
            Some(kept("a")),
            cut_short(weighable(FullRead, "a", 3, 0)),
            Confirm,
        ),
        (
            "with the frames it lacked",
            Some(weighable(LibraryFetch, "a", 3, 2)),
            weighable(FullRead, "a", 3, 1),
            Take,
        ),
        (
            "without frames it had, later",
            Some(kept("a")),
            weighable(FullRead, "a", 3, 1),
            Confirm,
        ),
        (
            "another, later",
            Some(kept("a")),
            weighable(FullRead, "b", 1, 1),
            Take,
        ),
        (
            "another, earlier",
            Some(kept("a")),
            weighable(LibraryFetch, "b", 3, 0),
            Leave,
        ),
        ("another, as whole", Some(kept("a")), kept("b"), Take),
        (
            "another, less whole",
            Some(kept("a")),
            weighable(PartialRead, "b", 3, 1),
            Leave,
        ),
        (
            "in another language, earlier",
            Some(kept("a")),
            in_french(weighable(LibraryFetch, "a", 3, 0)),
            Take,
        ),
    ];
    for (what, before, came, expected) in table {
        assert_eq!(weigh(before.as_ref(), &came), expected, "{what}");
    }
}

/// Two pages with pictures, `still` on both.
fn pictured(still: &[u8]) -> (Vec<DrawnPage>, Vec<Vec<u8>>) {
    let first = DrawnPage {
        still: Some(0),
        background: PageBackground::Included,
        buttons: vec![
            DrawnButton {
                normal: Some(1),
                chosen: Some(2),
                ..button(0, &[play(10)])
            },
            DrawnButton {
                chosen: Some(2),
                ..button(1, &[to(DrawnTargetKind::Page, 1)])
            },
        ],
        ..page(vec![])
    };
    let second = DrawnPage {
        id: Some(1),
        still: Some(0),
        background: PageBackground::Missing,
        ..page(vec![])
    };
    let pictures = vec![
        lossy(WIDTH, HEIGHT, still),
        lossless(30, 10, b"resting"),
        lossless(30, 10, b"chosen"),
    ];
    (vec![first, second], pictures)
}

/// The menu whose stills are `still`, made from `source`.
fn drawn(still: &[u8], source: MenuPagesSource) -> FetchedMenu {
    let (pages, pictures) = pictured(still);
    let facts = MenuPagesFacts {
        menu_hash: MenuHasher::new(MenuPagesKind::Hdmv)
            .part("menu", still)
            .finish(),
        ..facts(MenuPagesKind::Hdmv, source, pages)
    };
    sent(&facts, &pictures)
}

async fn keep(f: &Fixture, fetched: FetchedMenu) -> Result<Kept, OpticalReason> {
    let language = f.harness.menu_language().await;
    keep_blocking(
        &f.harness.previews(),
        f.harness.scratch(),
        IMPORT_ID,
        language,
        fetched,
    )
}

fn inspected() -> Fixture {
    fixture(
        &menu_disc(),
        true,
        Ok(drawn(b"page", MenuPagesSource::FetchedAhead)),
    )
}

/// The pictures in the import's menu folder.
fn pictures_kept(f: &Fixture) -> Vec<String> {
    let folder = menu_folder(f.harness.scratch(), IMPORT_ID).unwrap();
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".webp"))
        .collect();
    names.sort();
    names
}

fn names_of(pictures: &[Vec<u8>]) -> Vec<String> {
    let mut names: Vec<String> = pictures
        .iter()
        .map(|bytes| format!("{}.webp", blake3::hash(bytes).to_hex()))
        .collect();
    names.sort();
    names
}

/// Each picture is one file named by its content, served as it came.
#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn the_pages_are_the_imports_menu() {
    let f = inspected();
    let menu = drawn(b"page", MenuPagesSource::FetchedAhead);
    assert_eq!(keep(&f, menu).await, Ok(Kept::Taken));
    let (_, sent) = pictured(b"page");
    assert_eq!(pictures_kept(&f), names_of(&sent));
    // As the index file holds it.
    f.harness.previews().menus.forget(IMPORT_ID);
    let menu = f.menu().await;
    assert_eq!(menu.status, OpticalMenuStatus::Available);
    assert_eq!(menu.origin, Some(OpticalMenuOrigin::LibraryFetch));
    assert_eq!(menu.pages_state, Some(OpticalMenuPagesState::Complete));
    assert_eq!(menu.language.as_deref(), Some("en"));
    assert_eq!(menu.titles[0].title_id, "00010");
    assert_eq!(
        menu.titles[0].buttons,
        [OpticalMenuButtonRef { page: 0, button: 0 }]
    );
    let backgrounds: Vec<_> = menu.pages.iter().map(|page| page.background).collect();
    assert_eq!(
        backgrounds,
        [
            OpticalMenuBackground::Included,
            OpticalMenuBackground::Missing
        ]
    );
    let (app, admin) = (&f.harness.app, &f.harness.admin);
    use OpticalMenuButtonState::{Normal, Selected};
    for (page, button, state, number) in [
        (0, None, Normal, 0),
        (1, None, Normal, 0),
        (0, Some(0), Normal, 1),
        (0, Some(0), Selected, 2),
        (0, Some(1), Selected, 2),
    ] {
        let (file, bytes) = app
            .optical_menu_picture(admin, IMPORT_ID, page, button, state)
            .await
            .unwrap();
        assert_eq!(file.content_type(), "image/webp");
        assert_eq!(bytes, sent[number]);
    }
    for (page, button, state) in [
        (0, Some(1), Normal),
        (0, None, Selected),
        (0, Some(2), Normal),
        (2, None, Normal),
        (u32::MAX, Some(u32::MAX), Normal),
    ] {
        let refused = app
            .optical_menu_picture(admin, IMPORT_ID, page, button, state)
            .await
            .unwrap_err();
        assert_eq!(
            refused.reason(),
            Some(OpticalReason::MenuPictureNotFound.code())
        );
    }
    assert!(
        app.optical_menu_picture(&stranger(), IMPORT_ID, 0, None, Normal)
            .await
            .is_err()
    );
}

/// The same menu from a later source changes where it is from and nothing
/// else; another takes its place, with its pictures, and nothing beside them.
#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn a_menu_in_anothers_place_takes_the_pictures_it_does_not_list_with_it() {
    let f = inspected();
    let menu = drawn(b"page", MenuPagesSource::FetchedAhead);
    assert_eq!(keep(&f, menu).await, Ok(Kept::Taken));
    let before = f.menu().await;
    let same = drawn(b"page", MenuPagesSource::ReadInProgress);
    assert_eq!(keep(&f, same).await, Ok(Kept::AsBefore));
    assert_eq!(
        f.menu().await,
        OpticalDiscMenu {
            origin: Some(OpticalMenuOrigin::PartialRead),
            ..before.clone()
        }
    );

    let folder = menu_folder(f.harness.scratch(), IMPORT_ID).unwrap();
    let neighbour = format!("{}.webp", "0".repeat(64));
    std::fs::write(folder.join(&neighbour), b"a neighbour").unwrap();
    std::fs::write(folder.join("unrelated.txt"), b"kept").unwrap();
    let other = drawn(b"another page", MenuPagesSource::FinishedRead);
    assert_eq!(keep(&f, other).await, Ok(Kept::Taken));
    let after = f.menu().await;
    assert_eq!(after.origin, Some(OpticalMenuOrigin::FullRead));
    assert_ne!(after.menu_hash, before.menu_hash);
    // What a title was chosen by is the same, so what was assigned stands.
    assert_eq!(after.titles, before.titles);
    let mut expected = names_of(&pictured(b"another page").1);
    expected.push(neighbour);
    expected.sort();
    assert_eq!(pictures_kept(&f), expected);
    assert_eq!(
        std::fs::read(folder.join("unrelated.txt")).unwrap(),
        b"kept"
    );
}

/// What an operator assigned is by disc title: a menu that comes later, the
/// same one or another in its place, leads to the same titles and changes
/// nothing of the import.
#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn what_was_assigned_stands_when_the_menu_is_replaced() {
    let f = inspected();
    let assigned = OpticalSelectedTitle {
        disc_title_id: "00010".into(),
        episode_ids: vec!["episode-synthetic".into()],
    };
    let row = {
        let mut row = f.harness.imports.row.lock().unwrap();
        let row = row.as_mut().unwrap();
        row.selection_json = Some(serde_json::to_string(&[&assigned]).unwrap());
        row.clone()
    };
    let ahead = drawn(b"page", MenuPagesSource::FetchedAhead);
    assert_eq!(keep(&f, ahead).await, Ok(Kept::Taken));
    let first = f.menu().await;
    for (still, source, origin, same) in [
        (
            b"page".as_slice(),
            MenuPagesSource::ReadInProgress,
            OpticalMenuOrigin::PartialRead,
            true,
        ),
        (
            b"another page",
            MenuPagesSource::FinishedRead,
            OpticalMenuOrigin::FullRead,
            false,
        ),
    ] {
        let language = f.harness.menu_language().await;
        f.harness
            .app
            .keep_optical_menu_brought(IMPORT_ID, language, drawn(still, source))
            .await;
        let menu = f.menu().await;
        assert_eq!(menu.origin, Some(origin));
        assert_eq!(menu.menu_hash == first.menu_hash, same);
        let leads = |menu: &OpticalDiscMenu| {
            menu.titles
                .iter()
                .find(|title| title.title_id == assigned.disc_title_id)
                .map(|title| title.buttons.clone())
        };
        assert!(leads(&menu).is_some_and(|buttons| !buttons.is_empty()));
        assert_eq!(leads(&menu), leads(&first));
        assert_eq!(f.harness.imports.row.lock().unwrap().as_ref(), Some(&row));
    }
}

/// Why no pages came is kept until some do, and never takes their place.
#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn a_failure_is_told_until_pages_come() {
    let f = fixture(
        &java_disc(),
        true,
        Ok(drawn(b"page", MenuPagesSource::FetchedAhead)),
    );
    let why = scryer_domain::OpticalReadCause {
        file: Some("BDMV/JAR/00000.jar".into()),
        ..scryer_domain::OpticalReadCause::new(scryer_domain::OpticalReadCauseKind::MenuClipsFailed)
    };
    let failed = |fault| FetchedMenu {
        state: Some(OpticalMenuPagesState::Failed(fault)),
        pages: None,
        cause: Some(Box::new(why.clone())),
    };
    // Only a reason that names the program says the menu is a Java one.
    for (fault, status) in [
        (
            OpticalMenuPagesFault::LimitReached,
            OpticalMenuStatus::NotReady,
        ),
        (
            OpticalMenuPagesFault::CodeUnsupported,
            OpticalMenuStatus::Java,
        ),
    ] {
        assert_eq!(keep(&f, failed(fault)).await, Ok(Kept::Taken));
        let menu = f.menu().await;
        assert_eq!(menu.status, status);
        assert_eq!(menu.pages_state, Some(OpticalMenuPagesState::Failed(fault)));
        assert_eq!(menu.pages_cause.as_ref(), Some(&why));
        assert!(menu.pages.is_empty());
    }
    let pages = drawn(b"page", MenuPagesSource::FetchedAhead);
    assert_eq!(keep(&f, pages).await, Ok(Kept::Taken));
    let menu = f.menu().await;
    assert_eq!(menu.pages.len(), 2);
    assert_eq!(menu.pages_cause, None);
    assert_eq!(
        keep(&f, failed(OpticalMenuPagesFault::Other)).await,
        Ok(Kept::AsBefore)
    );
    assert_eq!(f.menu().await, menu);
}

/// A package whose worker's report says another thing than it does, that is
/// missing, or that is no such package, is not kept.
#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn pages_that_do_not_agree_with_their_report_are_not_kept() {
    let good = drawn(b"page", MenuPagesSource::FinishedRead);
    let mut damaged = good.pages.clone().unwrap();
    damaged.truncate(damaged.len() - 1);
    let f = inspected();
    for (state, pages) in [
        (
            Some(OpticalMenuPagesState::Partial(
                OpticalMenuPagesPartial::PageLimit,
            )),
            good.pages.clone(),
        ),
        (
            Some(OpticalMenuPagesState::Failed(OpticalMenuPagesFault::NoPage)),
            good.pages.clone(),
        ),
        (Some(OpticalMenuPagesState::Complete), None),
        (Some(OpticalMenuPagesState::Complete), Some(damaged)),
        (
            Some(OpticalMenuPagesState::Complete),
            Some(bytes::Bytes::new()),
        ),
        (None, None),
    ] {
        assert_eq!(
            keep(
                &f,
                FetchedMenu {
                    state,
                    pages,
                    cause: None
                }
            )
            .await,
            Err(OpticalReason::ReadIncomplete)
        );
        assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
    }
    // Pages whose report never came say themselves how they are.
    let alone = FetchedMenu {
        state: None,
        ..good
    };
    assert_eq!(keep(&f, alone).await, Ok(Kept::Taken));
}

/// Every state is kept as its own code, one this build does not know too.
#[cfg_attr(unit_test_group = "8", test)]
fn how_the_work_ended_is_kept_as_its_code() {
    for state in OpticalMenuPagesState::ALL
        .iter()
        .cloned()
        .chain([OpticalMenuPagesState::Unknown("MENU_PAGES_LATER".into())])
    {
        let menu = OpticalDiscMenu {
            pages_state: Some(state),
            ..OpticalDiscMenu::of(OpticalMenuStatus::Unreadable)
        };
        let text = serde_json::to_string(&menu).unwrap();
        let code = menu.pages_state.as_ref().unwrap().code();
        assert!(text.contains(code), "{text}");
        assert_eq!(
            serde_json::from_str::<OpticalDiscMenu>(&text).unwrap(),
            menu
        );
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_still_is_the_whole_page_and_a_buttons_pictures_lie_at_its_zone() {
    let (pages, pictures) = pictured(b"page");
    let facts = facts(MenuPagesKind::Hdmv, MenuPagesSource::FinishedRead, pages);
    let frame = sent(&facts, &pictures).pages.unwrap();
    let (menu, _) = menu_of(&menu_pages::decode(&frame).unwrap(), &disc_of_episodes()).unwrap();
    let hash = |at: usize| OpticalMenuPictureFile::Webp {
        blake3: *blake3::hash(&pictures[at]).as_bytes(),
    };
    let still = menu.pages[0].still.unwrap();
    assert_eq!(
        (still.at, still.file),
        (
            OpticalMenuRect {
                x: 0,
                y: 0,
                width: WIDTH,
                height: HEIGHT
            },
            hash(0)
        )
    );
    let button = &menu.pages[0].buttons[0];
    let shown: Vec<_> = button
        .pictures
        .iter()
        .map(|picture| (picture.state, picture.at, picture.file))
        .collect();
    assert_eq!(
        shown,
        [
            (OpticalMenuButtonState::Normal, button.rect, hash(1)),
            (OpticalMenuButtonState::Selected, button.rect, hash(2)),
        ]
    );
}
