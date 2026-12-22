//! Startup evidence for the in-application upgrade classifier.
//!
//! The observation and the classification both live in the shared
//! `application-updater` crate; this binding supplies Scryer's product identity
//! (its environment markers, registry key and write-probe prefix).

use scryer_application::application_upgrade::{InstallationAssessment, SCRYER_PRODUCT};

#[cfg(not(target_os = "android"))]
pub fn collect_installation_assessment() -> InstallationAssessment {
    application_updater::evidence::collect_installation_assessment(&SCRYER_PRODUCT)
}

/// On Android the server is a file of an installed package: the system
/// replaces it with the package, and nothing here may. Whatever the folder it
/// runs from allows, it is never eligible for an in-application upgrade.
#[cfg(target_os = "android")]
pub fn collect_installation_assessment() -> InstallationAssessment {
    let _ = &SCRYER_PRODUCT;
    InstallationAssessment::default()
}
