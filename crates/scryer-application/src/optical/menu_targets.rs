//! Where a disc menu's button leads, as the mapping table names it: the
//! disc titles it plays, another page of the menu, or a menu that is not a
//! page. The commands are never run; a target the disc computes stays
//! unresolved.
//!
//! A button that plays several titles one after another, a "play all", is
//! marked so, whether the disc plays them as a run of playlists or as one
//! title made of the others' segments: it is never offered as one episode.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use scryer_domain::DiscTitleId;
use scryer_media_types::{DiscMetadata, MenuTarget, MenuTargetKind};
use serde::{Deserialize, Serialize};

use crate::media::disc_segments::{filler_endings, same_segment, without_filler};

/// The index title number of the top menu.
const TOP_MENU: u32 = 0;
/// The index title number of first play.
const FIRST_PLAY: u32 = 0xffff;

/// What one target of a button resolves to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ResolvedMenuTarget {
    /// The disc titles the target plays, by their disc title ids, in the
    /// order the disc names them; `chapter` is the chapter, from 1, a DVD
    /// chapter target starts at.
    Titles {
        title_ids: Vec<String>,
        chapter: Option<u32>,
        /// The titles play one after another as a "play all": the button
        /// stands for none of them alone.
        #[serde(default)]
        play_all: bool,
    },
    /// Another page of the menu, by its number in the menu's pages.
    Page { page: u32 },
    /// A menu that is not one of the pages: the top menu, first play, or a
    /// DVD menu program chain.
    Menu,
    /// The disc computes the target, or names something it does not have.
    Unresolved,
}

/// The disc a menu's targets resolve against, as its navigation describes
/// it, with its titles looked up by id, by alias and by the file of their
/// first segment. Built once for a menu; each title's play all is worked
/// out once.
pub struct MenuDisc<'a> {
    disc: &'a DiscMetadata,
    /// Each title by its own id; the first title of an id wins.
    own: HashMap<&'a str, usize>,
    /// Each title by its id and its aliases; the first title in title
    /// order that has a name, as id or alias, is the one it names.
    named: HashMap<&'a str, usize>,
    /// The titles, in title order, whose first segment is in each file.
    starting_in: HashMap<&'a str, Vec<usize>>,
    /// The cells DVD title sets end every title with.
    filler: HashSet<&'a str>,
    play_all: RefCell<HashMap<usize, Option<Vec<String>>>>,
}

impl<'a> MenuDisc<'a> {
    pub fn new(disc: &'a DiscMetadata) -> Self {
        let mut own = HashMap::with_capacity(disc.titles.len());
        let mut named = HashMap::with_capacity(disc.titles.len());
        let mut starting_in: HashMap<&str, Vec<usize>> = HashMap::new();
        for (at, title) in disc.titles.iter().enumerate() {
            own.entry(title.id.as_str()).or_insert(at);
            named.entry(title.id.as_str()).or_insert(at);
            for alias in &title.aliases {
                named.entry(alias.as_str()).or_insert(at);
            }
            if let Some(first) = title.segments.first() {
                starting_in.entry(first.path.as_str()).or_default().push(at);
            }
        }
        Self {
            disc,
            own,
            named,
            starting_in,
            filler: filler_endings(&disc.titles.iter().collect::<Vec<_>>()),
            play_all: RefCell::default(),
        }
    }

    /// The disc title named `id`, itself or as an alias of the title kept
    /// for it.
    fn title_of(&self, id: &str) -> Option<String> {
        self.named
            .get(id)
            .map(|at| self.disc.titles[*at].id.clone())
    }

    fn title(&self, id: &str) -> Option<(usize, &'a scryer_media_types::DiscTitle)> {
        let at = *self.own.get(id)?;
        Some((at, &self.disc.titles[at]))
    }
}

