use scryer_media_types::{DiscMetadata, DiscSegment, DiscTitlePart};

use super::derived::{DiscSplits, needs_names, split_titles};
use super::*;
use crate::media::disc_pieces::tests::{
    CLOCK_START, bluray, cell, dvd, episode_cells, filler, six_episodes, title_of,
};
use crate::optical::menu::{
    OpticalDiscMenu, OpticalMenuBackground, OpticalMenuButton, OpticalMenuPage, OpticalMenuRect,
    OpticalMenuStatus, OpticalMenuTarget, OpticalMenuTargetKind, OpticalMenuTextRead,
    title_buttons,
};
use crate::optical::menu_match::ButtonEpisodes;
use crate::optical::menu_targets::ResolvedMenuTarget;

const FLOOR: f64 = 300.0;

/// Where the twelve buttons of the chapter page lead: two an episode.
const BUTTONS: [u32; 12] = [1, 3, 6, 8, 11, 13, 16, 18, 21, 23, 26, 28];

fn to(title: &str, chapter: Option<u32>) -> ResolvedMenuTarget {
    ResolvedMenuTarget::Titles {
        title_ids: vec![title.into()],
        chapter,
        play_all: false,
    }
}

/// A read menu of one page with a button for each target.
fn menu(targets: Vec<ResolvedMenuTarget>) -> OpticalDiscMenu {
    let rect = OpticalMenuRect {
        x: 0,
        y: 0,
        width: 10,
        height: 10,
    };
    let buttons = targets
        .into_iter()
        .zip(0..)
        .map(|(resolved, number)| OpticalMenuButton {
            number,
            id: number as u16 + 1,
            auto_action: false,
            rect,
            pictures: Vec::new(),
            targets: vec![OpticalMenuTarget {
                kind: OpticalMenuTargetKind::Chapter,
                number: Some(1),
                chapter: None,
                title_set: None,
                audio: None,
                subtitle: None,
                angle: None,
                computed: resolved == ResolvedMenuTarget::Unresolved,
                by_running: false,
                run: Vec::new(),
                resolved,
            }],
            text: None,
            written: None,
            edge: None,
            depends_on: None,
            painted: Vec::new(),
        })
        .collect();
    let pages = vec![OpticalMenuPage {
        number: 0,
        id: 1,
        playlist: None,
        menu_titles: Vec::new(),
        passes_on: false,
        width: 720,
        height: 480,
        aspect: None,
        wide_fit: None,
        background: OpticalMenuBackground::None,
        still: None,
        buttons,
        language: None,
    }];
    OpticalDiscMenu {
        titles: title_buttons(&pages),
        pages,
        text: Some(OpticalMenuTextRead::Read),
        ..OpticalDiscMenu::of(OpticalMenuStatus::Available)
    }
}

fn chapter_menu(chapters: &[u32]) -> OpticalDiscMenu {
    menu(
        chapters
            .iter()
            .map(|chapter| to("1", Some(*chapter)))
            .collect(),
    )
}

/// The episode each button of the page names, by its number.
fn naming(named: &[(u32, &str)]) -> ButtonEpisodes {
    named
        .iter()
        .map(|(button, episode)| ((0, *button), (*episode).to_owned()))
        .collect()
}

/// How title `id` is split: the status, and the chapters of each part.
fn split_of(
    disc: &DiscMetadata,
    menu: &OpticalDiscMenu,
    named: &ButtonEpisodes,
    id: &str,
) -> (Option<OpticalSplitStatus>, Vec<(u32, u32)>) {
    let splits = split_titles(disc, menu, named, FLOOR, &[]).unwrap();
    (splits.shown(id).status, parts(disc, &splits, id))
}

fn parts(disc: &DiscMetadata, splits: &DiscSplits, id: &str) -> Vec<(u32, u32)> {
    let mut disc = disc.clone();
    splits.add_to(&mut disc);
    disc.titles
        .iter()
        .filter_map(|title| match scryer_domain::DiscTitleId::parse(&title.id) {
            scryer_domain::DiscTitleId::Chapters {
                parent,
                first,
                last,
            } if parent == id => Some((first, last)),
            _ => None,
        })
        .collect()
}

fn range(first: u32, last: u32) -> OpticalChapterRange {
    OpticalChapterRange { first, last }
}

fn asked(first_chapters: &[u32], last_chapter: Option<u32>) -> Vec<OpticalTitlePieces> {
    vec![OpticalTitlePieces {
        title_id: "1".into(),
        first_chapters: first_chapters.to_vec(),
        last_chapter,
    }]
}

#[test]
fn a_title_that_plays_others_holds_several_episodes() {
    let both: Vec<DiscSegment> = (0..2).flat_map(episode_cells).collect();
    let disc = dvd(vec![
        title_of("1", episode_cells(0)),
        title_of("2", episode_cells(1)),
        title_of("3", both),
    ]);
    assert_eq!(
        crate::media::disc_selection::titles_of_several(&disc, FLOOR),
        std::collections::HashSet::from(["3".to_owned()])
    );
}

