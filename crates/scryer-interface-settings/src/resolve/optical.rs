use crate::optical::*;
use crate::optical_imports::{OpticalCopyModeValue, OpticalImportPayload, OpticalReaderKindValue};
use graphql_turbo::{Context, ID, Result as GqlResult};
use scryer_application::AppUseCase;
use scryer_application::optical::{
    OpticalAnswersInput, OpticalImportProgress, OpticalImportViewer, OpticalKeyFileView,
    OpticalReadChoice, OpticalWorkerReading, OpticalWorkerView, inventory::OpticalDrive,
    inventory::disc_kind as kind_of_disc, makemkv_key::reader_registration,
    settings::OpticalSettings,
};
use scryer_domain::{
    OpticalDiscKind, OpticalDraft, OpticalImport, OpticalReaderRegistration, User,
};
use scryer_interface_core::{actor_from_ctx, to_gql_error};
use scryer_interface_media::types::Long;
use scryer_transcode_link::checkin::{DiscFormat, DriveState, Reader, ReaderMissing};
use scryer_transcode_link::messages::ReaderKind;
use std::collections::{HashMap, HashSet};

/// The caller as a viewer of optical imports, read once for the request and
/// only when the query selects `viewerCanCancel`: on the import itself, or
/// on each of a page's `items` when `in_items`.
pub(crate) async fn import_viewer(
    ctx: &Context<'_>,
    app: &AppUseCase,
    actor: &User,
    in_items: bool,
) -> GqlResult<Option<OpticalImportViewer>> {
    let selection = ctx.look_ahead();
    let selection = if in_items {
        selection.field("items")
    } else {
        selection
    };
    if !selection.field("viewerCanCancel").exists() {
        return Ok(None);
    }
    app.optical_import_viewer(actor)
        .await
        .map(Some)
        .map_err(to_gql_error)
}

/// What the query selects beside the imports themselves, by import.
#[derive(Default)]
pub struct ImportParts {
    pub(crate) progress: HashMap<String, OpticalImportProgress>,
    pub(crate) drafts: HashMap<String, OpticalDraft>,
    /// The imports others of these went on as that the caller may open.
    pub(crate) openable: HashSet<String>,
}

/// How far each of `rows` has come and what is picked in it, each read once
/// for all and only when the query selects it, as [`import_viewer`].
pub(crate) async fn import_parts(
    ctx: &Context<'_>,
    app: &AppUseCase,
    rows: &[OpticalImport],
    in_items: bool,
) -> GqlResult<ImportParts> {
    let selection = ctx.look_ahead();
    let selection = if in_items {
        selection.field("items")
    } else {
        selection
    };
    let mut parts = ImportParts::default();
    if selection.field("progress").exists() {
        parts.progress = app
            .optical_import_progress(rows)
            .await
            .map_err(to_gql_error)?;
    }
    if selection.field("draft").exists() {
        let ids: Vec<String> = rows.iter().map(|row| row.id.clone()).collect();
        parts.drafts = app
            .optical_import_drafts(&actor_from_ctx(ctx)?, &ids)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .collect();
    }
    if selection.field("sameDiscImportId").exists() {
        let ids: Vec<String> = rows
            .iter()
            .filter_map(|row| row.same_disc_import_id.clone())
            .collect();
        parts.openable = app
            .visible_optical_imports(&actor_from_ctx(ctx)?, &ids)
            .await
            .map_err(to_gql_error)?;
    }
    Ok(parts)
}

/// The import a field answers with.
pub(crate) async fn import_payload(
    ctx: &Context<'_>,
    app: &AppUseCase,
    row: OpticalImport,
    viewer: Option<&OpticalImportViewer>,
) -> GqlResult<OpticalImportPayload> {
    let mut parts = import_parts(ctx, app, std::slice::from_ref(&row), false).await?;
    Ok(OpticalImportPayload::new(row, viewer, &mut parts))
}

impl From<OpticalSettings> for OpticalSettingsPayload {
    fn from(value: OpticalSettings) -> Self {
        Self {
            enabled: value.enabled,
            auto_fallback: value.auto_fallback,
            eject_after_read: value.eject_after_read,
        }
    }
}

impl From<UpdateOpticalSettingsInput> for OpticalSettings {
    fn from(value: UpdateOpticalSettingsInput) -> Self {
        Self {
            enabled: value.enabled,
            auto_fallback: value.auto_fallback,
            eject_after_read: value.eject_after_read,
        }
    }
}

impl From<OpticalKeyFileView> for OpticalKeyFilePayload {
    fn from(value: OpticalKeyFileView) -> Self {
        let long = |bytes: u64| Long(i64::try_from(bytes).unwrap_or(i64::MAX));
        match value {
            OpticalKeyFileView::Recorded { file, held_by } => Self {
                id: ID(file.id),
                state: OpticalKeyFileStateValue::Recorded,
                name: Some(file.name),
                size_bytes: Some(long(file.size_bytes)),
                created_at: Some(file.created_at),
                held_by: i32::try_from(held_by).unwrap_or(i32::MAX),
            },
            OpticalKeyFileView::Unrecorded(file) => Self {
                id: ID(file.id),
                state: OpticalKeyFileStateValue::Unrecorded,
                name: None,
                size_bytes: file.size_bytes.map(long),
                created_at: None,
                held_by: 0,
            },
        }
    }
}