/// Resolve `target` against the disc `disc` as its navigation describes it.
/// `page_ids` are the menu's page ids in page order. `title_pages` names,
/// for each Blu-ray index title whose playlist carries pages of the menu,
/// the page it shows: a target that moves to such a title is that page,
/// not the titles it plays.
pub fn resolve_menu_target(
    target: &MenuTarget,
    disc: &MenuDisc<'_>,
    page_ids: &[u8],
    title_pages: &[(u32, u32)],
) -> ResolvedMenuTarget {
    if target.computed {
        return ResolvedMenuTarget::Unresolved;
    }
    let Some(number) = target.number else {
        return ResolvedMenuTarget::Unresolved;
    };
    let dvd =
        crate::media::discs::disc_type(disc.disc) == Some(scryer_domain::OpticalDiscType::Dvd);
    let titles = |ids: Vec<String>, chapter: Option<u32>| match ids.as_slice() {
        [] => ResolvedMenuTarget::Unresolved,
        // One title made of others' segments plays them all.
        [id] if chapter.is_none()
            && let Some(parts) = play_all_parts(disc, id) =>
        {
            ResolvedMenuTarget::Titles {
                title_ids: parts,
                chapter: None,
                play_all: true,
            }
        }
        _ => ResolvedMenuTarget::Titles {
            title_ids: ids,
            chapter,
            play_all: false,
        },
    };
    // A move to an index title that shows a page, directly or through the
    // menu playlist it went on to play, is that page.
    let index_title = match target.kind {
        MenuTargetKind::Title if !dvd => Some(number),
        MenuTargetKind::Playlist if !dvd => target.title,
        _ => None,
    };
    let shown =
        index_title.and_then(|number| title_pages.iter().find(|(title, _)| *title == number));
    if let Some((_, page)) = shown {
        return ResolvedMenuTarget::Page { page: *page };
    }
    match target.kind {
        MenuTargetKind::Playlist if !dvd && let Some(item) = target.item => {
            // A button that plays a playlist from one of its items leads to
            // the title the disc reader made of that item; without one, to
            // the playlist at the item's first chapter.
            let Some(id) = disc.title_of(&format!("{number:05}")) else {
                return ResolvedMenuTarget::Unresolved;
            };
            let part = item.checked_add(1).and_then(|place| {
                let part = DiscTitleId::PlayItem {
                    parent: id.clone(),
                    place,
                };
                disc.title(&part.to_string())
            });
            match part {
                Some((_, part)) => ResolvedMenuTarget::Titles {
                    title_ids: vec![part.id.clone()],
                    chapter: None,
                    play_all: false,
                },
                None => ResolvedMenuTarget::Titles {
                    chapter: chapter_at_item(disc, &id, item),
                    title_ids: vec![id],
                    play_all: false,
                },
            }
        }
        MenuTargetKind::Playlist if !dvd => {
            let id = disc.title_of(&format!("{number:05}"));
            let chapter = id
                .as_deref()
                .zip(target.mark)
                .and_then(|(id, mark)| chapter_at_mark(disc, id, mark));
            titles(id.into_iter().collect(), chapter)
        }
        MenuTargetKind::Title if number == FIRST_PLAY || (!dvd && number == TOP_MENU) => {
            ResolvedMenuTarget::Menu
        }
        MenuTargetKind::Title if dvd => titles(
            disc.title_of(&number.to_string()).into_iter().collect(),
            None,
        ),
        MenuTargetKind::Title => titles(index_title_playlists(disc, number), None),
        MenuTargetKind::Chapter if dvd => titles(
            disc.title_of(&number.to_string()).into_iter().collect(),
            target.chapter,
        ),
        MenuTargetKind::Page => u8::try_from(number)
            .ok()
            .and_then(|id| page_ids.iter().position(|page| *page == id))
            .map_or(ResolvedMenuTarget::Unresolved, |page| {
                ResolvedMenuTarget::Page { page: page as u32 }
            }),
        MenuTargetKind::Menu => ResolvedMenuTarget::Menu,
        _ => ResolvedMenuTarget::Unresolved,
    }
}

/// Resolve the targets of one button. A run of playlists the button plays
/// one after another is one target, at its first member: the titles in
/// order, a "play all" when there are several, unresolved when the disc
/// computes any member. Playlists in `menu_playlists`, which carry pages of
/// the menu, are not titles of a run. Each entry is the index of the target
/// it stands at, the playlists of its run (empty for a lone target), and
/// what it resolves to.
pub fn resolve_button_targets(
    targets: &[MenuTarget],
    disc: &MenuDisc<'_>,
    page_ids: &[u8],
    title_pages: &[(u32, u32)],
    menu_playlists: &[u32],
) -> Vec<(usize, Vec<u32>, ResolvedMenuTarget)> {
    let mut resolved = Vec::with_capacity(targets.len());
    let mut at = 0;
    while at < targets.len() {
        let target = &targets[at];
        if target.sequence != Some(0) {
            let one = resolve_menu_target(target, disc, page_ids, title_pages);
            resolved.push((at, Vec::new(), one));
            at += 1;
            continue;
        }
        let length = run_length(targets, at);
        let run: Vec<&MenuTarget> = targets[at..at + length]
            .iter()
            .filter(|member| {
                member
                    .number
                    .is_none_or(|number| !menu_playlists.contains(&number))
            })
            .collect();
        let playlists = run.iter().filter_map(|member| member.number).collect();
        resolved.push((at, playlists, resolve_run(&run, disc)));
        at += length;
    }
    resolved
}

