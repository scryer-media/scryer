//! The devices paired with an instance that an app runs on a phone or TV:
//! pairing one with the code on the screen, listing them, removing one, and
//! the check every request from a paired device passes.
//!
//! The owner signs in by holding the device that runs the instance, so there
//! is no password to give to a second one. It types the code instead; the
//! code and what a wrong one costs are the pairing engine's,
//! [`crate::identity::pairing`].

use std::time::Duration;

use chrono::{DateTime, Utc};
use tokio::time::Instant;

use super::pairing::typed::{CodeLimits, PairingDesk, TypedKind};
use super::pairing::{PairingCondition, PairingKind, PairingOffer};
use crate::{AppError, AppResult, AppUseCase, RefusalFact};
use scryer_domain::{CallerAuthentication, Id, User};

/// Paired devices an instance keeps. Far more than a household has; the
/// bound only keeps the table from growing without end.
pub const MAX_PAIRED_DEVICES: u64 = 1_000;

/// Bytes of a `User-Agent` read to tell what a device is.
const USER_AGENT_BYTES_READ: usize = 512;

/// The extension that carries how many seconds a paused pairing has left.
pub const RETRY_AFTER_SECONDS_FACT: &str = "retryAfterSeconds";

/// The browser a device paired with. Shown in the list of devices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PairedBrowser {
    Chrome,
    Edge,
    Firefox,
    Safari,
    Other,
}

impl PairedBrowser {
    pub const ALL: [Self; 5] = [
        Self::Chrome,
        Self::Edge,
        Self::Firefox,
        Self::Safari,
        Self::Other,
    ];

    /// The stored code.
    pub fn code(self) -> &'static str {
        match self {
            Self::Chrome => "chrome",
            Self::Edge => "edge",
            Self::Firefox => "firefox",
            Self::Safari => "safari",
            Self::Other => "other",
        }
    }

    /// Reads a stored code; one this version does not know is `Other`.
    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|browser| browser.code() == code)
            .unwrap_or(Self::Other)
    }
}

/// The system a device paired from. Shown in the list of devices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PairedPlatform {
    Android,
    ChromeOs,
    Ios,
    Linux,
    MacOs,
    Windows,
    Other,
}

impl PairedPlatform {
    pub const ALL: [Self; 7] = [
        Self::Android,
        Self::ChromeOs,
        Self::Ios,
        Self::Linux,
        Self::MacOs,
        Self::Windows,
        Self::Other,
    ];

    /// The stored code.
    pub fn code(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::ChromeOs => "chrome_os",
            Self::Ios => "ios",
            Self::Linux => "linux",
            Self::MacOs => "mac_os",
            Self::Windows => "windows",
            Self::Other => "other",
        }
    }

    /// Reads a stored code; one this version does not know is `Other`.
    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|platform| platform.code() == code)
            .unwrap_or(Self::Other)
    }
}

/// What a device says it is. The one place a `User-Agent` is read: it is
/// free text from the device, good for a label in a list and nothing else.
pub fn classify_user_agent(user_agent: Option<&str>) -> (PairedBrowser, PairedPlatform) {
    let Some(user_agent) = user_agent else {
        return (PairedBrowser::Other, PairedPlatform::Other);
    };
    let read = user_agent
        .char_indices()
        .take_while(|(index, _)| *index < USER_AGENT_BYTES_READ)
        .map(|(_, character)| character.to_ascii_lowercase())
        .collect::<String>();
    // Order matters: Edge and Chrome both say "safari", Edge also "chrome".
    let browser = if read.contains("edg/") || read.contains("edga/") || read.contains("edgios/") {
        PairedBrowser::Edge
    } else if read.contains("firefox/") || read.contains("fxios/") {
        PairedBrowser::Firefox
    } else if read.contains("chrome/") || read.contains("crios/") {
        PairedBrowser::Chrome
    } else if read.contains("safari/") {
        PairedBrowser::Safari
    } else {
        PairedBrowser::Other
    };
    // Order matters: Android says "linux", iPhones and iPads say "mac os x".
    let platform = if read.contains("android") {
        PairedPlatform::Android
    } else if read.contains("iphone") || read.contains("ipad") || read.contains("ipod") {
        PairedPlatform::Ios
    } else if read.contains("cros") {
        PairedPlatform::ChromeOs
    } else if read.contains("windows") {
        PairedPlatform::Windows
    } else if read.contains("mac os x") || read.contains("macintosh") {
        PairedPlatform::MacOs
    } else if read.contains("linux") {
        PairedPlatform::Linux
    } else {
        PairedPlatform::Other
    };
    (browser, platform)
}

/// One paired device.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PairedDeviceRecord {
    pub id: String,
    /// The account the device acts as: the device's owner.
    pub user_id: String,
    pub browser: PairedBrowser,
    pub platform: PairedPlatform,
    pub created_at: DateTime<Utc>,
}