impl From<OpticalWorkerReading> for OpticalWorkerReadingValue {
    fn from(value: OpticalWorkerReading) -> Self {
        match value {
            OpticalWorkerReading::On => Self::On,
            OpticalWorkerReading::Off => Self::Off,
            OpticalWorkerReading::NotUnderstood => Self::NotUnderstood,
            OpticalWorkerReading::Disconnected => Self::Disconnected,
        }
    }
}

impl From<OpticalSelectedTitleInput> for scryer_domain::OpticalSelectedTitle {
    fn from(value: OpticalSelectedTitleInput) -> Self {
        Self {
            disc_title_id: value.disc_title_id.0,
            episode_ids: value.episode_ids.into_iter().map(|id| id.0).collect(),
        }
    }
}

impl From<OpticalImportAnswersInput> for OpticalAnswersInput {
    fn from(value: OpticalImportAnswersInput) -> Self {
        Self {
            accept_unvouched: value.accept_unvouched,
            existing_files: value.existing_files.map(Into::into),
        }
    }
}

pub(crate) fn read_choice(
    copy_mode: Option<OpticalCopyModeValue>,
    titles: Option<Vec<OpticalSelectedTitleInput>>,
    answers: Option<OpticalImportAnswersInput>,
) -> OpticalReadChoice {
    OpticalReadChoice {
        mode: copy_mode.map(Into::into),
        titles: titles
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect(),
        answers: answers.map(Into::into),
    }
}

impl From<OpticalWorkerView> for OpticalWorkerPayload {
    fn from(value: OpticalWorkerView) -> Self {
        Self {
            worker_id: ID(value.worker_id),
            name: value.name,
            own: value.own,
            enabled: value.enabled,
            reading: value.reading.into(),
            does_disc_and_menu_work: value.does_disc_and_menu_work,
            // A reader this build does not know is not listed.
            readers: value
                .readers
                .into_iter()
                .filter_map(OpticalWorkerReaderPayload::from_reader)
                .collect(),
        }
    }
}

impl From<OpticalReaderRegistration> for OpticalReaderRegistrationValue {
    fn from(value: OpticalReaderRegistration) -> Self {
        match value {
            OpticalReaderRegistration::Worker => Self::Worker,
            OpticalReaderRegistration::Scryer => Self::Scryer,
            OpticalReaderRegistration::Unregistered => Self::Unregistered,
            OpticalReaderRegistration::Unsupported => Self::Unsupported,
            OpticalReaderRegistration::Unknown => Self::Unknown,
        }
    }
}

impl OpticalWorkerReaderPayload {
    pub(crate) fn from_reader(reader: Reader) -> Option<Self> {
        let kind = match reader.kind {
            ReaderKind::DvdCss => OpticalReaderKindValue::DvdCss,
            ReaderKind::FreeMkv => OpticalReaderKindValue::FreeMkv,
            ReaderKind::MakeMkv => OpticalReaderKindValue::MakeMkv,
            ReaderKind::Unknown => return None,
        };
        Some(Self {
            kind,
            registration: reader_registration(&reader).map(Into::into),
            key_unused: reader.key_unused,
            version: reader.version,
            ready: reader.ready,
            missing: match reader.missing {
                ReaderMissing::None => OpticalReaderMissingValue::None,
                ReaderMissing::Keys => OpticalReaderMissingValue::Keys,
                ReaderMissing::Registration => OpticalReaderMissingValue::Registration,
                ReaderMissing::Executable => OpticalReaderMissingValue::Executable,
                ReaderMissing::Unknown => OpticalReaderMissingValue::Unknown,
            },
        })
    }
}

impl From<DriveState> for OpticalDriveStateValue {
    fn from(value: DriveState) -> Self {
        match value {
            DriveState::Empty => Self::Empty,
            DriveState::Loading => Self::Loading,
            DriveState::Ready => Self::Ready,
            DriveState::Reading => Self::Reading,
            DriveState::PermissionDenied => Self::PermissionDenied,
            DriveState::Unavailable => Self::Unavailable,
            DriveState::Faulted => Self::Faulted,
            DriveState::Unknown => Self::Unknown,
        }
    }
}

impl From<DiscFormat> for OpticalDiscFormatValue {
    fn from(value: DiscFormat) -> Self {
        match value {
            DiscFormat::BluRay => Self::BluRay,
            DiscFormat::Uhd => Self::Uhd,
            DiscFormat::Dvd => Self::Dvd,
            DiscFormat::Unknown => Self::Unknown,
        }
    }
}

impl From<OpticalDiscKind> for OpticalDiscKindValue {
    fn from(value: OpticalDiscKind) -> Self {
        match value {
            OpticalDiscKind::DvdVideo => Self::DvdVideo,
            OpticalDiscKind::BlurayVideo => Self::BlurayVideo,
            OpticalDiscKind::UhdBlurayVideo => Self::UhdBlurayVideo,
            OpticalDiscKind::AudioCd => Self::AudioCd,
            OpticalDiscKind::Other => Self::Other,
            OpticalDiscKind::Unknown => Self::Unknown,
        }
    }
}

impl OpticalDrivePayload {
    /// `value` with the finished import of its disc, read only when the
    /// query selects it.
    pub(crate) fn new(value: OpticalDrive, finished_import: Option<String>) -> Self {
        let disc_kind = kind_of_disc(&value.drive).map(Into::into);
        Self {
            id: ID(value.id),
            worker_id: ID(value.worker_id),
            worker_name: value.worker_name,
            state: value.drive.state.into(),
            formats: value.drive.formats.into_iter().map(Into::into).collect(),
            disc_kind,
            label: value.drive.label,
            finished_import_id: finished_import.map(ID),
        }
    }
}