/// The members of the run that starts at `at`.
fn run_length(targets: &[MenuTarget], at: usize) -> usize {
    targets[at..]
        .iter()
        .enumerate()
        .take_while(|(place, member)| member.sequence == Some(*place as u16))
        .count()
}

/// The titles a run plays, in order, once each.
fn resolve_run(run: &[&MenuTarget], disc: &MenuDisc<'_>) -> ResolvedMenuTarget {
    if run
        .iter()
        .any(|member| member.computed || member.number.is_none())
    {
        return ResolvedMenuTarget::Unresolved;
    }
    let (mut ids, mut seen) = (Vec::new(), HashSet::new());
    for member in run {
        let Some(id) = disc.title_of(&format!("{:05}", member.number.unwrap_or_default())) else {
            return ResolvedMenuTarget::Unresolved;
        };
        if seen.insert(id.clone()) {
            ids.push(id);
        }
    }
    match ids.len() {
        0 => ResolvedMenuTarget::Unresolved,
        count => ResolvedMenuTarget::Titles {
            title_ids: ids,
            chapter: None,
            play_all: count > 1,
        },
    }
}

/// The chapter, from 1, that Blu-ray title `id` starts at its playlist
/// mark `mark`; `None` for the title's start or a mark that starts no
/// chapter.
fn chapter_at_mark(disc: &MenuDisc<'_>, id: &str, mark: u32) -> Option<u32> {
    let (_, title) = disc.title(id)?;
    let mark = mark.to_string();
    let at = title
        .chapters
        .iter()
        .position(|chapter| chapter.id == mark)?;
    (at > 0).then_some(at as u32 + 1)
}

/// The chapter, from 1, that Blu-ray title `id`'s play item `item`, from
/// 0, starts in: its first chapter at or after the item's start. `None` for
/// the title's start, an item the title does not have, or an item no chapter
/// starts in.
fn chapter_at_item(disc: &MenuDisc<'_>, id: &str, item: u32) -> Option<u32> {
    let (_, title) = disc.title(id)?;
    let ticks = |play: &scryer_media_types::DiscPlayItem| {
        f64::from(play.out_time_45k.saturating_sub(play.in_time_45k)) / 45_000.0
    };
    let items = title.play_items.get(..=usize::try_from(item).ok()?)?;
    let (own, before) = items.split_last()?;
    let start: f64 = before.iter().map(ticks).sum();
    let end = start + ticks(own);
    let at = title.chapters.iter().position(|chapter| {
        chapter.start_seconds + SEGMENT_TOLERANCE >= start && chapter.start_seconds < end
    })?;
    (at > 0).then_some(u32::try_from(at).ok()? + 1)
}

/// The most segments of a title checked for a play all.
const PLAY_ALL_SEGMENTS: usize = 512;

/// The titles, in order, whose whole segments one after another are the
/// segments of title `id`, when there are two or more: a play-all title.
/// The filler cell every title of a DVD's title set ends with is no part of
/// any. Worked out once for each title; only titles whose first segment is in
/// the same file are tried at each place.
fn play_all_parts(disc: &MenuDisc<'_>, id: &str) -> Option<Vec<String>> {
    let (index, title) = disc.title(id)?;
    if let Some(known) = disc.play_all.borrow().get(&index) {
        return known.clone();
    }
    let parts = find_play_all_parts(disc, index, title);
    disc.play_all.borrow_mut().insert(index, parts.clone());
    parts
}