/// What a device gets for the right code.
#[derive(Clone, Debug)]
pub struct PairedDeviceSession {
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub device: PairedDeviceRecord,
    pub owner: User,
}

crate::reason_codes! {
    /// Why a device was not paired, or a paired one was refused.
    pub enum PairingRefusal {
        /// No code is on offer: the screen is not showing one, or it ran out.
        NotOffered => "DEVICE_PAIRING_NOT_OFFERED",
        /// The code is not the one on offer.
        WrongCode => "DEVICE_PAIRING_CODE_WRONG",
        /// Too many wrong codes; nothing is accepted until the pause ends.
        Paused => "DEVICE_PAIRING_PAUSED",
        /// As many devices are paired as an instance keeps; one must be removed.
        DeviceLimit => "DEVICE_PAIRING_DEVICE_LIMIT",
        /// The device was removed; its session is over.
        Removed => "DEVICE_PAIRING_REMOVED",
        /// Only the screen of the app that runs this instance offers codes and
        /// removes devices.
        OwnScreenOnly => "DEVICE_PAIRING_OWN_SCREEN_ONLY",
        /// A paired device asked for another session; it keeps the one it has.
        SessionFixed => "DEVICE_PAIRING_SESSION_FIXED",
    }
}

impl PairingRefusal {
    /// The sentence shown beside the code.
    pub fn message(self) -> &'static str {
        match self {
            Self::NotOffered => "no pairing code is on offer",
            Self::WrongCode => "that is not the code on the screen",
            Self::Paused => "pairing is paused after too many wrong codes",
            Self::DeviceLimit => "too many devices are paired",
            Self::Removed => "this device was removed",
            Self::OwnScreenOnly => {
                "only the screen of the app that runs Scryer manages paired devices"
            }
            Self::SessionFixed => "a paired device keeps the session it was given",
        }
    }

    /// The error this refusal makes.
    pub fn refusal(self) -> AppError {
        match self {
            Self::Removed | Self::OwnScreenOnly | Self::SessionFixed => {
                AppError::unauthorized_reason(self, self.message())
            }
            Self::NotOffered | Self::WrongCode | Self::Paused | Self::DeviceLimit => {
                AppError::validation_refused(self, self.message())
            }
        }
    }
}

/// A second device as a kind of thing that pairs. The right code grants it a
/// session.
pub(crate) enum DevicePairing {}

impl TypedKind for DevicePairing {
    const KIND: PairingKind = PairingKind::Device;
    const LIMITS: CodeLimits = CodeLimits {
        // Nothing in it reads like another symbol on a television across a
        // room: no `0`, `1`, `I`, `L`, `O` or `Q`, and one of each pair below.
        alphabet: b"23456789ACDEFHJKMNPRTUWXY",
        lookalikes: &[
            (b'Z', b'2'),
            (b'S', b'5'),
            (b'G', b'6'),
            (b'B', b'8'),
            (b'V', b'U'),
        ],
        length: 6,
        lifetime: Duration::from_mins(5),
        most_wrong: 5,
        pause: Duration::from_mins(1),
    };
    type Refusal = AppError;

    fn refused(condition: PairingCondition) -> AppError {
        match condition {
            // Nothing waits and nothing is committed to when a code is typed,
            // so the last two are never met.
            PairingCondition::NotFound
            | PairingCondition::Busy
            | PairingCondition::CommitmentMismatch => PairingRefusal::NotOffered.refusal(),
            PairingCondition::WrongCode => PairingRefusal::WrongCode.refusal(),
            PairingCondition::Paused { retry_after } => AppError::validation_refused_with_facts(
                PairingRefusal::Paused,
                PairingRefusal::Paused.message(),
                vec![RefusalFact::new(
                    RETRY_AFTER_SECONDS_FACT,
                    retry_after.as_secs().max(1).to_string(),
                )],
            ),
            PairingCondition::NoRandomness => {
                AppError::Repository("no random pairing code could be made".into())
            }
        }
    }
}

/// The code on the screen of the app that runs this instance.
pub(crate) type DeviceDesk = PairingDesk<DevicePairing>;

impl AppUseCase {
    /// Only the screen of the app that runs the instance offers codes and
    /// manages devices: whoever holds the device decides who else gets in.
    fn require_own_screen(actor: &User) -> AppResult<()> {
        if actor.caller().authentication == CallerAuthentication::DeviceSession {
            return Ok(());
        }
        Err(PairingRefusal::OwnScreenOnly.refusal())
    }

    /// What the pairing screen shows now; asking again at the deadline gives
    /// the next code.
    pub fn show_device_pairing(&self, actor: &User) -> AppResult<PairingOffer> {
        Self::require_own_screen(actor)?;
        self.pairing_desk.show(Instant::now())
    }

