use async_graphql::{Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject};
use chrono::{DateTime, Utc};
use scryer_application::optical::{
    OpticalKeyFileView, OpticalWorkerReading, OpticalWorkerView, inventory::OpticalDrive,
    settings::OpticalSettings,
};
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::types::Long;
use scryer_transcode_link::checkin::{DiscFormat, DriveState, Reader, ReaderMissing};
use scryer_transcode_link::messages::ReaderKind;

use crate::optical_imports::{
    OpticalDiscTitleConnectionPayload, OpticalImportConnectionPayload, OpticalImportPayload,
    OpticalImportStateValue, OpticalReaderKindValue,
};
use crate::optical_menus::{
    OpticalDiscMenuPayload, OpticalPreviewPayload, OpticalPreviewRequestInput,
};

/// Optical import settings. A reader's own files and paths are the
/// worker's: each worker takes them from its command line, Scryer's own
/// included.
#[derive(SimpleObject)]
#[graphql(name = "OpticalSettings")]
pub struct OpticalSettingsPayload {
    /// Whether optical imports are on. Off by default; while off no disc is
    /// offered and no drive is listed.
    enabled: bool,
    /// Whether a worker falls back to MakeMKV by itself when FreeMKV cannot
    /// read a Blu-ray and a MakeMKV registration is present.
    auto_fallback: bool,
    /// Whether the tray opens once a read ends well.
    eject_after_read: bool,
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

/// The optical settings to save, all of them at once.
#[derive(InputObject)]
pub struct UpdateOpticalSettingsInput {
    /// Whether optical imports are on.
    enabled: bool,
    /// Whether a worker falls back to MakeMKV by itself.
    auto_fallback: bool,
    /// Whether the tray opens once a read ends well.
    eject_after_read: bool,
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

/// One of the operator's own disc key files: never its bytes.
#[derive(SimpleObject)]
#[graphql(name = "OpticalKeyFile")]
pub struct OpticalKeyFilePayload {
    /// The key file, for removing it.
    id: ID,
    /// What the operator named the file.
    name: String,
    /// Its size in bytes.
    size_bytes: Long,
    /// When it was added.
    created_at: DateTime<Utc>,
    /// Connected workers that hold the file and use it.
    held_by: i32,
}

impl From<OpticalKeyFileView> for OpticalKeyFilePayload {
    fn from(value: OpticalKeyFileView) -> Self {
        Self {
            id: ID(value.file.id),
            name: value.file.name,
            size_bytes: Long(i64::try_from(value.file.size_bytes).unwrap_or(i64::MAX)),
            created_at: value.file.created_at,
            held_by: i32::try_from(value.held_by).unwrap_or(i32::MAX),
        }
    }
}

/// Whether a worker reads discs, as the worker reports it.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalWorkerReading", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalWorkerReadingValue {
    /// The worker reads discs.
    On,
    /// The worker understands disc reading and has it turned off.
    Off,
    /// The worker does not report disc reading in a form this build reads.
    NotUnderstood,
    /// The worker is not connected.
    Disconnected,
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

/// One worker's disc reading, for its detail screen.
#[derive(SimpleObject)]
#[graphql(name = "OpticalWorker")]
pub struct OpticalWorkerPayload {
    /// The worker.
    worker_id: ID,
    /// Scryer's own switch: whether it reads discs on this worker.
    enabled: bool,
    /// Whether the worker reads discs, as it reports it.
    reading: OpticalWorkerReadingValue,
    /// The worker's readers. Empty unless `reading` is `ON`.
    readers: Vec<OpticalWorkerReaderPayload>,
}

impl From<OpticalWorkerView> for OpticalWorkerPayload {
    fn from(value: OpticalWorkerView) -> Self {
        Self {
            worker_id: ID(value.worker_id),
            enabled: value.enabled,
            reading: value.reading.into(),
            // A reader this build does not know is not listed.
            readers: value
                .readers
                .into_iter()
                .filter_map(OpticalWorkerReaderPayload::from_reader)
                .collect(),
        }
    }
}

/// What a worker's reader misses before it can read.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReaderMissing", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReaderMissingValue {
    /// Nothing: the reader is ready.
    None,
    /// The disc keys it needs.
    Keys,
    /// A registration.
    Registration,
    /// Its executable.
    Executable,
    /// Something this build does not name.
    Unknown,
}

/// One reader a worker has.
#[derive(SimpleObject)]
#[graphql(name = "OpticalWorkerReader")]
pub struct OpticalWorkerReaderPayload {
    /// Which reader it is.
    kind: OpticalReaderKindValue,
    /// The version the worker reports, when it reports one.
    version: Option<String>,
    /// Whether it can read a disc now.
    ready: bool,
    /// What it misses before it can, `NONE` when ready.
    missing: OpticalReaderMissingValue,
}

impl OpticalWorkerReaderPayload {
    fn from_reader(reader: Reader) -> Option<Self> {
        let kind = match reader.kind {
            ReaderKind::FreeMkv => OpticalReaderKindValue::FreeMkv,
            ReaderKind::MakeMkv => OpticalReaderKindValue::MakeMkv,
            _ => return None,
        };
        Some(Self {
            kind,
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

/// What a drive reports about the disc in it.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDriveState", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDriveStateValue {
    /// No disc.
    Empty,
    /// A disc was inserted and is spinning up.
    Loading,
    /// A disc is in the drive and can be inspected.
    Ready,
    /// A job is reading the disc.
    Reading,
    /// The worker may not open the drive's device nodes.
    PermissionDenied,
    /// The drive does not answer.
    Unavailable,
    /// The drive reported a fault.
    Faulted,
    /// A state this Scryer does not know.
    Unknown,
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

/// A disc format a drive reads.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDiscFormat", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDiscFormatValue {
    /// Blu-ray.
    BluRay,
    /// UHD Blu-ray.
    Uhd,
    /// DVD.
    Dvd,
    /// A format this Scryer does not know.
    Unknown,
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

/// An optical drive on a connected transcode worker. Holds no device path.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDrive")]
pub struct OpticalDrivePayload {
    /// Identifies the drive to the mutations; not for display.
    id: ID,
    /// The worker the drive is attached to; not for display.
    worker_id: ID,
    /// The worker's name.
    worker_name: String,
    /// What the drive reports.
    state: OpticalDriveStateValue,
    /// The disc formats the drive reads.
    formats: Vec<OpticalDiscFormatValue>,
    /// The label of the disc in the drive, when it has one.
    label: Option<String>,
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

#[derive(Default)]
pub struct OpticalQueries;

#[Object]
impl OpticalQueries {
    /// The optical import settings. Needs the system settings permission.
    async fn optical_settings(&self, ctx: &Context<'_>) -> GqlResult<OpticalSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_settings(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// The operator's own key files, oldest first, each with how many
    /// connected workers hold it. Needs the system settings permission.
    async fn optical_key_files(&self, ctx: &Context<'_>) -> GqlResult<Vec<OpticalKeyFilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_key_files(&actor)
            .await
            .map(|files| files.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)
    }

    /// One worker's disc reading: Scryer's switch and what the worker
    /// reports. Needs the transcode worker admin permission.
    async fn optical_worker(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker.")] worker_id: ID,
    ) -> GqlResult<OpticalWorkerPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_worker(&actor, &worker_id)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Every optical drive on every connected worker that reads discs, by
    /// worker and drive. Empty while optical imports are off. Changes ride
    /// on `transcodeWorkersChanged`.
    async fn optical_drives(&self, ctx: &Context<'_>) -> GqlResult<Vec<OpticalDrivePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_drives(&actor)
            .await
            .map(|drives| drives.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)
    }

    /// One optical import. Before its read starts it is visible to anyone
    /// who may resolve imports in some library; after, only in its title's
    /// library. Refused with `OPTICAL_IMPORT_NOT_FOUND` otherwise. Changes
    /// ride on `opticalImportChanged`.
    async fn optical_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] id: ID,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_import(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// The optical imports the caller may see, newest first. A cursor no
    /// listing gave is refused with `OPTICAL_CURSOR_INVALID`.
    async fn optical_imports(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "How many imports to list: 50 when omitted, at most 200.")] first: Option<
            i32,
        >,
        #[graphql(desc = "The `endCursor` of the page before.")] after: Option<String>,
        #[graphql(desc = "Only imports in this state; every state when omitted.")] state: Option<
            OpticalImportStateValue,
        >,
    ) -> GqlResult<OpticalImportConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let filter = scryer_application::optical::OpticalImportsFilter {
            state: state.map(Into::into),
        };
        app.optical_imports(
            &actor,
            first.map(|first| usize::try_from(first).unwrap_or(0)),
            after.as_deref(),
            &filter,
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// The titles of an import's disc to pick from, from its navigation
    /// files, or from the read once it is ready. Refused with
    /// `OPTICAL_IMPORT_NOT_READY` before the disc is inspected.
    async fn optical_disc_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "How many titles to list; every listed title when omitted.")]
        first: Option<i32>,
        #[graphql(desc = "The `endCursor` of the page before.")] after: Option<String>,
    ) -> GqlResult<OpticalDiscTitleConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_disc_titles(
            &actor,
            import_id.as_str(),
            first.map(|first| usize::try_from(first).unwrap_or(0)),
            after.as_deref(),
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// An import's disc menu: its pages, their buttons with hot zones and
    /// pictures, and what each button leads to. Read and drawn once the
    /// read is ready; before, a Java menu or none is known from the
    /// navigation files and anything else is `NOT_READY`. Visible to
    /// whoever may see the import.
    async fn optical_disc_menu(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
    ) -> GqlResult<OpticalDiscMenuPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_disc_menu(&actor, import_id.as_str())
            .await
            .map(|menu| OpticalDiscMenuPayload::new(import_id.as_str(), menu))
            .map_err(to_gql_error)
    }

    /// An import's previews: those kept, in the order they finished, then
    /// those waiting, running or failed, in request order. Visible to
    /// whoever may see the import.
    async fn optical_previews(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
    ) -> GqlResult<Vec<OpticalPreviewPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_previews(&actor, import_id.as_str())
            .await
            .map(|previews| {
                previews
                    .into_iter()
                    .map(|preview| OpticalPreviewPayload::new(import_id.as_str(), preview))
                    .collect()
            })
            .map_err(to_gql_error)
    }
}

#[derive(Default)]
pub struct OpticalMutations;

#[Object]
impl OpticalMutations {
    /// Save the optical import settings. Needs the system settings
    /// permission. Paths are refused with `OPTICAL_SETTING_INVALID` when
    /// they are too long or hold control characters.
    async fn update_optical_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Every optical setting, saved together.")]
        input: UpdateOpticalSettingsInput,
    ) -> GqlResult<OpticalSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.update_optical_settings(&actor, input.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Turn disc reading on or off for one worker, Scryer's own included.
    /// Off, none of its drives is listed, inspected or read. Needs the
    /// system settings permission; refused with `OPTICAL_SETTING_INVALID`
    /// for an id no worker can have.
    async fn set_optical_worker_enabled(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The worker.")] worker_id: ID,
        #[graphql(desc = "Whether Scryer reads discs on it.")] enabled: bool,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_optical_worker_enabled(&actor, &worker_id, enabled)
            .await
            .map_err(to_gql_error)
    }

    /// Stop keeping a key file; every worker is told to drop it. Needs the
    /// system settings permission. Refused with `OPTICAL_KEY_FILE_NOT_FOUND`.
    async fn remove_optical_key_file(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The key file.")] id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.remove_optical_key_file(&actor, &id)
            .await
            .map(|()| true)
            .map_err(to_gql_error)
    }

    /// Start inspecting the disc in a drive: its navigation files are read
    /// and the disc recorded, without reading its streams. Returns the
    /// optical import's id at once; `opticalImportChanged` names it when
    /// the inspection ends. Refusals carry an `OPTICAL_*` reason with
    /// `driveId` or `workerId` beside it.
    async fn inspect_optical_disc(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The drive, as `opticalDrives` names it.")] drive_id: ID,
    ) -> GqlResult<ID> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.inspect_optical_disc(&actor, drive_id.as_str())
            .await
            .map(ID)
            .map_err(to_gql_error)
    }

