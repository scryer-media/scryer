use super::*;
use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER, TREE_FOLDER};
use crate::optical::test_harness::{Harness, IMPORT_ID, stranger};
use scryer_domain::OpticalReadPhase;

const STREAM: &str = "BDMV/STREAM/00001.m2ts";
const INDEX: &str = "BDMV/index.bdmv";

/// A Blu-ray index whose first play is `first_play`, with no titles.
#[cfg(feature = "runtime-media-analysis")]
fn index_bdmv(first_play: [u8; 12]) -> Vec<u8> {
    let mut body = first_play.to_vec();
    body.extend_from_slice(&[0; 12]);
    body.extend_from_slice(&0_u16.to_be_bytes());
    let mut bytes = b"INDX0200".to_vec();
    bytes.extend_from_slice(&40_u32.to_be_bytes());
    bytes.resize(40, 0);
    bytes.extend_from_slice(&(body.len() as u32).to_be_bytes());
    bytes.extend(body);
    bytes
}

#[cfg(feature = "runtime-media-analysis")]
fn java_entry() -> [u8; 12] {
    let mut entry = [0; 12];
    entry[0] = 0x80;
    entry[6..11].copy_from_slice(b"00000");
    entry
}

/// Store navigation files as the navigation pass would, with one stream
/// file listed: `index` is the disc's index.bdmv, when it has one.
fn store_navigation(harness: &Harness, index: Option<&[u8]>) {
    let folder = harness.import_folder();
    let mut files = vec![ListedFile {
        path: STREAM.into(),
        length: 4,
        navigation: false,
    }];
    if let Some(index) = index {
        std::fs::create_dir_all(folder.join(NAV_FOLDER).join("BDMV")).unwrap();
        std::fs::write(folder.join(NAV_FOLDER).join(INDEX), index).unwrap();
        files.push(ListedFile {
            path: INDEX.into(),
            length: index.len() as u64,
            navigation: true,
        });
    }
    std::fs::write(
        folder.join(NAV_FOLDER).join(LISTING_FILE),
        serde_json::to_vec(&Listing { files }).unwrap(),
    )
    .unwrap();
}

/// Put the stream file in `tree/`, as a finished read leaves it.
fn finish_read(harness: &Harness) {
    let tree = harness.import_folder_path().join(TREE_FOLDER);
    std::fs::create_dir_all(tree.join("BDMV/STREAM")).unwrap();
    std::fs::write(tree.join(STREAM), b"\x47\x00\x00\x00").unwrap();
}

impl Harness {
    fn import_folder_path(&self) -> PathBuf {
        folder::import_folder(self.scratch(), IMPORT_ID).unwrap()
    }
}

fn menus_drawn(harness: &Harness) -> usize {
    harness.app.runtime.imports.optical_previews.menus_drawn()
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn before_the_read_a_java_menu_is_known_from_the_navigation_files() {
    let harness = Harness::new(OpticalReadPhase::Queued);
    store_navigation(&harness, Some(&index_bdmv(java_entry())));
    let menu = harness
        .app
        .optical_disc_menu(&harness.admin, IMPORT_ID)
        .await
        .unwrap();
    assert_eq!(menu.status, OpticalMenuStatus::Java);
    assert!(menu.pages.is_empty());
    assert_eq!(menus_drawn(&harness), 0);
    // Nothing is kept before the read.
    assert!(
        cached_menu_blocking(&harness.previews(), harness.scratch(), IMPORT_ID)
            .unwrap()
            .is_none()
    );
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn before_the_read_a_disc_without_an_index_has_no_menu() {
    let harness = Harness::new(OpticalReadPhase::Reading);
    store_navigation(&harness, None);
    let menu = harness
        .app
        .optical_disc_menu(&harness.admin, IMPORT_ID)
        .await
        .unwrap();
    assert_eq!(menu.status, OpticalMenuStatus::None);
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_ready_import_whose_tree_is_gone_is_not_ready() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    store_navigation(&harness, None);
    let menu = harness
        .app
        .optical_disc_menu(&harness.admin, IMPORT_ID)
        .await
        .unwrap();
    assert_eq!(menu.status, OpticalMenuStatus::NotReady);
    assert_eq!(menus_drawn(&harness), 0);
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn the_menu_is_read_once_after_the_read_and_served_from_its_cache() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    store_navigation(&harness, None);
    finish_read(&harness);
    let first = harness
        .app
        .optical_disc_menu(&harness.admin, IMPORT_ID)
        .await
        .unwrap();
    assert_eq!(first.status, OpticalMenuStatus::None);
    assert_eq!(menus_drawn(&harness), 1);
    assert!(
        harness
            .import_folder_path()
            .join(PREVIEWS_FOLDER)
            .join(MENU_FOLDER)
            .join(MENU_INDEX_FILE)
            .is_file()
    );
    let second = harness
        .app
        .optical_disc_menu(&harness.admin, IMPORT_ID)
        .await
        .unwrap();
    assert_eq!(second, first);
    assert_eq!(menus_drawn(&harness), 1);
}

#[tokio::test]
async fn a_caller_without_import_permission_is_refused() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    store_navigation(&harness, None);
    finish_read(&harness);
    let error = harness
        .app
        .optical_disc_menu(&stranger(), IMPORT_ID)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(crate::error_reasons::integration::LIBRARY_ACCESS_DENIED)
    );
    assert_eq!(menus_drawn(&harness), 0);
    assert!(
        cached_menu_blocking(&harness.previews(), harness.scratch(), IMPORT_ID)
            .unwrap()
            .is_none()
    );
    let error = harness
        .app
        .optical_menu_picture(
            &stranger(),
            IMPORT_ID,
            0,
            None,
            OpticalMenuButtonState::Normal,
        )
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(crate::error_reasons::integration::LIBRARY_ACCESS_DENIED)
    );
}

