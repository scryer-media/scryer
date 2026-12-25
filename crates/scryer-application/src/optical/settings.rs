//! Typed optical settings. Every worker, Scryer's own among them, finds its
//! drives and readers itself; Scryer stores only whether optical imports are
//! on, how a read falls back and ends, and which workers it reads no disc
//! on.
use std::collections::BTreeSet;
use std::sync::Arc;

use super::refusal;
use crate::{AppError, AppResult, AppUseCase, User};
use scryer_domain::{AppPermission, OpticalCopyMode};

pub const ENABLED: &str = "optical.enabled";
pub const AUTO_FALLBACK: &str = "optical.auto_fallback";
pub const EJECT_AFTER_READ: &str = "optical.eject_after_read";
/// What a disc read copies unless its start says otherwise, as an
/// [`OpticalCopyMode`]'s code.
pub const COPY_MODE: &str = "optical.copy_mode";
/// The ids of the workers Scryer reads no disc on, as a JSON list. A worker
/// not listed reads discs.
pub const DISABLED_WORKERS: &str = "optical.disabled_workers";

/// The most workers the disabled list holds.
pub const MAX_DISABLED_WORKERS: usize = 4096;

/// What a worker's key file fetch is checked against: whether disc import
/// is on, and the workers Scryer reads no disc on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalKeyAccess {
    pub enabled: bool,
    pub disabled_workers: BTreeSet<String>,
}

impl OpticalKeyAccess {
    /// Whether the worker `worker_id` may fetch key files.
    pub fn allows(&self, worker_id: &str) -> bool {
        self.enabled && !self.disabled_workers.contains(worker_id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalSettings {
    pub enabled: bool,
    pub auto_fallback: bool,
    pub eject_after_read: bool,
    pub copy_mode: OpticalCopyMode,
}

impl Default for OpticalSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_fallback: true,
            eject_after_read: false,
            copy_mode: OpticalCopyMode::WholeDisc,
        }
    }
}

impl OpticalSettings {
    /// The stored value of every optical setting.
    pub fn setting_values(&self) -> AppResult<Vec<(String, String)>> {
        Ok(vec![
            (
                ENABLED.to_owned(),
                serde_json::json!(self.enabled).to_string(),
            ),
            (
                AUTO_FALLBACK.to_owned(),
                serde_json::json!(self.auto_fallback).to_string(),
            ),
            (
                EJECT_AFTER_READ.to_owned(),
                serde_json::json!(self.eject_after_read).to_string(),
            ),
            (
                COPY_MODE.to_owned(),
                serde_json::json!(self.copy_mode.as_str()).to_string(),
            ),
        ])
    }
}

/// A worker id as the disabled list keeps it: what a worker's id can be.
fn valid_worker_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 256
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
}

/// The refusal for a worker whose disc reading Scryer has turned off.
pub fn worker_disabled(worker_id: &str) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::OpticalReason::WorkerDisabled.code(),
        "Disc reading is turned off for this worker.",
        vec![crate::RefusalFact::new("workerId", worker_id)],
    )
}

/// The refusal for a worker that is paused on its machine.
pub fn worker_paused(worker_id: &str) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::OpticalReason::WorkerPaused.code(),
        "The worker is paused on its machine and takes no new disc work.",
        vec![crate::RefusalFact::new(
            refusal::OpticalFactKey::WorkerId.code(),
            worker_id,
        )],
    )
}

/// The refusal for a worker whose ffmpeg does no disc and menu work.
pub fn worker_ffmpeg_unsupported(worker_id: &str) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::OpticalReason::WorkerFfmpegUnsupported.code(),
        "The worker does not run the version of Scryer's own ffmpeg that disc and menu work needs.",
        vec![crate::RefusalFact::new(
            refusal::OpticalFactKey::WorkerId.code(),
            worker_id,
        )],
    )
}

