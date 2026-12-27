use std::collections::BTreeMap;

use crate::optical_menus::*;
use scryer_application::optical::early_menu::{MenuFetchPhase, MenuFetchProgress, MenuFetchStatus};
use scryer_application::optical::early_previews::{EarlyPreviewsStatus, title_of};
use scryer_application::optical::{
    OpticalDiscMenu, OpticalMenuAspect, OpticalMenuBackground, OpticalMenuButton,
    OpticalMenuButtonRef, OpticalMenuButtonState, OpticalMenuDependsOn, OpticalMenuEdge,
    OpticalMenuFetch, OpticalMenuOrigin, OpticalMenuPage, OpticalMenuPagesFault,
    OpticalMenuPagesPartial, OpticalMenuPagesState, OpticalMenuPicture, OpticalMenuPictureFile,
    OpticalMenuRect, OpticalMenuStatus, OpticalMenuTarget, OpticalMenuTargetKind,
    OpticalMenuTitleButtons, OpticalMenuWideFit, OpticalPreview, OpticalPreviewAvailability,
    OpticalPreviewRequest, OpticalPreviewState, OpticalTitlePreviewAvailability,
    ResolvedMenuTarget,
};
use scryer_domain::{OpticalEarlyPreviewFault, OpticalEarlyPreviews, OpticalEarlyPreviewsState};

/// The route of one menu picture: a page's still when `button` is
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