fn find_play_all_parts(
    disc: &MenuDisc<'_>,
    index: usize,
    title: &scryer_media_types::DiscTitle,
) -> Option<Vec<String>> {
    let segments = without_filler(title, &disc.filler);
    if segments.len() < 2 || segments.len() > PLAY_ALL_SEGMENTS {
        return None;
    }
    let mut parts = Vec::new();
    let mut at = 0;
    while at < segments.len() {
        // The longest other title that starts here, made of fewer segments;
        // of several equally long, the last in title order.
        let part = disc
            .starting_in
            .get(segments[at].path.as_str())?
            .iter()
            .map(|other| {
                let part = &disc.disc.titles[*other];
                (*other, part, without_filler(part, &disc.filler))
            })
            .filter(|(other, part, played)| {
                *other != index
                    && part.id != title.id
                    && played.len() < segments.len()
                    && segments[at..].len() >= played.len()
                    && played
                        .iter()
                        .zip(&segments[at..])
                        .all(|(a, b)| same_segment(a, b))
            })
            .max_by_key(|(_, _, played)| played.len())?;
        at += part.2.len();
        parts.push(part.1.id.clone());
    }
    (parts.len() > 1).then_some(parts)
}

/// How far before a play item's start a chapter may lie and start in it.
const SEGMENT_TOLERANCE: f64 = 0.05;

