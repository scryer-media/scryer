use super::*;
use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER, TREE_FOLDER};
use crate::optical::test_harness::{Harness, IMPORT_ID, stranger};

const STREAM: &str = "BDMV/STREAM/00001.m2ts";
const INDEX: &str = "BDMV/index.bdmv";

/// A Blu-ray index whose first play is `first_play`, with no titles.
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
        cached_menu_blocking(harness.scratch(), IMPORT_ID)
            .unwrap()
            .is_none()
    );
}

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
        cached_menu_blocking(harness.scratch(), IMPORT_ID)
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
                    time: 0.0,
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

    #[tokio::test]
    async fn a_kept_menu_serves_its_pictures_by_number_and_refuses_others() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        finish_read(&harness);
        let kept = cache_menu_blocking(
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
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
        assert_eq!(served, kept);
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
                Some(refusal::MENU_PICTURE_NOT_FOUND),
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
            harness.scratch(),
            IMPORT_ID,
            &synthetic_menu(),
            &DiscMetadata::default(),
        )
        .unwrap();
        let neighbour_id = "7c1e3a52-9b8d-4f6e-a0c2-3d4e5f6a7b8c";
        let neighbour =
            folder::create_import_folder_blocking(harness.scratch(), neighbour_id).unwrap();
        std::fs::create_dir_all(neighbour.join(PREVIEWS_FOLDER)).unwrap();
        std::fs::write(neighbour.join(PREVIEWS_FOLDER).join("1-0.jpg"), b"kept").unwrap();
        let beside = harness.scratch().join("optical").join("unrelated.txt");
        std::fs::write(&beside, b"kept").unwrap();

        folder::remove_import_folder_blocking(harness.scratch(), IMPORT_ID).unwrap();

        assert!(!harness.import_folder_path().exists());
        assert_eq!(
            std::fs::read(neighbour.join(PREVIEWS_FOLDER).join("1-0.jpg")).unwrap(),
            b"kept"
        );
        assert_eq!(std::fs::read(&beside).unwrap(), b"kept");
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
            harness.scratch(),
            IMPORT_ID,
            &menu,
            &DiscMetadata::default(),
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
}