    /// The pairing screen was left; no code is on offer.
    pub fn close_device_pairing(&self, actor: &User) -> AppResult<()> {
        Self::require_own_screen(actor)?;
        self.pairing_desk.close();
        Ok(())
    }

    /// Pairs the device that entered the code on the screen. The caller has
    /// no session yet; the entry point bounds how often an address may try.
    pub async fn redeem_device_pairing_code(
        &self,
        code: &str,
        user_agent: Option<&str>,
    ) -> AppResult<PairedDeviceSession> {
        self.pairing_desk.redeem(code, Instant::now())?;
        let paired = self.services.identity.oauth.count_paired_devices().await?;
        if paired >= MAX_PAIRED_DEVICES {
            return Err(PairingRefusal::DeviceLimit.refusal());
        }
        let owner = self.find_or_create_default_user().await?;
        let (browser, platform) = classify_user_agent(user_agent);
        let device = self
            .services
            .identity
            .oauth
            .create_paired_device(PairedDeviceRecord {
                id: Id::new().0,
                user_id: owner.id.clone(),
                browser,
                platform,
                created_at: Utc::now(),
            })
            .await?;
        let token = self.issue_paired_device_token(&owner, &device.id).await?;
        // The reply tells the new device what its owner may do.
        let owner = self.attach_user_authorization(owner).await?;
        tracing::info!(device_id = %device.id, "a device was paired");
        Ok(PairedDeviceSession {
            token,
            expires_at: Utc::now()
                + chrono::Duration::seconds(Self::PAIRED_DEVICE_TOKEN_TTL_SECONDS),
            device,
            owner,
        })
    }

    /// Every paired device, newest first.
    pub async fn list_paired_devices(&self, actor: &User) -> AppResult<Vec<PairedDeviceRecord>> {
        Self::require_own_screen(actor)?;
        self.services
            .identity
            .oauth
            .list_paired_devices(MAX_PAIRED_DEVICES)
            .await
    }

    /// Removes a device; its session stops working at its next request, and
    /// its open connections close with its owner's others, which open again.
    /// `false` when no such device is paired.
    pub async fn remove_paired_device(&self, actor: &User, id: &str) -> AppResult<bool> {
        Self::require_own_screen(actor)?;
        let owner_id = self
            .services
            .identity
            .oauth
            .delete_paired_device(id)
            .await?;
        if let Some(owner_id) = &owner_id {
            self.close_user_connections(owner_id);
            tracing::info!(device_id = %id, "a paired device was removed");
        }
        Ok(owner_id.is_some())
    }

    /// The check every request from a paired device passes.
    pub(crate) async fn ensure_device_still_paired(&self, id: &str) -> AppResult<()> {
        if self
            .services
            .identity
            .oauth
            .paired_device_exists(id)
            .await?
        {
            return Ok(());
        }
        Err(PairingRefusal::Removed.refusal())
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod pairing_tests;

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn stored_codes_are_distinct_and_read_back() {
        for browser in PairedBrowser::ALL {
            assert_eq!(PairedBrowser::from_code(browser.code()), browser);
        }
        for platform in PairedPlatform::ALL {
            assert_eq!(PairedPlatform::from_code(platform.code()), platform);
        }
        assert_eq!(PairedBrowser::from_code("netscape"), PairedBrowser::Other);
        assert_eq!(PairedPlatform::from_code("beos"), PairedPlatform::Other);
    }

    #[test]
    fn user_agents_are_read_for_a_label() {
        let cases = [
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15",
                (PairedBrowser::Safari, PairedPlatform::MacOs),
            ),
            (
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36 Edg/130.0.0.0",
                (PairedBrowser::Edge, PairedPlatform::Windows),
            ),
            (
                "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36",
                (PairedBrowser::Chrome, PairedPlatform::Android),
            ),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1",
                (PairedBrowser::Safari, PairedPlatform::Ios),
            ),
            (
                "Mozilla/5.0 (X11; Linux x86_64; rv:131.0) Gecko/20100101 Firefox/131.0",
                (PairedBrowser::Firefox, PairedPlatform::Linux),
            ),
            (
                "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
                (PairedBrowser::Chrome, PairedPlatform::ChromeOs),
            ),
            ("curl/8.7.1", (PairedBrowser::Other, PairedPlatform::Other)),
        ];
        for (user_agent, expected) in cases {
            assert_eq!(
                classify_user_agent(Some(user_agent)),
                expected,
                "{user_agent}"
            );
        }
        assert_eq!(
            classify_user_agent(None),
            (PairedBrowser::Other, PairedPlatform::Other)
        );
    }

    #[test]
    fn a_long_user_agent_is_read_only_at_its_start() {
        let late = format!("{}android", "x".repeat(USER_AGENT_BYTES_READ));
        assert_eq!(classify_user_agent(Some(&late)).1, PairedPlatform::Other);
    }
}
