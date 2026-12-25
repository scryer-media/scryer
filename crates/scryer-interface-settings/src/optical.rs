use async_graphql::{
    ComplexObject, Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject,
};
use chrono::{DateTime, Utc};
use scryer_application::AppUseCase;
use scryer_application::optical::{
    OpticalAnswersInput, OpticalImportProgress, OpticalImportTitleParts, OpticalImportViewer,
    OpticalKeyFileView, OpticalReadChoice, OpticalWorkerReading, OpticalWorkerView,
    inventory::OpticalDrive, makemkv_key::reader_registration, settings::OpticalSettings,
};
use scryer_domain::{OpticalImport, OpticalReaderRegistration, User};
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_interface_media::types::Long;
use scryer_transcode_link::checkin::{DiscFormat, DriveState, Reader, ReaderMissing};
use scryer_transcode_link::messages::ReaderKind;
use std::collections::HashMap;

use crate::optical_imports::{
    OpticalCopyChoicesPayload, OpticalCopyModeValue, OpticalDiscTitleConnectionPayload,
    OpticalEpisodeSuggestionConnectionPayload, OpticalExistingFilesValue,
    OpticalImportConnectionPayload, OpticalImportPayload, OpticalImportStateValue,
    OpticalImportTitlePayload, OpticalReaderKindValue, OpticalStartCheckPayload,
    OpticalTitleNotOfferedConnectionPayload, OpticalTitlePiecesInput,
};
use crate::optical_menus::{
    OpticalDiscMenuPayload, OpticalPreviewPayload, OpticalPreviewRequestInput,
    OpticalPreviewTicketPayload, OpticalTitlePreviewAvailabilityPayload,
};