const SIX: [(u32, u32); 6] = [(1, 5), (6, 10), (11, 15), (16, 20), (21, 25), (26, 30)];

#[test]
fn twelve_chapter_buttons_split_one_title_into_its_six_episodes() {
    let disc = dvd(vec![six_episodes()]);
    let menu = chapter_menu(&BUTTONS);
    let splits = split_titles(&disc, &menu, &ButtonEpisodes::new(), FLOOR, &[]).unwrap();
    assert_eq!(parts(&disc, &splits, "1"), SIX);
    let whole = splits.shown("1");
    assert_eq!(whole.status, Some(OpticalSplitStatus::Split));
    assert_eq!(whole.origin, Some(OpticalPieceOrigin::Menu));
    assert_eq!(whole.unused_chapters, [range(31, 32)]);
    assert_eq!(whole.chapters.len(), 32);
    assert_eq!(whole.chapters[5].number, 6);
    assert_eq!(whole.chapters[5].start_seconds, 1410.0);
    assert_eq!(whole.chapters[5].cut, OpticalChapterCut::Clean);
    assert_eq!(whole.chapters[7].cut, OpticalChapterCut::InsideVideoObject);
    let part = splits.shown("1.6-10");
    assert_eq!(part.origin, Some(OpticalPieceOrigin::Menu));
    assert_eq!(part.status, None);
    assert!(part.unused_chapters.is_empty() && part.chapters.is_empty());
    assert!(
        !needs_names(&menu, &splits),
        "the disc's structure is enough"
    );
}

#[test]
fn the_buttons_lead_to_the_part_that_holds_their_chapter() {
    let disc = dvd(vec![six_episodes()]);
    let mut targets: Vec<_> = BUTTONS.iter().map(|at| to("1", Some(*at))).collect();
    targets.push(to("1", None));
    let mut menu = menu(targets);
    let splits = split_titles(&disc, &menu, &ButtonEpisodes::new(), FLOOR, &[]).unwrap();
    assert!(needs_names(&menu, &splits), "a button to the whole title");
    lead_to_pieces(&mut menu, &splits, &ButtonEpisodes::new());
    let resolved = |button: usize| menu.pages[0].buttons[button].targets[0].resolved.clone();
    assert_eq!(resolved(0), to("1.1-5", Some(1)));
    assert_eq!(resolved(1), to("1.1-5", Some(3)));
    assert_eq!(resolved(7), to("1.16-20", Some(3)));
    let ids: Vec<String> = SIX
        .iter()
        .map(|(first, last)| format!("1.{first}-{last}"))
        .collect();
    assert_eq!(
        resolved(12),
        ResolvedMenuTarget::Titles {
            title_ids: ids,
            chapter: None,
            play_all: true,
        }
    );
    // Two buttons lead to each part, the play all to none of them.
    let first = menu
        .titles
        .iter()
        .find(|title| title.title_id == "1.6-10")
        .unwrap();
    assert_eq!(
        first.buttons.iter().map(|at| at.button).collect::<Vec<_>>(),
        [2, 3]
    );
    // A button to a chapter in no part stays with the title.
    let mut menu = chapter_menu(&BUTTONS);
    let cut = asked(&[1, 6], Some(20));
    let splits = split_titles(&disc, &menu, &ButtonEpisodes::new(), FLOOR, &cut).unwrap();
    lead_to_pieces(&mut menu, &splits, &ButtonEpisodes::new());
    let resolved = |button: usize| menu.pages[0].buttons[button].targets[0].resolved.clone();
    assert_eq!(resolved(7), to("1.6-20", Some(13)));
    assert_eq!(resolved(8), to("1", Some(21)));
}

#[test]
fn a_button_to_the_whole_title_that_names_an_episode_leads_to_the_first_part() {
    let disc = dvd(vec![six_episodes()]);
    let named = naming(&[(0, "e1")]);
    let mut menu = menu(vec![to("1", None), to("1", Some(6)), to("1", Some(11))]);
    let splits = split_titles(&disc, &menu, &named, FLOOR, &[]).unwrap();
    // Chapter 1 is a start only because the button names an episode.
    assert_eq!(parts(&disc, &splits, "1"), [(1, 5), (6, 10), (11, 15)]);
    lead_to_pieces(&mut menu, &splits, &named);
    assert_eq!(
        menu.pages[0].buttons[0].targets[0].resolved,
        to("1.1-5", None)
    );
}