impl AppUseCase {
    pub(crate) async fn optical_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(ENABLED, None)
            .await?
            .unwrap_or(false))
    }

    /// What a disc read copies when its start does not say.
    pub(crate) async fn optical_copy_mode(&self) -> AppResult<OpticalCopyMode> {
        Ok(OpticalCopyMode::of_setting(
            self.read_setting_string_value(COPY_MODE, None)
                .await?
                .as_deref(),
        ))
    }

    /// The workers Scryer reads no disc on. A stored list that does not
    /// read is an empty one: every worker reads.
    pub(crate) async fn optical_disabled_workers(&self) -> AppResult<BTreeSet<String>> {
        Ok(self
            .read_setting_string_value(DISABLED_WORKERS, None)
            .await?
            .and_then(|json| scryer_codec::json::from_str(&json).ok())
            .unwrap_or_default())
    }

    /// Whether Scryer reads discs on the worker `worker_id`; on unless an
    /// administrator turned it off.
    pub async fn optical_worker_enabled(&self, worker_id: &str) -> AppResult<bool> {
        Ok(!self.optical_disabled_workers().await?.contains(worker_id))
    }

    /// Refuses with `OPTICAL_WORKER_DISABLED` when Scryer reads no disc on
    /// the worker, and with `OPTICAL_WORKER_FFMPEG_UNSUPPORTED` when its
    /// ffmpeg does no disc and menu work.
    pub(crate) async fn ensure_optical_worker_reads(&self, worker_id: &str) -> AppResult<()> {
        if !self.optical_worker_enabled(worker_id).await? {
            return Err(worker_disabled(worker_id));
        }
        if self.optical_worker_lacks_ffmpeg(worker_id) {
            return Err(worker_ffmpeg_unsupported(worker_id));
        }
        Ok(())
    }

    /// As [`Self::ensure_optical_worker_reads`], for disc work that starts at
    /// once instead of waiting in the queue: refuses with
    /// `OPTICAL_WORKER_PAUSED` too while the worker is paused on its machine.
    pub(crate) async fn ensure_optical_worker_takes_work(&self, worker_id: &str) -> AppResult<()> {
        self.ensure_optical_worker_reads(worker_id).await?;
        if self.transcode_worker_paused(worker_id) {
            return Err(worker_paused(worker_id));
        }
        Ok(())
    }

    /// Whether the worker is connected with an ffmpeg that does no disc and
    /// menu work. One that is not connected says nothing of its ffmpeg:
    /// whoever asks finds it gone.
    pub(crate) fn optical_worker_lacks_ffmpeg(&self, worker_id: &str) -> bool {
        let connections = &self.services.config.transcode_worker_connections;
        connections
            .optical_workers()
            .iter()
            .any(|worker| worker.worker_id == worker_id)
            && !connections
                .disc_and_menu_workers()
                .iter()
                .any(|able| able == worker_id)
    }

    /// Turn disc reading on or off for one worker, Scryer's own included.
    /// Off, Scryer lists none of its drives and inspects or reads none, and
    /// Scryer's own worker is started without disc reading. Refuses with
    /// `OPTICAL_SETTING_INVALID` for an id no worker can have, or when the
    /// list is full.
    pub async fn set_optical_worker_enabled(
        &self,
        actor: &User,
        worker_id: &str,
        enabled: bool,
    ) -> AppResult<bool> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let invalid = || {
            AppError::validation_refused(
                refusal::OpticalReason::SettingInvalid.code(),
                "Check the worker the setting is for.",
            )
        };
        if !valid_worker_id(worker_id) {
            return Err(invalid());
        }
        let mut disabled = self.optical_disabled_workers().await?;
        let changed = if enabled {
            disabled.remove(worker_id)
        } else {
            disabled.insert(worker_id.to_owned())
        };
        if !changed {
            return Ok(enabled);
        }
        if disabled.len() > MAX_DISABLED_WORKERS {
            return Err(invalid());
        }
        let values = vec![(
            DISABLED_WORKERS.to_owned(),
            serde_json::json!(disabled).to_string(),
        )];
        self.store_optical_settings(actor, values).await?;
        Ok(enabled)
    }

    pub async fn optical_settings(&self, actor: &User) -> AppResult<OpticalSettings> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        Ok(OpticalSettings {
            enabled: self.optical_enabled().await?,
            auto_fallback: self
                .read_setting_bool_value(AUTO_FALLBACK, None)
                .await?
                .unwrap_or(true),
            eject_after_read: self
                .read_setting_bool_value(EJECT_AFTER_READ, None)
                .await?
                .unwrap_or(false),
            copy_mode: self.optical_copy_mode().await?,
        })
    }

    pub async fn update_optical_settings(
        &self,
        actor: &User,
        input: OpticalSettings,
    ) -> AppResult<OpticalSettings> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        self.store_optical_settings(actor, input.setting_values()?)
            .await?;
        Ok(input)
    }

    /// Whether disc import is on and the workers Scryer reads no disc on,
    /// read from the settings once and kept until they change.
    pub(crate) async fn optical_key_access(&self) -> AppResult<Arc<OpticalKeyAccess>> {
        let mut cached = self.runtime.imports.optical_key_access.lock().await;
        if let Some(access) = cached.as_ref() {
            return Ok(access.clone());
        }
        let access = Arc::new(OpticalKeyAccess {
            enabled: self.optical_enabled().await?,
            disabled_workers: self.optical_disabled_workers().await?,
        });
        *cached = Some(access.clone());
        Ok(access)
    }

    async fn store_optical_settings(
        &self,
        actor: &User,
        values: Vec<(String, String)>,
    ) -> AppResult<()> {
        {
            // Held across the write, so no read of the old values is kept
            // after it.
            let mut access = self.runtime.imports.optical_key_access.lock().await;
            let stored = self
                .services
                .config
                .settings
                .upsert_global_settings_json(
                    crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                    &values,
                    crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                    Some(actor.id.clone()),
                )
                .await;
            *access = None;
            stored?;
        }
        // The dispatcher starts Scryer's own worker again on the new
        // setting; the SSH hosts' workers are brought in line here.
        self.ring_transcode_queue();
        self.reconcile_ssh_workers_after_change().await;
        self.announce_optical_key_files().await;
        self.announce_optical_makemkv_key().await;
        self.emit_configuration_changed_event(
            actor,
            "optical_settings",
            None,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        let _ = self
            .runtime
            .events
            .settings_changed_broadcast
            .send(values.into_iter().map(|(key, _)| key).collect());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_by_default_and_worker_ids_are_checked() {
        let settings = OpticalSettings::default();
        assert!(!settings.enabled && !settings.eject_after_read);
        assert!(settings.auto_fallback);
        assert_eq!(settings.setting_values().unwrap().len(), 4);
        assert!(valid_worker_id("local"));
        assert!(valid_worker_id("worker-1.lan:7"));
        for bad in ["", "a b", "../x", "a\nb", &"w".repeat(257)] {
            assert!(!valid_worker_id(bad), "{bad}");
        }
        assert_eq!(
            worker_disabled("w").validation_reason(),
            Some(refusal::OpticalReason::WorkerDisabled.code())
        );
    }
}
