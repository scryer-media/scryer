//! The operator's MakeMKV registration key: what is kept, who may change it,
//! and what connected workers are told.

use super::*;
use crate::optical::makemkv_key::{MakeMkvKeyOffer, SETTING, reader_registration};
use crate::optical::refusal::OpticalReason;
use crate::optical::settings::OpticalSettings;
use crate::settings::keys::SETTINGS_SCOPE_SYSTEM;
use scryer_domain::OpticalReaderRegistration;
use scryer_transcode_link::checkin::{Reader, ReaderMissing, Registration};
use scryer_transcode_link::keys::MakeMkvKey;
use scryer_transcode_link::messages::ReaderKind;

const KEY: &str = "T-synthetic-fixture-key";
const NEXT_KEY: &str = "T-synthetic-fixture-key-2";

/// Keeps every offer made to the connected workers.
#[derive(Default)]
struct OfferLog(std::sync::Mutex<Vec<MakeMkvKeyOffer>>);

impl OfferLog {
    /// The keys offered to `worker` since the last call, one per offer.
    fn take(&self, worker: &str) -> Vec<Option<String>> {
        std::mem::take(&mut *self.0.lock().unwrap())
            .iter()
            .map(|offer| offer.key_for(worker).map(|key| key.expose().to_string()))
            .collect()
    }
}

#[async_trait::async_trait]
impl crate::transcoding::workers::TranscodeWorkerConnections for OfferLog {
    async fn end_connections(&self, _worker_id: &str) {}

    fn announce_makemkv_key(&self, offer: &MakeMkvKeyOffer) {
        self.0.lock().unwrap().push(offer.clone());
    }
}

fn app_with_offers() -> (AppUseCase, Arc<StoredSettingsRepo>, Arc<OfferLog>) {
    let mut app = bootstrap_media_request_app().app;
    let settings = Arc::new(StoredSettingsRepo::default());
    let offers = Arc::new(OfferLog::default());
    app.services.config.settings = settings.clone();
    app.services.config.transcode_worker_connections = offers.clone();
    (app, settings, offers)
}

fn settings_with(enabled: bool) -> OpticalSettings {
    OpticalSettings {
        enabled,
        ..OpticalSettings::default()
    }
}

#[tokio::test]
async fn a_kept_key_is_offered_on_every_change_and_withdrawn_when_removed() {
    let (app, settings, offers) = app_with_offers();
    let admin = test_admin_user();
    app.update_optical_settings(&admin, settings_with(true))
        .await
        .expect("disc import on");
    assert_eq!(offers.take("w"), [None], "no key is kept yet");
    assert!(!app.optical_makemkv_key_set(&admin).await.unwrap());

    app.set_optical_makemkv_key(&admin, format!("  {KEY}\n"))
        .await
        .expect("the key is kept");
    assert!(app.optical_makemkv_key_set(&admin).await.unwrap());
    assert_eq!(offers.take("w"), [Some(KEY.to_owned())]);

    app.set_optical_makemkv_key(&admin, NEXT_KEY.to_owned())
        .await
        .expect("the key is replaced");
    assert_eq!(offers.take("w"), [Some(NEXT_KEY.to_owned())]);

    // A worker Scryer reads no disc on is to hold none; the others keep it.
    app.set_optical_worker_enabled(&admin, "w", false)
        .await
        .expect("worker off");
    let offer = app.optical_makemkv_key_offer().await.unwrap();
    assert!(offer.key_for("w").is_none());
    assert_eq!(
        offer.key_for("other").map(|key| key.expose().to_string()),
        Some(NEXT_KEY.to_owned())
    );
    assert_eq!(offers.take("w"), [None]);
    app.set_optical_worker_enabled(&admin, "w", true)
        .await
        .expect("worker on");
    assert_eq!(offers.take("w"), [Some(NEXT_KEY.to_owned())]);

    app.update_optical_settings(&admin, settings_with(false))
        .await
        .expect("disc import off");
    assert_eq!(offers.take("w"), [None]);
    assert!(
        app.optical_makemkv_key_set(&admin).await.unwrap(),
        "turning disc import off keeps the key"
    );
    app.update_optical_settings(&admin, settings_with(true))
        .await
        .expect("disc import on");
    assert_eq!(offers.take("w"), [Some(NEXT_KEY.to_owned())]);

    app.remove_optical_makemkv_key(&admin)
        .await
        .expect("the key is removed");
    assert_eq!(offers.take("w"), [None]);
    assert!(!app.optical_makemkv_key_set(&admin).await.unwrap());
    assert_eq!(
        settings.get_value(SETTINGS_SCOPE_SYSTEM, SETTING).await,
        None
    );
    app.remove_optical_makemkv_key(&admin)
        .await
        .expect("nothing to remove");
    assert!(
        offers.take("w").is_empty(),
        "nothing changed, nothing is said"
    );
}

