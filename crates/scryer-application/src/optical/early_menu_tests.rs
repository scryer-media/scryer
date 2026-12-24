use super::*;
use crate::optical::refusal::DriveRequestError;

#[test]
fn every_fault_a_worker_names_is_told_apart() {
    use std::collections::HashSet;
    let faults = [
        MenuClipsFault::NoRegistration,
        MenuClipsFault::NotSupported,
        MenuClipsFault::LibraryMissing,
        MenuClipsFault::OpenFailed,
        MenuClipsFault::TimedOut,
        MenuClipsFault::ClipNotFound,
        MenuClipsFault::DecryptFailed,
        MenuClipsFault::Scrambled,
        MenuClipsFault::DiscUnreadable,
        MenuClipsFault::TooLarge,
        MenuClipsFault::NoMenu,
        MenuClipsFault::DriveBusy,
        MenuClipsFault::HelperFailed,
        MenuClipsFault::JavaTooLarge,
        MenuClipsFault::JavaUnreadable,
    ];
    let outcomes: HashSet<&str> = faults
        .into_iter()
        .map(|fault| faulted_fetch(&MenuClipsReason::Known(fault)).as_str())
        .collect();
    assert_eq!(outcomes.len(), faults.len());
    assert!(!outcomes.contains(OpticalMenuFetch::Fetched.as_str()));
    assert!(!outcomes.contains(OpticalMenuFetch::Failed.as_str()));
    assert_eq!(
        faulted_fetch(&MenuClipsReason::Unknown("LATER".into())),
        OpticalMenuFetch::Failed
    );
}

#[test]
fn a_refused_drive_names_what_a_form_can_tell() {
    assert_eq!(
        refused_fetch(DriveRequestError::DriveBusy),
        OpticalMenuFetch::DriveBusy
    );
    assert_eq!(
        refused_fetch(PassReason::WorkerBusy.into()),
        OpticalMenuFetch::DriveBusy
    );
    assert_eq!(
        refused_fetch(PassReason::WorkerDisconnected.into()),
        OpticalMenuFetch::Failed
    );
}

