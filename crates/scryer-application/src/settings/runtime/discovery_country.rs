/// The country discovery is read for: popular and new titles, and where a
/// title can be watched. Always an assigned ISO 3166-1 alpha-2 code in upper
/// case, so a value of this type never needs checking again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscoveryCountry(&'static str);

impl DiscoveryCountry {
    /// Reads a code in any case, with surrounding space. Anything that is not
    /// an assigned code is refused.
    pub fn parse(value: &str) -> AppResult<Self> {
        assigned_country_code(&value.trim().to_ascii_uppercase())
            .map(Self)
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SettingsReason::DiscoveryCountryInvalid,
                    "discovery country must be a two-letter ISO 3166-1 country code",
                )
            })
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl Default for DiscoveryCountry {
    fn default() -> Self {
        Self("US")
    }
}

impl AppUseCase {
    /// The country an administrator chose for the whole instance. This is the
    /// single place the default lives. A stored value that is not a country
    /// code reads as the default; a failed read is an error, so an outage
    /// never fetches another country's feed.
    ///
    /// A discovery run reads this once and uses it throughout.
    pub async fn discovery_country(&self) -> AppResult<DiscoveryCountry> {
        Ok(self
            .read_setting_string_value(DISCOVERY_REGION_KEY, None)
            .await?
            .and_then(|stored| DiscoveryCountry::parse(&stored).ok())
            .unwrap_or_default())
    }

    /// Rebuilds discovery for a country that was just saved, in the
    /// background. The previous country's feed is served until the new one
    /// lands. When a run is already under way this one is refused, and that
    /// run asks for another evaluation as it ends.
    fn refresh_discovery_for_country(&self, country: DiscoveryCountry) {
        let app = self.clone();
        self.restore_coordinator().spawn_task(async move {
            match app
                .refresh_public_discovery_feed_now(crate::JobTriggerSource::SystemInternal)
                .await
            {
                Ok(()) => info!(
                    country = country.as_str(),
                    "discovery refreshed after the discovery country changed"
                ),
                Err(error) => warn!(
                    error = %error,
                    country = country.as_str(),
                    "discovery refresh after the discovery country changed did not run"
                ),
            }
        });
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod discovery_country_tests {
    use super::DiscoveryCountry;
    use crate::AppError;

    #[test]
    fn country_codes_are_normalised_to_upper_case() {
        for (given, stored) in [("US", "US"), ("de", "DE"), (" gB ", "GB")] {
            let country = DiscoveryCountry::parse(given).expect("assigned country code");
            assert_eq!(country.as_str(), stored);
        }
    }

    #[test]
    fn anything_but_an_assigned_country_code_is_refused() {
        for given in ["", "  ", "USA", "1A", "U", "ZZ", "U S", "\u{dc}S"] {
            match DiscoveryCountry::parse(given) {
                Err(AppError::ValidationRefused { reason, .. }) => assert_eq!(
                    reason,
                    crate::SettingsReason::DiscoveryCountryInvalid.code(),
                    "{given:?}"
                ),
                other => panic!("{given:?}: {other:?}"),
            }
        }
    }

    #[test]
    fn the_default_country_is_an_assigned_code() {
        let country = DiscoveryCountry::default();
        assert_eq!(country.as_str(), "US");
        assert_eq!(
            DiscoveryCountry::parse(country.as_str()).expect("default parses"),
            country
        );
    }
}