#[cfg(feature = "runtime-media-analysis")]
mod drawn {
    use super::*;
    use scryer_media_types::{
        DiscMenu, DiscMenuStatus, DiscMetadata, MenuBackground, MenuButton, MenuImage, MenuPage,
        MenuRect,
    };

    /// One page of 64 by 48 with one button whose normal picture is a
    /// 16 by 8 block of one opaque colour.
    fn synthetic_menu() -> DiscMenu {
        let mut palette = vec![0_u8; 256 * 4];
        palette[4..8].copy_from_slice(&[180, 128, 128, 255]);
        DiscMenu {
            status: DiscMenuStatus::Available,
            pages: vec![MenuPage {
                id: 0,
                width: 64,
                height: 48,
                background: MenuBackground {
                    clip: STREAM.into(),
                    ..Default::default()
                },
                buttons: vec![MenuButton {
                    id: 7,
                    rect: MenuRect {
                        x: 8,
                        y: 8,
                        width: 16,
                        height: 8,
                    },
                    image: Some(MenuImage {
                        width: 16,
                        height: 8,
                        palette,
                        pixels: vec![1; 16 * 8],
                    }),
                    ..Default::default()
                }],
                ..Default::default()
            }],
        }
    }

    /// A menu whose files arrived is drawn before the read's end, and
    /// answered from then on.
    #[tokio::test]
    async fn a_menu_drawn_while_the_disc_arrives_is_served_before_the_read_ends() {
        let harness = Harness::new(OpticalReadPhase::Reading);
        store_navigation(&harness, Some(&index_bdmv([0; 12])));
        let ask = || async {
            harness
                .app
                .optical_disc_menu(&harness.admin, IMPORT_ID)
                .await
                .unwrap()
        };
        assert_ne!(ask().await.status, OpticalMenuStatus::Available);
        let kept = cache_menu_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
            harness.menu_language().await,
        )
        .unwrap();
        assert_eq!(ask().await, *kept);
    }

    /// The menu is not read again for each file, only for the one it needs;
    /// what turns out to be no menu is left to the read's end.
    #[tokio::test]
    async fn an_arriving_menu_is_read_again_only_for_the_file_it_needs() {
        use crate::optical::test_harness::{piece, read_job};
        let harness = Harness::new(OpticalReadPhase::Reading);
        store_navigation(&harness, None);
        let waits = harness.previews();
        waits
            .menu_waits
            .put(IMPORT_ID, MenuWait::File(STREAM.into()));
        let mut job = read_job(&[("BDMV/STREAM/00099.m2ts", 4), (STREAM, 4)]);
        let accepted = harness.scratch().join("accepted");
        std::fs::write(&accepted, b"\x47\x00\x00\x00").unwrap();
        job.ledger.pieces.push(piece(0, &accepted, 4));
        harness.start_read(&job).await;
        harness.app.draw_optical_menu_as_it_arrives(&job, IMPORT_ID);
        assert_eq!(
            waits.menu_waits.get(IMPORT_ID),
            Some(MenuWait::File(STREAM.into()))
        );
        job.ledger.pieces.push(piece(1, &accepted, 4));
        assert!(has_arrived(&job, STREAM));
        harness.store_read(&job).await;
        harness.app.draw_arriving_optical_menu(IMPORT_ID).await;
        assert_eq!(waits.menu_waits.get(IMPORT_ID), Some(MenuWait::ReadEnd));
        assert_eq!(menus_drawn(&harness), 0);
    }

    #[tokio::test]
    async fn a_kept_menu_serves_its_pictures_by_number_and_refuses_others() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let kept = cache_menu_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
            harness.menu_language().await,
        )
        .unwrap();
        assert_eq!(kept.status, OpticalMenuStatus::Available);
        assert_eq!(kept.pages.len(), 1);
        assert_eq!(kept.pages[0].buttons.len(), 1);
        assert_eq!(kept.pages[0].buttons[0].id, 7);
        assert!(!kept.pages[0].composites.is_empty());
        assert!(!kept.pages[0].buttons[0].pictures.is_empty());

        let served = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(served, *kept);
        // Served from the cache: the menu is not read or drawn again.
        assert_eq!(menus_drawn(&harness), 0);

        let normal = harness
            .app
            .optical_menu_picture(
                &harness.admin,
                IMPORT_ID,
                0,
                Some(0),
                OpticalMenuButtonState::Normal,
            )
            .await
            .unwrap();
        assert!(normal.starts_with(b"\x89PNG\r\n\x1a\n"));
        let composite = harness
            .app
            .optical_menu_picture(
                &harness.admin,
                IMPORT_ID,
                0,
                None,
                OpticalMenuButtonState::Normal,
            )
            .await
            .unwrap();
        assert!(composite.starts_with(b"\x89PNG\r\n\x1a\n"));

        for (page, button) in [(1, None), (0, Some(1)), (u32::MAX, Some(u32::MAX))] {
            let error = harness
                .app
                .optical_menu_picture(
                    &harness.admin,
                    IMPORT_ID,
                    page,
                    button,
                    OpticalMenuButtonState::Normal,
                )
                .await
                .unwrap_err();
            assert_eq!(
                error.reason(),
                Some(refusal::OpticalReason::MenuPictureNotFound.code()),
                "page {page} button {button:?}"
            );
        }
    }

    #[tokio::test]
    async fn the_kept_menu_goes_with_the_import_folder_and_neighbours_stay() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        cache_menu_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
            harness.menu_language().await,
        )
        .unwrap();
        let neighbour_id = "7c1e3a52-9b8d-4f6e-a0c2-3d4e5f6a7b8c";
        let neighbour =
            folder::create_import_folder_blocking(harness.scratch(), neighbour_id).unwrap();
        std::fs::create_dir_all(neighbour.join(PREVIEWS_FOLDER)).unwrap();
        std::fs::write(neighbour.join(PREVIEWS_FOLDER).join("1-0.avif"), b"kept").unwrap();
        let beside = harness.scratch().join("optical").join("unrelated.txt");
        std::fs::write(&beside, b"kept").unwrap();

        folder::remove_import_folder_blocking(harness.scratch(), IMPORT_ID).unwrap();

        assert!(!harness.import_folder_path().exists());
        assert_eq!(
            std::fs::read(neighbour.join(PREVIEWS_FOLDER).join("1-0.avif")).unwrap(),
            b"kept"
        );
        assert_eq!(std::fs::read(&beside).unwrap(), b"kept");
    }

    /// A title with a pop-up menu of its own is still a title: a button of
    /// the main menu that leads to it plays it, whether or not the pop-up's
    /// pages were read.
    #[tokio::test]
    async fn a_button_to_a_title_with_a_pop_up_menu_leads_to_the_title() {
        use scryer_media_types::{DiscSegment, DiscTitle, MenuTarget, MenuTargetKind};
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let base = synthetic_menu().pages.remove(0);
        let mut top = base.clone();
        top.titles = vec![0];
        top.playlist = Some(0);
        // Index title 3 plays playlist 10.
        top.buttons[0].targets = vec![MenuTarget {
            kind: MenuTargetKind::Playlist,
            number: Some(10),
            title: Some(3),
            ..Default::default()
        }];
        let mut pop_up = base.clone();
        pop_up.id = 1;
        pop_up.titles = vec![3];
        pop_up.playlist = Some(10);
        pop_up.pop_up = true;
        let disc = DiscMetadata {
            disc_type: "bluray".into(),
            titles: vec![DiscTitle {
                id: "00010".into(),
                segments: vec![DiscSegment {
                    path: "BDMV/STREAM/00010.m2ts".into(),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let leads_to = |pages: Vec<MenuPage>| {
            let menu = DiscMenu {
                status: DiscMenuStatus::Available,
                pages,
            };
            let kept = cache_menu_blocking(
                &harness.previews(),
                harness.scratch(),
                IMPORT_ID,
                &menu,
                &disc,
                None,
            )
            .unwrap();
            kept.pages[0].buttons[0].targets[0].resolved.clone()
        };
        let title = ResolvedMenuTarget::Titles {
            title_ids: vec!["00010".into()],
            chapter: None,
            play_all: false,
        };
        assert_eq!(leads_to(vec![top.clone()]), title);
        assert_eq!(leads_to(vec![top.clone(), pop_up.clone()]), title);
        // The same pages always on show are a menu the button opens.
        pop_up.pop_up = false;
        assert_eq!(
            leads_to(vec![top, pop_up]),
            ResolvedMenuTarget::Page { page: 1 }
        );
    }

    #[tokio::test]
    async fn a_title_that_plays_menu_pages_leads_to_its_first_page_with_a_choice() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let base = synthetic_menu().pages.remove(0);
        let to_title = |number| scryer_media_types::MenuTarget {
            kind: scryer_media_types::MenuTargetKind::Title,
            number: Some(number),
            ..Default::default()
        };
        let mut top = base.clone();
        top.titles = vec![0];
        top.playlist = Some(0);
        top.buttons[0].targets = vec![to_title(7)];
        // Title 7 shows a page that passes straight on, then its real one.
        let mut passing = base.clone();
        passing.id = 1;
        passing.titles = vec![7];
        passing.playlist = Some(6);
        passing.buttons[0].auto_action = true;
        let mut extras = base.clone();
        extras.id = 2;
        extras.titles = vec![7];
        extras.playlist = Some(6);
        extras.buttons[0].targets = vec![to_title(0)];
        let menu = DiscMenu {
            status: DiscMenuStatus::Available,
            pages: vec![top, passing, extras],
        };
        let kept = cache_menu_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &menu,
            &DiscMetadata::default(),
            harness.menu_language().await,
        )
        .unwrap();
        let resolved = |page: usize| kept.pages[page].buttons[0].targets[0].resolved.clone();
        assert_eq!(resolved(0), ResolvedMenuTarget::Page { page: 2 });
        assert_eq!(resolved(2), ResolvedMenuTarget::Page { page: 0 });
        assert_eq!(
            kept.pages
                .iter()
                .map(|page| page.passes_on)
                .collect::<Vec<_>>(),
            [false, true, false]
        );
        assert!(kept.pages[1].buttons[0].auto_action);
        assert_eq!(
            (kept.pages[1].playlist, kept.pages[1].menu_titles.clone()),
            (Some(6), vec![7])
        );
    }

    #[tokio::test]
    async fn episode_play_all_and_auto_page_buttons_lead_to_their_titles() {
        use scryer_media_types::{DiscSegment, DiscTitle, MenuTarget, MenuTargetKind};
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let segment = |clip: &str| DiscSegment {
            path: format!("BDMV/STREAM/{clip}.m2ts"),
            in_seconds: 0.0,
            out_seconds: 1200.0,
            ..Default::default()
        };
        let title = |id: &str, clips: &[&str]| DiscTitle {
            id: id.into(),
            segments: clips.iter().map(|clip| segment(clip)).collect(),
            ..Default::default()
        };
        // Two episodes, an extra, and a play-all playlist of both episodes.
        let disc = DiscMetadata {
            disc_type: "bluray".into(),
            titles: vec![
                title("00001", &["00011"]),
                title("00002", &["00012"]),
                title("00003", &["00013"]),
                title("00004", &["00011", "00012"]),
            ],
            ..Default::default()
        };
        let playlist = |number, title, sequence| MenuTarget {
            kind: MenuTargetKind::Playlist,
            number: Some(number),
            title: Some(title),
            sequence,
            ..Default::default()
        };
        let base = synthetic_menu().pages.remove(0);
        let button = |id: u16, targets: Vec<MenuTarget>| MenuButton {
            id,
            targets,
            ..base.buttons[0].clone()
        };
        let mut episodes = base.clone();
        episodes.titles = vec![1];
        episodes.playlist = Some(0);
        episodes.buttons = vec![
            button(1, vec![playlist(1, 2, None)]),
            button(2, vec![playlist(2, 3, None)]),
            // Play all as a run of the episodes' titles, back to the menu.
            button(
                3,
                vec![
                    playlist(1, 2, Some(0)),
                    playlist(2, 3, Some(1)),
                    playlist(0, 1, Some(2)),
                ],
            ),
            // Play all as one playlist of both episodes.
            button(4, vec![playlist(4, 5, None)]),
            // Through a page that passes straight on.
            button(
                5,
                vec![MenuTarget {
                    kind: MenuTargetKind::Page,
                    number: Some(1),
                    ..Default::default()
                }],
            ),
            // A title the disc computes.
            button(
                6,
                vec![MenuTarget {
                    kind: MenuTargetKind::Title,
                    computed: true,
                    ..Default::default()
                }],
            ),
            // A run with a member the disc computes.
            button(
                7,
                vec![
                    playlist(1, 2, Some(0)),
                    MenuTarget {
                        computed: true,
                        ..playlist(2, 3, Some(1))
                    },
                ],
            ),
        ];
        let mut passing = base.clone();
        passing.id = 1;
        passing.titles = vec![1];
        passing.playlist = Some(0);
        passing.buttons = vec![MenuButton {
            auto_action: true,
            ..button(1, vec![playlist(3, 4, None)])
        }];
        let menu = DiscMenu {
            status: DiscMenuStatus::Available,
            pages: vec![episodes, passing],
        };
        let kept = cache_menu_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &menu,
            &disc,
            None,
        )
        .unwrap();
        let resolved = |button: usize| {
            kept.pages[0].buttons[button]
                .targets
                .iter()
                .map(|target| target.resolved.clone())
                .collect::<Vec<_>>()
        };
        let titles = |ids: &[&str], play_all| ResolvedMenuTarget::Titles {
            title_ids: ids.iter().map(|id| id.to_string()).collect(),
            chapter: None,
            play_all,
        };
        assert_eq!(resolved(0), [titles(&["00001"], false)]);
        assert_eq!(resolved(1), [titles(&["00002"], false)]);
        assert_eq!(resolved(2), [titles(&["00001", "00002"], true)]);
        assert_eq!(kept.pages[0].buttons[2].targets[0].run, [1, 2]);
        assert_eq!(resolved(3), [titles(&["00001", "00002"], true)]);
        assert_eq!(resolved(4), [titles(&["00003"], false)]);
        assert_eq!(resolved(5), [ResolvedMenuTarget::Unresolved]);
        assert_eq!(resolved(6), [ResolvedMenuTarget::Unresolved]);
        // Each episode is offered by its own button only, never by a play
        // all.
        let leading = |id: &str| {
            kept.titles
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

    #[tokio::test]
    async fn the_navigation_status_is_read_once_before_the_read_ends() {
        let harness = Harness::new(OpticalReadPhase::Reading);
        store_navigation(&harness, Some(&index_bdmv(java_entry())));
        let ask = || harness.app.optical_disc_menu(&harness.admin, IMPORT_ID);
        assert_eq!(ask().await.unwrap().status, OpticalMenuStatus::Java);
        // Held: the navigation files are not read again.
        let nav = harness.import_folder_path().join(NAV_FOLDER);
        std::fs::remove_file(nav.join(INDEX)).unwrap();
        std::fs::remove_file(nav.join(LISTING_FILE)).unwrap();
        assert_eq!(ask().await.unwrap().status, OpticalMenuStatus::Java);
        // An unreadable answer is not held.
        let other = Harness::new(OpticalReadPhase::Reading);
        let ask = || other.app.optical_disc_menu(&other.admin, IMPORT_ID);
        assert_eq!(ask().await.unwrap().status, OpticalMenuStatus::NotReady);
        store_navigation(&other, None);
        assert_eq!(ask().await.unwrap().status, OpticalMenuStatus::None);
    }

    #[tokio::test]
    async fn the_menu_is_drawn_as_the_read_ends_and_not_again_by_a_query() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        harness.app.draw_optical_menu_after_read(IMPORT_ID).await;
        assert_eq!(menus_drawn(&harness), 1);
        let served = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(served.status, OpticalMenuStatus::None);
        assert_eq!(served.language.as_deref(), harness.menu_language().await);
        assert_eq!(menus_drawn(&harness), 1);
    }

    #[tokio::test]
    async fn a_menu_drawn_in_another_language_is_drawn_again_and_its_pictures_go() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let language = harness.menu_language().await;
        let other = if language == Some("fr") { "de" } else { "fr" };
        let before = cache_menu_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
            Some(other),
        )
        .unwrap();
        let menus = harness
            .import_folder_path()
            .join(PREVIEWS_FOLDER)
            .join(MENU_FOLDER);
        let pictures = before.picture_names();
        assert!(!pictures.is_empty());
        assert!(pictures.iter().all(|name| menus.join(name).is_file()));
        std::fs::write(menus.join("unrelated.png"), b"kept").unwrap();

        let served = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(menus_drawn(&harness), 1);
        assert_eq!(served.language.as_deref(), language);
        // The tree holds no menu of its own, so the pictures drawn before go.
        assert_eq!(served.status, OpticalMenuStatus::None);
        assert!(pictures.iter().all(|name| !menus.join(name).exists()));
        assert_eq!(std::fs::read(menus.join("unrelated.png")).unwrap(), b"kept");
        harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(menus_drawn(&harness), 1);
    }

    #[tokio::test]
    async fn menu_pictures_are_served_from_memory_until_the_import_folder_goes() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        cache_menu_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
            harness.menu_language().await,
        )
        .unwrap();
        let picture = || {
            harness.app.optical_menu_picture(
                &harness.admin,
                IMPORT_ID,
                0,
                Some(0),
                OpticalMenuButtonState::Normal,
            )
        };
        let first = picture().await.unwrap();
        let menu = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        let index = harness
            .import_folder_path()
            .join(PREVIEWS_FOLDER)
            .join(MENU_FOLDER)
            .join(MENU_INDEX_FILE);
        std::fs::write(&index, b"not json").unwrap();
        assert_eq!(picture().await.unwrap(), first);
        assert_eq!(
            harness
                .app
                .optical_disc_menu(&harness.admin, IMPORT_ID)
                .await
                .unwrap(),
            menu
        );
        assert_eq!(menus_drawn(&harness), 0);
        harness.app.remove_optical_folder(IMPORT_ID).await;
        assert!(!harness.import_folder_path().exists());
        assert_eq!(
            picture().await.unwrap_err().reason(),
            Some(refusal::OpticalReason::MenuPictureNotFound.code())
        );
    }

    #[tokio::test]
    async fn a_closed_import_draws_no_menu_and_its_folder_is_left_alone() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        harness.imports.row.lock().unwrap().as_mut().unwrap().state =
            scryer_domain::OpticalImportState::Cancelled;
        let error = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap_err();
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::ImportEnded.code())
        );
        harness.app.draw_optical_menu_after_read(IMPORT_ID).await;
        assert_eq!(menus_drawn(&harness), 0);
        assert!(!harness.import_folder_path().join(PREVIEWS_FOLDER).exists());
        assert_eq!(harness.previews().folders.held(), 0);
    }

    #[tokio::test]
    async fn a_draw_past_its_deadline_stops_and_keeps_no_menu() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let lapsed = std::time::Instant::now();
        let error = reading::cache_menu_until_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
            None,
            OpticalMenuOrigin::FullRead,
            Some(lapsed),
        )
        .unwrap_err();
        assert_eq!(error, refusal::OpticalReason::MenuTimedOut);
        assert!(
            cached_menu_blocking(&harness.previews(), harness.scratch(), IMPORT_ID)
                .unwrap()
                .is_none()
        );
        // With time left it is drawn.
        let later = std::time::Instant::now() + MENU_DRAW_DEADLINE;
        let kept = reading::cache_menu_until_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
            None,
            OpticalMenuOrigin::FullRead,
            Some(later),
        )
        .unwrap()
        .menu;
        assert_eq!(kept.status, OpticalMenuStatus::Available);
    }

    #[tokio::test]
    async fn reading_the_menu_from_the_tree_stops_at_the_deadline() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let lapsed = std::time::Instant::now();
        assert_eq!(
            reading::read_tree_menu_until_blocking(
                harness.scratch(),
                IMPORT_ID,
                None,
                Some(lapsed)
            )
            .unwrap_err(),
            refusal::OpticalReason::MenuTimedOut
        );
        // With time left, the tree is read: it holds no menu.
        let later = std::time::Instant::now() + MENU_DRAW_DEADLINE;
        let menu =
            reading::read_tree_menu_until_blocking(harness.scratch(), IMPORT_ID, None, Some(later))
                .unwrap();
        assert_eq!(menu.status, DiscMenuStatus::None);
    }
}
