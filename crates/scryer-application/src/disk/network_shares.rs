//! Network shares the operator added, mounted on the disk owner.
//!
//! A share is stored with its account, checked before it is saved, and
//! served under the folder the disk owner gives it. Everything else in the
//! application uses that folder as it uses any other: a library root, a
//! download folder or a recycle bin may lie in it.

use std::path::Path;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_disk::{
    DEFAULT_SHARE_PORT, NetworkShare, Offloaded, ShareAddressRefused, ShareProblem, offload,
};
pub use scryer_disk::{ShareProtection, ShareProtectionCause};
use scryer_domain::{AppPermission, Id, User};

use super::Disk;
use crate::{AppError, AppResult, AppUseCase};

/// The most shares an instance keeps.
pub const NETWORK_SHARE_LIMIT: usize = 64;

/// The most share names a server's listing is read to.
const SERVER_SHARE_LIMIT: usize = 512;

/// How long one search of the local network listens for servers.
const SERVER_SEARCH: std::time::Duration = std::time::Duration::from_secs(3);

/// A stored share. The password is held in the clear in memory and
/// encrypted at rest.
#[derive(Clone, PartialEq, Eq)]
pub struct NetworkShareRecord {
    pub id: String,
    pub host: String,
    pub port: u16,
    pub share: String,
    pub username: String,
    pub password: String,
    pub domain: String,
    pub require_encryption: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl std::fmt::Debug for NetworkShareRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkShareRecord")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl NetworkShareRecord {
    fn described(&self) -> Result<NetworkShare, NetworkShareRefusal> {
        describe(
            &self.host,
            self.port,
            &self.share,
            &self.username,
            &self.password,
            &self.domain,
            self.require_encryption,
        )
    }

    /// The folder the share's files appear under.
    pub fn root(&self) -> AppResult<String> {
        Ok(path_text(&self.described().map_err(refuse)?.root()))
    }
}

/// A share as the operator describes it.
#[derive(Clone, Default)]
pub struct NetworkShareDescription {
    pub host: String,
    /// The usual port when absent.
    pub port: Option<u16>,
    pub share: String,
    pub username: String,
    pub password: String,
    pub domain: String,
    pub require_encryption: bool,
}

/// The account of a stored share, changed. The server and share are fixed:
/// they name the folder paths are stored under.
#[derive(Clone, Default)]
pub struct NetworkShareAccount {
    pub username: String,
    /// The stored password stays when absent.
    pub password: Option<String>,
    pub domain: String,
    pub require_encryption: bool,
}

/// Why a network share request is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NetworkShareRefusal {
    /// The server is not a host name or an address.
    HostInvalid,
    /// The share is not a single share name.
    ShareInvalid,
    /// The port is zero.
    PortInvalid,
    /// The account name, password or domain is too long.
    AccountInvalid,
    /// The share is already added.
    AlreadyAdded,
    /// The instance keeps no more shares.
    Limit,
    /// No stored share has that id.
    NotFound,
    /// A library root or the recycle bin lies on the share.
    InUse,
    /// The server's name was not found.
    HostNotFound,
    /// The server cannot be reached.
    Unreachable,
    /// The server refused the connection.
    ConnectionRefused,
    /// The server did not answer in time.
    TimedOut,
    /// The connection to the server was lost.
    ConnectionLost,
    /// The server refused the account name or password.
    SignInRefused,
    /// The server offered a guest session instead of the account.
    GuestOnly,
    /// The server refused the session, and not the account name or password.
    SessionRefused,
    /// The server cannot encrypt the connection.
    EncryptionUnavailable,
    /// The server encrypts, which a session without an account cannot do.
    EncryptionRequired,
    /// The server has no share of that name.
    ShareNotFound,
    /// The account may not open the share.
    AccessDenied,
    /// The server's answer could not be trusted or read.
    BadAnswer,
    /// This build has no network share client.
    NotBuiltIn,
    /// The file on the share needs an inspection that reads only local files:
    /// a disc image, or structural media diagnostics.
    MediaInspectionUnsupported,
    /// The share could not be used, for a reason with no code of its own.
    Failed,
}

