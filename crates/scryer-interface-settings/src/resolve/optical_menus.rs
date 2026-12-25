use crate::optical_menus::*;
use scryer_application::optical::{
    OpticalDiscMenu, OpticalMenuButton, OpticalMenuButtonRef, OpticalMenuButtonState,
    OpticalMenuFetch, OpticalMenuOrigin, OpticalMenuPage, OpticalMenuPicture, OpticalMenuRect,
    OpticalMenuStatus, OpticalMenuTarget, OpticalMenuTargetKind, OpticalMenuTitleButtons,
    OpticalPreview, OpticalPreviewAvailability, OpticalPreviewRequest, OpticalPreviewState,
    OpticalTitlePreviewAvailability, ResolvedMenuTarget,
};

/// The route of one menu picture: a page's composite when `button` is
/// `None`, else that button's picture.

pub fn optical_menu_picture_path(
    import_id: &str,
    page: u32,
    button: Option<u32>,
    state: OpticalMenuButtonState,
) -> String {
    let state = state.as_str();
    match button {
        Some(button) => {
            format!("{OPTICAL_IMPORTS_PATH}/{import_id}/menu/{page}/buttons/{button}/{state}")
        }
        None => format!("{OPTICAL_IMPORTS_PATH}/{import_id}/menu/{page}/{state}"),
    }
}

impl From<OpticalPreviewAvailability> for OpticalPreviewAvailabilityValue {
    fn from(value: OpticalPreviewAvailability) -> Self {
        match value {
            OpticalPreviewAvailability::Available => Self::Available,
            OpticalPreviewAvailability::NotCopiedYet => Self::NotCopiedYet,
            OpticalPreviewAvailability::ReadFailed => Self::ReadFailed,
            OpticalPreviewAvailability::SelectedTitlesOnly => Self::SelectedTitlesOnly,
            OpticalPreviewAvailability::DiscOnWorker => Self::DiscOnWorker,
            OpticalPreviewAvailability::ImportEnded => Self::ImportEnded,
        }
    }
}

impl From<OpticalTitlePreviewAvailability> for OpticalTitlePreviewAvailabilityPayload {
    fn from(title: OpticalTitlePreviewAvailability) -> Self {
        Self {
            title_id: title.title_id,
            availability: title.availability.into(),
        }
    }
}

impl From<OpticalMenuStatus> for OpticalMenuStatusValue {
    fn from(value: OpticalMenuStatus) -> Self {
        match value {
            OpticalMenuStatus::Available => Self::Available,
            OpticalMenuStatus::Java => Self::Java,
            OpticalMenuStatus::None => Self::None,
            OpticalMenuStatus::Unreadable => Self::Unreadable,
            OpticalMenuStatus::NotReady => Self::NotReady,
        }
    }
}

impl From<OpticalMenuButtonState> for OpticalMenuButtonStateValue {
    fn from(value: OpticalMenuButtonState) -> Self {
        match value {
            OpticalMenuButtonState::Normal => Self::Normal,
            OpticalMenuButtonState::Selected => Self::Selected,
            OpticalMenuButtonState::Activated => Self::Activated,
        }
    }
}

impl From<OpticalMenuTargetKind> for OpticalMenuTargetKindValue {
    fn from(value: OpticalMenuTargetKind) -> Self {
        match value {
            OpticalMenuTargetKind::Playlist => Self::Playlist,
            OpticalMenuTargetKind::Title => Self::Title,
            OpticalMenuTargetKind::Page => Self::Page,
            OpticalMenuTargetKind::Object => Self::Object,
            OpticalMenuTargetKind::Chapter => Self::Chapter,
            OpticalMenuTargetKind::Menu => Self::Menu,
        }
    }
}

impl From<OpticalMenuRect> for OpticalMenuRectPayload {
    fn from(rect: OpticalMenuRect) -> Self {
        Self {
            x: rect.x.into(),
            y: rect.y.into(),
            width: rect.width.into(),
            height: rect.height.into(),
        }
    }
}

impl OpticalMenuPicturePayload {
    pub(crate) fn new(import_id: &str, version: Option<&str>, picture: OpticalMenuPicture) -> Self {
        Self {
            state: picture.state.into(),
            rect: picture.at.into(),
            url: {
                let path = optical_menu_picture_path(
                    import_id,
                    picture.page,
                    picture.button,
                    picture.state,
                );
                match version {
                    Some(version) => format!("{path}?v={version}"),
                    None => path,
                }
            },
        }
    }
}