#[cfg(feature = "runtime-media-analysis")]
pub(in crate::optical) mod with_the_reader {
    use super::*;
    use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER, TREE_FOLDER};
    use crate::optical::inventory::OpticalWorker;
    use crate::optical::menu::{OpticalDiscMenu, OpticalMenuOrigin, OpticalMenuStatus};
    use crate::optical::menu_fixture::{
        DVD_MENU, EPISODE_CLIP, MENU_CLIP, add_dvd_menu, dvd_menu, dvd_menu_disc, dvd_menu_of,
        java_files, menu_clip, menu_disc,
    };
    use crate::optical::menu_java::OpticalJavaMenuState;
    use crate::optical::test_harness::{Harness, IMPORT_ID, piece, read_job, stranger};
    use crate::transcoding::jobs::{TranscodeJob, TranscodePiece};
    use crate::transcoding::workers::TranscodeWorkerConnections;
    use scryer_domain::{OpticalDiscType, OpticalImportState, OpticalReadPhase};
    use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use tokio::sync::Semaphore;

    /// A worker with one drive, which answers a request for menu clips with
    /// `answer` once `gate` has a permit.
    struct MenuLink {
        menu_clips: bool,
        java_menu: bool,
        answer: Result<FetchedMenu, OpticalMenuFetch>,
        gate: Semaphore,
        /// One permit per request the worker was given.
        asked: Semaphore,
        requests: AtomicUsize,
        /// Whether a request was dropped before it was answered.
        dropped: AtomicBool,
    }

    struct Ask<'a>(&'a MenuLink, bool);

    impl Drop for Ask<'_> {
        fn drop(&mut self) {
            if !self.1 {
                self.0.dropped.store(true, Ordering::SeqCst);
            }
        }
    }

    #[async_trait::async_trait]
    impl TranscodeWorkerConnections for MenuLink {
        async fn end_connections(&self, _: &str) {}

        fn optical_workers(&self) -> Vec<OpticalWorker> {
            vec![OpticalWorker {
                worker_id: "worker".into(),
                name: "worker".into(),
                off: false,
                optical: Some(Optical {
                    menu_clips: self.menu_clips,
                    java_menu: self.java_menu,
                    resume_reads: false,
                    hold_reads: false,
                    title_builds: None,
                    contract: OPTICAL_CONTRACT,
                    readers: vec![],
                    drives: vec![Drive {
                        id: "drive".into(),
                        state: DriveState::Ready,
                        generation: 7,
                        label: None,
                        formats: vec![],
                    }],
                }),
            }]
        }

        async fn optical_menu_clips(
            &self,
            worker_id: &str,
            _: &str,
            drive_id: &str,
            generation: u64,
            fingerprint: [u8; 32],
        ) -> Result<FetchedMenu, OpticalMenuFetch> {
            assert_eq!((worker_id, drive_id, generation), ("worker", "drive", 7));
            assert_eq!(fingerprint, [0xab; 32]);
            let mut ask = Ask(self, false);
            self.requests.fetch_add(1, Ordering::SeqCst);
            self.asked.add_permits(1);
            self.gate.acquire().await.unwrap().forget();
            ask.1 = true;
            self.answer.clone()
        }
    }

    pub(in crate::optical) struct Fixture {
        pub(in crate::optical) harness: Harness,
        link: Arc<MenuLink>,
    }

    /// The frame a worker sends for the menu whose button is at `x`.
    fn frame(x: u16) -> Vec<u8> {
        frame_of(MENU_CLIP, menu_clip(x))
    }

    pub(in crate::optical) fn frame_of(path: &str, clip: Vec<u8>) -> Vec<u8> {
        scryer_transcode_link::menu_clips::encode(&[(path.to_owned(), clip.len() as u64, clip)])
            .unwrap()
    }

    /// An inspected disc of `files` and a worker that answers a fetch.
    pub(in crate::optical) fn fixture(
        files: &[(&'static str, Vec<u8>)],
        menu_clips: bool,
        answer: Result<Vec<u8>, OpticalMenuFetch>,
    ) -> Fixture {
        let answer = answer.map(|frame| FetchedMenu {
            frame,
            java_left_out: None,
        });
        fixture_of(files, menu_clips, false, answer)
    }

    /// An inspected disc of `files` and a worker that sends Java menus too.
    pub(in crate::optical) fn java_fixture(
        files: &[(&'static str, Vec<u8>)],
        answer: FetchedMenu,
    ) -> Fixture {
        fixture_of(files, true, true, Ok(answer))
    }

    /// The frame a worker sends for the Java menu of a disc of `files`, its
    /// paths in upper case.
    pub(in crate::optical) fn java_frame(files: &[(&'static str, Vec<u8>)]) -> FetchedMenu {
        let mut sent: Vec<(String, u64, Vec<u8>)> = files
            .iter()
            .map(|(path, bytes)| (path.to_ascii_uppercase(), bytes.len() as u64, bytes.clone()))
            .filter(|(path, ..)| scryer_transcode_link::menu_clips::is_java_menu_file(path))
            .collect();
        sent.sort();
        FetchedMenu {
            frame: scryer_transcode_link::menu_clips::encode(&sent).unwrap(),
            java_left_out: None,
        }
    }

    fn fixture_of(
        files: &[(&'static str, Vec<u8>)],
        menu_clips: bool,
        java_menu: bool,
        answer: Result<FetchedMenu, OpticalMenuFetch>,
    ) -> Fixture {
        let mut harness = Harness::new(OpticalReadPhase::None);
        let link = Arc::new(MenuLink {
            menu_clips,
            java_menu,
            answer,
            gate: Semaphore::new(0),
            asked: Semaphore::new(0),
            requests: AtomicUsize::new(0),
            dropped: AtomicBool::new(false),
        });
        harness.app.services.config.transcode_worker_connections = link.clone();
        {
            let mut row = harness.imports.row.lock().unwrap();
            let row = row.as_mut().unwrap();
            let dvd = files.iter().any(|(path, _)| path.starts_with("VIDEO_TS/"));
            row.disc_type = Some(if dvd {
                OpticalDiscType::Dvd
            } else {
                OpticalDiscType::BluRay
            });
            row.disc_fingerprint = Some("ab".repeat(32));
        }
        let nav = harness.import_folder().join(NAV_FOLDER);
        let mut listed = Vec::new();
        for (path, bytes) in files {
            let navigation = scryer_transcode_link::navigation::contents_required(path).unwrap();
            if navigation {
                put(&nav, path, bytes);
            }
            listed.push(ListedFile {
                path: (*path).into(),
                length: bytes.len() as u64,
                navigation,
            });
        }
        std::fs::write(
            nav.join(LISTING_FILE),
            serde_json::to_vec(&Listing { files: listed }).unwrap(),
        )
        .unwrap();
        Fixture { harness, link }
    }

    pub(in crate::optical) fn put(folder: &Path, path: &str, bytes: &[u8]) {
        let file = folder.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }

    impl Fixture {
        fn start(&self) {
            let row = self.harness.imports.row.lock().unwrap().clone().unwrap();
            self.harness.app.fetch_optical_menu_ahead(row, 7);
        }

        /// Until every fetch started so far ended.
        async fn ended(&self) {
            self.harness
                .app
                .transcode_queue()
                .optical_tasks_ended()
                .await;
        }

        async fn asked(&self) {
            self.link.asked.acquire().await.unwrap().forget();
        }

        /// A whole fetch the worker answers.
        pub(in crate::optical) async fn fetch(&self) {
            self.start();
            self.asked().await;
            self.link.gate.add_permits(1);
            self.ended().await;
        }

        async fn told(&self) -> (bool, Option<OpticalMenuFetch>) {
            let Harness { app, admin, .. } = &self.harness;
            app.optical_menu_fetch(admin, IMPORT_ID).await.unwrap()
        }

        pub(in crate::optical) async fn menu(&self) -> OpticalDiscMenu {
            let Harness { app, admin, .. } = &self.harness;
            app.optical_disc_menu(admin, IMPORT_ID).await.unwrap()
        }

        pub(in crate::optical) fn folder(&self) -> std::path::PathBuf {
            folder::import_folder(self.harness.scratch(), IMPORT_ID).unwrap()
        }

        fn clips(&self) -> std::path::PathBuf {
            self.folder().join(MENU_CLIPS_FILE)
        }

        fn drawn(&self) -> usize {
            self.harness.previews().menus_drawn()
        }

        /// The read of the disc under way, with the menu's clip as
        /// `menu_clip(x)` arrived.
        async fn clip_arrives(&self, x: u16) {
            let job = self.with_clip(x, 1);
            self.harness.set_phase(OpticalReadPhase::Reading);
            self.harness.start_read(&job).await;
            self.look(&job).await;
        }

        /// Run `run` of the read with the menu's clip as `menu_clip(x)` here.
        fn with_clip(&self, x: u16, run: u32) -> TranscodeJob {
            let clip = menu_clip(x);
            let accepted = self.harness.scratch().join("accepted");
            std::fs::write(&accepted, &clip).unwrap();
            let length = clip.len() as u64;
            let mut job = read_job(&[(EPISODE_CLIP, 4 * 6144), (MENU_CLIP, length)]);
            job.run = run;
            job.ledger.pieces.push(TranscodePiece {
                run,
                ..piece(1, &accepted, length)
            });
            job
        }

        /// A file of `job` arrived; until the menu was looked at for it.
        async fn look(&self, job: &TranscodeJob) {
            self.harness
                .app
                .draw_optical_menu_as_it_arrives(job, IMPORT_ID);
            self.ended().await;
        }

        /// The read ended with the disc `files`.
        pub(in crate::optical) fn read_ends(&self, files: &[(&'static str, Vec<u8>)]) {
            for (path, bytes) in files {
                put(&self.folder().join(TREE_FOLDER), path, bytes);
            }
            self.harness.set_phase(OpticalReadPhase::Ready);
        }
    }

    fn button_x(menu: &OpticalDiscMenu) -> u16 {
        menu.pages[0].buttons[0].rect.x
    }

    #[tokio::test]
    async fn a_menu_fetched_ahead_is_shown_before_any_read() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
        f.start();
        assert_eq!(f.told().await, (true, None));
        f.asked().await;
        f.link.gate.add_permits(1);
        f.ended().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Fetched)));
        let menu = f.menu().await;
        assert_eq!(menu.status, OpticalMenuStatus::Available);
        assert_eq!(menu.origin, Some(OpticalMenuOrigin::LibraryFetch));
        assert_eq!(button_x(&menu), 8);
        assert_eq!(std::fs::read(f.clips()).unwrap(), frame(8));
        // Nothing of it counts as a file of the read.
        assert!(!f.folder().join(TREE_FOLDER).join(MENU_CLIP).exists());
        let picture = f
            .harness
            .app
            .optical_menu_picture(
                &f.harness.admin,
                IMPORT_ID,
                0,
                Some(0),
                crate::optical::menu::OpticalMenuButtonState::Normal,
            )
            .await;
        assert!(picture.unwrap().starts_with(b"\x89PNG"));
        let refused = f
            .harness
            .app
            .optical_menu_fetch(&stranger(), IMPORT_ID)
            .await;
        assert!(refused.is_err());
    }

    /// A DVD's menu file is fetched as a Blu-ray's menu clip is. The disc's
    /// other menu file, with nothing to choose from, is not sent and not
    /// missed.
    #[tokio::test]
    async fn a_dvds_menu_fetched_ahead_is_shown_before_any_read() {
        let disc = dvd_menu_disc(8, 4);
        let f = fixture(&disc, true, Ok(frame_of(DVD_MENU, dvd_menu(8))));
        assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
        f.fetch().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Fetched)));
        let menu = f.menu().await;
        assert_eq!(menu.status, OpticalMenuStatus::Available);
        assert_eq!(menu.origin, Some(OpticalMenuOrigin::LibraryFetch));
        assert_eq!(menu.pages.len(), 1);
        assert_eq!(button_x(&menu), 8);
        // Its background is the page's own sectors of the file fetched.
        let clip = &menu.pages[0].background.as_ref().unwrap().clip;
        let listing = folder::read_listing_blocking(f.harness.scratch(), IMPORT_ID).unwrap();
        let files = crate::optical::titles::disc_files(&listing);
        let played = files.of_background(clip).unwrap();
        assert_eq!(played.path, DVD_MENU);
        let tree = f.folder().join(TREE_FOLDER);
        let source = TranscodeSource::Extents(vec![SourceExtent {
            path: tree.join(played.path),
            offset: played.offset,
            length: played.length,
        }]);
        let page = OpticalPreviewRequest::Background { page: 0 };
        let made =
            background_source_blocking(f.harness.scratch(), IMPORT_ID, &page, &source, &tree);
        let Some(TranscodeSource::Extents(extents)) = made else {
            panic!("the background has a source");
        };
        let [extent] = extents.as_slice() else {
            panic!("the page is one extent");
        };
        let kept = std::fs::read(&extent.path).unwrap();
        let from = extent.offset as usize;
        assert_eq!(kept[from..from + extent.length as usize], dvd_menu(8));
        // The read's own files draw the same menu.
        f.read_ends(&disc);
        let whole = f.menu().await;
        assert_eq!(whole.origin, Some(OpticalMenuOrigin::FullRead));
        assert_eq!(whole.pages, menu.pages);
    }

    /// A DVD whose six episodes are one title: its menu, fetched before any
    /// read, splits the title where its buttons lead, for a series only.
    #[tokio::test]
    async fn a_dvds_menu_fetched_ahead_lists_its_episodes_before_any_read() {
        use crate::media::disc_pieces::tests::six_episodes;
        use crate::optical::suggestions::tests::for_series;
        let buttons = [(4, 1), (8, 6), (12, 11), (16, 16), (20, 21), (24, 26)];
        let mut disc = crate::optical::dvd_fixture::dvd_files(&[six_episodes()]);
        add_dvd_menu(&mut disc, &buttons);
        let f = fixture(&disc, true, Ok(frame_of(DVD_MENU, dvd_menu_of(&buttons))));
        let Harness { app, admin, .. } = &f.harness;
        let listed = async || {
            app.optical_disc_titles(admin, IMPORT_ID, None, None, None, None, Vec::new())
                .await
                .unwrap()
                .titles
        };
        let ids = |titles: &[crate::DiscFolderTitle]| {
            titles
                .iter()
                .map(|title| title.id.clone())
                .collect::<Vec<_>>()
        };
        for_series(&f.harness, scryer_domain::MediaFacet::Series).await;
        let before = listed().await;
        assert_eq!(ids(&before), ["1"]);
        assert_eq!(
            before[0].split.status,
            Some(scryer_domain::OpticalSplitStatus::MenuNotRead)
        );

        f.fetch().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Fetched)));
        let row = f.harness.imports.row.lock().unwrap().clone().unwrap();
        assert_eq!(row.read_phase, OpticalReadPhase::None);
        let after = listed().await;
        assert_eq!(
            ids(&after),
            [
                "1", "1.1-5", "1.6-10", "1.11-15", "1.16-20", "1.21-25", "1.26-30"
            ]
        );
        assert_eq!(
            after[0].split.origin,
            Some(scryer_domain::OpticalPieceOrigin::Menu)
        );
        // Each button leads to its own episode.
        let menu = f.menu().await;
        let led_to: Vec<_> = menu.pages[0]
            .buttons
            .iter()
            .map(|button| match &button.targets[0].resolved {
                crate::optical::ResolvedMenuTarget::Titles { title_ids, .. } => title_ids.clone(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(led_to.concat(), ids(&after)[1..]);
    }

    #[tokio::test]
    async fn the_reads_same_clips_keep_the_menu_and_only_its_origin_changes() {
        let disc = menu_disc(8, 4);
        let f = fixture(&disc, true, Ok(frame(8)));
        f.fetch().await;
        std::fs::write(f.folder().join("menu-clips.bin.other"), b"kept").unwrap();
        assert_eq!(f.drawn(), 1);
        let before = f.menu().await;
        f.clip_arrives(8).await;
        let partial = f.menu().await;
        assert_eq!(partial.origin, Some(OpticalMenuOrigin::PartialRead));
        assert_eq!(partial.pages, before.pages);
        assert_eq!(f.drawn(), 1);
        // The early clips go by their name, and nothing beside them does.
        assert!(!f.clips().exists());
        assert_eq!(
            std::fs::read(f.folder().join("menu-clips.bin.other")).unwrap(),
            b"kept"
        );
        assert!(f.folder().join(NAV_FOLDER).join(LISTING_FILE).exists());
        f.read_ends(&disc);
        let whole = f.menu().await;
        assert_eq!(whole.origin, Some(OpticalMenuOrigin::FullRead));
        assert_eq!(whole.pages, before.pages);
        assert_eq!(f.drawn(), 1);
    }

    #[tokio::test]
    async fn a_clip_the_read_delivers_differently_draws_the_menu_again() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        f.fetch().await;
        f.clip_arrives(24).await;
        let partial = f.menu().await;
        assert_eq!(partial.origin, Some(OpticalMenuOrigin::PartialRead));
        assert_eq!(button_x(&partial), 24);
        assert_eq!(f.drawn(), 2);
        // The reader's last word differs from what was sent early.
        f.read_ends(&menu_disc(16, 4));
        let whole = f.menu().await;
        assert_eq!(whole.origin, Some(OpticalMenuOrigin::FullRead));
        assert_eq!(button_x(&whole), 16);
        assert_ne!(whole.read_hash, partial.read_hash);
        assert_eq!(f.drawn(), 3);
    }

    /// The menu drawn from a file that a failed attempt sent early stays,
    /// pictures included, while the read waits, is paused and goes on.
    #[tokio::test]
    async fn an_early_menu_stays_over_the_attempts_of_its_read() {
        let disc = menu_disc(8, 4);
        let f = fixture(&disc, false, Ok(vec![]));
        f.clip_arrives(8).await;
        let early = f.menu().await;
        assert_eq!(early.origin, Some(OpticalMenuOrigin::PartialRead));
        let stays = async |at: &str| {
            assert_eq!(f.menu().await, early, "{at}");
            let picture = f
                .harness
                .app
                .optical_menu_picture(
                    &f.harness.admin,
                    IMPORT_ID,
                    0,
                    Some(0),
                    crate::optical::menu::OpticalMenuButtonState::Normal,
                )
                .await;
            assert!(picture.unwrap().starts_with(b"\x89PNG"), "{at}");
            assert_eq!(f.drawn(), 1, "{at}");
        };
        for phase in [
            OpticalReadPhase::Queued,
            OpticalReadPhase::HeldForDisc,
            OpticalReadPhase::Paused,
            OpticalReadPhase::Failed,
        ] {
            f.harness.set_phase(phase);
            stays(&format!("{phase:?}")).await;
        }
        let next = f.with_clip(8, 2);
        f.harness.set_phase(OpticalReadPhase::Reading);
        f.harness.store_read(&next).await;
        f.look(&next).await;
        stays("the next attempt").await;
        f.read_ends(&disc);
        let whole = f.menu().await;
        assert_eq!(whole.origin, Some(OpticalMenuOrigin::FullRead));
        assert_eq!(whole.pages, early.pages);
    }

    /// An attempt that fails before its menu was looked at leaves it to the
    /// next one, which has the file from the start.
    #[tokio::test]
    async fn a_menu_missed_as_its_attempt_failed_is_drawn_in_the_next() {
        let f = fixture(&menu_disc(8, 4), false, Ok(vec![]));
        let first = f.with_clip(8, 1);
        f.harness.start_read(&first).await;
        f.harness.set_phase(OpticalReadPhase::Queued);
        f.look(&first).await;
        assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
        let next = f.with_clip(8, 2);
        f.harness.store_read(&next).await;
        f.harness.set_phase(OpticalReadPhase::Reading);
        f.look(&next).await;
        assert_eq!(f.menu().await.origin, Some(OpticalMenuOrigin::PartialRead));
    }

    #[tokio::test]
    async fn a_read_without_an_early_menu_draws_it_from_exactly_its_clips() {
        let f = fixture(&menu_disc(8, 4), false, Ok(vec![]));
        f.start();
        f.ended().await;
        assert_eq!(
            f.told().await,
            (false, Some(OpticalMenuFetch::NotSupported))
        );
        assert_eq!(f.link.requests.load(Ordering::SeqCst), 0);
        f.clip_arrives(8).await;
        assert_eq!(f.menu().await.origin, Some(OpticalMenuOrigin::PartialRead));
    }

    #[tokio::test]
    async fn how_a_fetch_ended_is_kept_and_no_menu_is_shown() {
        for outcome in [
            OpticalMenuFetch::NoRegistration,
            OpticalMenuFetch::LibraryMissing,
            OpticalMenuFetch::OpenFailed,
            OpticalMenuFetch::Scrambled,
            OpticalMenuFetch::HelperFailed,
        ] {
            for disc in [menu_disc(8, 4), dvd_menu_disc(8, 4)] {
                let f = fixture(&disc, true, Err(outcome));
                f.fetch().await;
                assert_eq!(f.told().await, (false, Some(outcome)));
                assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
                assert!(!f.clips().exists());
            }
        }
    }

    #[tokio::test]
    async fn a_disc_of_no_known_kind_and_a_java_menu_are_not_asked_for() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        if let Some(row) = f.harness.imports.row.lock().unwrap().as_mut() {
            row.disc_type = None;
        }
        f.start();
        f.ended().await;
        assert_eq!(f.told().await, (false, None));
        let java = fixture(&java_files(), true, Ok(frame(8)));
        java.start();
        java.ended().await;
        assert_eq!(java.told().await, (false, None));
        for f in [f, java] {
            assert_eq!(f.link.requests.load(Ordering::SeqCst), 0);
        }
    }

    /// A worker that sends Java menus is asked for one. A disc whose program
    /// is missing keeps that as why nothing was found; nothing of the files
    /// is kept.
    #[tokio::test]
    async fn a_java_menu_is_run_from_the_files_its_worker_sent() {
        let f = java_fixture(&java_files(), java_frame(&java_files()));
        f.fetch().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Fetched)));
        let menu = f.menu().await;
        assert_eq!(menu.status, OpticalMenuStatus::Java);
        assert_eq!(menu.origin, Some(OpticalMenuOrigin::LibraryFetch));
        let java = menu.java.unwrap();
        assert!(matches!(java.state, OpticalJavaMenuState::Failed(_)));
        assert!(java.items.is_empty());
        assert!(!f.clips().exists());
    }

    #[tokio::test]
    async fn why_java_menu_files_did_not_come_is_kept() {
        for outcome in [
            OpticalMenuFetch::JavaTooLarge,
            OpticalMenuFetch::JavaUnreadable,
        ] {
            let answer = FetchedMenu {
                frame: frame(8),
                java_left_out: Some(outcome),
            };
            let f = java_fixture(&java_files(), answer);
            f.fetch().await;
            assert_eq!(f.told().await, (false, Some(outcome)));
            let menu = f.menu().await;
            assert_eq!((menu.status, menu.java), (OpticalMenuStatus::Java, None));
        }
    }

    #[tokio::test]
    async fn java_menu_files_of_another_disc_are_not_run() {
        let mut other = java_files();
        other[0].1.push(0);
        let f = java_fixture(&java_files(), java_frame(&other));
        f.fetch().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Undrawable)));
        assert_eq!(f.menu().await.java, None);
    }

    /// A menu that waits for another to be run holds neither the drive nor
    /// the import's folder, and ends with its import.
    #[tokio::test]
    async fn a_java_menu_waiting_to_be_run_ends_with_its_import() {
        let f = java_fixture(&java_files(), java_frame(&java_files()));
        let previews = f.harness.previews();
        let another = previews.walking.clone().lock_owned().await;
        f.start();
        f.asked().await;
        f.link.gate.add_permits(1);
        let fetches = &f.harness.app.runtime.imports.optical_menu_fetches;
        while lock(&fetches.0)
            .values()
            .any(|fetch| !fetch.drive_free.is_cancelled())
        {
            tokio::task::yield_now().await;
        }
        assert_eq!(f.menu().await.java, None);
        fetches.cancel(IMPORT_ID);
        f.ended().await;
        drop(another);
        assert_eq!(f.told().await, (false, None));
        assert_eq!(f.menu().await.java, None);
    }

    #[tokio::test]
    async fn clips_the_disc_does_not_list_so_draw_nothing() {
        let clip = menu_clip(8);
        let shorter = scryer_transcode_link::menu_clips::encode(&[(
            MENU_CLIP.to_owned(),
            clip.len() as u64 - 192,
            clip[..clip.len() - 192].to_vec(),
        )])
        .unwrap();
        let unlisted = scryer_transcode_link::menu_clips::encode(&[(
            "BDMV/STREAM/00099.m2ts".to_owned(),
            clip.len() as u64,
            clip,
        )])
        .unwrap();
        let mut damaged = frame(8);
        *damaged.last_mut().unwrap() ^= 1;
        for answer in [shorter, unlisted, damaged, Vec::new()] {
            let f = fixture(&menu_disc(8, 4), true, Ok(answer));
            f.fetch().await;
            assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Undrawable)));
            assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
            assert!(!f.clips().exists());
            assert_eq!(f.drawn(), 0);
        }
    }

    #[tokio::test]
    async fn a_fetch_gives_its_drive_to_whatever_needs_it() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        let app = &f.harness.app;
        assert!(!app.take_drive_from_menu_fetch("worker", "drive", 7).await);
        f.start();
        f.asked().await;
        // Another drive's use leaves it running.
        assert!(!app.take_drive_from_menu_fetch("worker", "other", 7).await);
        assert!(!f.link.dropped.load(Ordering::SeqCst));
        assert!(app.take_drive_from_menu_fetch("worker", "drive", 7).await);
        // The worker's request is gone before the drive is given on.
        assert!(f.link.dropped.load(Ordering::SeqCst));
        f.ended().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::DriveNeeded)));
    }

    #[tokio::test]
    async fn a_fetch_that_finds_a_read_begun_leaves_the_drive() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        let row = f.harness.imports.row.lock().unwrap().clone().unwrap();
        f.harness.set_phase(OpticalReadPhase::Queued);
        f.harness.app.fetch_optical_menu_ahead(row, 7);
        f.ended().await;
        assert_eq!(f.link.requests.load(Ordering::SeqCst), 0);
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::DriveNeeded)));
    }

    #[tokio::test]
    async fn a_cancelled_import_ends_its_fetch_and_draws_nothing() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        f.start();
        f.asked().await;
        if let Some(row) = f.harness.imports.row.lock().unwrap().as_mut() {
            row.state = OpticalImportState::Cancelled;
        }
        f.link.gate.add_permits(1);
        f.ended().await;
        assert_eq!(f.told().await, (false, None));
        assert!(!f.clips().exists());
        assert_eq!(f.drawn(), 0);
    }

    #[tokio::test]
    async fn a_menu_the_read_drew_first_is_not_replaced_by_the_fetched_one() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        f.start();
        f.asked().await;
        let clip = menu_clip(24);
        let accepted = f.harness.scratch().join("accepted");
        std::fs::write(&accepted, &clip).unwrap();
        let mut job = read_job(&[(MENU_CLIP, clip.len() as u64)]);
        job.ledger
            .pieces
            .push(piece(0, &accepted, clip.len() as u64));
        f.harness.set_phase(OpticalReadPhase::Reading);
        f.harness.start_read(&job).await;
        f.harness.app.draw_arriving_optical_menu(IMPORT_ID).await;
        f.link.gate.add_permits(1);
        f.ended().await;
        let menu = f.menu().await;
        assert_eq!(menu.origin, Some(OpticalMenuOrigin::PartialRead));
        assert_eq!(button_x(&menu), 24);
        assert!(!f.clips().exists());
    }

    #[tokio::test]
    async fn a_page_background_is_made_from_the_fetched_clip_and_nothing_else_is() {
        let f = fixture(&menu_disc(8, 4), true, Ok(frame(8)));
        f.fetch().await;
        let tree = f.folder().join(TREE_FOLDER);
        let file = |path: &str| {
            TranscodeSource::Extents(vec![SourceExtent {
                path: tree.join(path),
                offset: 0,
                length: u64::MAX,
            }])
        };
        let source = |request: &OpticalPreviewRequest, path: &str| {
            background_source_blocking(f.harness.scratch(), IMPORT_ID, request, &file(path), &tree)
        };
        let background = OpticalPreviewRequest::Background { page: 0 };
        let Some(TranscodeSource::Extents(extents)) = source(&background, MENU_CLIP) else {
            panic!("the background has a source");
        };
        let [extent] = extents.as_slice() else {
            panic!("the clip is one extent");
        };
        let kept = std::fs::read(&extent.path).unwrap();
        let from = extent.offset as usize;
        assert_eq!(kept[from..from + extent.length as usize], menu_clip(8));
        assert!(source(&background, EPISODE_CLIP).is_none());
        let clip = OpticalPreviewRequest::Clip {
            title_id: "00010".into(),
            start_ms: 0,
        };
        assert!(source(&clip, MENU_CLIP).is_none());
    }
}