impl NetworkShareRefusal {
    /// Every refusal, for the test that keeps the wire strings distinct.
    pub const ALL: [Self; 24] = [
        Self::HostInvalid,
        Self::ShareInvalid,
        Self::PortInvalid,
        Self::AccountInvalid,
        Self::AlreadyAdded,
        Self::Limit,
        Self::NotFound,
        Self::InUse,
        Self::HostNotFound,
        Self::Unreachable,
        Self::ConnectionRefused,
        Self::TimedOut,
        Self::ConnectionLost,
        Self::SignInRefused,
        Self::GuestOnly,
        Self::SessionRefused,
        Self::EncryptionUnavailable,
        Self::EncryptionRequired,
        Self::ShareNotFound,
        Self::AccessDenied,
        Self::BadAnswer,
        Self::NotBuiltIn,
        Self::MediaInspectionUnsupported,
        Self::Failed,
    ];

    /// The stable code a client reads.
    pub fn code(self) -> &'static str {
        match self {
            Self::HostInvalid => "NETWORK_SHARE_HOST_INVALID",
            Self::ShareInvalid => "NETWORK_SHARE_NAME_INVALID",
            Self::PortInvalid => "NETWORK_SHARE_PORT_INVALID",
            Self::AccountInvalid => "NETWORK_SHARE_ACCOUNT_INVALID",
            Self::AlreadyAdded => "NETWORK_SHARE_ALREADY_ADDED",
            Self::Limit => "NETWORK_SHARE_LIMIT",
            Self::NotFound => "NETWORK_SHARE_NOT_FOUND",
            Self::InUse => "NETWORK_SHARE_IN_USE",
            Self::HostNotFound => "NETWORK_SHARE_HOST_NOT_FOUND",
            Self::Unreachable => "NETWORK_SHARE_UNREACHABLE",
            Self::ConnectionRefused => "NETWORK_SHARE_CONNECTION_REFUSED",
            Self::TimedOut => "NETWORK_SHARE_TIMED_OUT",
            Self::ConnectionLost => "NETWORK_SHARE_CONNECTION_LOST",
            Self::SignInRefused => "NETWORK_SHARE_SIGN_IN_REFUSED",
            Self::GuestOnly => "NETWORK_SHARE_GUEST_ONLY",
            Self::SessionRefused => "NETWORK_SHARE_SESSION_REFUSED",
            Self::EncryptionUnavailable => "NETWORK_SHARE_ENCRYPTION_UNAVAILABLE",
            Self::EncryptionRequired => "NETWORK_SHARE_ENCRYPTION_REQUIRED",
            Self::ShareNotFound => "NETWORK_SHARE_SHARE_NOT_FOUND",
            Self::AccessDenied => "NETWORK_SHARE_ACCESS_DENIED",
            Self::BadAnswer => "NETWORK_SHARE_BAD_ANSWER",
            Self::NotBuiltIn => "NETWORK_SHARE_NOT_BUILT_IN",
            Self::MediaInspectionUnsupported => "NETWORK_SHARE_MEDIA_INSPECTION_UNSUPPORTED",
            Self::Failed => "NETWORK_SHARE_FAILED",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::HostInvalid => "the server is not a host name or an address",
            Self::ShareInvalid => "the share is not a single share name",
            Self::PortInvalid => "the port is not usable",
            Self::AccountInvalid => "the account name, password or domain is too long",
            Self::AlreadyAdded => "that share is already added",
            Self::Limit => "no more network shares can be added",
            Self::NotFound => "no such network share",
            Self::InUse => "a library root or the recycle bin is on that share",
            Self::HostNotFound => "the server's name was not found",
            Self::Unreachable => "the server cannot be reached",
            Self::ConnectionRefused => "the server refused the connection",
            Self::TimedOut => "the server did not answer in time",
            Self::ConnectionLost => "the connection to the server was lost",
            Self::SignInRefused => "the server refused the account name or password",
            Self::GuestOnly => "the server offered a guest session instead of the account",
            Self::SessionRefused => "the server refused to open a session for the account",
            Self::EncryptionUnavailable => "the server cannot encrypt the connection",
            Self::EncryptionRequired => "the server requires encryption, which needs an account",
            Self::ShareNotFound => "the server has no share of that name",
            Self::AccessDenied => "the account may not open the share",
            Self::BadAnswer => "the server's answer could not be trusted or read",
            Self::NotBuiltIn => "this build has no network share client",
            Self::MediaInspectionUnsupported => {
                "this kind of media inspection cannot read a file on a network share"
            }
            Self::Failed => "the share could not be used",
        }
    }
}

