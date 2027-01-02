use super::*;
use crate::optical::refusal::DriveRequestError;

#[cfg_attr(unit_test_group = "8", test)]
fn every_fault_a_worker_names_is_told_apart() {
    use std::collections::HashSet;
    let faults = MenuClipsFault::ALL;
    let outcomes: HashSet<&str> = faults
        .iter()
        .map(|fault| faulted_fetch(&MenuClipsReason::Known(*fault)).as_str())
        .collect();
    assert_eq!(outcomes.len(), faults.len());
    assert!(!outcomes.contains(OpticalMenuFetch::Fetched.as_str()));
    assert!(!outcomes.contains(OpticalMenuFetch::Failed.as_str()));
    assert_eq!(
        faulted_fetch(&MenuClipsReason::Unknown("LATER".into())),
        OpticalMenuFetch::Failed
    );
}

#[cfg_attr(unit_test_group = "8", test)]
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
    assert_eq!(
        refused_fetch(PassReason::WorkerFfmpegUnsupported.into()),
        OpticalMenuFetch::WorkerFfmpegUnsupported
    );
    assert_eq!(
        refused_fetch(DriveRequestError::DiscCopyProtected),
        OpticalMenuFetch::Scrambled
    );
}

/// The menu's files say why there are no pages, unless the menu needs none
/// of them. A drive that kept the disc back for its copy protection is not a
/// disc that does not read.
#[cfg_attr(unit_test_group = "8", test)]
fn a_fetch_without_pages_ends_with_what_stopped_it() {
    use scryer_domain::{
        OpticalIoFault, OpticalNavigationFault, OpticalNavigationFaultKind, OpticalReadCauseKind,
    };
    let failed = |fault| Some(OpticalMenuPagesState::Failed(fault));
    let outcome = |told, state| MenuFetchEnd::without_pages(told, state, None).outcome;
    for (told, state, ended) in [
        (
            Some(OpticalMenuFetch::NoRoom),
            failed(OpticalMenuPagesFault::Other),
            OpticalMenuFetch::NoRoom,
        ),
        (
            Some(OpticalMenuFetch::NoMenu),
            failed(OpticalMenuPagesFault::LimitReached),
            OpticalMenuFetch::Undrawable,
        ),
        (
            Some(OpticalMenuFetch::NoMenu),
            None,
            OpticalMenuFetch::NoMenu,
        ),
        (
            None,
            failed(OpticalMenuPagesFault::NoMenu),
            OpticalMenuFetch::NoMenu,
        ),
        (None, None, OpticalMenuFetch::Failed),
    ] {
        assert_eq!(outcome(told, state), ended);
    }
    let cause = |kind| OpticalReadCause {
        navigation: Some(OpticalNavigationFault {
            kind: OpticalNavigationFaultKind::FileNotRead,
            length: None,
            offset: None,
            io: Some(OpticalIoFault { kind, code: None }),
        }),
        ..OpticalReadCause::new(OpticalReadCauseKind::MenuClipsFailed)
    };
    for (told, io, ended) in [
        (
            OpticalMenuFetch::DiscUnreadable,
            OpticalIoFaultKind::CopyProtected,
            OpticalMenuFetch::Scrambled,
        ),
        (
            OpticalMenuFetch::DiscUnreadable,
            OpticalIoFaultKind::DeviceError,
            OpticalMenuFetch::DiscUnreadable,
        ),
        (
            OpticalMenuFetch::NoRegistration,
            OpticalIoFaultKind::CopyProtected,
            OpticalMenuFetch::NoRegistration,
        ),
    ] {
        let end = MenuFetchEnd::without_pages(Some(told), None, Some(cause(io)));
        assert_eq!(end.outcome, ended);
        assert_eq!(end.cause.as_deref(), Some(&cause(io)));
    }
}