impl From<ResolvedMenuTarget> for OpticalMenuResolvedTargetPayload {
    fn from(value: ResolvedMenuTarget) -> Self {
        let empty = |kind| Self {
            kind,
            title_ids: Vec::new(),
            chapter: None,
            page: None,
            play_all: false,
        };
        match value {
            ResolvedMenuTarget::Titles {
                title_ids,
                chapter,
                play_all,
            } => Self {
                kind: OpticalMenuResolvedKindValue::Titles,
                title_ids,
                chapter: chapter.map(int),
                page: None,
                play_all,
            },
            ResolvedMenuTarget::Page { page } => Self {
                page: Some(int(page)),
                ..empty(OpticalMenuResolvedKindValue::Page)
            },
            ResolvedMenuTarget::Menu => empty(OpticalMenuResolvedKindValue::Menu),
            ResolvedMenuTarget::Unresolved => empty(OpticalMenuResolvedKindValue::Unresolved),
        }
    }
}

impl From<OpticalMenuTarget> for OpticalMenuTargetPayload {
    fn from(target: OpticalMenuTarget) -> Self {
        Self {
            kind: target.kind.into(),
            number: target.number.map(int),
            chapter: target.chapter.map(int),
            title_set: target.title_set.map(i32::from),
            computed: target.computed,
            resolved: target.resolved.into(),
        }
    }
}

impl OpticalMenuButtonPayload {
    pub(crate) fn new(
        import_id: &str,
        version: Option<&str>,
        button: OpticalMenuButton,
        painted_area: Option<OpticalMenuRect>,
    ) -> Self {
        Self {
            number: int(button.number),
            auto_action: button.auto_action,
            rect: button.rect.into(),
            background_area: painted_area.map(Into::into),
            pictures: button
                .pictures
                .into_iter()
                .map(|picture| OpticalMenuPicturePayload::new(import_id, version, picture))
                .collect(),
            targets: button.targets.into_iter().map(Into::into).collect(),
        }
    }
}

impl OpticalMenuPagePayload {
    pub(crate) fn new(import_id: &str, version: Option<&str>, page: OpticalMenuPage) -> Self {
        let painted_areas = page.painted_areas();
        Self {
            number: int(page.number),
            passes_on: page.passes_on,
            width: page.width.into(),
            height: page.height.into(),
            has_background: page.background.is_some(),
            composites: page
                .composites
                .into_iter()
                .map(|picture| OpticalMenuPicturePayload::new(import_id, version, picture))
                .collect(),
            buttons: page
                .buttons
                .into_iter()
                .zip(painted_areas)
                .map(|(button, area)| {
                    OpticalMenuButtonPayload::new(import_id, version, button, area)
                })
                .collect(),
        }
    }
}

impl From<OpticalMenuButtonRef> for OpticalMenuButtonRefPayload {
    fn from(value: OpticalMenuButtonRef) -> Self {
        Self {
            page: int(value.page),
            button: int(value.button),
        }
    }
}