impl From<ShareAddressRefused> for NetworkShareRefusal {
    fn from(refused: ShareAddressRefused) -> Self {
        match refused {
            ShareAddressRefused::Host => Self::HostInvalid,
            ShareAddressRefused::Share => Self::ShareInvalid,
            ShareAddressRefused::Port => Self::PortInvalid,
            ShareAddressRefused::Account => Self::AccountInvalid,
        }
    }
}

impl From<ShareProblem> for NetworkShareRefusal {
    fn from(problem: ShareProblem) -> Self {
        match problem {
            ShareProblem::HostNotFound => Self::HostNotFound,
            ShareProblem::Unreachable => Self::Unreachable,
            ShareProblem::ConnectionRefused => Self::ConnectionRefused,
            ShareProblem::TimedOut => Self::TimedOut,
            ShareProblem::ConnectionLost => Self::ConnectionLost,
            ShareProblem::SignInRefused => Self::SignInRefused,
            ShareProblem::GuestOnly => Self::GuestOnly,
            ShareProblem::SessionRefused => Self::SessionRefused,
            ShareProblem::EncryptionUnavailable => Self::EncryptionUnavailable,
            ShareProblem::EncryptionRequired => Self::EncryptionRequired,
            ShareProblem::ShareNotFound => Self::ShareNotFound,
            ShareProblem::AccessDenied => Self::AccessDenied,
            ShareProblem::BadAnswer => Self::BadAnswer,
            ShareProblem::NotBuiltIn => Self::NotBuiltIn,
            ShareProblem::Other => Self::Failed,
        }
    }
}

pub(crate) fn refuse(refusal: NetworkShareRefusal) -> AppError {
    match refusal {
        NetworkShareRefusal::NotFound => {
            AppError::not_found_reason(refusal.code(), refusal.message())
        }
        NetworkShareRefusal::HostInvalid
        | NetworkShareRefusal::ShareInvalid
        | NetworkShareRefusal::PortInvalid
        | NetworkShareRefusal::AccountInvalid
        | NetworkShareRefusal::AlreadyAdded
        | NetworkShareRefusal::Limit
        | NetworkShareRefusal::InUse
        | NetworkShareRefusal::HostNotFound
        | NetworkShareRefusal::Unreachable
        | NetworkShareRefusal::ConnectionRefused
        | NetworkShareRefusal::TimedOut
        | NetworkShareRefusal::ConnectionLost
        | NetworkShareRefusal::SignInRefused
        | NetworkShareRefusal::GuestOnly
        | NetworkShareRefusal::SessionRefused
        | NetworkShareRefusal::EncryptionUnavailable
        | NetworkShareRefusal::EncryptionRequired
        | NetworkShareRefusal::ShareNotFound
        | NetworkShareRefusal::AccessDenied
        | NetworkShareRefusal::BadAnswer
        | NetworkShareRefusal::NotBuiltIn
        | NetworkShareRefusal::MediaInspectionUnsupported
        | NetworkShareRefusal::Failed => {
            AppError::validation_refused(refusal.code(), refusal.message())
        }
    }
}