#[cfg(feature = "runtime-media-analysis")]
pub(in crate::optical) mod with_the_reader {
    use super::*;
    use crate::optical::avif::fixture::{drawable, undrawable};
    use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER, TREE_FOLDER};
    use crate::optical::inventory::OpticalWorker;
    use crate::optical::menu::{OpticalDiscMenu, OpticalMenuOrigin, OpticalMenuStatus};
    use crate::optical::menu_fixture::{MENU_CLIP, add_dvd_menu, java_index, menu_disc};
    use crate::optical::menu_pages::tests::{area, button, facts, page, play, sent};
    use crate::optical::menu_pages::{OpticalMenuPagesFault, OpticalMenuPagesPartial};
    use crate::optical::test_harness::{Harness, IMPORT_ID, stranger};
    use crate::transcoding::workers::TranscodeWorkerConnections;
    use scryer_domain::{
        OpticalDiscType, OpticalEarlyPreviewFault, OpticalEarlyPreviewsState, OpticalImportState,
        OpticalReadPhase,
    };
    use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};
    use scryer_transcode_link::early_previews::{EarlyPreview, PreviewFacts};
    use scryer_transcode_link::menu_pages::{
        DrawnButton, DrawnTarget, DrawnTargetKind, MenuHasher, MenuPagesFacts, MenuPagesKind,
        MenuPagesSource,
    };
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use tokio::sync::Semaphore;

    /// A worker with one drive, which answers a request for the disc's menu
    /// with `answer` once `gate` has a permit.
    struct MenuLink {
        menu_pages: bool,
        answer: Mutex<Result<FetchedMenu, MenuFetchEnd>>,
        /// Whether the worker samples a disc's titles ahead of its read.
        early_previews: AtomicBool,
        /// How it says that ended.
        previews: Mutex<Option<OpticalEarlyPreviewsEnd>>,
        /// Whether each request asked for early previews.
        previews_asked: Mutex<Vec<bool>>,
        gate: Semaphore,
        /// One permit per request the worker was given.
        asked: Semaphore,
        requests: AtomicUsize,
        /// The menu language of each request.
        languages: Mutex<Vec<Option<String>>>,
        /// The job of the last request.
        job: Mutex<String>,
        /// Whether a request was dropped before it was answered.
        dropped: AtomicBool,
        /// Whether the worker's ffmpeg does no disc and menu work.
        outside_ffmpeg: AtomicBool,
        /// Whether the worker is paused on its machine.
        paused: AtomicBool,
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

        fn live(
            &self,
        ) -> std::collections::HashMap<String, crate::transcoding::workers::LiveTranscodeWorker>
        {
            let paused = self.paused.load(Ordering::SeqCst);
            let worker = paused.then(|| "worker".to_string());
            crate::optical::test_harness::paused_workers(worker.as_slice())
        }

        fn disc_and_menu_workers(&self) -> Vec<String> {
            if self.outside_ffmpeg.load(Ordering::SeqCst) {
                Vec::new()
            } else {
                vec!["worker".into()]
            }
        }

        fn optical_workers(&self) -> Vec<OpticalWorker> {
            vec![OpticalWorker {
                worker_id: "worker".into(),
                name: "worker".into(),
                off: false,
                started_at: None,
                optical: Some(Optical {
                    menu_clips: true,
                    menu_pages: self.menu_pages,
                    resume_reads: false,
                    hold_reads: false,
                    early_previews: self.early_previews.load(Ordering::SeqCst),
                    clip_ranges: false,
                    title_builds: None,
                    contract: OPTICAL_CONTRACT,
                    readers: vec![],
                    drives: vec![Drive {
                        id: "drive".into(),
                        state: DriveState::Ready,
                        generation: 7,
                        label: None,
                        formats: vec![],
                        disc_kind: None,
                    }],
                }),
            }]
        }

        async fn optical_menu_clips(
            &self,
            worker_id: &str,
            job: &str,
            drive_id: &str,
            generation: u64,
            fingerprint: [u8; 32],
            language: Option<&str>,
            previews: bool,
        ) -> MenuAnswer {
            assert_eq!((worker_id, drive_id, generation), ("worker", "drive", 7));
            assert_eq!(fingerprint, [0xab; 32]);
            let mut ask = Ask(self, false);
            *lock(&self.job) = job.to_owned();
            lock(&self.languages).push(language.map(str::to_owned));
            lock(&self.previews_asked).push(previews);
            self.requests.fetch_add(1, Ordering::SeqCst);
            self.asked.add_permits(1);
            self.gate.acquire().await.unwrap().forget();
            ask.1 = true;
            MenuAnswer {
                menu: lock(&self.answer).clone(),
                previews: lock(&self.previews).clone(),
            }
        }
    }

    pub(in crate::optical) struct Fixture {
        pub(in crate::optical) harness: Harness,
        link: Arc<MenuLink>,
    }

    /// The menu whose one button, in the row `row`, plays the disc's episode.
    fn menu_at(row: u16, source: MenuPagesSource) -> FetchedMenu {
        let pages = vec![page(vec![button(row, &[play(10)])])];
        let facts = MenuPagesFacts {
            menu_hash: MenuHasher::new(MenuPagesKind::Hdmv)
                .part("row", &row.to_le_bytes())
                .finish(),
            ..facts(MenuPagesKind::Hdmv, source, pages)
        };
        sent(&facts, &[])
    }

    fn ahead(row: u16) -> FetchedMenu {
        menu_at(row, MenuPagesSource::FetchedAhead)
    }

    /// [`menu_disc`] with a menu that is a Java program.
    pub(in crate::optical) fn java_disc() -> Vec<(&'static str, Vec<u8>)> {
        let mut disc = menu_disc();
        disc[0].1 = java_index();
        disc
    }

    /// An inspected disc of `files` and a worker that answers a fetch, and
    /// sends finished pages when `menu_pages`.
    pub(in crate::optical) fn fixture(
        files: &[(&'static str, Vec<u8>)],
        menu_pages: bool,
        answer: Result<FetchedMenu, MenuFetchEnd>,
    ) -> Fixture {
        let mut harness = Harness::new(OpticalReadPhase::None);
        let link = Arc::new(MenuLink {
            menu_pages,
            answer: Mutex::new(answer),
            early_previews: AtomicBool::new(false),
            previews: Mutex::default(),
            previews_asked: Mutex::default(),
            gate: Semaphore::new(0),
            asked: Semaphore::new(0),
            requests: AtomicUsize::new(0),
            languages: Mutex::default(),
            job: Mutex::default(),
            dropped: AtomicBool::new(false),
            outside_ffmpeg: AtomicBool::new(false),
            paused: AtomicBool::new(false),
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

    fn put(folder: &Path, path: &str, bytes: &[u8]) {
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
        async fn fetch(&self) {
            self.start();
            self.asked().await;
            self.link.gate.add_permits(1);
            self.ended().await;
        }

        async fn status(&self) -> MenuFetchStatus {
            let Harness { app, admin, .. } = &self.harness;
            app.optical_menu_fetch(admin, IMPORT_ID).await.unwrap()
        }

        async fn told(&self) -> (bool, Option<OpticalMenuFetch>) {
            let MenuFetchStatus {
                running, outcome, ..
            } = self.status().await;
            (running, outcome)
        }

        pub(in crate::optical) async fn menu(&self) -> OpticalDiscMenu {
            let Harness { app, admin, .. } = &self.harness;
            app.optical_disc_menu(admin, IMPORT_ID).await.unwrap()
        }

        /// The read under way brings `menu`, asked for in the language of
        /// now.
        async fn read_brings(&self, menu: FetchedMenu) {
            let language = self.harness.menu_language().await;
            self.harness
                .app
                .keep_optical_menu_brought(IMPORT_ID, language, menu)
                .await;
        }

        fn requests(&self) -> usize {
            self.link.requests.load(Ordering::SeqCst)
        }
    }

    /// A still of the title 10 as its worker sends it.
    fn still(sample: u32, picture: Vec<u8>) -> EarlyPreview {
        EarlyPreview {
            facts: PreviewFacts {
                title: 10,
                part: None,
                sample,
                samples: 4,
                at_ms: 1_000 * u64::from(sample),
                length_ms: 60_000,
                chapter: Some(sample + 1),
            },
            still: picture,
        }
    }

    impl Fixture {
        /// A fetch under way of a worker that samples the disc's titles.
        async fn start_with_previews(&self) {
            self.link.early_previews.store(true, Ordering::SeqCst);
            self.start();
            self.asked().await;
        }

        /// The worker sends `still`; whether more are wanted.
        async fn keep(&self, still: EarlyPreview) -> bool {
            let job = lock(&self.link.job).clone();
            self.harness
                .app
                .keep_optical_early_preview("worker", &job, still)
                .await
        }

        async fn previews(&self) -> crate::optical::early_previews::EarlyPreviewsStatus {
            let Harness { app, admin, .. } = &self.harness;
            app.optical_early_previews(admin, IMPORT_ID).await.unwrap()
        }

        /// The worker says how its previews ended, and its pass with them.
        async fn end_previews(&self, end: OpticalEarlyPreviewsEnd) {
            *lock(&self.link.previews) = Some(end);
            self.link.gate.add_permits(1);
            self.ended().await;
        }
    }

    fn all_came() -> OpticalEarlyPreviewsEnd {
        OpticalEarlyPreviewsEnd {
            state: OpticalEarlyPreviewsState::Complete,
            cause: None,
            missing: Vec::new(),
        }
    }

    /// Each still is there once it came, with its place, while the pass that
    /// brings them goes on. Its file is served to who may see the import.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn early_previews_are_listed_before_their_pass_ends() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        assert!(f.previews().await.previews.stills.is_empty());
        f.start_with_previews().await;
        assert_eq!(*lock(&f.link.previews_asked), [true]);
        let picture = drawable();
        assert!(f.keep(still(0, picture.clone())).await);
        // One no browser draws is passed over, and the next is taken.
        assert!(f.keep(still(1, undrawable())).await);
        assert!(f.keep(still(2, picture.clone())).await);
        let status = f.previews().await;
        assert!(status.running);
        assert_eq!(status.previews.end, None);
        let told: Vec<_> = status
            .previews
            .stills
            .iter()
            .map(|still| (still.id.title, still.id.sample, still.at_ms, still.chapter))
            .collect();
        assert_eq!(told, [(10, 0, 0, Some(1)), (10, 2, 2_000, Some(3))]);

        let Harness { app, admin, .. } = &f.harness;
        let first = status.previews.stills[0].id;
        let file = app
            .optical_early_preview_file(admin, IMPORT_ID, first)
            .await
            .unwrap();
        assert_eq!(std::fs::read(&file.path).unwrap(), picture);
        assert_eq!(
            (file.size, file.media_type),
            (picture.len() as u64, "image/avif")
        );
        assert!(
            app.optical_early_preview_file(&stranger(), IMPORT_ID, first)
                .await
                .is_err()
        );

        f.end_previews(all_came()).await;
        let status = f.previews().await;
        assert!(!status.running);
        assert_eq!(status.previews.end, Some(all_came()));
        assert_eq!(status.previews.stills.len(), 2);
        // Nothing comes after the end, and a disc whose stills all came is
        // not asked for them again.
        assert!(!f.keep(still(3, picture)).await);
        f.fetch().await;
        assert_eq!(*lock(&f.link.previews_asked), [true, false]);
        assert_eq!(f.previews().await.previews.stills.len(), 2);
    }

    /// The menu is there once its pages came, though the pass still samples
    /// the titles.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_menu_is_shown_while_the_titles_are_sampled() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        let events = &f
            .harness
            .app
            .runtime
            .events
            .optical_import_changed_broadcast;
        let mut changes = events.subscribe();
        f.start_with_previews().await;
        let job = lock(&f.link.job).clone();
        f.harness
            .app
            .keep_optical_menu_pages("worker", &job, ahead(0).pages.unwrap());
        while f.menu().await.status != OpticalMenuStatus::Available {
            tokio::time::timeout(std::time::Duration::from_secs(60), changes.recv())
                .await
                .expect("the menu is announced")
                .unwrap();
        }
        assert_eq!(f.told().await, (true, None));
        assert!(f.previews().await.running);
        f.end_previews(all_came()).await;
    }

    /// A disc whose copy protection keeps its titles until the read says so,
    /// and one whose worker cannot sample titles says that.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn why_a_disc_has_no_early_preview_is_told() {
        let scrambled = OpticalEarlyPreviewsEnd {
            state: OpticalEarlyPreviewsState::Failed,
            cause: Some(OpticalEarlyPreviewFault::Scrambled),
            missing: Vec::new(),
        };
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        f.start_with_previews().await;
        f.end_previews(scrambled.clone()).await;
        assert_eq!(f.previews().await.previews.end, Some(scrambled));

        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        f.fetch().await;
        assert_eq!(*lock(&f.link.previews_asked), [false]);
        let end = f.previews().await.previews.end.expect("an end");
        assert_eq!(end.state, OpticalEarlyPreviewsState::Failed);
        assert_eq!(end.cause, Some(OpticalEarlyPreviewFault::NotSupported));
        // The menu came all the same.
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Fetched)));
    }

    /// Stills that come in a burst are told of once, and again when some
    /// time has passed.
    #[cfg_attr(unit_test_group = "8", tokio::test(start_paused = true))]
    async fn stills_are_announced_at_a_bounded_rate() {
        let fetches = Arc::new(MenuFetches::default());
        let running = Running::begin(&fetches, IMPORT_ID, "worker", "drive").unwrap();
        let told = |count: usize| {
            (0..count)
                .filter(|_| fetches.still_to_tell(IMPORT_ID))
                .count()
        };
        assert_eq!(told(30), 1);
        tokio::time::advance(crate::optical::early_previews::STILLS_TOLD_EVERY).await;
        assert_eq!(told(30), 1);
        drop(running);
        assert_eq!(told(1), 0);
    }

    fn button_y(menu: &OpticalDiscMenu) -> u16 {
        menu.pages[0].buttons[0].rect.y
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_menu_fetched_ahead_is_shown_before_any_read() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
        f.start();
        assert_eq!(f.told().await, (true, None));
        f.asked().await;
        let language = f.harness.menu_language().await.map(str::to_owned);
        assert_eq!(*lock(&f.link.languages), [language]);
        f.link.gate.add_permits(1);
        f.ended().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Fetched)));
        let menu = f.menu().await;
        assert_eq!(menu.status, OpticalMenuStatus::Available);
        assert_eq!(menu.origin, Some(OpticalMenuOrigin::LibraryFetch));
        assert_eq!(button_y(&menu), 5);
        // Nothing of it counts as a file of the read.
        let folder = f.harness.import_folder();
        assert!(!folder.join(TREE_FOLDER).join(MENU_CLIP).exists());
        let refused = f
            .harness
            .app
            .optical_menu_fetch(&stranger(), IMPORT_ID)
            .await;
        assert!(refused.is_err());
    }

    /// A DVD whose six episodes are one title: its menu, fetched before any
    /// read, splits the title where its buttons lead, for a series only.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_dvds_menu_fetched_ahead_lists_its_episodes_before_any_read() {
        use crate::media::disc_pieces::tests::six_episodes;
        use crate::optical::suggestions::tests::for_series;
        let mut disc = crate::optical::dvd_fixture::dvd_files(&[six_episodes()]);
        add_dvd_menu(&mut disc);
        let buttons = [1, 6, 11, 16, 21, 26]
            .into_iter()
            .zip(0_u16..)
            .map(|(chapter, row)| DrawnButton {
                area: area(10, 5 + 8 * row, 30, 6),
                ..button(
                    0,
                    &[DrawnTarget {
                        chapter: Some(chapter),
                        ..DrawnTarget::new(DrawnTargetKind::Chapter, Some(1))
                    }],
                )
            })
            .collect();
        let facts = facts(
            MenuPagesKind::Dvd,
            MenuPagesSource::FetchedAhead,
            vec![page(buttons)],
        );
        let f = fixture(&disc, true, Ok(sent(&facts, &[])));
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

    /// The read's own pages: the same ones only say so, others replace them.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn what_a_read_brings_is_kept_over_what_was_fetched_ahead() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        f.fetch().await;
        let before = f.menu().await;
        f.harness.set_phase(OpticalReadPhase::Reading);
        f.read_brings(menu_at(0, MenuPagesSource::FinishedRead))
            .await;
        let same = f.menu().await;
        assert_eq!(same.origin, Some(OpticalMenuOrigin::FullRead));
        assert_eq!(same.pages, before.pages);
        f.read_brings(menu_at(1, MenuPagesSource::FinishedRead))
            .await;
        assert_eq!(button_y(&f.menu().await), 25);
        // A fetch that ends after it changes nothing.
        f.harness.set_phase(OpticalReadPhase::Ready);
        f.fetch().await;
        let after = f.menu().await;
        assert_eq!(after.origin, Some(OpticalMenuOrigin::FullRead));
        assert_eq!(button_y(&after), 25);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn an_ended_import_keeps_nothing_a_read_brings() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        if let Some(row) = f.harness.imports.row.lock().unwrap().as_mut() {
            row.state = OpticalImportState::Cancelled;
        }
        f.read_brings(menu_at(0, MenuPagesSource::FinishedRead))
            .await;
        assert!(!f.harness.import_folder().join("previews").exists());
    }

    /// Pages asked for in another language are asked for again once, where
    /// the disc is still in its drive, and stay until others come.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_menu_in_another_language_is_asked_for_again_while_the_disc_is_there() {
        let f = fixture(&menu_disc(), true, Ok(ahead(1)));
        let now = f.harness.menu_language().await;
        let other = if now == Some("fr") { "de" } else { "fr" };
        f.harness
            .app
            .keep_optical_menu_brought(IMPORT_ID, Some(other), ahead(0))
            .await;
        // The read has the drive.
        f.harness.set_phase(OpticalReadPhase::Reading);
        assert_eq!(button_y(&f.menu().await), 5);
        f.ended().await;
        assert_eq!(f.requests(), 0);

        f.harness.set_phase(OpticalReadPhase::Ready);
        assert_eq!(button_y(&f.menu().await), 5);
        f.asked().await;
        assert_eq!(*lock(&f.link.languages), [now.map(str::to_owned)]);
        *lock(&f.link.answer) = Err(OpticalMenuFetch::OpenFailed.into());
        f.link.gate.add_permits(1);
        f.ended().await;
        // It stays, and is not asked for with every look at it.
        assert_eq!(button_y(&f.menu().await), 5);
        f.ended().await;
        assert_eq!(f.requests(), 1);

        *lock(&f.link.answer) = Ok(ahead(1));
        f.fetch().await;
        let menu = f.menu().await;
        assert_eq!(button_y(&menu), 25);
        assert_eq!(menu.asked_language.as_deref(), now);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn how_a_fetch_ended_is_kept_and_no_menu_is_shown() {
        for outcome in [
            OpticalMenuFetch::NoRegistration,
            OpticalMenuFetch::LibraryMissing,
            OpticalMenuFetch::LibraryNotLoaded,
            OpticalMenuFetch::OpenFailed,
            OpticalMenuFetch::Scrambled,
            OpticalMenuFetch::HelperFailed,
            OpticalMenuFetch::Stalled,
        ] {
            let f = fixture(&menu_disc(), true, Err(outcome.into()));
            f.fetch().await;
            assert_eq!(f.told().await, (false, Some(outcome)));
            assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
        }
    }

    /// The room a worker's scratch lacks is told beside the end it goes with,
    /// and no longer once another fetch ended.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn why_a_fetch_ended_is_told_until_another_ends() {
        let cause = OpticalReadCause {
            expected_bytes: Some(900),
            actual_bytes: Some(30),
            ..OpticalReadCause::new(scryer_domain::OpticalReadCauseKind::MenuClipsFailed)
        };
        let state = OpticalMenuPagesState::Failed(OpticalMenuPagesFault::Other);
        let f = fixture(
            &menu_disc(),
            true,
            Err(MenuFetchEnd {
                outcome: OpticalMenuFetch::NoRoom,
                state: Some(state.clone()),
                cause: Some(Box::new(cause.clone())),
            }),
        );
        f.fetch().await;
        let told = f.status().await;
        assert_eq!(
            (told.outcome, told.cause.as_ref()),
            (Some(OpticalMenuFetch::NoRoom), Some(&cause))
        );
        let menu = f.menu().await;
        assert_eq!(menu.pages_state, Some(state));
        // It stays with the menu, whatever becomes of what the process holds.
        assert_eq!(menu.pages_cause, told.cause);

        *lock(&f.link.answer) = Err(OpticalMenuFetch::NoRoom.into());
        f.fetch().await;
        let told = f.status().await;
        assert_eq!(
            (told.outcome, told.cause),
            (Some(OpticalMenuFetch::NoRoom), None)
        );
    }

    /// How far a protected menu's read has come is told while its fetch
    /// runs, and announced when it is news. What another worker says, or of
    /// another job, is not of it.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_running_fetch_tells_how_far_a_protected_menu_is_read() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        let Harness { app, .. } = &f.harness;
        let mut changes = app
            .runtime
            .events
            .optical_import_changed_broadcast
            .subscribe();
        f.start();
        f.asked().await;
        let job = lock(&f.link.job).clone();
        let at = |read| {
            let phase = MenuFetchPhase::ReadingProtectedMenu;
            Some(MenuFetchProgress::new(phase, read, 100))
        };
        app.optical_menu_fetch_progress("other", &job, at(10)).await;
        app.optical_menu_fetch_progress("worker", "other", at(10))
            .await;
        assert_eq!(f.status().await.progress, None);
        assert!(changes.try_recv().is_err());
        // All of it read, or a word of anything else, ends the phase at once:
        // the fetch goes on, and that is told once.
        for (said, told) in [
            (at(0), at(0)),
            (at(40), at(40)),
            (at(100), None),
            (at(60), at(60)),
            (None, None),
        ] {
            app.optical_menu_fetch_progress("worker", &job, said).await;
            let status = f.status().await;
            assert_eq!((status.running, status.progress), (true, told));
            assert_eq!(changes.try_recv().unwrap().id, IMPORT_ID);
        }
        for over in [at(100), None] {
            app.optical_menu_fetch_progress("worker", &job, over).await;
            assert!(changes.try_recv().is_err());
        }
        f.link.gate.add_permits(1);
        f.ended().await;
        app.optical_menu_fetch_progress("worker", &job, at(40))
            .await;
        let told = f.status().await;
        assert_eq!((told.running, told.progress), (false, None));
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_worker_that_sends_no_pages_is_not_asked() {
        let f = fixture(&menu_disc(), false, Ok(ahead(0)));
        f.start();
        f.ended().await;
        assert_eq!(
            f.told().await,
            (false, Some(OpticalMenuFetch::NotSupported))
        );
        assert_eq!(f.requests(), 0);
    }

    /// A worker whose ffmpeg does no disc and menu work is not asked, and
    /// the operator is told why rather than that it is an old worker.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_worker_with_an_outside_ffmpeg_is_not_asked() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        f.link.outside_ffmpeg.store(true, Ordering::SeqCst);
        f.start();
        f.ended().await;
        assert_eq!(
            f.told().await,
            (false, Some(OpticalMenuFetch::WorkerFfmpegUnsupported))
        );
        assert_eq!(f.requests(), 0);
    }

    /// A worker paused on its machine takes nothing new: it is not asked, and
    /// the fetch ends as one whose drive is in use.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_paused_worker_is_not_asked() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        f.link.paused.store(true, Ordering::SeqCst);
        f.start();
        f.ended().await;
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::DriveBusy)));
        assert_eq!(f.requests(), 0);
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_disc_of_no_known_kind_is_not_asked_for() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        if let Some(row) = f.harness.imports.row.lock().unwrap().as_mut() {
            row.disc_type = None;
        }
        f.start();
        f.ended().await;
        assert_eq!(f.told().await, (false, None));
        assert_eq!(f.requests(), 0);
    }

    /// A Java menu's pages come as any menu's do, all of them or what there
    /// was when its run was cut short.
    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn the_pages_of_a_java_menu_are_its_menu() {
        for state in [
            OpticalMenuPagesState::Complete,
            OpticalMenuPagesState::Partial(OpticalMenuPagesPartial::WalkScreens),
            OpticalMenuPagesState::Unknown("MENU_PAGES_LATER".into()),
        ] {
            let facts = MenuPagesFacts {
                state: state.clone(),
                ..facts(
                    MenuPagesKind::Java,
                    MenuPagesSource::FetchedAhead,
                    vec![page(vec![button(0, &[play(10)])])],
                )
            };
            let f = fixture(&java_disc(), true, Ok(sent(&facts, &[])));
            // Nothing is said of the menu before its worker told of it.
            assert_eq!(f.menu().await.status, OpticalMenuStatus::NotReady);
            f.fetch().await;
            assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Fetched)));
            let menu = f.menu().await;
            assert_eq!(menu.status, OpticalMenuStatus::Available);
            assert_eq!(menu.pages_state, Some(state));
            assert_eq!(menu.titles[0].title_id, "00010");
        }
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn why_a_menu_has_no_pages_is_kept() {
        let unsupported = OpticalMenuPagesFault::CodeUnsupported;
        let cut_short = OpticalMenuPagesPartial::DrawingDeadline;
        for (disc, state, told, status) in [
            (
                java_disc(),
                OpticalMenuPagesState::Failed(unsupported),
                OpticalMenuFetch::Undrawable,
                OpticalMenuStatus::Java,
            ),
            (
                menu_disc(),
                OpticalMenuPagesState::Partial(cut_short),
                OpticalMenuFetch::Undrawable,
                OpticalMenuStatus::NotReady,
            ),
            (
                menu_disc(),
                OpticalMenuPagesState::Failed(OpticalMenuPagesFault::NoMenu),
                OpticalMenuFetch::NoMenu,
                OpticalMenuStatus::None,
            ),
        ] {
            let answer = FetchedMenu {
                state: Some(state.clone()),
                pages: None,
                cause: None,
            };
            let f = fixture(&disc, true, Ok(answer));
            f.fetch().await;
            assert_eq!(f.told().await, (false, Some(told)));
            let menu = f.menu().await;
            assert_eq!((menu.status, menu.pages_state), (status, Some(state)));
            assert!(menu.pages.is_empty());
        }
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn pages_that_cannot_be_read_leave_the_menu_as_it_was() {
        let mut damaged = ahead(0);
        let pages = damaged.pages.as_mut().unwrap();
        pages.truncate(pages.len() - 1);
        let untrue = FetchedMenu {
            state: Some(OpticalMenuPagesState::Failed(OpticalMenuPagesFault::NoPage)),
            ..ahead(0)
        };
        for answer in [damaged, untrue] {
            let f = fixture(&menu_disc(), true, Ok(answer));
            f.fetch().await;
            assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::Undrawable)));
            let menu = f.menu().await;
            assert_eq!(
                (menu.status, menu.pages_state),
                (OpticalMenuStatus::NotReady, None)
            );
        }
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_fetch_gives_its_drive_to_whatever_needs_it() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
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

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_fetch_that_finds_a_read_begun_leaves_the_drive() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        let row = f.harness.imports.row.lock().unwrap().clone().unwrap();
        f.harness.set_phase(OpticalReadPhase::Queued);
        f.harness.app.fetch_optical_menu_ahead(row, 7);
        f.ended().await;
        assert_eq!(f.requests(), 0);
        assert_eq!(f.told().await, (false, Some(OpticalMenuFetch::DriveNeeded)));
    }

    #[cfg_attr(unit_test_group = "8", tokio::test)]
    async fn a_cancelled_import_ends_its_fetch_and_keeps_nothing() {
        let f = fixture(&menu_disc(), true, Ok(ahead(0)));
        f.start();
        f.asked().await;
        if let Some(row) = f.harness.imports.row.lock().unwrap().as_mut() {
            row.state = OpticalImportState::Cancelled;
        }
        f.link.gate.add_permits(1);
        f.ended().await;
        assert_eq!(f.told().await, (false, None));
        assert!(!f.harness.import_folder().join("previews").exists());
    }
}
