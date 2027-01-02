use scryer_application::AppUseCase;

pub(crate) const ID: &str = "0030_host_provider_catalog_builds";
pub(crate) const DESCRIPTION: &str =
    "run Newznab and Torznab in Scryer where a catalog build was installed over them";

/// Hands catalog builds of Newznab and Torznab back to Scryer's own engine.
///
/// Both became part of Scryer. An install that had taken a catalog update of
/// either one kept running that plugin, because a working catalog build goes
/// before the built-in. This moves those installs over once. Indexers, their
/// credentials and their limits are saved under the provider name and are not
/// touched.
///
/// It runs once, before the boot load of plugins. A build installed after it
/// is the operator's choice and is left alone, as is one they uploaded.
pub(crate) async fn migrate(app: &AppUseCase) -> Result<(), String> {
    let returned = app
        .return_catalog_builds_of_host_providers()
        .await
        .map_err(|error| error.to_string())?;
    tracing::info!(
        migration_id = ID,
        returned,
        "catalog builds of built-in indexers handed back to Scryer"
    );
    Ok(())
}