fn describe(
    host: &str,
    port: u16,
    share: &str,
    username: &str,
    password: &str,
    domain: &str,
    require_encryption: bool,
) -> Result<NetworkShare, NetworkShareRefusal> {
    Ok(
        NetworkShare::new(host, port, share, username.trim(), password, domain.trim())?
            .requiring_encryption(require_encryption),
    )
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// What a check of a share found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetworkShareSpace {
    pub total_bytes: u64,
    pub available_bytes: u64,
    /// What kept others from this connection, and why it was that.
    pub protection: ShareProtection,
    pub protection_cause: ShareProtectionCause,
}

/// An SMB server that answered a search of the local network. Any machine
/// can claim any name, so it is shown and dialled only when chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundNetworkServer {
    /// The name the server gave, when it gave a usable one.
    pub name: Option<String>,
    /// The address to dial it at: the first it was heard from.
    pub address: String,
    /// Every address it was heard from, at most eight.
    pub addresses: Vec<String>,
    pub port: u16,
    pub workgroup: Option<String>,
    pub domain: Option<String>,
}

/// Where stored shares are kept.
#[async_trait]
pub trait NetworkShareRepository: Send + Sync {
    /// Every stored share, oldest first. At most [`NETWORK_SHARE_LIMIT`].
    async fn list(&self) -> AppResult<Vec<NetworkShareRecord>>;
    async fn get(&self, id: &str) -> AppResult<Option<NetworkShareRecord>>;
    /// False when a share of the same server, port and name is stored.
    async fn create(&self, record: &NetworkShareRecord) -> AppResult<bool>;
    /// False when no share has the record's id.
    async fn update_account(&self, record: &NetworkShareRecord) -> AppResult<bool>;
    /// False when no share had the id.
    async fn delete(&self, id: &str) -> AppResult<bool>;
}

/// A repository that keeps nothing.
#[derive(Default)]
pub struct NullNetworkShareRepository;

#[async_trait]
impl NetworkShareRepository for NullNetworkShareRepository {
    async fn list(&self) -> AppResult<Vec<NetworkShareRecord>> {
        Ok(Vec::new())
    }

    async fn get(&self, _id: &str) -> AppResult<Option<NetworkShareRecord>> {
        Ok(None)
    }

    async fn create(&self, _record: &NetworkShareRecord) -> AppResult<bool> {
        Ok(true)
    }

    async fn update_account(&self, _record: &NetworkShareRecord) -> AppResult<bool> {
        Ok(false)
    }

    async fn delete(&self, _id: &str) -> AppResult<bool> {
        Ok(false)
    }
}

/// One blocking call to a share, off the runtime.
async fn ask<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, ShareProblem> + Send + 'static,
) -> AppResult<T> {
    match offload(None, call).await {
        Offloaded::Done(Ok(answer)) => Ok(answer),
        Offloaded::Done(Err(problem)) => Err(refuse(problem.into())),
        Offloaded::TimedOut => Err(refuse(NetworkShareRefusal::TimedOut)),
        Offloaded::Failed(_) => Err(refuse(NetworkShareRefusal::Failed)),
    }
}

