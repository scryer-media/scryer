use crate::types::identity::*;

impl MediaServerProviderValue {
    pub fn into_domain(self) -> scryer_domain::MediaServerProvider {
        match self {
            Self::Jellyfin => scryer_domain::MediaServerProvider::Jellyfin,
            Self::Plex => scryer_domain::MediaServerProvider::Plex,
            Self::Emby => scryer_domain::MediaServerProvider::Emby,
        }
    }

    pub fn from_domain(provider: scryer_domain::MediaServerProvider) -> Self {
        match provider {
            scryer_domain::MediaServerProvider::Jellyfin => Self::Jellyfin,
            scryer_domain::MediaServerProvider::Plex => Self::Plex,
            scryer_domain::MediaServerProvider::Emby => Self::Emby,
        }
    }
}

impl ExternalAccountProviderValue {
    pub fn into_domain(self) -> scryer_domain::ExternalAccountProvider {
        match self {
            Self::Plex => scryer_domain::ExternalAccountProvider::Plex,
            Self::Jellyfin => scryer_domain::ExternalAccountProvider::Jellyfin,
            Self::Emby => scryer_domain::ExternalAccountProvider::Emby,
            Self::Oidc => scryer_domain::ExternalAccountProvider::Oidc,
        }
    }

    pub fn from_domain(provider: scryer_domain::ExternalAccountProvider) -> Self {
        match provider {
            scryer_domain::ExternalAccountProvider::Plex => Self::Plex,
            scryer_domain::ExternalAccountProvider::Jellyfin => Self::Jellyfin,
            scryer_domain::ExternalAccountProvider::Emby => Self::Emby,
            scryer_domain::ExternalAccountProvider::Oidc => Self::Oidc,
        }
    }
}

impl ExternalAccountStatusValue {
    pub fn from_domain(status: scryer_domain::ExternalAccountStatus) -> Self {
        match status {
            scryer_domain::ExternalAccountStatus::PendingClaim => Self::PendingClaim,
            scryer_domain::ExternalAccountStatus::Active => Self::Active,
            scryer_domain::ExternalAccountStatus::Disabled => Self::Disabled,
        }
    }
}

impl InitialNetworkAccess {
    pub fn to_application(self) -> scryer_application::network_bind::InitialNetworkAccess {
        match self {
            Self::ThisComputer => {
                scryer_application::network_bind::InitialNetworkAccess::ThisComputer
            }
            Self::OtherComputers => {
                scryer_application::network_bind::InitialNetworkAccess::OtherComputers
            }
        }
    }
}

impl PairedBrowserValue {
    pub fn from_application(
        browser: scryer_application::identity::paired_devices::PairedBrowser,
    ) -> Self {
        use scryer_application::identity::paired_devices::PairedBrowser;
        match browser {
            PairedBrowser::Chrome => Self::Chrome,
            PairedBrowser::Edge => Self::Edge,
            PairedBrowser::Firefox => Self::Firefox,
            PairedBrowser::Safari => Self::Safari,
            PairedBrowser::Other => Self::Other,
        }
    }
}

impl PairedPlatformValue {
    pub fn from_application(
        platform: scryer_application::identity::paired_devices::PairedPlatform,
    ) -> Self {
        use scryer_application::identity::paired_devices::PairedPlatform;
        match platform {
            PairedPlatform::Android => Self::Android,
            PairedPlatform::ChromeOs => Self::ChromeOs,
            PairedPlatform::Ios => Self::Ios,
            PairedPlatform::Linux => Self::Linux,
            PairedPlatform::MacOs => Self::MacOs,
            PairedPlatform::Windows => Self::Windows,
            PairedPlatform::Other => Self::Other,
        }
    }
}

impl PairedDevicePayload {
    pub fn from_application(
        device: scryer_application::identity::paired_devices::PairedDeviceRecord,
    ) -> Self {
        Self {
            id: device.id.into(),
            browser: PairedBrowserValue::from_application(device.browser),
            platform: PairedPlatformValue::from_application(device.platform),
            created_at: device.created_at,
        }
    }
}
