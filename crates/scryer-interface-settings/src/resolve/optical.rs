use crate::optical::*;
use crate::optical_imports::{OpticalCopyModeValue, OpticalImportPayload, OpticalReaderKindValue};
use graphql_turbo::{Context, ID, Result as GqlResult};
use scryer_application::AppUseCase;
use scryer_application::optical::{
    OpticalAnswersInput, OpticalImportProgress, OpticalImportViewer, OpticalKeyFileView,
    OpticalReadChoice, OpticalWorkerReading, OpticalWorkerView, inventory::OpticalDrive,
    makemkv_key::reader_registration, settings::OpticalSettings,
};
use scryer_domain::{OpticalImport, OpticalReaderRegistration, User};
use scryer_interface_core::to_gql_error;
use scryer_interface_media::types::Long;
use scryer_transcode_link::checkin::{DiscFormat, DriveState, Reader, ReaderMissing};
use scryer_transcode_link::messages::ReaderKind;
use std::collections::HashMap;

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

/// How far each of `rows` has come, read once for all, or nothing when the
/// query does not select `progress`, as [`import_viewer`].

pub(crate) async fn import_progress(
    ctx: &Context<'_>,
    app: &AppUseCase,
    rows: &[OpticalImport],
    in_items: bool,
) -> GqlResult<HashMap<String, OpticalImportProgress>> {
    let selection = ctx.look_ahead();
    let selection = if in_items {
        selection.field("items")
    } else {
        selection
    };
    if !selection.field("progress").exists() {
        return Ok(HashMap::new());
    }
    app.optical_import_progress(rows)
        .await
        .map_err(to_gql_error)
}

/// The import a field answers with.

pub(crate) async fn import_payload(
    ctx: &Context<'_>,
    app: &AppUseCase,
    row: OpticalImport,
    viewer: Option<&OpticalImportViewer>,
) -> GqlResult<OpticalImportPayload> {
    let mut progress = import_progress(ctx, app, std::slice::from_ref(&row), false).await?;
    Ok(OpticalImportPayload::new(row, viewer, &mut progress))
}

impl From<OpticalSettings> for OpticalSettingsPayload {
    fn from(value: OpticalSettings) -> Self {
        Self {
            enabled: value.enabled,
            auto_fallback: value.auto_fallback,
            eject_after_read: value.eject_after_read,
            copy_mode: value.copy_mode.into(),
        }
    }
}

impl From<UpdateOpticalSettingsInput> for OpticalSettings {
    fn from(value: UpdateOpticalSettingsInput) -> Self {
        Self {
            enabled: value.enabled,
            auto_fallback: value.auto_fallback,
            eject_after_read: value.eject_after_read,
            copy_mode: value.copy_mode.into(),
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
            ReaderKind::FreeMkv => OpticalReaderKindValue::FreeMkv,
            ReaderKind::MakeMkv => OpticalReaderKindValue::MakeMkv,
            _ => return None,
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

impl From<OpticalDrive> for OpticalDrivePayload {
    fn from(value: OpticalDrive) -> Self {
        Self {
            id: ID(value.id),
            worker_id: ID(value.worker_id),
            worker_name: value.worker_name,
            state: value.drive.state.into(),
            formats: value.drive.formats.into_iter().map(Into::into).collect(),
            label: value.drive.label,
        }
    }
}