impl From<OpticalEarlyPreviewsState> for OpticalEarlyPreviewsStateValue {
    fn from(value: OpticalEarlyPreviewsState) -> Self {
        match value {
            OpticalEarlyPreviewsState::Complete => Self::Complete,
            OpticalEarlyPreviewsState::Partial => Self::Partial,
            OpticalEarlyPreviewsState::Failed => Self::Failed,
            OpticalEarlyPreviewsState::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalEarlyPreviewFault> for OpticalEarlyPreviewCauseValue {
    fn from(value: OpticalEarlyPreviewFault) -> Self {
        match value {
            OpticalEarlyPreviewFault::Stopped => Self::Stopped,
            OpticalEarlyPreviewFault::NotSupported => Self::NotSupported,
            OpticalEarlyPreviewFault::NoRegistration => Self::NoRegistration,
            OpticalEarlyPreviewFault::LibraryMissing => Self::LibraryMissing,
            OpticalEarlyPreviewFault::LibraryNotLoaded => Self::LibraryNotLoaded,
            OpticalEarlyPreviewFault::DiscNotOpened => Self::DiscNotOpened,
            OpticalEarlyPreviewFault::DiscUnreadable => Self::DiscUnreadable,
            OpticalEarlyPreviewFault::DiscChanged => Self::DiscChanged,
            OpticalEarlyPreviewFault::DriveBusy => Self::DriveBusy,
            OpticalEarlyPreviewFault::NoTitles => Self::NoTitles,
            OpticalEarlyPreviewFault::TitleLimit => Self::TitleLimit,
            OpticalEarlyPreviewFault::Scrambled => Self::Scrambled,
            OpticalEarlyPreviewFault::NoAccessPoint => Self::NoAccessPoint,
            OpticalEarlyPreviewFault::ClipNotFound => Self::ClipNotFound,
            OpticalEarlyPreviewFault::ClipUnreadable => Self::ClipUnreadable,
            OpticalEarlyPreviewFault::DecryptFailed => Self::DecryptFailed,
            OpticalEarlyPreviewFault::NotDecoded => Self::NotDecoded,
            OpticalEarlyPreviewFault::TooLarge => Self::TooLarge,
            OpticalEarlyPreviewFault::NoRoom => Self::NoRoom,
            OpticalEarlyPreviewFault::TimedOut => Self::TimedOut,
            OpticalEarlyPreviewFault::HelperFailed => Self::HelperFailed,
            OpticalEarlyPreviewFault::UploadFailed => Self::UploadFailed,
            OpticalEarlyPreviewFault::Unknown => Self::Unknown,
        }
    }
}

impl OpticalEarlyPreviewsPayload {
    pub fn new(import_id: &str, status: EarlyPreviewsStatus) -> Self {
        let OpticalEarlyPreviews { stills, end } = status.previews;
        let (state, cause, missing) = match end {
            Some(end) => (Some(end.state), end.cause, end.missing),
            None => (None, None, Vec::new()),
        };
        // By title, then part, which is how the disc's titles are numbered.
        let mut titles: BTreeMap<(u32, Option<u32>), OpticalTitleEarlyPreviewsPayload> =
            BTreeMap::new();
        if let Some(disc_type) = status.disc_type {
            let blank = |id| OpticalTitleEarlyPreviewsPayload {
                disc_title_id: title_of(id, disc_type).to_string(),
                stills: Vec::new(),
                missing: Vec::new(),
            };
            for still in stills {
                titles
                    .entry((still.id.title, still.id.part))
                    .or_insert_with(|| blank(still.id))
                    .stills
                    .push(OpticalEarlyStillPayload {
                        sample: int(still.id.sample),
                        at_ms: long(still.at_ms),
                        chapter: still.chapter.map(int),
                        url: optical_early_preview_path(import_id, still.id),
                        size_bytes: long(still.size_bytes),
                    });
            }
            for miss in missing {
                titles
                    .entry((miss.id.title, miss.id.part))
                    .or_insert_with(|| blank(miss.id))
                    .missing
                    .push(OpticalEarlyStillMissingPayload {
                        sample: int(miss.id.sample),
                        cause: miss.fault.into(),
                    });
            }
        }
        Self {
            running: status.running,
            state: state.map(Into::into),
            cause: cause.map(Into::into),
            titles: titles.into_values().collect(),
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
        }
    }
}

impl From<OpticalMenuBackground> for OpticalMenuBackgroundValue {
    fn from(value: OpticalMenuBackground) -> Self {
        match value {
            OpticalMenuBackground::Included => Self::Included,
            OpticalMenuBackground::Missing => Self::Missing,
            OpticalMenuBackground::None => Self::None,
        }
    }
}

impl From<OpticalMenuEdge> for OpticalMenuEdgeValue {
    fn from(value: OpticalMenuEdge) -> Self {
        match value {
            OpticalMenuEdge::Left => Self::Left,
            OpticalMenuEdge::Right => Self::Right,
            OpticalMenuEdge::Top => Self::Top,
            OpticalMenuEdge::Bottom => Self::Bottom,
        }
    }
}

impl From<OpticalMenuAspect> for OpticalMenuPageAspectValue {
    fn from(value: OpticalMenuAspect) -> Self {
        match value {
            OpticalMenuAspect::Standard => Self::Standard,
            OpticalMenuAspect::Wide => Self::Wide,
        }
    }
}

impl From<OpticalMenuWideFit> for OpticalMenuWideFitValue {
    fn from(value: OpticalMenuWideFit) -> Self {
        match value {
            OpticalMenuWideFit::PanScanOrLetterbox => Self::PanScanOrLetterbox,
            OpticalMenuWideFit::PanScan => Self::PanScan,
            OpticalMenuWideFit::Letterbox => Self::Letterbox,
            OpticalMenuWideFit::Neither => Self::Neither,
        }
    }
}

impl From<OpticalMenuDependsOn> for OpticalMenuDependsOnValue {
    fn from(value: OpticalMenuDependsOn) -> Self {
        match value {
            OpticalMenuDependsOn::Resume => Self::Resume,
            OpticalMenuDependsOn::Before => Self::Before,
            OpticalMenuDependsOn::Random => Self::Random,
            OpticalMenuDependsOn::Timer => Self::Timer,
            OpticalMenuDependsOn::Selection => Self::Selection,
            OpticalMenuDependsOn::Position => Self::Position,
            OpticalMenuDependsOn::Unread => Self::Unread,
            OpticalMenuDependsOn::Nowhere => Self::Nowhere,
            OpticalMenuDependsOn::Limit => Self::Limit,
            OpticalMenuDependsOn::Unknown => Self::Unknown,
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
    pub(crate) fn new(import_id: &str, picture: OpticalMenuPicture) -> Self {
        // A menu that comes again may have another picture at the same place.
        let OpticalMenuPictureFile::Webp { blake3 } = picture.file;
        let [a, b, c, d, e, f, g, h, ..] = blake3;
        let version = u64::from_be_bytes([a, b, c, d, e, f, g, h]);
        Self {
            state: picture.state.into(),
            rect: picture.at.into(),
            url: format!(
                "{}?v={version:016x}",
                optical_menu_picture_path(import_id, picture.page, picture.button, picture.state)
            ),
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
            audio: target.audio.map(i32::from),
            subtitle: target.subtitle.map(i32::from),
            angle: target.angle.map(i32::from),
            computed: target.computed,
            by_running: target.by_running,
            resolved: target.resolved.into(),
        }
    }
}

impl OpticalMenuButtonPayload {
    pub(crate) fn new(
        import_id: &str,
        button: OpticalMenuButton,
        words_area: Option<OpticalMenuRect>,
    ) -> Self {
        Self {
            number: int(button.number),
            auto_action: button.auto_action,
            rect: button.rect.into(),
            words_area: words_area.map(Into::into),
            pictures: button
                .pictures
                .into_iter()
                .map(|picture| OpticalMenuPicturePayload::new(import_id, picture))
                .collect(),
            targets: button.targets.into_iter().map(Into::into).collect(),
            written: button.written,
            edge: button.edge.map(Into::into),
            depends_on: button.depends_on.map(Into::into),
        }
    }
}

impl OpticalMenuPagePayload {
    pub(crate) fn new(import_id: &str, page: OpticalMenuPage) -> Self {
        let words_areas = page.words_beside();
        Self {
            number: int(page.number),
            passes_on: page.passes_on,
            width: page.width.into(),
            height: page.height.into(),
            aspect: page.aspect.map(Into::into),
            wide_fit: page.wide_fit.map(Into::into),
            background: page.background.into(),
            still: page
                .still
                .map(|picture| OpticalMenuPicturePayload::new(import_id, picture)),
            buttons: page
                .buttons
                .into_iter()
                .zip(words_areas)
                .map(|(button, area)| OpticalMenuButtonPayload::new(import_id, button, area))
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
            OpticalMenuFetch::WorkerFfmpegUnsupported => Self::WorkerFfmpegUnsupported,
            OpticalMenuFetch::LibraryMissing => Self::LibraryMissing,
            OpticalMenuFetch::LibraryNotLoaded => Self::LibraryNotLoaded,
            OpticalMenuFetch::OpenFailed => Self::OpenFailed,
            OpticalMenuFetch::TimedOut => Self::TimedOut,
            OpticalMenuFetch::Stalled => Self::Stalled,
            OpticalMenuFetch::ClipNotFound => Self::ClipNotFound,
            OpticalMenuFetch::DecryptFailed => Self::DecryptFailed,
            OpticalMenuFetch::Scrambled => Self::Scrambled,
            OpticalMenuFetch::DiscUnreadable => Self::DiscUnreadable,
            OpticalMenuFetch::TooLarge => Self::TooLarge,
            OpticalMenuFetch::NoRoom => Self::NoRoom,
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
    pub fn new(import_id: &str, menu: OpticalDiscMenu, fetch: MenuFetchStatus) -> Self {
        Self {
            origin: menu.origin.map(Into::into),
            fetching_ahead: fetch.running,
            ahead_fetch_progress: fetch.progress.map(Into::into),
            ahead_fetch: fetch.outcome.map(Into::into),
            ahead_fetch_cause: fetch.cause.map(Into::into),
            status: menu.status.into(),
            pages: menu
                .pages
                .into_iter()
                .map(|page| OpticalMenuPagePayload::new(import_id, page))
                .collect(),
            titles: menu.titles.into_iter().map(Into::into).collect(),
            language: menu.language,
            pages_outcome: menu
                .pages_state
                .map(|state| OpticalMenuPagesOutcomePayload {
                    cause: menu.pages_cause.map(Into::into),
                    ..state.into()
                }),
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
        let (kind, title_id, start_ms) = match preview.request {
            OpticalPreviewRequest::ChapterFrames { title_id } => {
                (OpticalPreviewKindValue::ChapterFrames, title_id, None)
            }
            OpticalPreviewRequest::ScrubStrip { title_id } => {
                (OpticalPreviewKindValue::ScrubStrip, title_id, None)
            }
            OpticalPreviewRequest::Clip { title_id, start_ms } => (
                OpticalPreviewKindValue::Clip,
                title_id,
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

impl From<OpticalMenuPagesPartial> for OpticalMenuPagesStopValue {
    fn from(value: OpticalMenuPagesPartial) -> Self {
        match value {
            OpticalMenuPagesPartial::WalkDepth => Self::Depth,
            OpticalMenuPagesPartial::WalkScreens => Self::Screens,
            OpticalMenuPagesPartial::WalkInstructions => Self::Instructions,
            OpticalMenuPagesPartial::LimitReached => Self::LimitReached,
            OpticalMenuPagesPartial::Strayed => Self::Strayed,
            OpticalMenuPagesPartial::PathEnded => Self::PathEnded,
            OpticalMenuPagesPartial::PageLimit => Self::PageLimit,
            OpticalMenuPagesPartial::PictureBytesLimit => Self::PictureBytesLimit,
            OpticalMenuPagesPartial::DrawingDeadline => Self::DrawingDeadline,
            OpticalMenuPagesPartial::BackgroundMissing => Self::BackgroundMissing,
            OpticalMenuPagesPartial::PicturesMissing => Self::PicturesMissing,
        }
    }
}

impl From<OpticalMenuPagesFault> for OpticalMenuPagesFaultValue {
    fn from(value: OpticalMenuPagesFault) -> Self {
        match value {
            OpticalMenuPagesFault::NoMenu => Self::NoMenu,
            OpticalMenuPagesFault::FileMissing => Self::FileMissing,
            OpticalMenuPagesFault::FileUnreadable => Self::FileUnreadable,
            OpticalMenuPagesFault::Scrambled => Self::Scrambled,
            OpticalMenuPagesFault::FileMalformed => Self::FileMalformed,
            OpticalMenuPagesFault::MenuMalformed => Self::MenuMalformed,
            OpticalMenuPagesFault::CodeMalformed => Self::CodeMalformed,
            OpticalMenuPagesFault::CodeUnsupported => Self::CodeUnsupported,
            OpticalMenuPagesFault::LimitReached => Self::LimitReached,
            OpticalMenuPagesFault::NoJavaTitle => Self::NoJavaTitle,
            OpticalMenuPagesFault::ProgramEnded => Self::ProgramEnded,
            OpticalMenuPagesFault::NoPage => Self::NoPage,
            OpticalMenuPagesFault::Other => Self::Failed,
        }
    }
}

impl From<MenuFetchPhase> for OpticalMenuFetchPhaseValue {
    fn from(phase: MenuFetchPhase) -> Self {
        match phase {
            MenuFetchPhase::ReadingProtectedMenu => Self::ReadingProtectedMenu,
        }
    }
}

impl From<MenuFetchProgress> for OpticalMenuFetchProgressPayload {
    fn from(progress: MenuFetchProgress) -> Self {
        Self {
            phase: progress.phase.into(),
            read_bytes: long(progress.read_bytes),
            total_bytes: long(progress.total_bytes),
        }
    }
}

impl From<OpticalMenuPagesState> for OpticalMenuPagesOutcomePayload {
    fn from(state: OpticalMenuPagesState) -> Self {
        let (state, stop_reason, failure) = match state {
            OpticalMenuPagesState::Complete => (OpticalMenuPagesStateValue::Complete, None, None),
            OpticalMenuPagesState::Partial(stop) => {
                (OpticalMenuPagesStateValue::Partial, Some(stop.into()), None)
            }
            OpticalMenuPagesState::Failed(fault) => {
                (OpticalMenuPagesStateValue::Failed, None, Some(fault.into()))
            }
            OpticalMenuPagesState::Unknown(_) => (OpticalMenuPagesStateValue::Unknown, None, None),
        };
        Self {
            state,
            stop_reason,
            failure,
            cause: None,
        }
    }
}