impl AppUseCase {
    /// Mount every stored share on the disk owner. Run once at start-up,
    /// before anything reads a library root. Nothing is dialled here: a
    /// share that is down is found by the first call on a path in it.
    pub async fn mount_network_shares(&self) {
        let shares = match self.services.catalog.network_shares.list().await {
            Ok(shares) => shares,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the network shares; none is mounted");
                return;
            }
        };
        let disk = Disk::process();
        let mut mounted = 0usize;
        for record in shares {
            match record.described() {
                Ok(share) => match disk.mount_network_share(share) {
                    Ok(_) => mounted += 1,
                    Err(problem) => {
                        tracing::warn!(share_id = %record.id, %problem, "a network share was not mounted");
                    }
                },
                Err(refusal) => {
                    tracing::warn!(share_id = %record.id, reason = refusal.code(), "a stored network share is not usable");
                }
            }
        }
        if mounted > 0 {
            tracing::info!(mounted, "network shares mounted");
        }
    }

    pub async fn list_network_shares(&self, actor: &User) -> AppResult<Vec<NetworkShareRecord>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        self.services.catalog.network_shares.list().await
    }

    /// Connect to a described share once and read its size. Stores nothing.
    pub async fn check_network_share(
        &self,
        actor: &User,
        description: NetworkShareDescription,
    ) -> AppResult<NetworkShareSpace> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let share = described(&description).map_err(refuse)?;
        check(share).await
    }

    /// Connect to a stored share once and read its size.
    pub async fn check_stored_network_share(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<NetworkShareSpace> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let record = self.stored_network_share(id).await?;
        check(record.described().map_err(refuse)?).await
    }

    /// The SMB servers that answer on the local network, named ones first.
    /// One search takes about three seconds and dials nothing.
    pub async fn find_network_servers(&self, actor: &User) -> AppResult<Vec<FoundNetworkServer>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let found = ask(|| Disk::find_network_servers(SERVER_SEARCH)).await?;
        Ok(found
            .into_iter()
            .filter_map(|server| {
                let addresses: Vec<String> =
                    server.addresses.iter().map(ToString::to_string).collect();
                Some(FoundNetworkServer {
                    name: server.name,
                    address: addresses.first()?.clone(),
                    addresses,
                    port: server.port,
                    workgroup: server.workgroup,
                    domain: server.domain,
                })
            })
            .collect())
    }

    /// The names of the shares a server offers the account.
    pub async fn list_server_shares(
        &self,
        actor: &User,
        mut description: NetworkShareDescription,
    ) -> AppResult<Vec<String>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        // The listing names no share; any valid name stands in for one.
        description.share = "share".to_string();
        let server = described(&description).map_err(refuse)?;
        let mut names = ask(move || Disk::list_network_shares(&server)).await?;
        names.truncate(SERVER_SHARE_LIMIT);
        names.sort_by_key(|name| name.to_lowercase());
        Ok(names)
    }

    /// Check a share, store it and mount it.
    pub async fn add_network_share(
        &self,
        actor: &User,
        description: NetworkShareDescription,
    ) -> AppResult<NetworkShareRecord> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let share = described(&description).map_err(refuse)?;
        let stored = self.services.catalog.network_shares.list().await?;
        if stored.len() >= NETWORK_SHARE_LIMIT {
            return Err(refuse(NetworkShareRefusal::Limit));
        }
        let root = share.root();
        if stored
            .iter()
            .any(|other| other.described().is_ok_and(|other| other.root() == root))
        {
            return Err(refuse(NetworkShareRefusal::AlreadyAdded));
        }
        check(share.clone()).await?;

        let now = Utc::now();
        let record = NetworkShareRecord {
            id: Id::new().0,
            host: share.host().to_string(),
            port: share.port(),
            share: share.share().to_string(),
            username: share.user().to_string(),
            password: description.password,
            domain: share.domain().to_string(),
            require_encryption: share.requires_encryption(),
            created_at: now,
            updated_at: now,
        };
        if !self.services.catalog.network_shares.create(&record).await? {
            return Err(refuse(NetworkShareRefusal::AlreadyAdded));
        }
        Disk::process()
            .mount_network_share(share)
            .map_err(|problem| refuse(problem.into()))?;
        Ok(record)
    }

    /// Change the account a stored share is opened with. The new account is
    /// checked first; the share is then mounted again with it.
    pub async fn update_network_share_account(
        &self,
        actor: &User,
        id: &str,
        account: NetworkShareAccount,
    ) -> AppResult<NetworkShareRecord> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let mut record = self.stored_network_share(id).await?;
        record.username = account.username.trim().to_string();
        if let Some(password) = account.password {
            record.password = password;
        }
        record.domain = account.domain.trim().to_string();
        record.require_encryption = account.require_encryption;
        record.updated_at = Utc::now();
        let share = record.described().map_err(refuse)?;
        check(share.clone()).await?;
        if !self
            .services
            .catalog
            .network_shares
            .update_account(&record)
            .await?
        {
            return Err(refuse(NetworkShareRefusal::NotFound));
        }
        Disk::process()
            .mount_network_share(share)
            .map_err(|problem| refuse(problem.into()))?;
        Ok(record)
    }

    /// Forget a stored share and stop serving its folder. Refused while a
    /// library root or the recycle bin lies in it. No file is touched.
    pub async fn remove_network_share(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let record = self.stored_network_share(id).await?;
        let root = record.described().map_err(refuse)?.root();
        let mut used = self.storage_capacity_roots().await?;
        let (_, recycle_bin, _) = self.recycle_bin_config_values().await;
        used.extend(recycle_bin.map(|bin| path_text(Path::new(&bin))));
        if used
            .iter()
            .any(|path| scryer_disk::path_is_under_configured_root(Path::new(path), &root))
        {
            return Err(refuse(NetworkShareRefusal::InUse));
        }
        if !self
            .services
            .catalog
            .network_shares
            .delete(&record.id)
            .await?
        {
            return Err(refuse(NetworkShareRefusal::NotFound));
        }
        Disk::process().unmount_network_share(&root);
        Ok(())
    }

    async fn stored_network_share(&self, id: &str) -> AppResult<NetworkShareRecord> {
        self.services
            .catalog
            .network_shares
            .get(id.trim())
            .await?
            .ok_or_else(|| refuse(NetworkShareRefusal::NotFound))
    }
}

