//! Where a disc menu's button leads, as the mapping table names it: the
//! disc titles it plays, another page of the menu, or a menu that is not a
//! page. The commands are never run; a target the disc computes stays
//! unresolved.
//!
//! A button that plays several titles one after another, a "play all", is
//! marked so, whether the disc plays them as a run of playlists or as one
//! title made of the others' segments: it is never offered as one episode.

use scryer_media_types::{DiscMetadata, MenuTarget, MenuTargetKind};
use serde::{Deserialize, Serialize};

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

/// Resolve `target` against the disc `disc` as its navigation describes it.
/// `page_ids` are the menu's page ids in page order. `title_pages` names,
/// for each Blu-ray index title whose playlist carries pages of the menu,
/// the page it shows: a target that moves to such a title is that page,
/// not the titles it plays.
pub fn resolve_menu_target(
    target: &MenuTarget,
    disc: &DiscMetadata,
    page_ids: &[u8],
    title_pages: &[(u32, u32)],
) -> ResolvedMenuTarget {
    if target.computed {
        return ResolvedMenuTarget::Unresolved;
    }
    let Some(number) = target.number else {
        return ResolvedMenuTarget::Unresolved;
    };
    let dvd = disc.disc_type == "dvd";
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
        MenuTargetKind::Playlist if !dvd => {
            let id = title_of(disc, &format!("{number:05}"));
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
            title_of(disc, &number.to_string()).into_iter().collect(),
            None,
        ),
        MenuTargetKind::Title => titles(index_title_playlists(disc, number), None),
        MenuTargetKind::Chapter if dvd => titles(
            title_of(disc, &number.to_string()).into_iter().collect(),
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
    disc: &DiscMetadata,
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
fn resolve_run(run: &[&MenuTarget], disc: &DiscMetadata) -> ResolvedMenuTarget {
    if run
        .iter()
        .any(|member| member.computed || member.number.is_none())
    {
        return ResolvedMenuTarget::Unresolved;
    }
    let mut ids = Vec::new();
    for member in run {
        let Some(id) = title_of(disc, &format!("{:05}", member.number.unwrap_or_default())) else {
            return ResolvedMenuTarget::Unresolved;
        };
        if !ids.contains(&id) {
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
fn chapter_at_mark(disc: &DiscMetadata, id: &str, mark: u32) -> Option<u32> {
    let title = disc.titles.iter().find(|title| title.id == id)?;
    let mark = mark.to_string();
    let at = title
        .chapters
        .iter()
        .position(|chapter| chapter.id == mark)?;
    (at > 0).then_some(at as u32 + 1)
}

/// The most segments of a title checked for a play all.
const PLAY_ALL_SEGMENTS: usize = 512;

/// The titles, in order, whose whole segments one after another are the
/// segments of title `id`, when there are two or more: a play-all title.
fn play_all_parts(disc: &DiscMetadata, id: &str) -> Option<Vec<String>> {
    let title = disc.titles.iter().find(|title| title.id == id)?;
    let segments = &title.segments;
    if segments.len() < 2 || segments.len() > PLAY_ALL_SEGMENTS {
        return None;
    }
    let same = |a: &scryer_media_types::DiscSegment, b: &scryer_media_types::DiscSegment| {
        a.path == b.path
            && a.angle == b.angle
            && (a.in_seconds - b.in_seconds).abs() < SEGMENT_TOLERANCE
            && (a.out_seconds - b.out_seconds).abs() < SEGMENT_TOLERANCE
    };
    let mut parts = Vec::new();
    let mut at = 0;
    while at < segments.len() {
        // The longest other title that starts here, made of fewer segments.
        let part = disc
            .titles
            .iter()
            .filter(|part| {
                part.id != title.id
                    && !part.segments.is_empty()
                    && part.segments.len() < segments.len()
                    && segments[at..].len() >= part.segments.len()
                    && part
                        .segments
                        .iter()
                        .zip(&segments[at..])
                        .all(|(a, b)| same(a, b))
            })
            .max_by_key(|part| part.segments.len())?;
        at += part.segments.len();
        parts.push(part.id.clone());
    }
    (parts.len() > 1).then_some(parts)
}

/// How far two segments' in and out times may differ and be the same.
const SEGMENT_TOLERANCE: f64 = 0.05;

/// The disc title named `id`, itself or as an alias of the title kept for
/// it.
fn title_of(disc: &DiscMetadata, id: &str) -> Option<String> {
    disc.titles
        .iter()
        .find(|title| title.id == id || title.aliases.iter().any(|alias| alias == id))
        .map(|title| title.id.clone())
}

/// The disc titles of the playlists the movie object of Blu-ray index
/// title `number` (from 1) names, once each. A Java title, or an object
/// that names none, gives none.
fn index_title_playlists(disc: &DiscMetadata, number: u32) -> Vec<String> {
    let object = disc
        .index
        .as_ref()
        .and_then(|index| index.titles.get(number.checked_sub(1)? as usize))
        .and_then(|entry| entry.movie_object)
        .and_then(|object| disc.movie_objects.get(usize::from(object)));
    let mut ids = Vec::new();
    for playlist in object
        .map(|object| object.playlists.as_slice())
        .unwrap_or_default()
    {
        if let Some(id) = title_of(disc, &format!("{playlist:05}"))
            && !ids.contains(&id)
        {
            ids.push(id);
        }
    }
    ids
}

#[cfg(test)]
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
                &disc,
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
                &disc,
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
            resolve_menu_target(&target(MenuTargetKind::Title, Some(2)), &disc, &[], &[]),
            played(&["2"], None)
        );
        let chapter = MenuTarget {
            chapter: Some(4),
            ..target(MenuTargetKind::Chapter, Some(1))
        };
        assert_eq!(
            resolve_menu_target(&chapter, &disc, &[], &[]),
            played(&["1"], Some(4))
        );
        // On a DVD, title 0 is no top menu and names no title.
        assert_eq!(
            resolve_menu_target(&target(MenuTargetKind::Title, Some(0)), &disc, &[], &[]),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(
                &target(MenuTargetKind::Title, Some(FIRST_PLAY)),
                &disc,
                &[],
                &[]
            ),
            ResolvedMenuTarget::Menu
        );
        assert_eq!(
            resolve_menu_target(&target(MenuTargetKind::Menu, Some(3)), &disc, &[], &[]),
            ResolvedMenuTarget::Menu
        );
        // A playlist is a Blu-ray target.
        assert_eq!(
            resolve_menu_target(&target(MenuTargetKind::Playlist, Some(1)), &disc, &[], &[]),
            ResolvedMenuTarget::Unresolved
        );
    }

    #[test]
    fn a_blu_ray_title_that_shows_a_page_resolves_to_it() {
        let disc = bluray();
        let shown = [(TOP_MENU, 1), (1, 3)];
        let resolve =
            |kind, number| resolve_menu_target(&target(kind, Some(number)), &disc, &[], &shown);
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
                &dvd(),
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
            resolve_menu_target(&target(MenuTargetKind::Page, Some(7)), &disc, &ids, &[]),
            ResolvedMenuTarget::Page { page: 1 }
        );
        assert_eq!(
            resolve_menu_target(&target(MenuTargetKind::Page, Some(5)), &disc, &ids, &[]),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(&target(MenuTargetKind::Page, Some(260)), &disc, &ids, &[]),
            ResolvedMenuTarget::Unresolved
        );
        let computed = MenuTarget {
            computed: true,
            ..target(MenuTargetKind::Playlist, Some(2))
        };
        assert_eq!(
            resolve_menu_target(&computed, &disc, &ids, &[]),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(&target(MenuTargetKind::Playlist, None), &disc, &ids, &[]),
            ResolvedMenuTarget::Unresolved
        );
        assert_eq!(
            resolve_menu_target(&target(MenuTargetKind::Object, Some(1)), &disc, &ids, &[]),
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
        let resolve = |mark| resolve_menu_target(&at_mark(mark), &disc, &[], &[]);
        assert_eq!(resolve(3), played(&["00002"], Some(3)));
        // The first mark is the title's start; a mark that starts no
        // chapter is the title.
        assert_eq!(resolve(0), played(&["00002"], None));
        assert_eq!(resolve(1), played(&["00002"], None));
    }

    #[test]
    fn a_playlist_reached_through_a_menu_title_is_its_page() {
        let disc = bluray();
        let through = MenuTarget {
            title: Some(1),
            ..target(MenuTargetKind::Playlist, Some(2))
        };
        assert_eq!(
            resolve_menu_target(&through, &disc, &[], &[(1, 3)]),
            ResolvedMenuTarget::Page { page: 3 }
        );
        assert_eq!(
            resolve_menu_target(&through, &disc, &[], &[(5, 3)]),
            played(&["00002"], None)
        );
    }
}