#[test]
fn one_video_object_is_split_only_where_the_text_names_the_episodes() {
    // Three episodes of two chapters in one video object.
    let cells: Vec<DiscSegment> = (0..6)
        .map(|at| {
            cell(
                (at * 1000, at * 1000 + 999),
                2,
                at as u8 + 1,
                CLOCK_START + at * 700 * 90_000,
                700.0,
            )
        })
        .collect();
    let disc = dvd(vec![title_of("1", cells)]);
    let menu = chapter_menu(&[1, 2, 3, 5, 6]);
    let unnamed = ButtonEpisodes::new();
    assert_eq!(
        split_of(&disc, &menu, &unnamed, "1"),
        (Some(OpticalSplitStatus::StartsUnclear), Vec::new())
    );
    let splits = split_titles(&disc, &menu, &unnamed, FLOOR, &[]).unwrap();
    assert!(needs_names(&menu, &splits));

    // The buttons at chapters 1, 3 and 5 name an episode each.
    let named = naming(&[(0, "e1"), (2, "e2"), (3, "e3")]);
    assert_eq!(
        split_of(&disc, &menu, &named, "1"),
        (
            Some(OpticalSplitStatus::Split),
            vec![(1, 2), (3, 4), (5, 6)]
        )
    );
    // Two chapters that name one episode start none.
    let named = naming(&[(0, "e1"), (2, "e2"), (3, "e2")]);
    assert_eq!(
        split_of(&disc, &menu, &named, "1").0,
        Some(OpticalSplitStatus::StartsUnclear)
    );
}

#[test]
fn a_cell_the_disc_plays_on_from_starts_no_episode() {
    // Every video object goes on seamlessly from the one before: scenes of
    // one film-like episode, not episodes.
    let mut title = six_episodes();
    for segment in &mut title.segments {
        segment.dvd_cell.as_mut().unwrap().seamless = true;
    }
    let disc = dvd(vec![title]);
    let menu = chapter_menu(&BUTTONS);
    assert_eq!(
        split_of(&disc, &menu, &ButtonEpisodes::new(), "1"),
        (Some(OpticalSplitStatus::StartsUnclear), Vec::new())
    );
}

#[test]
fn a_title_is_whole_without_buttons_that_say_where_it_starts() {
    let disc = dvd(vec![six_episodes()]);
    let status = |menu: &OpticalDiscMenu| split_of(&disc, menu, &ButtonEpisodes::new(), "1");
    let whole = |status| (Some(status), Vec::new());
    // Targets the disc computes, and the whole title only.
    assert_eq!(
        status(&menu(vec![ResolvedMenuTarget::Unresolved; 12])),
        whole(OpticalSplitStatus::NoChapterButtons)
    );
    assert_eq!(
        status(&menu(vec![to("1", None)])),
        whole(OpticalSplitStatus::NoChapterButtons)
    );
    // One episode start only.
    assert_eq!(
        status(&chapter_menu(&[6, 8])),
        whole(OpticalSplitStatus::StartsUnclear)
    );
    for (menu, says) in [
        (OpticalMenuStatus::None, OpticalSplitStatus::NoMenu),
        (OpticalMenuStatus::Java, OpticalSplitStatus::NoMenu),
        (OpticalMenuStatus::NotReady, OpticalSplitStatus::MenuNotRead),
        (
            OpticalMenuStatus::Unreadable,
            OpticalSplitStatus::MenuNotRead,
        ),
    ] {
        assert_eq!(status(&OpticalDiscMenu::of(menu)), whole(says));
    }
    let mut angles = six_episodes();
    angles.angle_count = 2;
    assert_eq!(
        split_of(
            &dvd(vec![angles]),
            &chapter_menu(&BUTTONS),
            &ButtonEpisodes::new(),
            "1"
        ),
        whole(OpticalSplitStatus::NotSplittable)
    );
}

#[test]
fn a_disc_that_lists_the_episodes_as_titles_is_not_split() {
    // Title 1 plays all six; titles 2 to 7 are one episode each, and every
    // title of the set ends with the same filler cell.
    let mut titles = vec![six_episodes()];
    for nth in 0..6 {
        let mut cells = episode_cells(nth);
        cells.push(filler());
        titles.push(title_of(&(nth + 2).to_string(), cells));
    }
    let disc = dvd(titles);
    assert_eq!(
        split_of(&disc, &chapter_menu(&BUTTONS), &ButtonEpisodes::new(), "1"),
        (Some(OpticalSplitStatus::SeparateTitles), Vec::new())
    );
    // Five of them listed: the sixth is only in title 1, yet the five make
    // it the disc's play-all.
    let mut fewer = disc.clone();
    fewer.titles.pop();
    assert_eq!(
        split_of(&fewer, &chapter_menu(&BUTTONS), &ButtonEpisodes::new(), "1").0,
        Some(OpticalSplitStatus::Split)
    );
}

#[test]
fn a_bluray_is_split_where_its_play_items_start() {
    // Three episodes of two play items: opening and episode, the second
    // joined to the first. Chapters start both, and one lies inside.
    let mut disc = bluray(
        &[90, 1300, 90, 1310, 90, 1290],
        &[0.0, 90.0, 700.0, 1390.0, 1480.0, 2790.0, 2880.0],
    );
    for item in [1, 3, 5] {
        disc.titles[0].play_items[item].connection_condition = 5;
    }
    let at = |chapter| to("00001", chapter);
    let menu = menu(vec![at(None), at(Some(4)), at(Some(6)), at(Some(7))]);
    assert_eq!(
        split_of(&disc, &menu, &ButtonEpisodes::new(), "00001"),
        (
            Some(OpticalSplitStatus::Split),
            vec![(1, 3), (4, 5), (6, 7)]
        )
    );
    let splits = split_titles(&disc, &menu, &ButtonEpisodes::new(), FLOOR, &[]).unwrap();
    let whole = splits.shown("00001");
    assert!(whole.unused_chapters.is_empty());
    assert_eq!(whole.chapters[2].cut, OpticalChapterCut::NotPossible);
}

