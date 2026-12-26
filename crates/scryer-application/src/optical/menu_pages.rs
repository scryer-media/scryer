//! A disc's menu as the worker that drew it sent it, whatever kind it is.
//!
//! Scryer draws no menu. The worker that has the disc reads the menu, or runs
//! it when it is a Java program, draws its pages, reads what is on its
//! buttons and sends one finished package
//! ([`scryer_transcode_link::menu_pages`]): from the menu's files fetched
//! ahead of the disc's read ([`super::early_menu`]), from a read in progress
//! or from the finished read. Here every such package becomes the import's
//! one menu ([`super::menu`]). `receiving::weigh` decides alone whether one
//! that arrives takes the place of the one that is kept.
//!
//! What a click assigns is decided here too. For a Blu-ray's or a DVD's own
//! menu the package carries what the disc's commands name, which
//! [`super::menu_targets`] resolves. For a Java menu it says what played after
//! each item was chosen (`receiving::java_targets`). Where that leaves a doubt
//! the button is shown and assigns nothing.

pub use scryer_transcode_link::menu_pages::{
    MenuPagesFault as OpticalMenuPagesFault, MenuPagesPartial as OpticalMenuPagesPartial,
    MenuPagesState as OpticalMenuPagesState,
};

#[cfg(feature = "runtime-media-analysis")]
pub(crate) mod receiving {
    use std::collections::{HashMap, HashSet};
    use std::path::Path;

    use scryer_media_types::{DiscMetadata, MenuTarget, MenuTargetKind};
    use scryer_transcode_command::menu_text::MenuArea;
    use scryer_transcode_link::menu_pages::{
        self, DependsOn, DrawnButton, DrawnPage, DrawnPicture, DrawnTarget, DrawnTargetKind,
        MAX_PICTURES_BYTES, MenuPages, MenuPagesKind, MenuPagesSource, PageAspect, PageBackground,
        ReadingPlace, ReadingResult, WideFit,
    };

    use super::*;
    use crate::optical::early_menu::FetchedMenu;
    use crate::optical::folder;
    use crate::optical::menu::{
        self, MENU_CACHE_BYTES, OpticalDiscMenu, OpticalMenuAspect, OpticalMenuBackground,
        OpticalMenuButton, OpticalMenuButtonState, OpticalMenuDependsOn, OpticalMenuEdge,
        OpticalMenuOrigin, OpticalMenuPage, OpticalMenuPicture, OpticalMenuPictureFile,
        OpticalMenuRect, OpticalMenuStatus, OpticalMenuTarget, OpticalMenuTargetKind,
        OpticalMenuTextRead, OpticalMenuWideFit, PREVIEWS_FOLDER, picture_file_name, reading,
    };
    use crate::optical::menu_painted::{OpticalMenuWordsPlace, OpticalPaintedWords};
    use crate::optical::menu_targets::{MenuDisc, ResolvedMenuTarget, resolve_button_targets};
    use crate::optical::previews::OpticalPreviews;
    use crate::optical::refusal::OpticalReason;

    // Each picture is one file however often it is shown, so what a package
    // may hold bounds what is written.
    const _: () = assert!(MAX_PICTURES_BYTES <= MENU_CACHE_BYTES);