fn described(description: &NetworkShareDescription) -> Result<NetworkShare, NetworkShareRefusal> {
    describe(
        &description.host,
        description.port.unwrap_or(DEFAULT_SHARE_PORT),
        &description.share,
        &description.username,
        &description.password,
        &description.domain,
        description.require_encryption,
    )
}

async fn check(share: NetworkShare) -> AppResult<NetworkShareSpace> {
    let found = ask(move || Disk::check_network_share(&share)).await?;
    Ok(NetworkShareSpace {
        total_bytes: found.space.total_bytes,
        available_bytes: found.space.available_bytes,
        protection: found.protection,
        protection_cause: found.protection_cause,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn reason_codes_are_distinct_and_carry_the_area() {
        let codes: HashSet<&str> = NetworkShareRefusal::ALL.iter().map(|r| r.code()).collect();
        assert_eq!(codes.len(), NetworkShareRefusal::ALL.len());
        assert!(codes.iter().all(|code| code.starts_with("NETWORK_SHARE_")));
    }

    #[test]
    fn a_description_is_refused_by_the_part_that_is_wrong() {
        let mut description = NetworkShareDescription {
            host: "nas.local".into(),
            share: "Media".into(),
            username: " jo ".into(),
            ..NetworkShareDescription::default()
        };
        let share = described(&description).expect("a usable share");
        assert_eq!(share.port(), DEFAULT_SHARE_PORT);
        assert_eq!(share.user(), "jo");
        assert_eq!(path_text(&share.root()), "/smb/nas.local/Media");

        description.share = "a/b".into();
        assert_eq!(
            described(&description).err(),
            Some(NetworkShareRefusal::ShareInvalid)
        );
        description.share = "Media".into();
        description.host = "not a host".into();
        assert_eq!(
            described(&description).err(),
            Some(NetworkShareRefusal::HostInvalid)
        );
        description.host = "nas".into();
        description.port = Some(0);
        assert_eq!(
            described(&description).err(),
            Some(NetworkShareRefusal::PortInvalid)
        );
    }

    #[test]
    fn a_stored_record_never_prints_its_account() {
        let record = NetworkShareRecord {
            id: "s1".into(),
            host: "nas".into(),
            port: 445,
            share: "media".into(),
            username: "jo".into(),
            password: "hunter2".into(),
            domain: String::new(),
            require_encryption: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let printed = format!("{record:?}");
        assert!(
            !printed.contains("hunter2") && !printed.contains("jo"),
            "{printed}"
        );
    }
}