#[test]
fn the_callers_cuts_take_the_place_of_the_menus() {
    let disc = dvd(vec![six_episodes()]);
    let menu = chapter_menu(&BUTTONS);
    let split = |asked: Vec<OpticalTitlePieces>| {
        split_titles(&disc, &menu, &ButtonEpisodes::new(), FLOOR, &asked)
    };
    // Out of order and named twice; the last part ends with the title.
    let splits = split(asked(&[13, 1, 13], None)).unwrap();
    assert_eq!(parts(&disc, &splits, "1"), [(1, 12), (13, 32)]);
    let whole = splits.shown("1");
    assert_eq!(whole.origin, Some(OpticalPieceOrigin::Operator));
    assert_eq!(whole.status, Some(OpticalSplitStatus::Split));
    assert!(whole.unused_chapters.is_empty());

    let splits = split(asked(&[6, 11], Some(15))).unwrap();
    assert_eq!(parts(&disc, &splits, "1"), [(6, 10), (11, 15)]);
    assert_eq!(
        splits.shown("1").unused_chapters,
        [range(1, 5), range(16, 32)]
    );

    // Kept whole.
    let splits = split(asked(&[], None)).unwrap();
    assert!(parts(&disc, &splits, "1").is_empty());
    assert_eq!(splits.shown("1").origin, None);
    assert_eq!(splits.part_count("1"), 0);

    for wrong in [
        asked(&[0, 6], None),
        asked(&[1, 33], None),
        asked(&[1, 6], Some(33)),
        asked(&[6, 11], Some(8)),
        [asked(&[1], None), asked(&[6], None)].concat(),
        vec![OpticalTitlePieces {
            title_id: "9".into(),
            first_chapters: vec![1],
            last_chapter: None,
        }],
    ] {
        let title = wrong[0].title_id.clone();
        assert_eq!(
            split(wrong.clone()).unwrap_err(),
            (title, OpticalPieceReason::RangeInvalid),
            "{wrong:?}"
        );
    }
}

#[test]
fn a_cut_the_disc_cannot_make_is_refused_with_its_reason() {
    let mut disc = bluray(&[600, 700], &[0.0, 300.0, 600.0]);
    let of = |firsts: &[u32]| {
        vec![OpticalTitlePieces {
            title_id: "00001".into(),
            first_chapters: firsts.to_vec(),
            last_chapter: None,
        }]
    };
    let split = |disc: &DiscMetadata, asked: Vec<OpticalTitlePieces>| {
        split_titles(
            disc,
            &OpticalDiscMenu::of(OpticalMenuStatus::None),
            &ButtonEpisodes::new(),
            FLOOR,
            &asked,
        )
        .map(|splits| parts(disc, &splits, "00001"))
        .map_err(|(_, reason)| reason)
    };
    assert_eq!(split(&disc, of(&[1, 3])), Ok(vec![(1, 2), (3, 3)]));
    assert_eq!(
        split(&disc, of(&[1, 2])),
        Err(OpticalPieceReason::CutInsideClip)
    );
    // A title that is itself a part is not divided.
    let mut item = disc.titles[0].clone();
    item.id = "00001.1".into();
    item.part_of = Some(DiscTitlePart {
        title_id: "00001".into(),
        item: 0,
    });
    disc.titles.push(item);
    let mut on_part = of(&[1]);
    on_part[0].title_id = "00001.1".into();
    assert_eq!(split(&disc, on_part), Err(OpticalPieceReason::RangeInvalid));
    disc.titles[0].angle_count = 2;
    assert_eq!(
        split(&disc, of(&[1, 3])),
        Err(OpticalPieceReason::MultiAngle)
    );
}

mod imported {
    use scryer_domain::{MediaFacet, OpticalReadPhase};

    use super::*;
    use crate::optical::menu::{ensure_folder_blocking, write_index_blocking};
    use crate::optical::suggestions::tests::{catalog_episode, for_series, seed_episodes};
    use crate::optical::test_harness::{Harness, IMPORT_ID};
    use crate::optical::{OpticalTitleNotOfferedReason, folder, refusal, titles::tests::frame};

    /// An inspected DVD whose six episodes are one title, its menu drawn
    /// before the read.
    fn inspected() -> Harness {
        inspected_with(&crate::optical::dvd_fixture::dvd_files(&[six_episodes()]))
    }