/// The caller as a viewer of optical imports, read once for the request and
/// only when the query selects `viewerCanCancel`: on the import itself, or
/// on each of a page's `items` when `in_items`.
async fn import_viewer(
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
async fn import_progress(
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
async fn import_payload(
    ctx: &Context<'_>,
    app: &AppUseCase,
    row: OpticalImport,
    viewer: Option<&OpticalImportViewer>,
) -> GqlResult<OpticalImportPayload> {
    let mut progress = import_progress(ctx, app, std::slice::from_ref(&row), false).await?;
    Ok(OpticalImportPayload::new(row, viewer, &mut progress))
}

/// Optical import settings. A reader's own files and paths are the
/// worker's: each worker takes them from its command line, Scryer's own
/// included.
#[derive(SimpleObject)]
#[graphql(name = "OpticalSettings", complex)]
pub struct OpticalSettingsPayload {
    /// Whether optical imports are on. Off by default; while off no disc is
    /// offered and no drive is listed.
    enabled: bool,
    /// Whether a worker falls back to MakeMKV by itself when FreeMKV cannot
    /// read a disc and a MakeMKV registration is present.
    auto_fallback: bool,
    /// Whether the tray opens once a read ends well.
    eject_after_read: bool,
    /// What a disc read copies unless its start says otherwise; the whole
    /// disc by default.
    copy_mode: OpticalCopyModeValue,
}

#[ComplexObject]
impl OpticalSettingsPayload {
    /// Whether a MakeMKV registration key is kept. The key itself is never
    /// returned.
    async fn makemkv_key_set(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_makemkv_key_set(&actor)
            .await
            .map_err(to_gql_error)
    }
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

/// The optical settings to save, all of them at once.
#[derive(InputObject)]
pub struct UpdateOpticalSettingsInput {
    /// Whether optical imports are on.
    enabled: bool,
    /// Whether a worker falls back to MakeMKV by itself.
    auto_fallback: bool,
    /// Whether the tray opens once a read ends well.
    eject_after_read: bool,
    /// What a disc read copies unless its start says otherwise.
    copy_mode: OpticalCopyModeValue,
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

/// Whether Scryer has a record of a key file.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalKeyFileState", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalKeyFileStateValue {
    /// The operator added it, and workers that read discs are sent it.
    Recorded,
    /// It is in Scryer's key folder and not in its database, for example
    /// after an older backup was restored. No worker is sent it, and it stays
    /// until it is removed with `removeOpticalKeyFile`.
    Unrecorded,
}

/// One of the operator's own disc key files: never its bytes.
#[derive(SimpleObject)]
#[graphql(name = "OpticalKeyFile")]
pub struct OpticalKeyFilePayload {
    /// The key file, for removing it.
    id: ID,
    /// Whether Scryer has a record of it.
    state: OpticalKeyFileStateValue,
    /// What the operator named the file; null without a record.
    name: Option<String>,
    /// Its size in bytes; null when it could not be read.
    size_bytes: Option<Long>,
    /// When it was added; null without a record.
    created_at: Option<DateTime<Utc>>,
    /// Connected workers that hold the file and use it.
    held_by: i32,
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

/// One disc title chosen for the library.
#[derive(InputObject)]
pub struct OpticalSelectedTitleInput {
    /// The disc title, as `opticalDiscTitles` names it.
    disc_title_id: ID,
    /// The episodes it holds; none for a film.
    #[graphql(default)]
    episode_ids: Vec<ID>,
}

impl From<OpticalSelectedTitleInput> for scryer_domain::OpticalSelectedTitle {
    fn from(value: OpticalSelectedTitleInput) -> Self {
        Self {
            disc_title_id: value.disc_title_id.0,
            episode_ids: value.episode_ids.into_iter().map(|id| id.0).collect(),
        }
    }
}

/// What the operator answers ahead, so an import can be left alone.
#[derive(InputObject)]
pub struct OpticalImportAnswersInput {
    /// Use titles nothing is known to be wrong with and nothing vouches for:
    /// neither the worker's look at their bytes (see
    /// `OpticalTitleEvidence`) nor, where it did not look, the reader. A
    /// title found bad is held all the same.
    accept_unvouched: bool,
    /// What becomes of a chosen episode or film that has a file already.
    /// Absent: not answered, which a selection with such a title refuses.
    existing_files: Option<OpticalExistingFilesValue>,
}

impl From<OpticalImportAnswersInput> for OpticalAnswersInput {
    fn from(value: OpticalImportAnswersInput) -> Self {
        Self {
            accept_unvouched: value.accept_unvouched,
            existing_files: value.existing_files.map(Into::into),
        }
    }
}

fn read_choice(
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

/// One worker's disc reading.
#[derive(SimpleObject)]
#[graphql(name = "OpticalWorker")]
pub struct OpticalWorkerPayload {
    /// The worker.
    worker_id: ID,
    /// The worker's name, as it reports it or as its record keeps it while
    /// it is not connected; null for a worker Scryer has no record of.
    name: Option<String>,
    /// Whether it is Scryer's own worker.
    own: bool,
    /// Scryer's own switch: whether it reads discs on this worker.
    enabled: bool,
    /// Whether the worker reads discs, as it reports it.
    reading: OpticalWorkerReadingValue,
    /// Whether the worker's ffmpeg does disc and menu work: Scryer's own
    /// build, recent enough. While false, reads, menus and previews on this
    /// worker are refused with `OPTICAL_WORKER_FFMPEG_UNSUPPORTED`; ejecting
    /// a disc still works. Null while the worker is not connected. A worker
    /// paused on its machine is refused with `OPTICAL_WORKER_PAUSED` instead.
    does_disc_and_menu_work: Option<bool>,
    /// The worker's readers. Empty unless `reading` is `ON`.
    readers: Vec<OpticalWorkerReaderPayload>,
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

/// Where a worker's MakeMKV registration comes from.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalReaderRegistration",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalReaderRegistrationValue {
    /// A key of the worker's own, which wins over the one Scryer keeps.
    Worker,
    /// The key kept in Scryer, handed to the worker.
    Scryer,
    /// It has none, and takes one from Scryer.
    Unregistered,
    /// The worker takes no key from Scryer; it needs one of its own.
    Unsupported,
    /// Something this build does not name.
    Unknown,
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
    /// Where its registration comes from; null for a reader that needs none.
    registration: Option<OpticalReaderRegistrationValue>,
    /// The registration already on the worker's host is in use, and a key the
    /// worker holds, its own or Scryer's, was not applied: a worker replaces
    /// no registration it did not write.
    key_unused: bool,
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

#[expect(
    clippy::too_many_arguments,
    reason = "each argument of a GraphQL field is a parameter of its resolver"
)]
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
    /// connected workers hold it, then up to 64 files of Scryer's key folder
    /// without a record. Needs the system settings permission.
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

    /// The disc reading of every connected worker that reports any, Scryer's
    /// own worker included, by worker id, each as `opticalWorker` gives it.
    /// Needs the transcode worker admin permission. Changes ride on
    /// `transcodeWorkersChanged`.
    async fn optical_workers(&self, ctx: &Context<'_>) -> GqlResult<Vec<OpticalWorkerPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_workers(&actor)
            .await
            .map(|workers| workers.into_iter().map(Into::into).collect())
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
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .optical_import(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// What `startOpticalImport` would do with the same arguments, starting
    /// nothing: why it would be refused, what would make its encodes wait,
    /// and which titles need an answer. Scratch space other reads reserve
    /// meanwhile can still refuse the start. Needs the import resolving
    /// permission in the title's library.
    async fn optical_start_check(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The library title the disc would be read for.")] title_id: ID,
        #[graphql(desc = "As in `startOpticalImport`.")] quality_profile_id: Option<ID>,
        #[graphql(desc = "As in `startOpticalImport`.")] copy_mode: Option<OpticalCopyModeValue>,
        #[graphql(desc = "As in `startOpticalImport`.")] titles: Option<
            Vec<OpticalSelectedTitleInput>,
        >,
        #[graphql(desc = "As in `startOpticalImport`.")] answers: Option<OpticalImportAnswersInput>,
    ) -> GqlResult<OpticalStartCheckPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_start_check(
            &actor,
            import_id.as_str(),
            title_id.as_str(),
            quality_profile_id.as_ref().map(|id| id.as_str()),
            read_choice(copy_mode, titles, answers),
        )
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
        let viewer = import_viewer(ctx, &app, &actor, true).await?;
        let page = app
            .optical_imports(
                &actor,
                first.map(|first| usize::try_from(first).unwrap_or(0)),
                after.as_deref(),
                &filter,
            )
            .await
            .map_err(to_gql_error)?;
        let mut progress = import_progress(ctx, &app, &page.items, true).await?;
        Ok(OpticalImportConnectionPayload::new(
            page,
            viewer.as_ref(),
            &mut progress,
        ))
    }

    /// The titles of an import's disc to pick from, from its navigation
    /// files, or from the read once it is ready: for a film, those that
    /// could be the film, longest first; for a series, those that could
    /// hold an episode, in disc order, each play item's title and each run
    /// of chapters after the title it is a part of. For a series, a title
    /// whose chapters the disc's menu gives to several episodes is listed
    /// with a run of chapters for each, whose id can be chosen, confirmed and
    /// previewed as any title's; `pieces` says otherwise for the titles it
    /// names. Refused with `OPTICAL_IMPORT_NOT_READY` before the disc is
    /// inspected, `OPTICAL_SELECTION_TOO_LARGE` for more than 200 ids or
    /// runs, and `OPTICAL_PIECE_RANGE_INVALID`, `OPTICAL_PIECE_MULTI_ANGLE`,
    /// `OPTICAL_PIECE_CUT_INSIDE_CLIP` or `OPTICAL_PIECE_START_UNCLEAR` for
    /// `pieces` the disc cannot be cut into, with `titleIds`.
    async fn optical_disc_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "Titles to list: 50 when omitted, at most 200.")] first: Option<i32>,
        #[graphql(desc = "The `endCursor` of the page before.")] after: Option<String>,
        #[graphql(
            desc = "List only these titles, by id, whatever their length; at most 200. Unsupported titles and ids the disc lacks are left out."
        )]
        ids: Option<Vec<String>>,
        #[graphql(
            desc = "List as for this library title until the import has one of its own. Needs `RESOLVE_IMPORTS` in the title's library."
        )]
        title_id: Option<ID>,
        #[graphql(
            desc = "How to split these titles by chapters, in place of what the disc's menu says; for a series only."
        )]
        pieces: Option<Vec<OpticalTitlePiecesInput>>,
    ) -> GqlResult<OpticalDiscTitleConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_disc_titles(
            &actor,
            import_id.as_str(),
            first.map(|first| usize::try_from(first).unwrap_or(0)),
            after.as_deref(),
            ids.as_deref(),
            title_id.as_ref().map(|id| id.as_str()),
            pieces
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// The episode suggestions for the titles of a series import's disc,
    /// from TheDiscDB and from the text of the disc's menu buttons, in disc
    /// title order. A title the two place on different episodes gets none.
    /// Sends TheDiscDB nothing while its lookup is off (`OFF`). Its answer
    /// is kept for a while; an outage is not, so asking again retries. A
    /// menu whose text was not read yet is given to a connected worker, and
    /// `menuText` says when to ask again. Refused as `opticalDiscTitles` is.
    /// Visible to whoever may see the import.
    async fn optical_episode_suggestions(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "Suggestions to list: 50 when omitted, at most 200.")] first: Option<i32>,
        #[graphql(desc = "The `endCursor` of the page before.")] after: Option<String>,
        #[graphql(
            desc = "Suggest for this library title until the import has one of its own. Needs `RESOLVE_IMPORTS` in the title's library."
        )]
        title_id: Option<ID>,
    ) -> GqlResult<OpticalEpisodeSuggestionConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_episode_suggestions(
            &actor,
            import_id.as_str(),
            first.map(|first| usize::try_from(first).unwrap_or(0)),
            after.as_deref(),
            title_id.as_ref().map(|id| id.as_str()),
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// The titles chosen from an import's disc, with how far each has come;
    /// empty before a selection is confirmed. Visible to whoever may see
    /// the import.
    async fn optical_import_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
    ) -> GqlResult<Vec<OpticalImportTitlePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let parts = OpticalImportTitleParts {
            progress: ctx.look_ahead().field("progress").exists(),
            evidence: ctx.look_ahead().field("evidence").exists(),
        };
        app.optical_import_titles(&actor, import_id.as_str(), parts)
            .await
            .map(|titles| titles.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)
    }

    /// How an import's disc can be read, by its drive's worker as it is
    /// now, and how it is unless the start says otherwise.
    async fn optical_copy_choices(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
    ) -> GqlResult<OpticalCopyChoicesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_copy_choices(&actor, import_id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// The titles of an import's disc that are not offered, each once with
    /// why. For a series, first those as long as an episode that
    /// `opticalDiscTitles` leaves out because Scryer cannot tell what they
    /// play, or because they are a still or a loop, in disc order; a shorter
    /// title is left out of both, and so is one whose length the disc does
    /// not give. Then, once `scanOpticalTitles` left `titleScan` `READY`,
    /// those MakeMKV cannot deliver alone; `scanned` says whether they are
    /// among them. Refused with `OPTICAL_IMPORT_NOT_READY` for a series
    /// before the disc is inspected. Visible to whoever may see the import.
    async fn optical_titles_not_offered(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "Titles to list: 50 when omitted, at most 200.")] first: Option<i32>,
        #[graphql(desc = "The `endCursor` of the page before.")] after: Option<String>,
        #[graphql(
            desc = "List as for this library title until the import has one of its own. Needs `RESOLVE_IMPORTS` in the title's library."
        )]
        title_id: Option<ID>,
    ) -> GqlResult<OpticalTitleNotOfferedConnectionPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_titles_not_offered(
            &actor,
            import_id.as_str(),
            first.map(|first| usize::try_from(first).unwrap_or(0)),
            after.as_deref(),
            title_id.as_ref().map(|id| id.as_str()),
        )
        .await
        .map(Into::into)
        .map_err(to_gql_error)
    }

    /// An import's disc menu: its pages, their buttons with hot zones and
    /// pictures, and what each button leads to. A worker draws it, in the
    /// instance's metadata language where the disc has it: ahead of the read
    /// on a worker that can fetch a menu from an inspected disc, else with
    /// the read; `origin` tells which one is shown. Before that, a Java menu
    /// or none is known from the navigation files and anything else is
    /// `NOT_READY`. A call made after the metadata language changed has the
    /// menu fetched again while its disc is in the drive.
    /// Once the import is for a series, a button to a chapter leads to the
    /// run of chapters `opticalDiscTitles` lists for the episode that holds
    /// it, and a button to the whole title to all of its runs. Before that
    /// it leads to the title and the chapter itself.
    /// Visible to whoever may see the import.
    async fn optical_disc_menu(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
    ) -> GqlResult<OpticalDiscMenuPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let menu = app
            .optical_disc_menu(&actor, import_id.as_str())
            .await
            .map_err(to_gql_error)?;
        let selected = ctx.look_ahead();
        let of_fetch = [
            "fetchingAhead",
            "aheadFetchProgress",
            "aheadFetch",
            "aheadFetchCause",
        ];
        let fetch = if of_fetch.iter().any(|name| selected.field(name).exists()) {
            app.optical_menu_fetch(&actor, import_id.as_str())
                .await
                .map_err(to_gql_error)?
        } else {
            Default::default()
        };
        Ok(OpticalDiscMenuPayload::new(import_id.as_str(), menu, fetch))
    }

    /// Whether each of some titles of an import's disc can be previewed
    /// now, in the order asked. A title can be once every file it plays has
    /// arrived, which may be before the rest of the disc has;
    /// `opticalImportChanged` names the import as files arrive. Ids the disc
    /// lacks are left out. Refused with `OPTICAL_PREVIEW_LIMIT` for more
    /// than 200 ids. Visible to whoever may see the import.
    async fn optical_preview_availability(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The disc titles' ids; at most 200.")] ids: Vec<String>,
    ) -> GqlResult<Vec<OpticalTitlePreviewAvailabilityPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_preview_availability(&actor, import_id.as_str(), &ids)
            .await
            .map(|titles| titles.into_iter().map(Into::into).collect())
            .map_err(to_gql_error)
    }

    /// An import's previews: those kept, in the order they finished, then
    /// those waiting, running or failed, in request order. A kept still
    /// browsers cannot draw is made again when this is read, and is
    /// reported until then as waiting or as failed, with
    /// `OPTICAL_PREVIEW_CANNOT_BE_REMADE` once the disc's copy is gone.
    /// Visible to whoever may see the import.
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