    /// Queue the read of an inspected disc for a library title and return
    /// the read job's id. Scryer's share of the space is reserved first. A
    /// start while the read is queued or running returns that read's job.
    /// Needs the import resolving permission in the title's library.
    /// Refusals carry an `OPTICAL_*` reason; a space refusal has
    /// `requiredBytes` and `availableBytes` beside it.
    async fn start_optical_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import, as `inspectOpticalDisc` returned it.")] import_id: ID,
        #[graphql(desc = "The library title the disc is read for.")] title_id: ID,
    ) -> GqlResult<ID> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.start_optical_import(&actor, import_id.as_str(), title_id.as_str())
            .await
            .map(ID)
            .map_err(to_gql_error)
    }

    /// Cancel an optical import: its read ends, it closes cancelled and its
    /// copy is removed. Cancelling a cancelled import returns it as it is;
    /// a completed or expired one is refused with `OPTICAL_IMPORT_ENDED`.
    async fn cancel_optical_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] id: ID,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.cancel_optical_import(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Ask for a preview of a ready import, made on a connected worker that
    /// makes previews. A preview kept or open for the same request is
    /// returned as it is; one that failed is asked for again. Refused with
    /// `OPTICAL_PREVIEW_UNAVAILABLE` when no such worker is connected,
    /// `OPTICAL_PREVIEW_LIMIT` past the import's or Scryer's preview bounds,
    /// `OPTICAL_PREVIEW_NOT_FOUND` for a page or title the disc does not
    /// have, and `OPTICAL_IMPORT_NOT_READY` before the read has ended.
    async fn request_optical_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The preview to make.")] request: OpticalPreviewRequestInput,
    ) -> GqlResult<OpticalPreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.request_optical_title_preview(&actor, import_id.as_str(), request.into())
            .await
            .map(|preview| OpticalPreviewPayload::new(import_id.as_str(), preview))
            .map_err(to_gql_error)
    }

    /// Open a drive's tray and return true once the worker says it opened.
    /// While an import is open on the drive only its owner or an
    /// administrator may, and no one while the disc is inspected or read
    /// (`OPTICAL_DRIVE_BUSY`). Refusals carry `driveId`.
    async fn eject_optical_disc(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The drive, as `opticalDrives` names it.")] drive_id: ID,
    ) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.eject_optical_disc(&actor, drive_id.as_str())
            .await
            .map(|()| true)
            .map_err(to_gql_error)
    }
}
