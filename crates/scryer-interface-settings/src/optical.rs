use async_graphql::{Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject};
use scryer_application::optical::{inventory::OpticalDrive, settings::OpticalSettings};
use scryer_interface_core::{actor_from_ctx, app_from_ctx, to_gql_error};
use scryer_transcode_link::checkin::{DiscFormat, DriveState};

use crate::optical_imports::{
    OpticalDiscTitleConnectionPayload, OpticalImportConnectionPayload, OpticalImportPayload,
    OpticalImportStateValue,
};

/// Optical import settings. Paths here reach only Scryer's own worker, as
/// its launch arguments; a remote worker takes its own from its command line.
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
    /// Whether Scryer's own worker reads discs. It does so only while
    /// optical imports are on as well.
    local_worker_enabled: bool,
    /// Drives Scryer's own worker is limited to, as device paths; empty for
    /// every optical drive it finds.
    local_worker_drives: Vec<String>,
    /// FreeMKV's key file for Scryer's own worker.
    freemkv_keydb_path: Option<String>,
    /// The MakeMKV executable for Scryer's own worker; without it MakeMKV is
    /// never run there.
    makemkv_path: Option<String>,
    /// Whether a MakeMKV registration is present on Scryer's host, for a
    /// host where the worker cannot detect one.
    makemkv_registered: bool,
}

impl From<OpticalSettings> for OpticalSettingsPayload {
    fn from(value: OpticalSettings) -> Self {
        Self {
            enabled: value.enabled,
            auto_fallback: value.auto_fallback,
            eject_after_read: value.eject_after_read,
            local_worker_enabled: value.local_worker_enabled,
            local_worker_drives: value.local_worker_drives,
            freemkv_keydb_path: value.freemkv_keydb_path,
            makemkv_path: value.makemkv_path,
            makemkv_registered: value.makemkv_registered,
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
    /// Whether Scryer's own worker reads discs.
    local_worker_enabled: bool,
    /// Device paths Scryer's own worker is limited to; empty for every drive.
    local_worker_drives: Vec<String>,
    /// FreeMKV's key file for Scryer's own worker; null for none.
    freemkv_keydb_path: Option<String>,
    /// The MakeMKV executable for Scryer's own worker; null for none.
    makemkv_path: Option<String>,
    /// Whether a MakeMKV registration is present on Scryer's host.
    makemkv_registered: bool,
}

impl From<UpdateOpticalSettingsInput> for OpticalSettings {
    fn from(value: UpdateOpticalSettingsInput) -> Self {
        // A blank text field means no path, not a path of spaces.
        let path = |value: Option<String>| value.filter(|path| !path.trim().is_empty());
        Self {
            enabled: value.enabled,
            auto_fallback: value.auto_fallback,
            eject_after_read: value.eject_after_read,
            local_worker_enabled: value.local_worker_enabled,
            local_worker_drives: value
                .local_worker_drives
                .into_iter()
                .filter(|drive| !drive.trim().is_empty())
                .collect(),
            freemkv_keydb_path: path(value.freemkv_keydb_path),
            makemkv_path: path(value.makemkv_path),
            makemkv_registered: value.makemkv_registered,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_paths_save_as_none_and_blank_drives_drop() {
        let settings: OpticalSettings = UpdateOpticalSettingsInput {
            enabled: true,
            auto_fallback: false,
            eject_after_read: true,
            local_worker_enabled: true,
            local_worker_drives: vec!["  ".into(), "/dev/sr0".into(), String::new()],
            freemkv_keydb_path: Some("   ".into()),
            makemkv_path: Some(String::new()),
            makemkv_registered: true,
        }
        .into();
        assert_eq!(settings.local_worker_drives, vec!["/dev/sr0".to_string()]);
        assert_eq!(settings.freemkv_keydb_path, None);
        assert_eq!(settings.makemkv_path, None);
        assert!(settings.enabled && settings.eject_after_read && !settings.auto_fallback);
    }
}