    /// The same of a DVD of `files`.
    fn inspected_with(files: &[(&'static str, Vec<u8>)]) -> Harness {
        let harness = Harness::new(OpticalReadPhase::None);
        folder::store_navigation_blocking(harness.scratch(), IMPORT_ID, &frame(files)).unwrap();
        harness
            .imports
            .row
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .disc_fingerprint = Some("fingerprint".into());
        let previews = harness.import_folder().join("previews");
        ensure_folder_blocking(&previews).unwrap();
        ensure_folder_blocking(&previews.join("menu")).unwrap();
        write_index_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            chapter_menu(&BUTTONS),
        )
        .unwrap();
        harness
    }

    fn ids() -> Vec<String> {
        SIX.iter()
            .map(|(first, last)| format!("1.{first}-{last}"))
            .collect()
    }

    #[tokio::test]
    async fn a_series_disc_lists_its_episodes_before_it_is_read() {
        let harness = inspected();
        for_series(&harness, MediaFacet::Series).await;
        let list = async |ids: Option<&[String]>, pieces| {
            harness
                .app
                .optical_disc_titles(&harness.admin, IMPORT_ID, None, None, ids, None, pieces)
                .await
        };
        let page = list(None, Vec::new()).await.unwrap();
        let listed: Vec<&str> = page.titles.iter().map(|title| title.id.as_str()).collect();
        let mut expected = vec!["1".to_string()];
        expected.extend(ids());
        assert_eq!(listed, expected);
        assert_eq!(page.title_count, 1, "a part is not a title of the disc");
        let whole = &page.titles[0];
        assert!(whole.play_all && !whole.possible_play_all);
        assert_eq!(whole.split.unused_chapters, [range(31, 32)]);
        let part = page.titles[2].part_of.as_ref().unwrap();
        assert_eq!(
            (part.title_id.as_str(), part.item, part.chapters),
            ("1", None, Some(range(6, 10)))
        );
        assert_eq!(page.titles[2].chapter_count, 5);
        assert_eq!(page.titles[2].duration_seconds, Some(1410.0));

        // The buttons lead to the same parts, and the kept menu does not
        // change.
        let menu = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(
            menu.pages[0].buttons[3].targets[0].resolved,
            to("1.6-10", Some(3))
        );
        assert_eq!(menu.titles.len(), 6);
        let row = harness.imports.row.lock().unwrap().clone().unwrap();
        assert_eq!(
            harness.app.optical_menu_now(&row).await.pages[0].buttons[3].targets[0].resolved,
            to("1", Some(8))
        );

        // The operator's cuts, asked for again by id alone.
        let page = list(None, asked(&[1, 13], Some(24))).await.unwrap();
        let listed: Vec<&str> = page.titles.iter().map(|title| title.id.as_str()).collect();
        assert_eq!(listed, ["1", "1.1-12", "1.13-24"]);
        let named = ["1.13-24".to_string()];
        let page = list(Some(&named), Vec::new()).await.unwrap();
        assert_eq!(page.titles.len(), 1);
        assert_eq!(page.titles[0].id, "1.13-24");

        let refused = list(None, asked(&[1, 40], None)).await.unwrap_err();
        assert_eq!(
            refused.validation_reason(),
            Some("OPTICAL_PIECE_RANGE_INVALID")
        );
        assert_eq!(
            refused.refusal_facts(),
            [crate::RefusalFact::list(
                refusal::TITLE_IDS_FACT,
                vec!["1".to_string()]
            )]
        );
        let many = vec![OpticalTitlePieces {
            title_id: "1".into(),
            first_chapters: (1..=201).collect(),
            last_chapter: None,
        }];
        assert_eq!(
            list(None, many).await.unwrap_err().validation_reason(),
            Some(refusal::OpticalReason::SelectionTooLarge.code())
        );
    }

    /// A disc of two episodes and a title that plays both. Its menu lists
    /// the episodes by name on one page, plays each from a page of its own,
    /// and has one button that plays both.
    #[tokio::test]
    async fn a_menu_of_two_episode_pages_and_a_play_all_settles_the_disc() {
        use crate::optical::menu_painted::{OpticalMenuWordsPlace, OpticalPaintedWords};
        let with_filler = |episodes: &[u32]| -> Vec<DiscSegment> {
            let cells = episodes.iter().flat_map(|nth| episode_cells(*nth));
            cells.chain([filler()]).collect()
        };
        let harness = inspected_with(&crate::optical::dvd_fixture::dvd_files(&[
            title_of("1", with_filler(&[0])),
            title_of("2", with_filler(&[1])),
            title_of("3", with_filler(&[])),
            title_of("4", with_filler(&[0, 1])),
        ]));
        for_series(&harness, MediaFacet::Series).await;
        seed_episodes(
            &harness,
            vec![
                catalog_episode(0, 9, Some("Behind the Lanterns")),
                catalog_episode(1, 8, Some("Harbour Lights")),
                catalog_episode(1, 9, Some("Ember")),
                catalog_episode(1, 10, Some("The Quiet Ferry")),
            ],
        )
        .await;
        let page = |page| ResolvedMenuTarget::Page { page };
        let both = ResolvedMenuTarget::Titles {
            title_ids: vec!["1".into(), "2".into()],
            chapter: None,
            play_all: true,
        };
        let store = |links: [&str; 2], both: ResolvedMenuTarget| {
            let mut stored = menu(vec![page(1)]);
            for (number, targets, words) in [
                (
                    1,
                    vec![page(2), page(3), both, page(0)],
                    vec![links[0], links[1], "Play ALL", "MAIN MENU"],
                ),
                (2, vec![to("1", None), page(1)], vec!["PLay", "INDEX"]),
                (3, vec![to("2", None), page(1)], vec!["PLAY", "INDEX"]),
            ] {
                let mut each = menu(targets).pages.remove(0);
                each.number = number;
                each.id = number as u8 + 1;
                for (button, words) in each.buttons.iter_mut().zip(words) {
                    button.painted = vec![OpticalPaintedWords {
                        place: OpticalMenuWordsPlace::OnButton,
                        at: button.rect,
                        text: Some(words.into()),
                    }];
                }
                stored.pages.push(each);
            }
            stored.titles = title_buttons(&stored.pages);
            write_index_blocking(&harness.previews(), harness.scratch(), IMPORT_ID, stored)
                .unwrap();
        };
        let suggested = async || -> Vec<(String, String)> {
            harness
                .app
                .optical_episode_suggestions(&harness.admin, IMPORT_ID, None, None, None)
                .await
                .unwrap()
                .suggestions
                .into_iter()
                .map(|each| (each.title_id, each.episode_id))
                .collect()
        };
        let marked = async || -> Vec<(String, bool, bool)> {
            harness
                .app
                .optical_disc_titles(
                    &harness.admin,
                    IMPORT_ID,
                    None,
                    None,
                    None,
                    None,
                    Vec::new(),
                )
                .await
                .unwrap()
                .titles
                .into_iter()
                .map(|title| (title.id, title.play_all, title.possible_play_all))
                .collect()
        };
        let choose_fourth = async || {
            let row = harness.imports.row.lock().unwrap().clone().unwrap();
            let chosen = scryer_domain::OpticalSelectedTitle {
                disc_title_id: "4".into(),
                episode_ids: vec!["episode-1-9".into()],
            };
            let series = row.title_id.clone().unwrap();
            harness
                .app
                .check_optical_selection(&row, &series, &[chosen])
                .await
        };
        let listed = |fourth: (bool, bool)| {
            [
                ("1".to_string(), false, false),
                ("2".to_string(), false, false),
                ("4".to_string(), fourth.0, fourth.1),
            ]
        };
        let nine = "EPISODE NINE: \u{201c}EMBER\u{201d}";
        let ten = "EPISODE TEN: \u{201c}THE QUIET FERRY\u{201d}";

        store([nine, ten], both);
        assert_eq!(
            suggested().await,
            [
                ("1".to_string(), "episode-1-9".to_string()),
                ("2".to_string(), "episode-1-10".to_string()),
            ]
        );
        assert_eq!(marked().await, listed((true, false)));
        assert_eq!(
            choose_fourth().await.unwrap_err().validation_reason(),
            Some(refusal::OpticalReason::TitlePlayAll.code())
        );

        // The first link's number is not its title's, and no button plays
        // both titles.
        store(
            ["EPISODE NINE: \u{201c}THE QUIET FERRY\u{201d}", ten],
            page(0),
        );
        assert_eq!(
            suggested().await,
            [("2".to_string(), "episode-1-10".to_string())]
        );
        assert_eq!(marked().await, listed((false, true)));
        choose_fourth().await.unwrap();
    }

    /// Chosen titles are read whole: a DVD's title is offered by its number,
    /// and its parts are not.
    #[tokio::test]
    async fn the_parts_of_a_dvd_title_are_not_offered_alone() {
        use scryer_transcode_link::titles::{ScannedSource, ScannedTitle, TitleScan};
        let harness = inspected();
        for_series(&harness, MediaFacet::Series).await;
        let not_offered = async || {
            harness
                .app
                .optical_titles_not_offered(&harness.admin, IMPORT_ID, None, None, None)
                .await
                .unwrap()
        };
        let page = not_offered().await;
        assert!(!page.scanned && page.titles.is_empty(), "no scan yet");
        let cells = six_episodes().segments.len() as u32;
        let scan = TitleScan {
            count: 1,
            titles: vec![ScannedTitle {
                index: 0,
                source: ScannedSource::Title { number: 1 },
                clips: Some((1..=cells).collect()),
                duration_ms: None,
                chapters: None,
                bytes: Some(9_000),
                named: true,
            }],
        };
        crate::optical::chosen_titles::store_scan_blocking(harness.scratch(), IMPORT_ID, &scan)
            .unwrap();
        harness
            .imports
            .row
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .title_scan = scryer_domain::OpticalTitleScan::Ready;
        let expected: Vec<_> = ids()
            .into_iter()
            .map(|id| {
                let reason = crate::optical::OpticalTitleReason::PartOfClip;
                (id, OpticalTitleNotOfferedReason::Reader(reason))
            })
            .collect();
        let page = not_offered().await;
        assert!(page.scanned && !page.has_next_page);
        let found: Vec<_> = page
            .titles
            .into_iter()
            .map(|title| (title.disc_title_id, title.reason))
            .collect();
        assert_eq!(found, expected);
    }

    /// Have the first cell of title `nth`, from 0, hold on a still, which
    /// the disc reader does not follow.
    fn hold_on_a_still(files: &mut [(&'static str, Vec<u8>)], nth: usize) {
        let (_, set) = files
            .iter_mut()
            .find(|(path, _)| *path == "VIDEO_TS/VTS_01_0.IFO")
            .unwrap();
        let long = |bytes: &[u8], at: usize| {
            u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
        };
        let table = long(set, 0xcc) * 2048;
        let chain = table + long(set, table + 12 + 8 * nth);
        let cells = usize::from(u16::from_be_bytes([set[chain + 232], set[chain + 233]]));
        set[chain + cells + 2] = 0xff;
    }

    #[tokio::test]
    async fn a_long_title_the_disc_reader_cannot_follow_is_told_before_any_scan() {
        use scryer_media_types::DvdNavigationWarning;
        let cells = six_episodes().segments;
        // The third is one cell long, shorter than an episode.
        let titles = [
            title_of("1", cells.clone()),
            title_of("2", cells[..30].to_vec()),
            title_of("3", cells[..1].to_vec()),
            title_of("4", cells[5..].to_vec()),
        ];
        let mut files = crate::optical::dvd_fixture::dvd_files(&titles);
        for nth in [0, 2, 3] {
            hold_on_a_still(&mut files, nth);
        }
        let harness = inspected_with(&files);
        let ask = async |first, after: Option<&str>| {
            harness
                .app
                .optical_titles_not_offered(&harness.admin, IMPORT_ID, first, after, None)
                .await
        };
        // Not of a series yet: nothing says how long an episode is.
        assert_eq!(ask(None, None).await.unwrap(), Default::default());

        for_series(&harness, MediaFacet::Series).await;
        let page = ask(None, None).await.unwrap();
        assert!(!page.scanned && !page.has_next_page);
        let ids: Vec<&str> = page
            .titles
            .iter()
            .map(|title| title.disc_title_id.as_str())
            .collect();
        assert_eq!(ids, ["1", "4"], "the short one is not reported");
        for title in &page.titles {
            assert_eq!(
                title.reason,
                OpticalTitleNotOfferedReason::NavigationUnsupported
            );
            assert_eq!(title.navigation, [DvdNavigationWarning::CellNavigation]);
            assert!(title.unsupported_causes.is_empty());
            assert!(
                title
                    .duration_seconds
                    .is_some_and(|seconds| seconds > 3600.0)
            );
        }

        let page = ask(Some(1), None).await.unwrap();
        assert_eq!(page.titles[0].disc_title_id, "1");
        assert!(page.has_next_page);
        let page = ask(Some(1), page.end_cursor.as_deref()).await.unwrap();
        assert_eq!(page.titles[0].disc_title_id, "4");
        assert!(!page.has_next_page);
        assert_eq!(
            ask(None, Some("2")).await.unwrap_err().validation_reason(),
            Some(refusal::OpticalReason::CursorInvalid.code())
        );
    }

    /// A Blu-ray's title says which of its clips' facts kept it from being
    /// read, from the disc's navigation files alone.
    #[tokio::test]
    async fn a_long_bluray_title_that_cannot_be_read_says_why() {
        use crate::optical::titles::tests::authored;
        use scryer_media_types::UnsupportedTitleCause;
        const LENGTH: u32 = 400 * 45_000;
        let info = authored::clpi(32, LENGTH, &[(0, 0)]);
        // The clip's audio track, declared MPEG-2 and French.
        let declared = [5, 3, 0x31, b'f', b'r', b'a'];
        let with_audio = |audio: [u8; 6]| {
            let mut info = info.clone();
            let at = info
                .windows(declared.len())
                .position(|bytes| bytes == declared)
                .unwrap();
            info[at..at + audio.len()].copy_from_slice(&audio);
            info
        };
        let plays = |clips: &[&str]| {
            let items: Vec<_> = clips.iter().map(|clip| (*clip, 0, LENGTH)).collect();
            authored::mpls(&items)
        };
        let mut held = plays(&["00004"]);
        // The still mode of its one play item.
        held[52 + 29] = 1;
        let clip = vec![0; 32 * 192];
        let harness = inspected_with(&[
            ("BDMV/CLIPINF/00001.clpi", info.clone()),
            (
                "BDMV/CLIPINF/00002.clpi",
                with_audio([5, 3, 0x31, b'e', b'n', b'g']),
            ),
            (
                "BDMV/CLIPINF/00003.clpi",
                with_audio([5, 0x7f, 0x31, b'f', b'r', b'a']),
            ),
            ("BDMV/CLIPINF/00004.clpi", info.clone()),
            ("BDMV/PLAYLIST/00001.mpls", plays(&["00001"])),
            ("BDMV/PLAYLIST/00002.mpls", plays(&["00001", "00002"])),
            ("BDMV/PLAYLIST/00003.mpls", plays(&["00001", "00003"])),
            ("BDMV/PLAYLIST/00004.mpls", held),
            ("BDMV/STREAM/00001.m2ts", clip.clone()),
            ("BDMV/STREAM/00002.m2ts", clip.clone()),
            ("BDMV/STREAM/00003.m2ts", clip.clone()),
            ("BDMV/STREAM/00004.m2ts", clip),
            ("BDMV/index.bdmv", b"INDX0300".to_vec()),
        ]);
        for_series(&harness, MediaFacet::Series).await;
        let page = harness
            .app
            .optical_titles_not_offered(&harness.admin, IMPORT_ID, None, None, None)
            .await
            .unwrap();
        let found: Vec<_> = page
            .titles
            .iter()
            .map(|title| {
                assert_eq!(title.reason, OpticalTitleNotOfferedReason::Unsupported);
                assert!(title.navigation.is_empty());
                (title.disc_title_id.as_str(), &title.unsupported_causes[..])
            })
            .collect();
        assert_eq!(
            found,
            [
                ("00002", &[UnsupportedTitleCause::ClipTracksDiffer][..]),
                (
                    "00003",
                    &[UnsupportedTitleCause::ClipDescriptionUnusable][..]
                ),
                ("00004", &[UnsupportedTitleCause::HoldsOnStill][..]),
            ]
        );
    }

    #[tokio::test]
    async fn a_film_keeps_its_title_and_its_menu_whole() {
        let harness = inspected();
        for_series(&harness, MediaFacet::Movie).await;
        let page = harness
            .app
            .optical_disc_titles(
                &harness.admin,
                IMPORT_ID,
                None,
                None,
                None,
                None,
                Vec::new(),
            )
            .await
            .unwrap();
        assert!(page.titles.iter().all(|title| title.part_of.is_none()));
        assert_eq!(page.titles[0].split, OpticalTitleSplit::default());
        let menu = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(
            menu.pages[0].buttons[3].targets[0].resolved,
            to("1", Some(8))
        );
        let refused = harness
            .app
            .optical_disc_titles(
                &harness.admin,
                IMPORT_ID,
                None,
                None,
                None,
                None,
                asked(&[1, 6], None),
            )
            .await
            .unwrap_err();
        assert_eq!(
            refused.validation_reason(),
            Some(refusal::OpticalReason::SelectionInvalid.code())
        );
    }
}

/// The words beside a page's buttons name the episode of the part each
/// button leads into, whichever of its chapters that is.
#[test]
fn the_words_painted_beside_a_parts_buttons_suggest_its_episode() {
    use crate::optical::menu_match::{button_episodes, episodes_by_title};
    use crate::optical::menu_painted::{OpticalMenuWordsPlace, OpticalPaintedWords};
    use crate::optical::suggestions::tests::catalog_episode;
    let titles = [
        "Harbour Lights",
        "The Long Ferry",
        "Seven Lanterns",
        "A Debt of Salt",
        "Old Friends",
        "The Last Crossing",
    ];
    let episodes: Vec<_> = titles
        .iter()
        .zip(1..)
        .map(|(title, number)| catalog_episode(1, number, Some(title)))
        .collect();
    let disc = dvd(vec![six_episodes()]);
    let mut menu = chapter_menu(&BUTTONS);
    for (index, button) in menu.pages[0].buttons.iter_mut().enumerate() {
        // The fourth row could not be read.
        let row = index / 2;
        let words = (row != 3).then(|| format!("{}. {}", 40 + row, titles[row].to_uppercase()));
        button.painted = vec![OpticalPaintedWords {
            place: OpticalMenuWordsPlace::Left,
            at: button.rect,
            text: words,
        }];
    }
    let named = button_episodes(&menu, &episodes, &[], false);
    let splits = split_titles(&disc, &menu, &named.titles, FLOOR, &[]).unwrap();
    assert_eq!(parts(&disc, &splits, "1"), SIX);
    lead_to_pieces(&mut menu, &splits, &named.titles);
    let mut suggested: Vec<_> = episodes_by_title(&menu, &named, &Default::default())
        .into_iter()
        .map(|(title, named)| (title, named.episode_id))
        .collect();
    suggested.sort();
    let mut wanted: Vec<_> = SIX
        .iter()
        .zip(1..)
        .filter(|(_, number)| *number != 4)
        .map(|((first, last), number)| (format!("1.{first}-{last}"), format!("episode-1-{number}")))
        .collect();
    wanted.sort();
    assert_eq!(suggested, wanted);
}
