//! Where a disc menu's button leads, as the mapping table names it: the
//! disc titles it plays, another page of the menu, or a menu that is not a
//! page. The commands are never run; a target the disc computes stays
//! unresolved.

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
    let titles = |ids: Vec<String>, chapter| {
        if ids.is_empty() {
            ResolvedMenuTarget::Unresolved
        } else {
            ResolvedMenuTarget::Titles {
                title_ids: ids,
                chapter,
            }
        }
    };
    let shown = (!dvd && target.kind == MenuTargetKind::Title)
        .then(|| title_pages.iter().find(|(title, _)| *title == number))
        .flatten();
    if let Some((_, page)) = shown {
        return ResolvedMenuTarget::Page { page: *page };
    }
    match target.kind {
        MenuTargetKind::Playlist if !dvd => titles(
            title_of(disc, &format!("{number:05}"))
                .into_iter()
                .collect(),
            None,
        ),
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
}