impl From<OpticalMenuTitleButtons> for OpticalMenuTitleButtonsPayload {
    fn from(value: OpticalMenuTitleButtons) -> Self {
        Self {
            title_id: value.title_id,
            buttons: value.buttons.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<OpticalMenuOrigin> for OpticalMenuOriginValue {
    fn from(value: OpticalMenuOrigin) -> Self {
        match value {
            OpticalMenuOrigin::LibraryFetch => Self::LibraryFetch,
            OpticalMenuOrigin::PartialRead => Self::PartialRead,
            OpticalMenuOrigin::FullRead => Self::FullRead,
        }
    }
}

impl From<OpticalMenuFetch> for OpticalMenuFetchValue {
    fn from(value: OpticalMenuFetch) -> Self {
        match value {
            OpticalMenuFetch::Fetched => Self::Fetched,
            OpticalMenuFetch::NoRegistration => Self::NoRegistration,
            OpticalMenuFetch::NotSupported => Self::NotSupported,
            OpticalMenuFetch::LibraryMissing => Self::LibraryMissing,
            OpticalMenuFetch::OpenFailed => Self::OpenFailed,
            OpticalMenuFetch::TimedOut => Self::TimedOut,
            OpticalMenuFetch::ClipNotFound => Self::ClipNotFound,
            OpticalMenuFetch::DecryptFailed => Self::DecryptFailed,
            OpticalMenuFetch::Scrambled => Self::Scrambled,
            OpticalMenuFetch::DiscUnreadable => Self::DiscUnreadable,
            OpticalMenuFetch::TooLarge => Self::TooLarge,
            OpticalMenuFetch::NoMenu => Self::NoMenu,
            OpticalMenuFetch::DriveBusy => Self::DriveBusy,
            OpticalMenuFetch::HelperFailed => Self::HelperFailed,
            OpticalMenuFetch::DriveNeeded => Self::DriveNeeded,
            OpticalMenuFetch::Undrawable => Self::Undrawable,
            OpticalMenuFetch::Failed => Self::Failed,
        }
    }
}

impl OpticalDiscMenuPayload {
    /// `menu` of the import, with whether it is fetched ahead of the read
    /// now and how the last such fetch ended.
    pub fn new(
        import_id: &str,
        menu: OpticalDiscMenu,
        (fetching_ahead, ahead_fetch): (bool, Option<OpticalMenuFetch>),
    ) -> Self {
        // A menu drawn again has pictures of its own at the same places.
        let version = menu.read_hash.as_deref().and_then(|hash| hash.get(..16));
        Self {
            origin: menu.origin.map(Into::into),
            fetching_ahead,
            ahead_fetch: ahead_fetch.map(Into::into),
            status: menu.status.into(),
            pages: menu
                .pages
                .into_iter()
                .map(|page| OpticalMenuPagePayload::new(import_id, version, page))
                .collect(),
            titles: menu.titles.into_iter().map(Into::into).collect(),
            language: menu.language,
        }
    }
}

impl From<OpticalPreviewState> for OpticalPreviewStateValue {
    fn from(value: OpticalPreviewState) -> Self {
        match value {
            OpticalPreviewState::Waiting => Self::Waiting,
            OpticalPreviewState::Running => Self::Running,
            OpticalPreviewState::Ready => Self::Ready,
            OpticalPreviewState::Failed => Self::Failed,
        }
    }
}

impl OpticalPreviewPayload {
    pub fn new(import_id: &str, preview: OpticalPreview) -> Self {
        let media_type = preview.request.media_type().to_owned();
        let (kind, page, title_id, start_ms) = match preview.request {
            OpticalPreviewRequest::Background { page } => (
                OpticalPreviewKindValue::Background,
                Some(int(page)),
                None,
                None,
            ),
            OpticalPreviewRequest::ChapterFrames { title_id } => (
                OpticalPreviewKindValue::ChapterFrames,
                None,
                Some(title_id),
                None,
            ),
            OpticalPreviewRequest::ScrubStrip { title_id } => (
                OpticalPreviewKindValue::ScrubStrip,
                None,
                Some(title_id),
                None,
            ),
            OpticalPreviewRequest::Clip { title_id, start_ms } => (
                OpticalPreviewKindValue::Clip,
                None,
                Some(title_id),
                Some(long(start_ms)),
            ),
        };
        let files = preview
            .files
            .iter()
            .enumerate()
            .map(|(index, size)| {
                let index = u32::try_from(index).unwrap_or(u32::MAX);
                OpticalPreviewFilePayload {
                    index: int(index),
                    size_bytes: long(*size),
                    url: optical_preview_file_path(import_id, preview.number, index),
                }
            })
            .collect();
        Self {
            number: int(preview.number),
            kind,
            page,
            title_id,
            start_ms,
            state: preview.state.into(),
            reason_code: preview
                .reason
                .as_ref()
                .map(|reason| reason.code().to_owned()),
            media_type,
            files,
        }
    }
}

impl From<OpticalPreviewRequestInput> for OpticalPreviewRequest {
    fn from(value: OpticalPreviewRequestInput) -> Self {
        match value {
            OpticalPreviewRequestInput::Background(input) => Self::Background { page: input.page },
            OpticalPreviewRequestInput::ChapterFrames(input) => Self::ChapterFrames {
                title_id: input.title_id,
            },
            OpticalPreviewRequestInput::ScrubStrip(input) => Self::ScrubStrip {
                title_id: input.title_id,
            },
            OpticalPreviewRequestInput::Clip(input) => Self::Clip {
                title_id: input.title_id,
                start_ms: u64::try_from(input.start_ms.0).unwrap_or(0),
            },
        }
    }
}

impl From<scryer_application::optical::OpticalPreviewTicket> for OpticalPreviewTicketPayload {
    fn from(value: scryer_application::optical::OpticalPreviewTicket) -> Self {
        Self {
            ticket: value.ticket,
            expires_at: value.expires_at,
        }
    }
}
