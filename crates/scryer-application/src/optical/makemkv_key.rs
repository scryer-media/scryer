//! The operator's MakeMKV registration key: kept with the settings, sealed
//! with the instance key, and handed to each worker that reads discs with
//! MakeMKV and has no key of its own. Nothing reads it back out of Scryer.
use std::collections::BTreeSet;

use super::refusal::OpticalReason;
use super::settings::AUTO_FALLBACK;
use crate::settings::keys::{SETTINGS_SCOPE_SYSTEM, SETTINGS_SOURCE_TYPED_GRAPHQL};
use crate::{AppError, AppResult, AppUseCase, User};
use scryer_domain::{AppPermission, OpticalReaderRegistration};
use scryer_transcode_link::checkin::{Reader, Registration};
use scryer_transcode_link::keys::MakeMkvKey;
use scryer_transcode_link::messages::ReaderKind;
use tracing::warn;

/// The setting that holds the key, a sensitive one.
pub const SETTING: &str = "optical.makemkv_key";

/// The kept key as link-ups and check-ins ask for it, so none of them reads
/// the settings again.
#[derive(Clone, Debug, Default)]
pub(crate) enum KeptMakeMkvKey {
    /// Not read since the start or the last change.
    #[default]
    Unread,
    /// No key is kept.
    Absent,
    Present(MakeMkvKey),
}

/// The key each connected worker is to hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MakeMkvKeyOffer {
    /// `None` when no key is kept or disc import is off.
    pub key: Option<MakeMkvKey>,
    /// The workers Scryer reads no disc on: none of them is handed a key.
    pub disabled_workers: BTreeSet<String>,
}

impl MakeMkvKeyOffer {
    /// The key the worker `worker_id` is to hold.
    pub fn key_for(&self, worker_id: &str) -> Option<&MakeMkvKey> {
        self.key
            .as_ref()
            .filter(|_| !self.disabled_workers.contains(worker_id))
    }
}

/// Where a reader's registration comes from, as its worker reports it;
/// `None` for a reader that needs none.
pub fn reader_registration(reader: &Reader) -> Option<OpticalReaderRegistration> {
    if reader.kind != ReaderKind::MakeMkv {
        return None;
    }
    Some(match reader.registration {
        // A worker that does not say takes no key.
        None => OpticalReaderRegistration::Unsupported,
        Some(Registration::Worker) => OpticalReaderRegistration::Worker,
        Some(Registration::Core) => OpticalReaderRegistration::Scryer,
        Some(Registration::None) => OpticalReaderRegistration::Unregistered,
        Some(Registration::Unknown) => OpticalReaderRegistration::Unknown,
    })
}

impl AppUseCase {
    /// The kept key, read from the settings once and kept until it changes.
    async fn makemkv_key(&self) -> AppResult<Option<MakeMkvKey>> {
        let mut kept = self.runtime.imports.optical_makemkv_key.lock().await;
        match &*kept {
            KeptMakeMkvKey::Present(key) => return Ok(Some(key.clone())),
            KeptMakeMkvKey::Absent => return Ok(None),
            KeptMakeMkvKey::Unread => {}
        }
        let key = self
            .read_setting_string_value(SETTING, None)
            .await?
            .and_then(MakeMkvKey::take);
        *kept = match &key {
            Some(key) => KeptMakeMkvKey::Present(key.clone()),
            None => KeptMakeMkvKey::Absent,
        };
        Ok(key)
    }

    /// Whether a MakeMKV registration key is kept. The key itself is never
    /// given back.
    pub async fn optical_makemkv_key_set(&self, actor: &User) -> AppResult<bool> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        Ok(self.makemkv_key().await?.is_some())
    }

    /// Keep `key` as the MakeMKV registration key, replacing the one kept,
    /// and hand it to the connected workers that take one. In the same write
    /// reads fall back to MakeMKV from now on, until the operator turns that
    /// off. Refuses with `OPTICAL_MAKEMKV_KEY_INVALID` what cannot be a key.
    pub async fn set_optical_makemkv_key(&self, actor: &User, key: String) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        // The refusal says nothing of what was entered.
        let key = MakeMkvKey::take(key).ok_or_else(|| {
            AppError::validation_refused(
                OpticalReason::MakemkvKeyInvalid,
                "That is not a MakeMKV registration key.",
            )
        })?;
        let key_json = scryer_codec::json::to_string(&key.expose())
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let stored = {
            // Held across the write, so no read of the old key is kept
            // after it.
            let mut kept = self.runtime.imports.optical_makemkv_key.lock().await;
            let stored = self
                .services
                .config
                .settings
                .upsert_global_settings_json(
                    SETTINGS_SCOPE_SYSTEM,
                    &[
                        (SETTING.to_owned(), key_json),
                        (AUTO_FALLBACK.to_owned(), "true".to_owned()),
                    ],
                    SETTINGS_SOURCE_TYPED_GRAPHQL,
                    Some(actor.id.clone()),
                )
                .await;
            *kept = KeptMakeMkvKey::Unread;
            stored
        };
        stored?;
        self.makemkv_key_changed(actor, scryer_domain::ConfigurationChangeAction::Saved)
            .await;
        Ok(())
    }

    /// Stop keeping the MakeMKV registration key and falling back to
    /// MakeMKV; every worker that was handed it is told to drop it. Nothing
    /// happens when none is kept.
    pub async fn remove_optical_makemkv_key(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        if self.makemkv_key().await?.is_none() {
            return Ok(());
        }
        // First, so a stop in between leaves the key in place and removable.
        self.upsert_system_setting_json(AUTO_FALLBACK, &false, Some(actor.id.clone()))
            .await?;
        let removed = {
            let mut kept = self.runtime.imports.optical_makemkv_key.lock().await;
            let removed = self
                .services
                .config
                .settings
                .delete_setting_value(SETTINGS_SCOPE_SYSTEM, SETTING, None)
                .await;
            *kept = KeptMakeMkvKey::Unread;
            removed
        };
        removed?;
        self.makemkv_key_changed(actor, scryer_domain::ConfigurationChangeAction::Deleted)
            .await;
        Ok(())
    }

    async fn makemkv_key_changed(
        &self,
        actor: &User,
        action: scryer_domain::ConfigurationChangeAction,
    ) {
        self.announce_optical_makemkv_key().await;
        // The change is named, never the key.
        self.emit_configuration_changed_event(actor, "optical_makemkv_key", None, action)
            .await;
        self.publish_settings_changed(vec![SETTING.to_owned(), AUTO_FALLBACK.to_owned()]);
    }

    /// The key workers are to hold now. With disc import off, none.
    pub async fn optical_makemkv_key_offer(&self) -> AppResult<MakeMkvKeyOffer> {
        let access = self.optical_key_access().await?;
        if !access.enabled {
            return Ok(MakeMkvKeyOffer::default());
        }
        Ok(MakeMkvKeyOffer {
            key: self.makemkv_key().await?,
            disabled_workers: access.disabled_workers.clone(),
        })
    }

    /// Hand the key to every connected worker that is to hold it, and
    /// withdraw it from those that are not.
    pub(crate) async fn announce_optical_makemkv_key(&self) {
        match self.optical_makemkv_key_offer().await {
            Ok(offer) => self
                .services
                .config
                .transcode_worker_connections
                .announce_makemkv_key(&offer),
            Err(error) => {
                warn!(error = %error, "could not read the MakeMKV key handed to workers");
            }
        }
    }
}
