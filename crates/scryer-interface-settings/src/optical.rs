use crate::optical_imports::{
    OpticalCopyChoicesPayload, OpticalCopyModeValue, OpticalDiscTitleConnectionPayload,
    OpticalDraftOriginValue, OpticalDraftTitleInput, OpticalEpisodeSuggestionConnectionPayload,
    OpticalExistingFilesValue, OpticalImportConnectionPayload, OpticalImportPayload,
    OpticalImportStateValue, OpticalImportTitlePayload, OpticalReaderKindValue,
    OpticalStartCheckPayload, OpticalTitleNotOfferedConnectionPayload, OpticalTitlePiecesInput,
};
use crate::optical_menus::{
    OpticalDiscMenuPayload, OpticalEarlyPreviewsPayload, OpticalPreviewPayload,
    OpticalPreviewRequestInput, OpticalPreviewTicketPayload,
    OpticalTitlePreviewAvailabilityPayload,
};
use crate::resolve::*;
use chrono::{DateTime, Utc};
use graphql_turbo::{
    ComplexObject, Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject,
};
use scryer_interface_media::types::Long;

/// Optical import settings. A reader's own files and paths are the
/// worker's: each worker takes them from its command line, Scryer's own
/// included.
#[derive(SimpleObject)]
#[graphql(name = "OpticalSettings", complex)]
pub struct OpticalSettingsPayload {
    /// Whether optical imports are on. Off by default; while off no disc is
    /// offered and no drive is listed.
    pub(crate) enabled: bool,
    /// Whether a worker reads with MakeMKV without being told to: before
    /// FreeMKV, on a worker that reports MakeMKV registered. libdvdcss still
    /// reads a DVD first.
    pub(crate) auto_fallback: bool,
    /// Whether the tray opens once a read ends well.
    pub(crate) eject_after_read: bool,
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

/// The optical settings to save, all of them at once.
#[derive(InputObject)]
pub struct UpdateOpticalSettingsInput {
    /// Whether optical imports are on.
    pub(crate) enabled: bool,
    /// Whether a worker reads with MakeMKV without being told to, where it is
    /// registered.
    pub(crate) auto_fallback: bool,
    /// Whether the tray opens once a read ends well.
    pub(crate) eject_after_read: bool,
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
    pub(crate) id: ID,
    /// Whether Scryer has a record of it.
    pub(crate) state: OpticalKeyFileStateValue,
    /// What the operator named the file; null without a record.
    pub(crate) name: Option<String>,
    /// Its size in bytes; null when it could not be read.
    pub(crate) size_bytes: Option<Long>,
    /// When it was added; null without a record.
    pub(crate) created_at: Option<DateTime<Utc>>,
    /// Connected workers that hold the file and use it.
    pub(crate) held_by: i32,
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

/// One disc title chosen for the library.
#[derive(InputObject)]
pub struct OpticalSelectedTitleInput {
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) disc_title_id: ID,
    /// The episodes it holds; none for a film.
    #[graphql(default)]
    pub(crate) episode_ids: Vec<ID>,
}

/// What the operator answers ahead, so an import can be left alone.
#[derive(InputObject)]
pub struct OpticalImportAnswersInput {
    /// Use titles nothing is known to be wrong with and nothing vouches for:
    /// neither the worker's look at their bytes (see
    /// `OpticalTitleEvidence`) nor, where it did not look, the reader. A
    /// title found bad is held all the same. A title MakeMKV wrote in a read
    /// of `SELECTED_TITLES` is vouched for and needs no answer.
    pub(crate) accept_unvouched: bool,
    /// What becomes of a chosen episode or film that has a file already.
    /// Absent: not answered, which a selection with such a title refuses.
    pub(crate) existing_files: Option<OpticalExistingFilesValue>,
}

/// One worker's disc reading.
#[derive(SimpleObject)]
#[graphql(name = "OpticalWorker")]
pub struct OpticalWorkerPayload {
    /// The worker.
    pub(crate) worker_id: ID,
    /// The worker's name, as it reports it or as its record keeps it while
    /// it is not connected; null for a worker Scryer has no record of.
    pub(crate) name: Option<String>,
    /// Whether it is Scryer's own worker.
    pub(crate) own: bool,
    /// Scryer's own switch: whether it reads discs on this worker.
    pub(crate) enabled: bool,
    /// Whether the worker reads discs, as it reports it.
    pub(crate) reading: OpticalWorkerReadingValue,
    /// Whether the worker's ffmpeg does disc and menu work: Scryer's own
    /// build, recent enough. While false, reads, menus and previews on this
    /// worker are refused with `OPTICAL_WORKER_FFMPEG_UNSUPPORTED`; ejecting
    /// a disc still works. Null while the worker is not connected. A worker
    /// paused on its machine is refused with `OPTICAL_WORKER_PAUSED` instead.
    pub(crate) does_disc_and_menu_work: Option<bool>,
    /// The worker's readers. Empty unless `reading` is `ON`.
    pub(crate) readers: Vec<OpticalWorkerReaderPayload>,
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

/// One reader a worker has.
#[derive(SimpleObject)]
#[graphql(name = "OpticalWorkerReader")]
pub struct OpticalWorkerReaderPayload {
    /// Which reader it is.
    pub(crate) kind: OpticalReaderKindValue,
    /// The version the worker reports, when it reports one.
    pub(crate) version: Option<String>,
    /// Whether it can read a disc now.
    pub(crate) ready: bool,
    /// What it misses before it can, `NONE` when ready.
    pub(crate) missing: OpticalReaderMissingValue,
    /// Where its registration comes from; null for a reader that needs none.
    pub(crate) registration: Option<OpticalReaderRegistrationValue>,
    /// The registration already on the worker's host is in use, and a key the
    /// worker holds, its own or Scryer's, was not applied: a worker replaces
    /// no registration it did not write.
    pub(crate) key_unused: bool,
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

/// What is on the disc in a drive.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDiscKind", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDiscKindValue {
    /// A DVD with video.
    DvdVideo,
    /// A Blu-ray with video.
    BlurayVideo,
    /// A UHD Blu-ray with video.
    UhdBlurayVideo,
    /// An audio CD.
    AudioCd,
    /// Anything else, such as files of data: nothing Scryer imports.
    Other,
    /// A kind this Scryer does not know.
    Unknown,
}

/// An optical drive on a connected transcode worker. Holds no device path.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDrive")]
pub struct OpticalDrivePayload {
    /// Identifies the drive to the mutations; not for display.
    pub(crate) id: ID,
    /// The worker the drive is attached to; not for display.
    pub(crate) worker_id: ID,
    /// The worker's name.
    pub(crate) worker_name: String,
    /// What the drive reports.
    pub(crate) state: OpticalDriveStateValue,
    /// The disc formats the drive reads.
    pub(crate) formats: Vec<OpticalDiscFormatValue>,
    /// What is on the disc in the drive; null when there is none, or its
    /// worker does not say.
    pub(crate) disc_kind: Option<OpticalDiscKindValue>,
    /// The label of the disc in the drive, when it has one.
    pub(crate) label: Option<String>,
    /// The finished import of the disc in the drive, while that disc stays
    /// in and has no open import; null otherwise. A worker that restarted
    /// tells no disc from the one before, so it is null then too.
    pub(crate) finished_import_id: Option<ID>,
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
    /// on `transcodeWorkersChanged`, those of `finishedImportId` on
    /// `opticalImportChanged` too.
    async fn optical_drives(&self, ctx: &Context<'_>) -> GqlResult<Vec<OpticalDrivePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let drives = app.optical_drives(&actor).await.map_err(to_gql_error)?;
        let mut finished = if ctx.look_ahead().field("finishedImportId").exists() {
            app.finished_optical_imports(&drives)
                .await
                .map_err(to_gql_error)?
        } else {
            Default::default()
        };
        Ok(drives
            .into_iter()
            .map(|drive| {
                let finished = finished.remove(&drive.id);
                OpticalDrivePayload::new(drive, finished)
            })
            .collect())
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
    /// nothing: what would be read of the disc, what would be done with the
    /// titles and how large they are,
    /// why it would be refused, what would make its encodes wait,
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
        let mut loaded = import_parts(ctx, &app, &page.items, true).await?;
        Ok(OpticalImportConnectionPayload::new(
            page,
            viewer.as_ref(),
            &mut loaded,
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
    /// now. What a read for chosen titles copies is in `opticalStartCheck`.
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

    /// The stills of the disc's titles that come ahead of its read, by title,
    /// each listed as it comes: `opticalImportChanged` names the import then.
    /// They stay when the read's own previews can be asked for. Visible to
    /// whoever may see the import.
    async fn optical_early_previews(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
    ) -> GqlResult<OpticalEarlyPreviewsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.optical_early_previews(&actor, import_id.as_str())
            .await
            .map(|status| OpticalEarlyPreviewsPayload::new(import_id.as_str(), status))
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
    /// key of its own. It is never returned. Turns `autoFallback` on; turned
    /// off afterwards, it stays off until a key is given again. Needs the
    /// system settings permission. Refused with `OPTICAL_MAKEMKV_KEY_INVALID` for what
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
    /// handed to is told to drop it. Turns `autoFallback` off. Needs the
    /// system settings permission. Changes nothing when none is kept.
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
    /// the inspection ends. A disc has one open import: while the disc of one
    /// stays in the drive that import's id is returned and nothing is
    /// inspected. A disc put in again, or whose worker restarted, is
    /// recognized once it is inspected: the inspection then ends `CANCELLED`
    /// with the open import in `sameDiscImportId`. Refusals carry an `OPTICAL_*` reason with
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
    /// `SELECTED_TITLES` needs first, so that `opticalStartCheck` can say
    /// which can be read alone. `startOpticalImport` does it by itself. It opens the disc, which takes about a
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

    /// Start the read of an inspected disc for a library title, and return
    /// the import. Scryer's share of the space is reserved first. A start
    /// while the read is queued or running changes nothing. Needs the import resolving permission in the title's library.
    /// Refusals carry an `OPTICAL_*` reason; a space refusal has
    /// `requiredBytes` and `availableBytes` beside it, and a quality
    /// profile that does not exist is refused with
    /// `OPTICAL_PROFILE_NOT_FOUND`.
    ///
    /// Titles are transcoded with the transcode profile the quality profile
    /// names. Where it names none they are remuxed: their streams are copied
    /// and nothing is encoded. A title MakeMKV wrote in a read of
    /// `SELECTED_TITLES` goes on to that with nothing more asked.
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
    /// A read of `SELECTED_TITLES` needs the disc scanned for its titles.
    /// When it was not, the start does that first: `startWaiting` is true
    /// while the scan runs, `titleScan` says how it goes, and the read is
    /// queued once it ends, whoever is watching and across a restart. A scan
    /// that fails has the whole disc read. A start that cannot go on then
    /// ends with its reason in `attentionCode`; what is chosen in `draft` by
    /// then is what is read. A start while the disc is scanned waits as well.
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
            desc = "The quality profile the chosen titles are made with: transcoded with the transcode profile it names, or remuxed when it names none. Absent: the one the import was started with before, else the profile the title resolves to, its own or the one it inherits."
        )]
        quality_profile_id: Option<ID>,
        #[graphql(
            desc = "What the read copies. Absent: Scryer decides from `titles`. It reads the whole disc when they are 80% or more of the disc's title data, what titles share counted once, when a size is not known, or when they cannot be read alone; otherwise only them. Without `titles` it goes on as the import was read before, and reads the whole disc the first time."
        )]
        copy_mode: Option<OpticalCopyModeValue>,
        #[graphql(
            desc = "The titles to import, each once, and all that a read of `SELECTED_TITLES` reads; those `REMOVED` in `draft` are left out. Absent: those already chosen, or before the first start those `CHOSEN` in `draft` for this library title; a whole disc can then be read and its titles confirmed later."
        )]
        titles: Option<Vec<OpticalSelectedTitleInput>>,
        #[graphql(
            desc = "What is answered ahead, in place of what the import has. Absent: the import's answers stay."
        )]
        answers: Option<OpticalImportAnswersInput>,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        app.start_optical_import(
            &actor,
            import_id.as_str(),
            title_id.as_str(),
            quality_profile_id.as_ref().map(|id| id.as_str()),
            read_choice(copy_mode, titles, answers),
        )
        .await
        .map_err(to_gql_error)?;
        let row = app
            .optical_import(&actor, import_id.as_str())
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Pick the library title an open import goes into, and its quality
    /// profile; null takes the one the title has. Kept in the import's
    /// `draft`; nothing starts. Another title than before lets go of the
    /// titles chosen and left out, and of the `existingFiles` answer, which
    /// were for the earlier one. Picking what is picked changes nothing.
    /// Needs the import resolving permission in the title's library. Refused
    /// with `OPTICAL_SELECTION_LOCKED` while a start waits and once the
    /// disc's read is under way or done, with `OPTICAL_PROFILE_NOT_FOUND`
    /// for a profile that does not exist, and with `OPTICAL_IMPORT_ENDED` for
    /// an import that ended.
    async fn set_optical_import_target(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "The library title; null for none.")] title_id: Option<ID>,
        #[graphql(desc = "The quality profile; null for the library title's own.")]
        quality_profile_id: Option<ID>,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let row = app
            .set_optical_import_target(
                &actor,
                import_id.as_str(),
                title_id.as_ref().map(|id| id.as_str()),
                quality_profile_id.as_ref().map(|id| id.as_str()),
            )
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Change what is picked for some titles of an open import's disc, all
    /// at once, in the import's `draft`. Titles not named stay as they are,
    /// and an edit that changes nothing writes nothing.
    ///
    /// With `origin` `OPERATOR` each title becomes what is given; an episode
    /// given to it leaves a title that held it by suggestion. With
    /// `SUGGESTED` a title is filled in only where the operator has not
    /// chosen, left out or removed it and no other title holds an episode of
    /// it, and nothing is while a start waits; the rest of the edit still
    /// counts, and `draft` tells what was taken.
    ///
    /// A `REMOVED` title is in no read, no size and no start until it is
    /// `UNDECIDED` or `CHOSEN` again. Refused with
    /// `OPTICAL_SELECTION_INVALID` or `OPTICAL_SELECTION_TOO_LARGE` for an
    /// edit of the wrong shape, with `OPTICAL_EPISODE_NOT_IN_TITLE` for an
    /// episode that is not one of the library title picked, with
    /// `OPTICAL_SELECTION_LOCKED` for removing
    /// a title the import was confirmed with (confirm it without that title
    /// first), and with `OPTICAL_IMPORT_ENDED` for an import that ended.
    /// Whether the disc has the titles is checked when the import starts.
    async fn edit_optical_import_titles(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "Whose edit it is.")] origin: OpticalDraftOriginValue,
        #[graphql(desc = "The titles that change, each once.")] titles: Vec<OpticalDraftTitleInput>,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let edits: Vec<_> = titles.into_iter().map(Into::into).collect();
        let row = app
            .edit_optical_import_titles(&actor, import_id.as_str(), origin.into(), &edits)
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
    }

    /// Keep how the titles of an open import's disc are split by chapters,
    /// in place of every split kept in its `draft`. Refused with
    /// `OPTICAL_SELECTION_INVALID` or `OPTICAL_SELECTION_TOO_LARGE` for
    /// splits of the wrong shape, and with `OPTICAL_IMPORT_ENDED` for an
    /// import that ended.
    async fn set_optical_import_pieces(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The optical import.")] import_id: ID,
        #[graphql(desc = "Every title split or kept whole, each once.")] pieces: Vec<
            OpticalTitlePiecesInput,
        >,
    ) -> GqlResult<OpticalImportPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let viewer = import_viewer(ctx, &app, &actor, false).await?;
        let pieces = pieces.into_iter().map(Into::into).collect();
        let row = app
            .set_optical_import_pieces(&actor, import_id.as_str(), pieces)
            .await
            .map_err(to_gql_error)?;
        import_payload(ctx, &app, row, viewer.as_ref()).await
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

    /// Change what was answered ahead for an open import, before or after its
    /// read is started. A title held for want of an answer now given goes on: one
    /// held with `OPTICAL_READ_UNVOUCHED` when `acceptUnvouched` is true,
    /// and one held with `OPTICAL_EXISTING_FILE_KEPT` when `existingFiles`
    /// is `REPLACE`. Needs the import resolving permission in the title's
    /// library once the import has one. Refused with `OPTICAL_IMPORT_ENDED`
    /// for an import that ended.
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
    /// registration with `OPTICAL_READER_REGISTRATION_REQUIRED`. libdvdcss is
    /// refused for anything but a DVD with `OPTICAL_READER_UNAVAILABLE`.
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
                    scryer_application::optical::refusal::OpticalReason::PreviewNotFound,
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
