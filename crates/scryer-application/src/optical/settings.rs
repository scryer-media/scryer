//! Typed optical settings. The worker receives paths only through its
//! launch arguments, never from a job or a navigation request.
use super::refusal;
use crate::{AppError, AppResult, AppUseCase, User};
use scryer_domain::AppPermission;
use scryer_transcode_link::checkin::MAX_DEVICES;

pub const ENABLED: &str = "optical.enabled";
pub const AUTO_FALLBACK: &str = "optical.auto_fallback";
pub const EJECT_AFTER_READ: &str = "optical.eject_after_read";
pub const LOCAL_WORKER_ENABLED: &str = "optical.local_worker_enabled";
pub const LOCAL_WORKER_DRIVES: &str = "optical.local_worker_drives";
pub const FREEMKV_KEYDB_PATH: &str = "optical.freemkv_keydb_path";
pub const MAKEMKV_PATH: &str = "optical.makemkv_path";
pub const MAKEMKV_REGISTERED: &str = "optical.makemkv_registered";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalSettings {
    pub enabled: bool,
    pub auto_fallback: bool,
    pub eject_after_read: bool,
    pub local_worker_enabled: bool,
    pub local_worker_drives: Vec<String>,
    pub freemkv_keydb_path: Option<String>,
    pub makemkv_path: Option<String>,
    pub makemkv_registered: bool,
}

impl Default for OpticalSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_fallback: true,
            eject_after_read: false,
            local_worker_enabled: false,
            local_worker_drives: Vec::new(),
            freemkv_keydb_path: None,
            makemkv_path: None,
            makemkv_registered: false,
        }
    }
}

impl OpticalSettings {
    /// The stored value of every optical setting, checked first.
    pub fn setting_values(&self) -> AppResult<Vec<(String, String)>> {
        let mut paths = self
            .local_worker_drives
            .iter()
            .chain(self.freemkv_keydb_path.iter())
            .chain(self.makemkv_path.iter());
        if self.local_worker_drives.len() > MAX_DEVICES
            || paths.any(|p| {
                p.len() > 4096
                    || p.trim().is_empty()
                    || p.trim() != p
                    || p.chars().any(char::is_control)
            })
        {
            return Err(AppError::validation_refused(
                refusal::SETTING_INVALID,
                "Check the optical device and reader paths.",
            ));
        }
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
                LOCAL_WORKER_ENABLED.to_owned(),
                serde_json::json!(self.local_worker_enabled).to_string(),
            ),
            (
                LOCAL_WORKER_DRIVES.to_owned(),
                serde_json::json!(self.local_worker_drives).to_string(),
            ),
            (
                FREEMKV_KEYDB_PATH.to_owned(),
                serde_json::json!(self.freemkv_keydb_path).to_string(),
            ),
            (
                MAKEMKV_PATH.to_owned(),
                serde_json::json!(self.makemkv_path).to_string(),
            ),
            (
                MAKEMKV_REGISTERED.to_owned(),
                serde_json::json!(self.makemkv_registered).to_string(),
            ),
        ])
    }
}

impl AppUseCase {
    pub(crate) async fn optical_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(ENABLED, None)
            .await?
            .unwrap_or(false))
    }

    pub async fn optical_settings(&self, actor: &User) -> AppResult<OpticalSettings> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        Ok(OpticalSettings {
            enabled: self
                .read_setting_bool_value(ENABLED, None)
                .await?
                .unwrap_or(false),
            auto_fallback: self
                .read_setting_bool_value(AUTO_FALLBACK, None)
                .await?
                .unwrap_or(true),
            eject_after_read: self
                .read_setting_bool_value(EJECT_AFTER_READ, None)
                .await?
                .unwrap_or(false),
            local_worker_enabled: self
                .read_setting_bool_value(LOCAL_WORKER_ENABLED, None)
                .await?
                .unwrap_or(false),
            local_worker_drives: self
                .read_setting_json_value(LOCAL_WORKER_DRIVES, None)
                .await?
                .unwrap_or_default(),
            freemkv_keydb_path: self
                .read_setting_string_value(FREEMKV_KEYDB_PATH, None)
                .await?,
            makemkv_path: self.read_setting_string_value(MAKEMKV_PATH, None).await?,
            makemkv_registered: self
                .read_setting_bool_value(MAKEMKV_REGISTERED, None)
                .await?
                .unwrap_or(false),
        })
    }

    pub async fn update_optical_settings(
        &self,
        actor: &User,
        input: OpticalSettings,
    ) -> AppResult<OpticalSettings> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let values = input.setting_values()?;
        self.services
            .config
            .settings
            .upsert_global_settings_json(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                &values,
                crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                Some(actor.id.clone()),
            )
            .await?;
        self.ring_transcode_queue();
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
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_by_default_and_invalid_device_lists_are_rejected() {
        let mut settings = OpticalSettings::default();
        assert!(!settings.enabled && !settings.local_worker_enabled && !settings.eject_after_read);
        assert!(settings.auto_fallback);
        assert_eq!(settings.setting_values().unwrap().len(), 8);
        settings.local_worker_drives = vec!["/dev/sr0".into(); MAX_DEVICES + 1];
        assert_eq!(
            settings.setting_values().unwrap_err().validation_reason(),
            Some(refusal::SETTING_INVALID)
        );
        settings.local_worker_drives = vec!["/dev/sr0\n".into()];
        assert!(settings.setting_values().is_err());
    }
}
