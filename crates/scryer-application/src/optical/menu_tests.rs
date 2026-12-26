use super::*;
use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER};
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

impl Harness {
    fn import_folder_path(&self) -> PathBuf {
        folder::import_folder(self.scratch(), IMPORT_ID).unwrap()
    }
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

/// Once the read ended nothing more comes by itself: a disc whose menu was
/// not told to be none, or a Java one, has one that could not be read.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_ready_import_no_pages_came_for_says_what_is_known_of_its_menu() {
    for (index, expected) in [
        (None, OpticalMenuStatus::None),
        (Some(index_bdmv(java_entry())), OpticalMenuStatus::Java),
    ] {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, index.as_deref());
        let menu = harness
            .app
            .optical_disc_menu(&harness.admin, IMPORT_ID)
            .await
            .unwrap();
        assert_eq!(menu.status, expected);
    }
    // Navigation files that cannot be read tell nothing.
    let harness = Harness::new(OpticalReadPhase::Reading);
    let ask = || harness.app.optical_disc_menu(&harness.admin, IMPORT_ID);
    assert_eq!(ask().await.unwrap().status, OpticalMenuStatus::NotReady);
    harness.set_phase(OpticalReadPhase::Ready);
    assert_eq!(ask().await.unwrap().status, OpticalMenuStatus::Unreadable);
}

#[tokio::test]
async fn a_caller_without_import_permission_is_refused() {
    let harness = Harness::new(OpticalReadPhase::Ready);
    store_navigation(&harness, None);
    let error = harness
        .app
        .optical_disc_menu(&stranger(), IMPORT_ID)
        .await
        .unwrap_err();
    assert_eq!(
        crate::IntegrationReason::of(&error),
        Some(crate::IntegrationReason::LibraryAccessDenied)
    );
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
        crate::IntegrationReason::of(&error),
        Some(crate::IntegrationReason::LibraryAccessDenied)
    );
}

#[cfg(feature = "runtime-media-analysis")]
mod kept {
    use super::*;
    use crate::optical::early_menu::FetchedMenu;
    use crate::optical::menu_pages::receiving::{Kept, keep_blocking};
    use crate::optical::menu_pages::tests::{button, facts, lossless, page, play, sent};
    use scryer_transcode_link::menu_pages::{DrawnButton, MenuPagesKind, MenuPagesSource};

    /// The bytes of the one picture of [`one_button`].
    fn picture() -> Vec<u8> {
        lossless(30, 10, b"resting")
    }

    /// A menu of one page with one button, which has a picture.
    fn one_button() -> FetchedMenu {
        let pages = vec![page(vec![DrawnButton {
            normal: Some(0),
            ..button(0, &[play(10)])
        }])];
        sent(
            &facts(MenuPagesKind::Hdmv, MenuPagesSource::FinishedRead, pages),
            &[picture()],
        )
    }

    /// An import of a finished read with that menu.
    async fn with_a_menu() -> Harness {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
        let kept = keep_blocking(
            &harness.previews(),
            harness.scratch(),
            IMPORT_ID,
            harness.menu_language().await,
            one_button(),
        );
        assert_eq!(kept, Ok(Kept::Taken));
        harness
    }

    #[tokio::test]
    async fn the_kept_menu_goes_with_the_import_folder_and_neighbours_stay() {
        let harness = with_a_menu().await;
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
    async fn a_menu_is_served_from_memory_until_the_import_folder_goes() {
        let harness = with_a_menu().await;
        let ask = || {
            harness.app.optical_menu_picture(
                &harness.admin,
                IMPORT_ID,
                0,
                Some(0),
                OpticalMenuButtonState::Normal,
            )
        };
        assert_eq!(ask().await.unwrap().1, picture());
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
        assert_eq!(ask().await.unwrap().1, picture());
        assert_eq!(
            harness
                .app
                .optical_disc_menu(&harness.admin, IMPORT_ID)
                .await
                .unwrap(),
            menu
        );
        harness.app.remove_optical_folder(IMPORT_ID).await;
        assert!(!harness.import_folder_path().exists());
        assert_eq!(
            ask().await.unwrap_err().reason(),
            Some(refusal::OpticalReason::MenuPictureNotFound.code())
        );
    }

    #[tokio::test]
    async fn a_closed_import_keeps_no_menu_and_its_folder_is_left_alone() {
        let harness = Harness::new(OpticalReadPhase::Ready);
        store_navigation(&harness, None);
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
        harness
            .app
            .keep_optical_menu_brought(IMPORT_ID, None, one_button())
            .await;
        assert!(!harness.import_folder_path().join(PREVIEWS_FOLDER).exists());
        assert_eq!(harness.previews().folders.held(), 0);
    }
}