#[expect(
    clippy::too_many_arguments,
    reason = "each argument of a GraphQL field is a parameter of its resolver"
)]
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

    /// Stop keeping a key file; every worker is told to drop it. One without
    /// a record is removed from Scryer's key folder. Needs the system settings
    /// permission. Refused with `OPTICAL_KEY_FILE_NOT_FOUND`.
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

    /// Keep a MakeMKV registration key, replacing the one kept, and hand it
    /// to every connected worker that reads discs with MakeMKV and has no
    /// key of its own. It is never returned. Needs the system settings
    /// permission. Refused with `OPTICAL_MAKEMKV_KEY_INVALID` for what
    /// cannot be a key.
    async fn set_optical_makemkv_key(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The registration key.", secret)] registration_key: String,
    ) -> GqlResult<OpticalSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.set_optical_makemkv_key(&actor, registration_key)
            .await
            .map_err(to_gql_error)?;
        app.optical_settings(&actor)
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Stop keeping the MakeMKV registration key; every worker it was
    /// handed to is told to drop it. Needs the system settings permission.
    /// Changes nothing when none is kept.
    async fn remove_optical_makemkv_key(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<OpticalSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.remove_optical_makemkv_key(&actor)
            .await
            .map_err(to_gql_error)?;
        app.optical_settings(&actor)
            .await
            .map(Into::into)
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

    /// Have MakeMKV list the titles of an inspected disc, which a read of
    /// `SELECTED_TITLES` needs first. It opens the disc, which takes about a
    /// minute, and MakeMKV contacts its vendor over the network. Returns at
    /// once; `titleScan` tells when it ended and `opticalImportChanged`
    /// names the import then. A scan already running is left to run.
    /// Refused as `startOpticalImport` refuses that mode, with
    /// `OPTICAL_IMPORT_NOT_READY` while the disc is read, and with
    /// `OPTICAL_DRIVE_BUSY` while something else holds the drive.
    async fn scan_optical_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .scan_optical_titles(&actor, import_id.as_str())
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Queue the read of an inspected disc for a library title and return
    /// the read job's id. Scryer's share of the space is reserved first. A
    /// start while the read is queued or running returns that read's job.
    /// Needs the import resolving permission in the title's library.
    /// Refusals carry an `OPTICAL_*` reason; a space refusal has
    /// `requiredBytes` and `availableBytes` beside it, and a quality
    /// profile with no transcode policy is refused with
    /// `OPTICAL_NO_TRANSCODE_POLICY`.
    ///
    /// `titles` and `answers` are stored before the read is queued, with the
    /// refusals of `confirmOpticalImport`: once the read ends the titles are
    /// copied with nothing more asked. Nothing starts, and nothing is
    /// stored, when `titleIds` names titles whose Dolby Vision the quality
    /// profile would lose (`OPTICAL_DOLBY_VISION_LOST`), when no connected
    /// worker can encode with it (`OPTICAL_PROFILE_NOT_ENCODABLE`), or when
    /// the drive's worker reports that no reader of the read is ready.
    /// `opticalStartCheck` answers the same without starting.
    ///
    /// A read of `SELECTED_TITLES` needs the disc scanned first
    /// (`scanOpticalTitles`, else `OPTICAL_TITLE_SCAN_REQUIRED`);
    /// `OPTICAL_TITLE_NOT_OFFERED` names in
    /// `titleIds` the titles MakeMKV cannot deliver. It is refused with
    /// `OPTICAL_TITLES_MODE_UNAVAILABLE`,
    /// `OPTICAL_READER_REGISTRATION_REQUIRED` or
    /// `OPTICAL_WORKER_DISCONNECTED` when the drive's worker cannot do it.
    async fn start_optical_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import, as `inspectOpticalDisc` returned it.")] import_id: ID,
        #[graphql(desc = "The library title the disc is read for.")] title_id: ID,
        #[graphql(
            desc = "The quality profile whose transcode policy copies the chosen titles. Absent: the one the import was started with before, else the profile the title resolves to, its own or the one it inherits."
        )]
        quality_profile_id: Option<ID>,
        #[graphql(
            desc = "What the read copies. Absent: as the optical settings say, or the whole disc where the disc or its worker does not allow reading titles alone."
        )]
        copy_mode: Option<OpticalCopyModeValue>,
        #[graphql(
            desc = "The titles to import, each once, and all that a read of `SELECTED_TITLES` reads. Absent: those already chosen; a whole disc can then be read and its titles confirmed later."
        )]
        titles: Option<Vec<OpticalSelectedTitleInput>>,
        #[graphql(
            desc = "What is answered ahead, in place of what the import has. Absent: the import's answers stay."
        )]
        answers: Option<OpticalImportAnswersInput>,
    ) -> GqlResult<ID> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.start_optical_import(
            &actor,
            import_id.as_str(),
            title_id.as_str(),
            quality_profile_id.as_ref().map(|id| id.as_str()),
            read_choice(copy_mode, titles, answers),
        )
        .await
        .map(ID)
        .map_err(to_gql_error)
    }

    /// Confirm which titles of an import's disc go into the library, and
    /// the episodes each holds. Nothing is copied by the confirmation
    /// itself: the copies queue once the read has left the disc ready.
    /// Needs the import resolving permission in the title's library.
    /// Refused with `OPTICAL_SELECTION_INVALID` (with `titleIds` for a title
    /// the disc does not have) or `OPTICAL_SELECTION_TOO_LARGE` for a
    /// selection of the wrong shape, `OPTICAL_TITLE_UNSUPPORTED` (with
    /// `titleIds`) for a title whose contents the disc reader could not
    /// describe, `OPTICAL_IMPORT_NOT_READY` before the read was started,
    /// `OPTICAL_IMPORT_ENDED` for an import that ended,
    /// `OPTICAL_EXISTING_FILES_UNANSWERED` (with `titleIds`) when a chosen
    /// episode or film has a file and `existingFiles` was never answered,
    /// and `OPTICAL_SELECTION_LOCKED` once a chosen title runs or was
    /// placed.
    async fn confirm_optical_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The chosen titles, each once.")] titles: Vec<OpticalSelectedTitleInput>,
        #[graphql(
            desc = "What is answered ahead, in place of what the import has. Absent: the import's answers stay."
        )]
        answers: Option<OpticalImportAnswersInput>,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let titles = titles.into_iter().map(Into::into).collect();
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .confirm_optical_import(&actor, import_id.as_str(), titles, answers.map(Into::into))
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Change what was answered ahead for an open import whose read was
    /// started. A title held for want of an answer now given goes on: one
    /// held with `OPTICAL_READ_UNVOUCHED` when `acceptUnvouched` is true,
    /// and one held with `OPTICAL_EXISTING_FILE_KEPT` when `existingFiles`
    /// is `REPLACE`. Needs the import resolving permission in the title's
    /// library. Refused with `OPTICAL_IMPORT_NOT_READY` before the read was
    /// started and with `OPTICAL_IMPORT_ENDED` for an import that ended.
    async fn answer_optical_import(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The answers, in place of those the import has.")]
        answers: OpticalImportAnswersInput,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .answer_optical_import(&actor, import_id.as_str(), answers.into())
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Try again a chosen title that is held, failed or cancelled, or every
    /// such title when `discTitleId` is omitted. While `readPhase` is `PAUSED`
    /// or `FAILED`, a title that waits for the disc starts its read again, for
    /// every title that waits, with what the import was started with; refused
    /// then as `startOpticalImport` is. Needs the import resolving
    /// permission in the title's library. Refused with
    /// `OPTICAL_TITLE_NOT_RETRYABLE` when there is no such title, and with
    /// `OPTICAL_IMPORT_ENDED` for an import that ended.
    async fn retry_optical_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(
            desc = "The disc title to try again; every one that ended without its file when omitted."
        )]
        disc_title_id: Option<ID>,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .retry_optical_titles(
                &actor,
                import_id.as_str(),
                disc_title_id.as_ref().map(|id| id.as_str()),
            )
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Accept the disc's read for a chosen title held because it plays a
    /// file the read could not read whole, or for every such title when
    /// `discTitleId` is omitted. The title then goes on as the others do;
    /// accepting places nothing by itself. Needs the import resolving
    /// permission in the title's library. Refused with
    /// `OPTICAL_READ_NOT_ACCEPTABLE` when no such title is held, and with
    /// `OPTICAL_IMPORT_ENDED` for an import that ended.
    async fn accept_optical_read(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(
            desc = "The disc title to accept the read for; every one held for an unreadable file when omitted."
        )]
        disc_title_id: Option<ID>,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .accept_optical_read(
                &actor,
                import_id.as_str(),
                disc_title_id.as_ref().map(|id| id.as_str()),
            )
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Name the reader the import's next read uses, alone and without
    /// fallback, or go back to the default order when `reader` is omitted.
    /// Only while no read is queued or running (`OPTICAL_IMPORT_NOT_READY`
    /// otherwise). MakeMKV is refused while the import's worker lacks its
    /// registration with `OPTICAL_READER_REGISTRATION_REQUIRED`.
    async fn select_optical_reader(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The reader to use; the default order when omitted.")] reader: Option<
            OpticalReaderKindValue,
        >,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .select_optical_reader(&actor, import_id.as_str(), reader.map(Into::into))
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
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
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .cancel_optical_import(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Ask for a preview of an import's disc, made on a connected worker that
    /// makes previews. A preview kept or open for the same request is
    /// returned as it is; one that failed, or that browsers cannot draw, is
    /// asked for again. The oldest kept previews of the import are dropped
    /// to make room for a new one, so a file of a preview listed earlier may
    /// since be gone. Refused with `OPTICAL_PREVIEW_CANNOT_BE_REMADE` when
    /// one browsers cannot draw lost the disc's copy it was made from,
    /// `OPTICAL_PREVIEW_UNAVAILABLE` when no such worker is connected,
    /// `OPTICAL_PREVIEW_LIMIT` when the open previews alone leave no room,
    /// `OPTICAL_PREVIEW_NOT_FOUND` for a page or title the disc does not
    /// have, and `OPTICAL_IMPORT_NOT_READY` before every file the preview
    /// reads has arrived, as `opticalPreviewAvailability` tells.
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

    /// A short-lived ticket that opens file `index` of the ready preview
    /// `number` of an import, for a player that cannot send the session:
    /// the file's route takes it as its `ticket` query parameter, for every
    /// range asked until `expiresAt`. It opens that file only, and goes once
    /// the import's previews end. Visible to whoever may see the import;
    /// refused with `OPTICAL_PREVIEW_NOT_FOUND` for a file the import does
    /// not keep.
    async fn request_optical_preview_ticket(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The preview's number, as `opticalPreviews` gives it.")] number: i32,
        #[graphql(desc = "The file's index in the preview's `files`.")] index: i32,
    ) -> GqlResult<OpticalPreviewTicketPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let (Ok(number), Ok(index)) = (u32::try_from(number), u32::try_from(index)) else {
            return Err(to_gql_error(
                scryer_application::AppError::not_found_reason(
                    scryer_application::optical::refusal::OpticalReason::PreviewNotFound.code(),
                    "The import has no such preview.".to_string(),
                ),
            ));
        };
        app.issue_optical_preview_ticket(&actor, import_id.as_str(), number, index)
            .await
            .map(Into::into)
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