    /// What became of a menu that arrived.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Kept {
        /// It is the import's menu now, or how its work ended is.
        Taken,
        /// The menu kept before stays.
        AsBefore,
    }

    /// What is done with a menu that arrived.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum Weighed {
        /// It takes the place of what is kept.
        Take,
        /// It is the one that is kept, now from a later source: only that is
        /// noted.
        Confirm,
        /// What is kept stays.
        Leave,
    }

    fn origin_of(source: MenuPagesSource) -> OpticalMenuOrigin {
        match source {
            // One this build does not know is not taken for the read's.
            MenuPagesSource::FetchedAhead | MenuPagesSource::Unknown => {
                OpticalMenuOrigin::LibraryFetch
            }
            MenuPagesSource::ReadInProgress => OpticalMenuOrigin::PartialRead,
            MenuPagesSource::FinishedRead => OpticalMenuOrigin::FullRead,
        }
    }

    /// How late in the disc's import an origin is.
    fn lateness(origin: Option<OpticalMenuOrigin>) -> u8 {
        match origin {
            None => 0,
            Some(OpticalMenuOrigin::LibraryFetch) => 1,
            Some(OpticalMenuOrigin::PartialRead) => 2,
            Some(OpticalMenuOrigin::FullRead) => 3,
        }
    }

    /// How whole a menu with pages is: whether all of it came, then how few
    /// pages lack their frame, then how many pages there are.
    fn wholeness(menu: &OpticalDiscMenu) -> (bool, std::cmp::Reverse<usize>, usize) {
        let lacking = menu
            .pages
            .iter()
            .filter(|page| page.background == OpticalMenuBackground::Missing)
            .count();
        (
            menu.pages_state == Some(OpticalMenuPagesState::Complete),
            std::cmp::Reverse(lacking),
            menu.pages.len(),
        )
    }

    /// What is done with `came`, a menu that arrived, beside `before`, the
    /// one that is kept. In order:
    ///
    /// - Pages replace a menu without any, and never the other way round. Of
    ///   two failures the later one is told.
    /// - Pages asked for in another menu language replace the kept ones.
    /// - The same menu, by its hash and the language it is drawn in, replaces
    ///   the kept one only when it is more whole. Otherwise a later source is
    ///   noted, and nothing else is written.
    /// - Another menu replaces the kept one when it is from a later source,
    ///   or from the same one and no less whole.
    pub(super) fn weigh(before: Option<&OpticalDiscMenu>, came: &OpticalDiscMenu) -> Weighed {
        let Some(before) = before.filter(|before| !before.pages.is_empty()) else {
            return Weighed::Take;
        };
        if came.pages.is_empty() {
            return Weighed::Leave;
        }
        if came.asked_language != before.asked_language {
            return Weighed::Take;
        }
        let (late, was_late) = (lateness(came.origin), lateness(before.origin));
        if came.menu_hash == before.menu_hash && came.language == before.language {
            return if wholeness(came) > wholeness(before) {
                Weighed::Take
            } else if late > was_late {
                Weighed::Confirm
            } else {
                Weighed::Leave
            };
        }
        if late > was_late || (late == was_late && wholeness(came) >= wholeness(before)) {
            Weighed::Take
        } else {
            Weighed::Leave
        }
    }

    /// Weigh what a worker brought of the import's menu, asked for in the
    /// menu language `asked`, against the one that is kept, and keep it when
    /// it is to be: each picture as it came, then the index that lists them,
    /// after which the pictures only the menu before listed are removed by
    /// their names. A picture is named by its content, so until the index is
    /// written the menu before is whole. Refused when the package is not one,
    /// or does not say what its worker's report did. The caller holds the
    /// import's folder lock.
    pub(crate) fn keep_blocking(
        previews: &OpticalPreviews,
        scratch: &Path,
        id: &str,
        asked: Option<&str>,
        fetched: FetchedMenu,
    ) -> Result<Kept, OpticalReason> {
        let FetchedMenu {
            state,
            pages,
            cause,
        } = fetched;
        let came = match &pages {
            // Checks every bound and digest before anything is used.
            Some(frame) => Some(
                menu_pages::decode(frame)
                    .ok()
                    .filter(|came| {
                        state
                            .as_ref()
                            .is_none_or(|state| came.facts.state == *state)
                    })
                    .ok_or(OpticalReason::ReadIncomplete)?,
            ),
            None => None,
        };
        // An index that cannot be read lists nothing worth keeping.
        let before = menu::cached_menu_blocking(previews, scratch, id)
            .ok()
            .flatten();
        let mut menu = match (&came, state) {
            (Some(came), _) => {
                let disc = reading::navigation_disc_blocking(scratch, id);
                let (menu, unplaced) = menu_of(came, &disc).ok_or(OpticalReason::ReadIncomplete)?;
                if unplaced > 0 {
                    tracing::info!(
                        optical_import_id = id,
                        unplaced,
                        "items of a menu are not shown: their place on the page is not known"
                    );
                }
                menu
            }
            (None, Some(state)) if state != OpticalMenuPagesState::Complete => OpticalDiscMenu {
                status: match state {
                    OpticalMenuPagesState::Failed(fault) => pageless_status(fault),
                    OpticalMenuPagesState::Complete
                    | OpticalMenuPagesState::Partial(_)
                    | OpticalMenuPagesState::Unknown(_) => OpticalMenuStatus::NotReady,
                },
                pages_cause: cause
                    .filter(|_| matches!(state, OpticalMenuPagesState::Failed(_)))
                    .map(|cause| *cause),
                pages_state: Some(state),
                ..OpticalDiscMenu::of(OpticalMenuStatus::NotReady)
            },
            (None, _) => return Err(OpticalReason::ReadIncomplete),
        };
        menu.asked_language = asked.map(str::to_owned);
        match (weigh(before.as_deref(), &menu), &before) {
            (Weighed::Leave, _) => return Ok(Kept::AsBefore),
            (Weighed::Confirm, Some(before)) => {
                let noted = OpticalDiscMenu {
                    origin: menu.origin,
                    ..OpticalDiscMenu::clone(before)
                };
                menu::write_index_blocking(previews, scratch, id, noted)?;
                return Ok(Kept::AsBefore);
            }
            (Weighed::Take | Weighed::Confirm, _) => {}
        }
        let import = folder::import_folder(scratch, id).ok_or(OpticalReason::ImportNotFound)?;
        let menus = menu::menu_folder(scratch, id).ok_or(OpticalReason::ImportNotFound)?;
        menu::ensure_folder_blocking(&import.join(PREVIEWS_FOLDER))?;
        menu::ensure_folder_blocking(&menus)?;
        let held: HashSet<String> = before
            .iter()
            .flat_map(|before| before.pictures().map(picture_file_name))
            .collect();
        let sent: HashMap<[u8; 32], &DrawnPicture> = came
            .iter()
            .flat_map(|came| &came.pictures)
            .map(|picture| (picture.blake3, picture))
            .collect();
        let disk = scryer_disk::Disk::process();
        let mut listed = HashSet::new();
        for picture in menu.pictures() {
            let OpticalMenuPictureFile::Webp { blake3 } = picture.file;
            let name = picture_file_name(picture);
            if !listed.insert(name.clone()) || held.contains(&name) {
                continue;
            }
            let sent = sent.get(&blake3).ok_or(OpticalReason::ReadIncomplete)?;
            disk.write_durable_blocking(
                &menus.join(name),
                &sent.bytes,
                scryer_disk::Replace::Allowed,
                scryer_disk::Access::OwnerOnly,
            )
            .map_err(|_| OpticalReason::ReadIncomplete)?;
        }
        menu::write_index_blocking(previews, scratch, id, menu)?;
        for name in held.difference(&listed) {
            match disk.remove_blocking(&menus.join(name), scryer_disk::Remove::File) {
                Ok(_) => {}
                Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {}
                Err(error) => {
                    tracing::warn!(optical_import_id = id, file = %name, reason = error.reason(), "could not remove a menu picture no longer listed");
                }
            }
        }
        Ok(Kept::Taken)
    }

    /// What a worker's reason for sending no page says of the menu: that the
    /// disc has none, that it runs a Java program, or neither.
    fn pageless_status(fault: OpticalMenuPagesFault) -> OpticalMenuStatus {
        match fault {
            OpticalMenuPagesFault::NoMenu => OpticalMenuStatus::None,
            OpticalMenuPagesFault::CodeMalformed
            | OpticalMenuPagesFault::CodeUnsupported
            | OpticalMenuPagesFault::ProgramEnded => OpticalMenuStatus::Java,
            OpticalMenuPagesFault::FileMissing
            | OpticalMenuPagesFault::FileUnreadable
            | OpticalMenuPagesFault::Scrambled
            | OpticalMenuPagesFault::FileMalformed
            | OpticalMenuPagesFault::MenuMalformed
            | OpticalMenuPagesFault::LimitReached
            | OpticalMenuPagesFault::NoJavaTitle
            | OpticalMenuPagesFault::NoPage
            | OpticalMenuPagesFault::Other => OpticalMenuStatus::NotReady,
        }
    }

    /// The menu `came` is on the disc `disc`, and how many of its items have
    /// no place on their page and so no button. `None` when a page that is
    /// not a Java menu's has no id: its buttons' pages could not be told.
    pub(super) fn menu_of(
        came: &MenuPages,
        disc: &DiscMetadata,
    ) -> Option<(OpticalDiscMenu, usize)> {
        let facts = &came.facts;
        let disc = MenuDisc::new(disc);
        let mut unplaced = 0;
        let mut pages: Vec<OpticalMenuPage> = match facts.kind {
            MenuPagesKind::Java => (0_u32..)
                .zip(&facts.pages)
                .map(|(number, page)| {
                    unplaced += page
                        .buttons
                        .iter()
                        .filter(|item| item.area.is_none())
                        .count();
                    java_page(number, page, came, &disc)
                })
                .collect(),
            MenuPagesKind::Hdmv | MenuPagesKind::Dvd => {
                let ids: Vec<u8> = facts
                    .pages
                    .iter()
                    .map(|page| page.id)
                    .collect::<Option<_>>()?;
                let around = Around {
                    disc: &disc,
                    title_pages: reading::title_pages(&facts.pages),
                    // A playlist with only a pop-up menu is a title, and
                    // counts in a run.
                    menu_playlists: facts
                        .pages
                        .iter()
                        .filter(|page| !page.pop_up)
                        .filter_map(|page| page.playlist)
                        .collect(),
                    page_ids: ids,
                };
                (0_u32..)
                    .zip(&facts.pages)
                    .map(|(number, page)| commanded_page(number, page, came, &around))
                    .collect()
            }
            // The frame's own check refuses one.
            MenuPagesKind::Unknown => return None,
        };
        reading::pass_on(&mut pages);
        let menu = OpticalDiscMenu {
            titles: menu::title_buttons(&pages),
            pages,
            language: facts.language.map(|language| language.to_string()),
            text: Some(text_read(&facts.pages)),
            origin: Some(origin_of(facts.source)),
            menu_hash: Some(
                blake3::Hash::from_bytes(facts.menu_hash)
                    .to_hex()
                    .to_string(),
            ),
            pages_state: Some(facts.state.clone()),
            ..OpticalDiscMenu::of(OpticalMenuStatus::Available)
        };
        Some((menu, unplaced))
    }

    /// How the worker's reading of the buttons went. A button with nothing to
    /// read, or whose text the program wrote itself, says nothing of it.
    pub(super) fn text_read(pages: &[DrawnPage]) -> OpticalMenuTextRead {
        let (mut read, mut failed, mut left) = (false, false, false);
        for button in pages.iter().flat_map(|page| &page.buttons) {
            for reading in &button.readings {
                match reading.result {
                    ReadingResult::Read { .. } | ReadingResult::Nothing => read = true,
                    ReadingResult::Failed | ReadingResult::Unknown => failed = true,
                    ReadingResult::NotAttempted => left |= button.written.is_none(),
                }
            }
        }
        match (read, failed, left) {
            (true, _, _) | (false, false, false) => OpticalMenuTextRead::Read,
            (false, true, _) => OpticalMenuTextRead::Failed,
            (false, false, true) => OpticalMenuTextRead::NotAttempted,
        }
    }

    /// What the buttons of a Blu-ray's or a DVD's own menu resolve against.
    struct Around<'a> {
        disc: &'a MenuDisc<'a>,
        page_ids: Vec<u8>,
        title_pages: Vec<(u32, u32)>,
        menu_playlists: Vec<u32>,
    }

    /// A page of a menu whose buttons are commands the disc names.
    fn commanded_page(
        number: u32,
        page: &DrawnPage,
        came: &MenuPages,
        around: &Around<'_>,
    ) -> OpticalMenuPage {
        let buttons = (0_u32..)
            .zip(&page.buttons)
            .map(|(at, button)| OpticalMenuButton {
                targets: commanded_targets(button, around),
                ..button_of(number, at, button, came)
            })
            .collect();
        page_of(number, page, came, buttons)
    }

    /// Where a button's commands lead, by the names the disc has for it. One
    /// of a kind this build does not know leaves all of it open, and so does
    /// a button whose outcome the worker could not settle.
    fn commanded_targets(button: &DrawnButton, around: &Around<'_>) -> Vec<OpticalMenuTarget> {
        let targets = &button.targets;
        let open = button.depends_on.is_some();
        let Some(named) = targets
            .iter()
            .map(|target| {
                let named = named(target)?;
                Some(MenuTarget {
                    computed: named.computed || open,
                    ..named
                })
            })
            .collect::<Option<Vec<MenuTarget>>>()
        else {
            return vec![unknown_target()];
        };
        resolve_button_targets(
            &named,
            around.disc,
            &around.page_ids,
            &around.title_pages,
            &around.menu_playlists,
        )
        .into_iter()
        .filter_map(|(at, run, resolved)| {
            let from = targets.get(at..)?;
            let in_turn = (0_u16..)
                .zip(from)
                .take_while(|(place, target)| target.sequence == Some(*place))
                .count();
            // A target that is in no run is one by itself.
            let selection = Selection::of(from.get(..in_turn.max(1))?);
            Some(selection.on(OpticalMenuTarget {
                by_running: from.first()?.by_running,
                ..reading::target_of(named.get(at)?, run, resolved)
            }))
        })
        .collect()
    }

    /// The streams and the angle a button newly selects on the way to what it
    /// plays.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    struct Selection {
        audio: Option<u16>,
        subtitle: Option<u16>,
        angle: Option<u16>,
    }

    impl Selection {
        /// What is selected once all of `plays` played in turn: a later one
        /// that selects nothing leaves what was selected before.
        fn of(plays: &[DrawnTarget]) -> Self {
            plays.iter().fold(Self::default(), |before, play| Self {
                audio: play.audio.or(before.audio),
                subtitle: play.subtitle.or(before.subtitle),
                angle: play.angle.or(before.angle),
            })
        }

        /// `target` with this selected on the way to it.
        fn on(self, target: OpticalMenuTarget) -> OpticalMenuTarget {
            OpticalMenuTarget {
                audio: self.audio,
                subtitle: self.subtitle,
                angle: self.angle,
                ..target
            }
        }
    }

    /// `target` as the resolver takes it; `None` for a kind this build does
    /// not know.
    fn named(target: &DrawnTarget) -> Option<MenuTarget> {
        let kind = match target.kind {
            DrawnTargetKind::Playlist => MenuTargetKind::Playlist,
            DrawnTargetKind::Title => MenuTargetKind::Title,
            DrawnTargetKind::Chapter => MenuTargetKind::Chapter,
            DrawnTargetKind::Page => MenuTargetKind::Page,
            DrawnTargetKind::Menu => MenuTargetKind::Menu,
            DrawnTargetKind::Object => MenuTargetKind::Object,
            DrawnTargetKind::Unknown => return None,
        };
        Some(MenuTarget {
            kind,
            number: target.number,
            item: target.item,
            mark: target.mark,
            chapter: target.chapter,
            title_set: target.title_set,
            audio: target.audio,
            subtitle: target.subtitle,
            computed: target.computed,
            title: target.title,
            sequence: target.sequence,
        })
    }

    /// Something a button leads to that cannot be told.
    fn unknown_target() -> OpticalMenuTarget {
        OpticalMenuTarget {
            kind: OpticalMenuTargetKind::Object,
            number: None,
            chapter: None,
            title_set: None,
            audio: None,
            subtitle: None,
            angle: None,
            computed: false,
            by_running: false,
            run: Vec::new(),
            resolved: ResolvedMenuTarget::Unresolved,
        }
    }

    fn rect_of(area: MenuArea) -> OpticalMenuRect {
        OpticalMenuRect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: area.height,
        }
    }

    /// The picture `sent` names, shown at `at`.
    fn picture_of(
        came: &MenuPages,
        sent: Option<u16>,
        page: u32,
        button: Option<u32>,
        state: OpticalMenuButtonState,
        at: OpticalMenuRect,
    ) -> Option<OpticalMenuPicture> {
        let blake3 = came.pictures.get(usize::from(sent?))?.blake3;
        Some(OpticalMenuPicture {
            page,
            button,
            state,
            at,
            file: OpticalMenuPictureFile::Webp { blake3 },
        })
    }

    /// The page `page` with its still and `buttons`.
    fn page_of(
        number: u32,
        page: &DrawnPage,
        came: &MenuPages,
        buttons: Vec<OpticalMenuButton>,
    ) -> OpticalMenuPage {
        let whole = OpticalMenuRect {
            x: 0,
            y: 0,
            width: page.width,
            height: page.height,
        };
        OpticalMenuPage {
            number,
            id: page
                .id
                .unwrap_or_else(|| u8::try_from(number).unwrap_or(u8::MAX)),
            playlist: page.playlist,
            menu_titles: page.titles.clone(),
            passes_on: page.passes_on(),
            width: page.width,
            height: page.height,
            aspect: page.aspect.and_then(aspect_of),
            wide_fit: page.wide_fit.and_then(wide_fit_of),
            background: match page.background {
                PageBackground::Included => OpticalMenuBackground::Included,
                PageBackground::Missing => OpticalMenuBackground::Missing,
                // Of one this build does not know nothing is claimed.
                PageBackground::None | PageBackground::Unknown => OpticalMenuBackground::None,
            },
            still: picture_of(
                came,
                page.still,
                number,
                None,
                OpticalMenuButtonState::Normal,
                whole,
            ),
            buttons,
            language: page.language.map(|language| language.to_string()),
        }
    }

    /// The shape `aspect` names; `None` for one this build does not know.
    fn aspect_of(aspect: PageAspect) -> Option<OpticalMenuAspect> {
        match aspect {
            PageAspect::Standard => Some(OpticalMenuAspect::Standard),
            PageAspect::Wide => Some(OpticalMenuAspect::Wide),
            PageAspect::Unknown => None,
        }
    }

    /// The way `fit` names; `None` for one this build does not know.
    fn wide_fit_of(fit: WideFit) -> Option<OpticalMenuWideFit> {
        match fit {
            WideFit::PanScanOrLetterbox => Some(OpticalMenuWideFit::PanScanOrLetterbox),
            WideFit::PanScan => Some(OpticalMenuWideFit::PanScan),
            WideFit::Letterbox => Some(OpticalMenuWideFit::Letterbox),
            WideFit::Neither => Some(OpticalMenuWideFit::Neither),
            WideFit::Unknown => None,
        }
    }

    fn depends_on_of(depends_on: DependsOn) -> OpticalMenuDependsOn {
        match depends_on {
            DependsOn::Resume => OpticalMenuDependsOn::Resume,
            DependsOn::Before => OpticalMenuDependsOn::Before,
            DependsOn::Random => OpticalMenuDependsOn::Random,
            DependsOn::Timer => OpticalMenuDependsOn::Timer,
            DependsOn::Selection => OpticalMenuDependsOn::Selection,
            DependsOn::Position => OpticalMenuDependsOn::Position,
            DependsOn::Unread => OpticalMenuDependsOn::Unread,
            DependsOn::Nowhere => OpticalMenuDependsOn::Nowhere,
            DependsOn::Limit => OpticalMenuDependsOn::Limit,
            DependsOn::Unknown => OpticalMenuDependsOn::Unknown,
        }
    }

    /// `button` with its pictures and what was read of it, leading nowhere
    /// yet. One the disc gives no place has an empty one: it is not shown,
    /// and where it leads still tells where its page does.
    fn button_of(
        page: u32,
        number: u32,
        button: &DrawnButton,
        came: &MenuPages,
    ) -> OpticalMenuButton {
        let at = rect_of(button.area.unwrap_or(MenuArea {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }));
        let read = |result: &ReadingResult| match result {
            ReadingResult::Read { text } => Some(text.clone()),
            ReadingResult::Nothing
            | ReadingResult::NotAttempted
            | ReadingResult::Failed
            | ReadingResult::Unknown => None,
        };
        let pictures = [
            (OpticalMenuButtonState::Normal, button.normal),
            (OpticalMenuButtonState::Selected, button.chosen),
        ];
        OpticalMenuButton {
            id: button
                .id
                .unwrap_or_else(|| u16::try_from(number).unwrap_or(u16::MAX)),
            auto_action: button.auto_action,
            pictures: pictures
                .into_iter()
                .filter_map(|(state, sent)| picture_of(came, sent, page, Some(number), state, at))
                .collect(),
            text: button
                .readings
                .iter()
                .filter(|reading| reading.place == ReadingPlace::Picture)
                .find_map(|reading| read(&reading.result)),
            painted: button
                .readings
                .iter()
                .filter_map(|reading| {
                    Some(OpticalPaintedWords {
                        place: painted_place(reading.place)?,
                        at: rect_of(reading.area?),
                        text: read(&reading.result),
                    })
                })
                .collect(),
            written: button.written.clone(),
            depends_on: button.depends_on.map(depends_on_of),
            ..plain_button(number, at)
        }
    }

    /// Where in the page's frame `place` is; `None` for the button's own
    /// picture, and for a place this build does not know.
    fn painted_place(place: ReadingPlace) -> Option<OpticalMenuWordsPlace> {
        Some(match place {
            ReadingPlace::Picture | ReadingPlace::Unknown => return None,
            ReadingPlace::OnButton => OpticalMenuWordsPlace::OnButton,
            ReadingPlace::Left => OpticalMenuWordsPlace::Left,
            ReadingPlace::LeftAndAbove => OpticalMenuWordsPlace::LeftAndAbove,
            ReadingPlace::LeftAndBelow => OpticalMenuWordsPlace::LeftAndBelow,
            ReadingPlace::Right => OpticalMenuWordsPlace::Right,
            ReadingPlace::RightAndAbove => OpticalMenuWordsPlace::RightAndAbove,
            ReadingPlace::RightAndBelow => OpticalMenuWordsPlace::RightAndBelow,
            ReadingPlace::Above => OpticalMenuWordsPlace::Above,
            ReadingPlace::Below => OpticalMenuWordsPlace::Below,
        })
    }

    /// A page of a Java menu.
    fn java_page(
        number: u32,
        page: &DrawnPage,
        came: &MenuPages,
        disc: &MenuDisc<'_>,
    ) -> OpticalMenuPage {
        let alone = Alone::of(page);
        let mut buttons: Vec<OpticalMenuButton> = (0_u32..)
            .zip(page.buttons.iter().filter(|item| item.area.is_some()))
            .map(|(at, item)| OpticalMenuButton {
                targets: java_targets(item, number, &alone, disc),
                ..button_of(number, at, item, came)
            })
            .collect();
        let whole = OpticalMenuRect {
            x: 0,
            y: 0,
            width: page.width,
            height: page.height,
        };
        let zones: Vec<OpticalMenuRect> = buttons.iter().map(|button| button.rect).collect();
        let links = [
            (OpticalMenuEdge::Left, page.links.left),
            (OpticalMenuEdge::Right, page.links.right),
            (OpticalMenuEdge::Top, page.links.top),
            (OpticalMenuEdge::Bottom, page.links.bottom),
        ];
        for (edge, to) in links {
            let Some(to) = to.map(u32::from).filter(|to| *to != number) else {
                continue;
            };
            let button = u32::try_from(buttons.len()).unwrap_or(u32::MAX);
            buttons.push(OpticalMenuButton {
                targets: vec![page_target(to)],
                edge: Some(edge),
                ..plain_button(button, edge_place(edge, whole, &zones))
            });
        }
        page_of(number, page, came, buttons)
    }

    fn plain_button(number: u32, rect: OpticalMenuRect) -> OpticalMenuButton {
        OpticalMenuButton {
            number,
            id: u16::try_from(number).unwrap_or(u16::MAX),
            auto_action: false,
            rect,
            pictures: Vec::new(),
            targets: Vec::new(),
            text: None,
            written: None,
            edge: None,
            depends_on: None,
            painted: Vec::new(),
        }
    }

    /// What an item is chosen for: what it plays without what the disc plays
    /// by itself, at its start or behind the menu, when anything else is
    /// left.
    fn run_of(item: &DrawnButton) -> Vec<DrawnTarget> {
        let own: Vec<DrawnTarget> = item
            .targets
            .iter()
            .filter(|play| !play.at_startup && !play.behind_menu)
            .copied()
            .collect();
        if own.is_empty() {
            item.targets.clone()
        } else {
            own
        }
    }

    /// The playlist a run is of, when it is of one alone.
    fn only_playlist(run: &[DrawnTarget]) -> Option<u32> {
        let playlist = |play: &DrawnTarget| match play.kind {
            DrawnTargetKind::Playlist => play.number,
            DrawnTargetKind::Title
            | DrawnTargetKind::Chapter
            | DrawnTargetKind::Page
            | DrawnTargetKind::Menu
            | DrawnTargetKind::Object
            | DrawnTargetKind::Unknown => None,
        };
        let first = playlist(run.first()?)?;
        run.iter()
            .all(|play| playlist(play) == Some(first))
            .then_some(first)
    }

    /// How many items of a page play each playlist and nothing else.
    #[derive(Default)]
    struct Alone {
        playlists: HashMap<u32, usize>,
        /// With the same streams and angle selected: one playlist with others
        /// is another choice.
        choices: HashMap<(u32, Selection), usize>,
    }

    impl Alone {
        fn of(page: &DrawnPage) -> Self {
            let mut alone = Self::default();
            for item in &page.buttons {
                let run = run_of(item);
                if let Some(playlist) = only_playlist(&run) {
                    *alone.playlists.entry(playlist).or_default() += 1;
                    let choice = (playlist, Selection::of(&run));
                    *alone.choices.entry(choice).or_default() += 1;
                }
            }
            alone
        }

        /// Whether another item of the page is the same choice as `item`,
        /// whose plays are `run`. The worker's word for it goes by the
        /// playlist alone, so it counts only where the page shows no other
        /// item of that playlist to compare with.
        fn repeats(&self, item: &DrawnButton, run: &[DrawnTarget]) -> bool {
            let Some(playlist) = only_playlist(run) else {
                return item.playlist_repeated;
            };
            let is_shared = |count: Option<&usize>| count.is_some_and(|count| *count > 1);
            is_shared(self.choices.get(&(playlist, Selection::of(run))))
                || (item.playlist_repeated && !is_shared(self.playlists.get(&playlist)))
        }
    }

    /// What a click on `item` of the page `page` of a Java menu assigns or
    /// opens. In order:
    ///
    /// - An item that leads to another page opens it, whatever plays on the
    ///   way, and assigns nothing.
    /// - An item whose playlist another item of the page plays alone too, with
    ///   the same streams and angle selected, assigns nothing: the page does
    ///   not say which of them is the title.
    /// - One play is resolved as any menu's button that plays a playlist, and
    ///   several as any menu's run: refused whole when the disc does not list
    ///   one of them.
    /// - Several plays that come down to one title, some of them from inside
    ///   it, are parts of the title and not the title: nothing is assigned.
    /// - Anything but a playlist is nothing such a menu can say.
    fn java_targets(
        item: &DrawnButton,
        page: u32,
        alone: &Alone,
        disc: &MenuDisc<'_>,
    ) -> Vec<OpticalMenuTarget> {
        if let Some(to) = item.page.map(u32::from).filter(|to| *to != page) {
            return vec![page_target(to)];
        }
        let run = run_of(item);
        if run
            .iter()
            .any(|play| play.kind != DrawnTargetKind::Playlist)
        {
            return vec![unknown_target()];
        }
        let repeated = alone.repeats(item, &run);
        let selection = Selection::of(&run);
        let in_turn = run.len() > 1;
        let targets: Vec<MenuTarget> = run
            .iter()
            .enumerate()
            .map(|(place, play)| MenuTarget {
                kind: MenuTargetKind::Playlist,
                number: play.number,
                item: play.item,
                mark: play.mark,
                computed: play.computed,
                sequence: in_turn.then(|| u16::try_from(place).unwrap_or(u16::MAX)),
                ..MenuTarget::default()
            })
            .collect();
        let from_inside = in_turn
            && run
                .iter()
                .any(|play| play.item.is_some() || play.mark.is_some());
        resolve_button_targets(&targets, disc, &[], &[], &[])
            .into_iter()
            .filter_map(|(at, playlists, resolved)| {
                let in_parts = from_inside
                    && matches!(
                        resolved,
                        ResolvedMenuTarget::Titles {
                            play_all: false,
                            ..
                        }
                    );
                let resolved = if repeated || in_parts {
                    ResolvedMenuTarget::Unresolved
                } else {
                    resolved
                };
                Some(selection.on(reading::target_of(targets.get(at)?, playlists, resolved)))
            })
            .collect()
    }

    fn page_target(page: u32) -> OpticalMenuTarget {
        OpticalMenuTarget {
            kind: OpticalMenuTargetKind::Page,
            number: Some(page),
            resolved: ResolvedMenuTarget::Page { page },
            ..unknown_target()
        }
    }

    /// Where the way to the page over an edge is shown: a strip at that edge,
    /// beside the page's items where there is room.
    fn edge_place(
        edge: OpticalMenuEdge,
        page: OpticalMenuRect,
        zones: &[OpticalMenuRect],
    ) -> OpticalMenuRect {
        const LAST_PLACE: u32 = 8;
        let (width, height) = (page.width, page.height);
        let short = (width.max(height) / 30).max(1);
        let long = (width.min(height) / 6).max(1);
        let at = |place: u32| {
            let along = |side: u16| {
                let free = u32::from(side.saturating_sub(long));
                u16::try_from(free * place / LAST_PLACE).unwrap_or(0)
            };
            let (x, y, wide, tall) = match edge {
                OpticalMenuEdge::Left => (0, along(height), short, long),
                OpticalMenuEdge::Right => (width.saturating_sub(short), along(height), short, long),
                OpticalMenuEdge::Top => (along(width), 0, long, short),
                OpticalMenuEdge::Bottom => {
                    (along(width), height.saturating_sub(short), long, short)
                }
            };
            OpticalMenuRect {
                x,
                y,
                width: wide.min(width),
                height: tall.min(height),
            }
        };
        let apart = |a: &OpticalMenuRect, b: &OpticalMenuRect| {
            let after = |from: u16, size: u16, to: u16| from.saturating_add(size) <= to;
            after(a.x, a.width, b.x)
                || after(b.x, b.width, a.x)
                || after(a.y, a.height, b.y)
                || after(b.y, b.height, a.y)
        };
        // The middle first.
        [4, 3, 5, 2, 6, 1, 7, 0, 8]
            .into_iter()
            .map(at)
            .find(|place| zones.iter().all(|zone| apart(zone, place)))
            .unwrap_or_else(|| at(LAST_PLACE / 2))
    }
}

#[cfg(all(test, feature = "runtime-media-analysis"))]
#[path = "menu_pages_tests.rs"]
pub(super) mod tests;