/// Providing a key turns the fallback to MakeMKV on and removing it turns it
/// off; turned off with a key kept, it stays off until a key is provided.
#[tokio::test]
async fn the_fallback_to_makemkv_follows_the_key() {
    let (app, _settings, _offers) = app_with_offers();
    let admin = test_admin_user();
    let fallback_off = || OpticalSettings {
        auto_fallback: false,
        ..settings_with(true)
    };
    let falls_back = async || app.optical_settings(&admin).await.unwrap().auto_fallback;
    app.update_optical_settings(&admin, fallback_off())
        .await
        .unwrap();
    app.remove_optical_makemkv_key(&admin).await.unwrap();
    assert!(!falls_back().await);

    app.set_optical_makemkv_key(&admin, KEY.to_owned())
        .await
        .unwrap();
    assert!(falls_back().await, "the key was provided");
    assert!(app.optical_settings(&admin).await.unwrap().enabled);

    app.update_optical_settings(&admin, fallback_off())
        .await
        .unwrap();
    app.optical_makemkv_key_offer().await.unwrap();
    assert!(app.optical_makemkv_key_set(&admin).await.unwrap());
    assert!(!falls_back().await, "the operator's choice stands");

    app.set_optical_makemkv_key(&admin, NEXT_KEY.to_owned())
        .await
        .unwrap();
    assert!(falls_back().await, "a key was provided again");
    app.remove_optical_makemkv_key(&admin).await.unwrap();
    assert!(!falls_back().await, "the key is gone");

    // With no key kept, removing one changes nothing.
    app.update_optical_settings(&admin, settings_with(true))
        .await
        .unwrap();
    app.remove_optical_makemkv_key(&admin).await.unwrap();
    assert!(falls_back().await);
}

/// A worker's check-in asks for the key each time; only the first after a
/// change reads the settings.
#[tokio::test]
async fn offering_the_key_again_reads_no_settings() {
    let (app, settings, _offers) = app_with_offers();
    let admin = test_admin_user();
    app.update_optical_settings(&admin, settings_with(true))
        .await
        .unwrap();
    app.set_optical_makemkv_key(&admin, KEY.to_owned())
        .await
        .unwrap();
    app.optical_makemkv_key_offer().await.unwrap();
    settings.reset_read_log();
    settings.reset_write_log();
    for _ in 0..3 {
        let offer = app.optical_makemkv_key_offer().await.unwrap();
        assert!(offer.key_for("w").is_some());
    }
    assert!(settings.read_log().is_empty(), "{:?}", settings.read_log());
    assert!(settings.write_log().is_empty());
}

#[tokio::test]
async fn what_cannot_be_a_key_is_refused_and_not_repeated() {
    let (app, settings, offers) = app_with_offers();
    let admin = test_admin_user();
    for bad in [
        "",
        "  ",
        "T-short",
        "T-synthetic fixture key",
        "T-synthetic-\u{e9}-key",
    ] {
        let error = app
            .set_optical_makemkv_key(&admin, bad.to_owned())
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(OpticalReason::MakemkvKeyInvalid.code()),
            "{bad:?}"
        );
        if !bad.trim().is_empty() {
            assert!(!format!("{error} {error:?}").contains(bad), "{bad:?}");
        }
    }
    assert_eq!(
        settings.get_value(SETTINGS_SCOPE_SYSTEM, SETTING).await,
        None
    );
    assert!(offers.take("w").is_empty());
}

#[tokio::test]
async fn the_key_needs_the_settings_permission() {
    let (app, settings, offers) = app_with_offers();
    let viewer = library_permission_user_with_grants("makemkv-key-viewer", &[]);
    for refused in [
        app.set_optical_makemkv_key(&viewer, KEY.to_owned())
            .await
            .unwrap_err(),
        app.remove_optical_makemkv_key(&viewer).await.unwrap_err(),
        app.optical_makemkv_key_set(&viewer).await.unwrap_err(),
    ] {
        assert!(
            matches!(
                refused,
                AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
            ),
            "{refused:?}"
        );
    }
    assert_eq!(
        settings.get_value(SETTINGS_SCOPE_SYSTEM, SETTING).await,
        None
    );
    assert!(offers.take("w").is_empty());
}

#[test]
fn an_offer_does_not_print_its_key() {
    let offer = MakeMkvKeyOffer {
        key: MakeMkvKey::parse(KEY),
        ..MakeMkvKeyOffer::default()
    };
    assert!(offer.key.is_some());
    assert!(!format!("{offer:?}").contains(KEY));
}

#[test]
fn a_reader_s_registration_is_what_its_worker_says() {
    let reader = |kind, registration| Reader {
        kind,
        version: None,
        ready: false,
        missing: ReaderMissing::None,
        registration,
        title_read: false,
        key_unused: false,
    };
    for (said, shown) in [
        (None, OpticalReaderRegistration::Unsupported),
        (
            Some(Registration::Worker),
            OpticalReaderRegistration::Worker,
        ),
        (Some(Registration::Core), OpticalReaderRegistration::Scryer),
        (
            Some(Registration::None),
            OpticalReaderRegistration::Unregistered,
        ),
        (
            Some(Registration::Unknown),
            OpticalReaderRegistration::Unknown,
        ),
    ] {
        assert_eq!(
            reader_registration(&reader(ReaderKind::MakeMkv, said)),
            Some(shown),
            "{said:?}"
        );
    }
    assert_eq!(
        reader_registration(&reader(ReaderKind::FreeMkv, None)),
        None,
        "FreeMKV needs none"
    );
}