/// The disc titles of the playlists the movie object of Blu-ray index
/// title `number` (from 1) names, once each. A Java title, or an object
/// that names none, gives none.
fn index_title_playlists(disc: &MenuDisc<'_>, number: u32) -> Vec<String> {
    let object = disc
        .disc
        .index
        .as_ref()
        .and_then(|index| index.titles.get(number.checked_sub(1)? as usize))
        .and_then(|entry| entry.movie_object)
        .and_then(|object| disc.disc.movie_objects.get(usize::from(object)));
    let (mut ids, mut seen) = (Vec::new(), HashSet::new());
    for playlist in object
        .map(|object| object.playlists.as_slice())
        .unwrap_or_default()
    {
        if let Some(id) = disc.title_of(&format!("{playlist:05}"))
            && seen.insert(id.clone())
        {
            ids.push(id);
        }
    }
    ids
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use scryer_media_types::{DiscIndex, DiscIndexEntry, DiscMovieObject, DiscTitle};

    fn title(id: &str, aliases: &[&str]) -> DiscTitle {
        DiscTitle {
            id: id.into(),
            aliases: aliases.iter().map(|alias| alias.to_string()).collect(),
            ..Default::default()
        }
    }

    fn bluray() -> DiscMetadata {
        DiscMetadata {
            disc_type: "bluray".into(),
            titles: vec![
                title("00001", &["00011"]),
                title("00002", &[]),
                title("00003", &[]),
            ],
            index: Some(DiscIndex {
                first_play: None,
                top_menu: None,
                titles: vec![
                    DiscIndexEntry {
                        movie_object: Some(1),
                        ..Default::default()
                    },
                    DiscIndexEntry {
                        java_object: Some("00000".into()),
                        ..Default::default()
                    },
                    DiscIndexEntry {
                        movie_object: Some(9),
                        ..Default::default()
                    },
                ],
            }),
            movie_objects: vec![
                DiscMovieObject::default(),
                DiscMovieObject {
                    playlists: vec![2, 11, 1, 3, 404],
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    }

    fn dvd() -> DiscMetadata {
        DiscMetadata {
            disc_type: "dvd".into(),
            titles: vec![title("1", &[]), title("2", &[])],
            ..Default::default()
        }
    }

    fn target(kind: MenuTargetKind, number: Option<u32>) -> MenuTarget {
        MenuTarget {
            kind,
            number,
            ..Default::default()
        }
    }

    fn played(ids: &[&str], chapter: Option<u32>) -> ResolvedMenuTarget {
        ResolvedMenuTarget::Titles {
            title_ids: ids.iter().map(|id| id.to_string()).collect(),
            chapter,
            play_all: false,
        }
    }

    #[test]
    fn a_blu_ray_playlist_resolves_to_the_title_kept_for_it() {
        let disc = bluray();
        let resolve = |number| {
            resolve_menu_target(
                &target(MenuTargetKind::Playlist, Some(number)),
                &MenuDisc::new(&disc),
                &[],
                &[],
            )
        };
        assert_eq!(resolve(2), played(&["00002"], None));
        // An alias names the title kept for it.
        assert_eq!(resolve(11), played(&["00001"], None));
        assert_eq!(resolve(404), ResolvedMenuTarget::Unresolved);
    }

    #[test]
    fn a_blu_ray_index_title_resolves_through_its_movie_object() {
        let disc = bluray();
        let resolve = |number| {
            resolve_menu_target(
                &target(MenuTargetKind::Title, Some(number)),
                &MenuDisc::new(&disc),
                &[],
                &[],
            )
        };
        // In the object's order, each title once, unknown playlists left out.
        assert_eq!(resolve(1), played(&["00002", "00001", "00003"], None));
        // A Java title and an object the disc does not have resolve to nothing.
        assert_eq!(resolve(2), ResolvedMenuTarget::Unresolved);
        assert_eq!(resolve(3), ResolvedMenuTarget::Unresolved);
        assert_eq!(resolve(4), ResolvedMenuTarget::Unresolved);
        assert_eq!(resolve(TOP_MENU), ResolvedMenuTarget::Menu);
        assert_eq!(resolve(FIRST_PLAY), ResolvedMenuTarget::Menu);
    }

    #[test]
    fn dvd_titles_and_chapters_resolve_by_title_number() {
        let disc = dvd();
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Title, Some(2)),
                &MenuDisc::new(&disc),
                &[],
                &[]
            ),
            played(&["2"], None)
        );
        let chapter = MenuTarget {
            chapter: Some(4),
            ..target(MenuTargetKind::Chapter, Some(1))
        };
        assert_eq!(
            resolve_menu_target(&chapter, &MenuDisc::new(&disc), &[], &[]),
            played(&["1"], Some(4))
        );
        // On a DVD, title 0 is no top menu and names no title.
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Title, Some(0)),
                &MenuDisc::new(&disc),
                &[],
                &[]
            ),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Title, Some(FIRST_PLAY)),
                &MenuDisc::new(&disc),
                &[],
                &[]
            ),
            ResolvedMenuTarget::Menu
        );
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Menu, Some(3)),
                &MenuDisc::new(&disc),
                &[],
                &[]
            ),
            ResolvedMenuTarget::Menu
        );
        // A playlist is a Blu-ray target.
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Playlist, Some(1)),
                &MenuDisc::new(&disc),
                &[],
                &[]
            ),
            ResolvedMenuTarget::Unresolved
        );
    }

    #[test]
    fn a_blu_ray_title_that_shows_a_page_resolves_to_it() {
        let disc = bluray();
        let shown = [(TOP_MENU, 1), (1, 3)];
        let resolve = |kind, number| {
            resolve_menu_target(
                &target(kind, Some(number)),
                &MenuDisc::new(&disc),
                &[],
                &shown,
            )
        };
        assert_eq!(
            resolve(MenuTargetKind::Title, TOP_MENU),
            ResolvedMenuTarget::Page { page: 1 }
        );
        assert_eq!(
            resolve(MenuTargetKind::Title, 1),
            ResolvedMenuTarget::Page { page: 3 }
        );
        // First play shows no page here, and a playlist is never a page.
        assert_eq!(
            resolve(MenuTargetKind::Title, FIRST_PLAY),
            ResolvedMenuTarget::Menu
        );
        assert_eq!(
            resolve(MenuTargetKind::Playlist, 2),
            played(&["00002"], None)
        );
        // A DVD's title numbers are not index titles.
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Title, Some(2)),
                &MenuDisc::new(&dvd()),
                &[],
                &[(2, 0)]
            ),
            played(&["2"], None)
        );
    }

    #[test]
    fn pages_resolve_by_their_place_and_computed_targets_stay_unresolved() {
        let disc = bluray();
        let ids = [4, 7];
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Page, Some(7)),
                &MenuDisc::new(&disc),
                &ids,
                &[]
            ),
            ResolvedMenuTarget::Page { page: 1 }
        );
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Page, Some(5)),
                &MenuDisc::new(&disc),
                &ids,
                &[]
            ),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Page, Some(260)),
                &MenuDisc::new(&disc),
                &ids,
                &[]
            ),
            ResolvedMenuTarget::Unresolved
        );
        let computed = MenuTarget {
            computed: true,
            ..target(MenuTargetKind::Playlist, Some(2))
        };
        assert_eq!(
            resolve_menu_target(&computed, &MenuDisc::new(&disc), &ids, &[]),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Playlist, None),
                &MenuDisc::new(&disc),
                &ids,
                &[]
            ),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Object, Some(1)),
                &MenuDisc::new(&disc),
                &ids,
                &[]
            ),
            ResolvedMenuTarget::Unresolved
        );
    }

    #[test]
    fn a_scene_button_starts_at_the_chapter_of_its_mark() {
        let mut disc = bluray();
        disc.titles[1].chapters = ["0", "2", "3"]
            .iter()
            .map(|id| scryer_media_types::Chapter {
                id: id.to_string(),
                ..Default::default()
            })
            .collect();
        let at_mark = |mark| MenuTarget {
            mark: Some(mark),
            ..target(MenuTargetKind::Playlist, Some(2))
        };
        let resolve = |mark| resolve_menu_target(&at_mark(mark), &MenuDisc::new(&disc), &[], &[]);
        assert_eq!(resolve(3), played(&["00002"], Some(3)));
        // The first mark is the title's start; a mark that starts no
        // chapter is the title.
        assert_eq!(resolve(0), played(&["00002"], None));
        assert_eq!(resolve(1), played(&["00002"], None));
    }

    #[test]
    fn an_episode_button_leads_to_the_title_made_of_its_item_or_else_its_chapter() {
        let mut disc = bluray();
        let item = |seconds: u32| scryer_media_types::DiscPlayItem {
            in_time_45k: 0,
            out_time_45k: seconds * 45_000,
            ..Default::default()
        };
        disc.titles[1].play_items = vec![item(60), item(60), item(60)];
        disc.titles[1].chapters = [(0, 0.0), (1, 30.0), (2, 60.0), (3, 120.0)]
            .iter()
            .map(|(id, start)| scryer_media_types::Chapter {
                id: id.to_string(),
                start_seconds: *start,
                ..Default::default()
            })
            .collect();
        let mut part = title("00002.2", &[]);
        part.part_of = Some(scryer_media_types::DiscTitlePart {
            title_id: "00002".into(),
            item: 1,
        });
        disc.titles.push(part);
        let menu = MenuDisc::new(&disc);
        let at_item = |item| {
            resolve_menu_target(
                &MenuTarget {
                    item: Some(item),
                    ..target(MenuTargetKind::Playlist, Some(2))
                },
                &menu,
                &[],
                &[],
            )
        };
        assert_eq!(at_item(1), played(&["00002.2"], None));
        // No title of its own: the playlist, at the item's first chapter,
        // never a play all.
        assert_eq!(at_item(2), played(&["00002"], Some(4)));
        assert_eq!(at_item(0), played(&["00002"], None));
        assert_eq!(at_item(7), played(&["00002"], None));
    }

    #[test]
    fn a_playlist_reached_through_a_menu_title_is_its_page() {
        let disc = bluray();
        let through = MenuTarget {
            title: Some(1),
            ..target(MenuTargetKind::Playlist, Some(2))
        };
        assert_eq!(
            resolve_menu_target(&through, &MenuDisc::new(&disc), &[], &[(1, 3)]),
            ResolvedMenuTarget::Page { page: 3 }
        );
        assert_eq!(
            resolve_menu_target(&through, &MenuDisc::new(&disc), &[], &[(5, 3)]),
            played(&["00002"], None)
        );
    }

    fn segment(path: &str, from: f64, to: f64) -> scryer_media_types::DiscSegment {
        scryer_media_types::DiscSegment {
            path: path.into(),
            in_seconds: from,
            out_seconds: to,
            ..Default::default()
        }
    }

    #[test]
    fn a_name_is_the_first_title_in_order_that_has_it_as_id_or_alias() {
        let disc = DiscMetadata {
            disc_type: "bluray".into(),
            titles: vec![
                title("00001", &["00011"]),
                title("00002", &[]),
                title("00004", &["00002", "00005"]),
                title("00011", &[]),
                title("00004", &["00006"]),
            ],
            ..Default::default()
        };
        let menu = MenuDisc::new(&disc);
        let playlist = |number| {
            resolve_menu_target(
                &target(MenuTargetKind::Playlist, Some(number)),
                &menu,
                &[],
                &[],
            )
        };
        assert_eq!(playlist(1), played(&["00001"], None));
        // An alias of an earlier title names it, not a later title of
        // that id.
        assert_eq!(playlist(11), played(&["00001"], None));
        // An id names its own title, not a later title's alias of it.
        assert_eq!(playlist(2), played(&["00002"], None));
        assert_eq!(playlist(5), played(&["00004"], None));
        // A second title of an id is named only by its own aliases.
        assert_eq!(playlist(4), played(&["00004"], None));
        assert_eq!(playlist(6), played(&["00004"], None));
        assert_eq!(playlist(7), ResolvedMenuTarget::Unresolved);
    }

    #[test]
    fn a_play_all_is_made_of_the_longest_titles_that_cover_its_segments() {
        let mut disc = DiscMetadata {
            disc_type: "bluray".into(),
            ..Default::default()
        };
        let mut add = |id: &str, segments| {
            let mut made = title(id, &[]);
            made.segments = segments;
            disc.titles.push(made);
        };
        let a = || segment("STREAM/00001.m2ts", 0.0, 60.0);
        let b = || segment("STREAM/00002.m2ts", 0.0, 60.0);
        let c = || segment("STREAM/00003.m2ts", 0.0, 60.0);
        add("00010", vec![a(), b(), c()]);
        add("00011", vec![a()]);
        // Two segments starting where the play all starts: longer than
        // "00011", so it is taken.
        add("00012", vec![a(), b()]);
        // Two titles of the third segment, equally long, the second
        // within the tolerance: the later one is taken.
        add("00013", vec![c()]);
        add("00014", vec![segment("STREAM/00003.m2ts", 0.01, 60.0)]);
        // Outside the tolerance: not the same segment.
        add("00015", vec![segment("STREAM/00003.m2ts", 1.0, 60.0)]);
        add("00016", vec![segment("STREAM/00009.m2ts", 0.0, 60.0)]);
        // Two segments, one of which no other title covers.
        add("00017", vec![a(), segment("STREAM/00008.m2ts", 0.0, 60.0)]);
        let menu = MenuDisc::new(&disc);
        let play = |number| {
            resolve_menu_target(
                &target(MenuTargetKind::Playlist, Some(number)),
                &menu,
                &[],
                &[],
            )
        };
        let all = ResolvedMenuTarget::Titles {
            title_ids: vec!["00012".into(), "00014".into()],
            chapter: None,
            play_all: true,
        };
        assert_eq!(play(10), all);
        // Asked again, the play all worked out once answers the same.
        assert_eq!(play(10), all);
        assert_eq!(menu.play_all.borrow().len(), 1);
        // A segment no other title starts at leaves a title of its own.
        assert_eq!(play(12), played(&["00012"], None));
        // One segment is no play all, nor are segments no title covers.
        assert_eq!(play(16), played(&["00016"], None));
        assert_eq!(play(17), played(&["00017"], None));
    }

    /// Cell `cell` of video object `object`, `at` cells into the title set.
    fn cell(object: u16, cell: u8, at: u32) -> scryer_media_types::DiscSegment {
        scryer_media_types::DiscSegment {
            dvd_cell: Some(scryer_media_types::DvdCell {
                vob_id: object,
                cell_id: cell,
                ..Default::default()
            }),
            ..segment(
                &format!("VIDEO_TS/VTS_01_TITLE.VOB#{}-{}", at * 100, at * 100 + 99),
                0.0,
                300.0,
            )
        }
    }

    #[test]
    fn titles_of_one_cell_do_not_hide_the_filler_a_play_all_ends_with() {
        let nine = |object: u16, at: u32| -> Vec<_> {
            (0..9)
                .map(|nth| cell(object, nth as u8 + 1, at + nth))
                .collect()
        };
        let filler = || vec![cell(1, 1, 0)];
        let (a, b) = (nine(3, 10), nine(4, 20));
        let mut disc = dvd();
        disc.titles.clear();
        for (id, segments) in [
            ("1", [a.clone(), filler()].concat()),
            ("2", [b.clone(), filler()].concat()),
            ("3", filler()),
            ("4", [a, b, filler()].concat()),
            ("5", vec![cell(2, 1, 1)]),
            ("6", vec![cell(5, 1, 40)]),
        ] {
            let mut made = title(id, &[]);
            made.segments = segments;
            disc.titles.push(made);
        }
        let menu = MenuDisc::new(&disc);
        let play = |number| {
            resolve_menu_target(
                &target(MenuTargetKind::Title, Some(number)),
                &menu,
                &[],
                &[],
            )
        };
        assert_eq!(
            play(4),
            ResolvedMenuTarget::Titles {
                title_ids: vec!["1".into(), "2".into()],
                chapter: None,
                play_all: true,
            }
        );
        for (number, id) in [(1, "1"), (2, "2"), (3, "3"), (5, "5")] {
            assert_eq!(play(number), played(&[id], None));
        }
    }
}
