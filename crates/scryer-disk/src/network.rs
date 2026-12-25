//! Network shares as roots.
//!
//! A caller describes a share in plain terms (server, share, account) and
//! gets back the folder its files appear under. From then on that folder is
//! a disk like any other: every verb of the service works on a path below
//! it, and nothing outside this crate knows which protocol answers.
//!
//! The folder is `/smb/<server>/<share>`. It exists only inside the service:
//! nothing is made on the device's own filesystem, and a real folder of the
//! same name is hidden while the share is mounted.

use std::fmt;
use std::hint::black_box;
use std::io;
use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use super::Disk;
use super::capacity::FilesystemSpace;
use super::name::PathFaultCause;

/// The folder every network share appears under.
pub const NETWORK_ROOT: &str = "/smb";

/// The port a server listens on unless told otherwise.
pub const DEFAULT_SHARE_PORT: u16 = 445;

const MAX_HOST_BYTES: usize = 253;
const MAX_SHARE_BYTES: usize = 80;
const MAX_ACCOUNT_BYTES: usize = 256;

/// A share on a server, and the account to open it with.
#[derive(Clone)]
pub struct NetworkShare {
    host: String,
    port: u16,
    share: String,
    user: String,
    password: Secret,
    domain: String,
    require_encryption: bool,
}

/// Which part of a share's description cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ShareAddressRefused {
    #[error("the server is not a host name or an address")]
    Host,
    #[error("the share is not a single share name")]
    Share,
    #[error("the port is zero")]
    Port,
    #[error("the account name, password or domain is too long")]
    Account,
}

impl NetworkShare {
    /// `host` is a name or an address; `share` is the share's own name, not
    /// a path. `domain` is empty for an account on the server itself.
    pub fn new(
        host: &str,
        port: u16,
        share: &str,
        user: &str,
        password: &str,
        domain: &str,
    ) -> Result<Self, ShareAddressRefused> {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let named = !host.is_empty()
            && host.len() <= MAX_HOST_BYTES
            && host != "."
            && host != ".."
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'));
        if !named {
            return Err(ShareAddressRefused::Host);
        }
        if port == 0 {
            return Err(ShareAddressRefused::Port);
        }
        let share = share.trim();
        let plain = !share.is_empty()
            && share.len() <= MAX_SHARE_BYTES
            && share != "."
            && share != ".."
            && !share.chars().any(|c| {
                c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            });
        if !plain {
            return Err(ShareAddressRefused::Share);
        }
        if [user, password, domain]
            .iter()
            .any(|part| part.len() > MAX_ACCOUNT_BYTES)
        {
            return Err(ShareAddressRefused::Account);
        }
        Ok(Self {
            host,
            port,
            share: share.to_string(),
            user: user.to_string(),
            password: Secret(password.to_string()),
            domain: domain.to_string(),
            require_encryption: false,
        })
    }

    /// Refuse a connection the server will not encrypt.
    #[must_use]
    pub fn requiring_encryption(mut self, require: bool) -> Self {
        self.require_encryption = require;
        self
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn share(&self) -> &str {
        &self.share
    }

    pub fn user(&self) -> &str {
        &self.user
    }

    pub fn domain(&self) -> &str {
        &self.domain
    }

    pub fn requires_encryption(&self) -> bool {
        self.require_encryption
    }

    #[cfg_attr(not(feature = "smb"), allow(dead_code))]
    pub(crate) fn password(&self) -> &str {
        &self.password.0
    }

    /// The folder this share's files appear under.
    pub fn root(&self) -> PathBuf {
        network_share_root(&self.host, self.port, &self.share)
    }
}

/// The folder a share appears under, from the parts [`NetworkShare::new`]
/// accepted. A server on another port than the usual one is a different
/// folder.
fn network_share_root(host: &str, port: u16, share: &str) -> PathBuf {
    let server = if port == DEFAULT_SHARE_PORT {
        host.to_string()
    } else {
        format!("{host}:{port}")
    };
    Path::new(NETWORK_ROOT).join(server).join(share)
}

impl fmt::Debug for NetworkShare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetworkShare")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("share", &self.share)
            .finish_non_exhaustive()
    }
}

/// A password: never printed, and zeroed when dropped.
#[derive(Clone)]
struct Secret(String);

impl Drop for Secret {
    fn drop(&mut self) {
        let mut bytes = std::mem::take(&mut self.0).into_bytes();
        bytes.fill(0);
        // Keeps the writes above from being removed as dead stores.
        black_box(&mut bytes);
    }
}

/// An SMB server that answered a search of the local network. Nothing
/// about it is proven: it is shown, and dialled only when chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundServer {
    /// The name the server gave, when it gave a usable one.
    pub name: Option<String>,
    /// One to eight addresses, in the order they were learned.
    pub addresses: Vec<IpAddr>,
    /// The port it serves SMB on.
    pub port: u16,
    /// The workgroup it says it is in.
    pub workgroup: Option<String>,
    /// The domain it says it is joined to.
    pub domain: Option<String>,
}

/// What one connection to a share found out about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetworkShareCheck {
    pub space: FilesystemSpace,
    pub protection: ShareProtection,
    pub protection_cause: ShareProtectionCause,
}

/// What keeps others on the network from a share's traffic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShareProtection {
    /// Nobody else can read or change it.
    Encrypted,
    /// Nobody else can change it; anyone on the way can read it.
    Signed,
    /// Anyone on the way can read and change it.
    Unprotected,
}

/// Why a connection has the [`ShareProtection`] it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShareProtectionCause {
    /// Encrypted, because this share is set to require it.
    RequiredHere,
    /// Encrypted, because the server requires it.
    RequiredByServer,
    /// Encrypted, because the server signs too slowly.
    FasterThanSigning,
    /// Signed: the server offered encryption and then did not answer an
    /// encrypted request.
    EncryptionNotAnswered,
    /// Signed, with nothing that asked for more.
    NothingMoreAsked,
    /// Unprotected: a session without an account has no key.
    NoAccount,
}

/// Why a share cannot be used, as far as its operator can act on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ShareProblem {
    #[error("the server's name was not found")]
    HostNotFound,
    #[error("the server cannot be reached")]
    Unreachable,
    #[error("the server refused the connection")]
    ConnectionRefused,
    #[error("the server did not answer in time")]
    TimedOut,
    #[error("the connection to the server was lost")]
    ConnectionLost,
    #[error("the server refused the account name or password")]
    SignInRefused,
    #[error("the server offered a guest session instead of the account")]
    GuestOnly,
    /// The server refused the session, and not the account name or password.
    #[error("the server refused the session")]
    SessionRefused,
    #[error("the server cannot encrypt the connection")]
    EncryptionUnavailable,
    /// The server encrypts, which a session without an account cannot do.
    #[error("the server requires encryption, which needs an account")]
    EncryptionRequired,
    #[error("the server has no share of that name")]
    ShareNotFound,
    #[error("the account may not open the share")]
    AccessDenied,
    #[error("the server's answer could not be trusted or read")]
    BadAnswer,
    #[error("this build has no network share client")]
    NotBuiltIn,
    #[error("the share could not be used")]
    Other,
}

impl ShareProblem {
    /// The problem an error from a path on a share carries, when the share
    /// itself is what failed. `None` for an error about the file or folder
    /// asked for, and for any error from a local disk.
    pub fn of(error: &io::Error) -> Option<Self> {
        #[cfg(feature = "smb")]
        {
            super::share::problem_of(error)
        }
        #[cfg(not(feature = "smb"))]
        {
            let _ = error;
            None
        }
    }
}

impl Disk {
    /// Serve the share's folder ([`NetworkShare::root`]) from the share, and
    /// answer with that folder. Nothing is dialled until the first call on a
    /// path under it. A share mounted again takes the new description.
    pub fn mount_network_share(&self, share: NetworkShare) -> Result<PathBuf, ShareProblem> {
        #[cfg(feature = "smb")]
        {
            let root = share.root();
            self.mount(
                root.clone(),
                std::sync::Arc::new(super::share::ShareBackend::dialling(root.clone(), share)),
            );
            Ok(root)
        }
        #[cfg(not(feature = "smb"))]
        {
            let _ = share;
            Err(ShareProblem::NotBuiltIn)
        }
    }

    /// Stop serving `root` from a share. Files open on it stay usable until
    /// they are closed. False when no share was mounted there.
    pub fn unmount_network_share(&self, root: &Path) -> bool {
        if !self.is_network_share_root(root) {
            return false;
        }
        self.unmount(root)
    }

    /// Whether `root` is a folder a mounted share appears under.
    pub fn is_network_share_root(&self, root: &Path) -> bool {
        root.starts_with(NETWORK_ROOT) && self.mounted_roots().iter().any(|at| at == root)
    }

    /// A listing of `dir` with the folders that lead to a mounted share
    /// added: `smb` under the filesystem's root, then each server, then each
    /// share. Those folders exist only here, so a `dir` that holds nothing
    /// else, or cannot be read at all, lists them alone. Reads the mounts
    /// only.
    pub(crate) fn with_share_folders(
        &self,
        dir: &Path,
        listed: Result<Vec<super::Listed>, super::DiskError>,
    ) -> Result<Vec<super::Listed>, super::DiskError> {
        let mut leading: Vec<PathBuf> = self
            .network_share_roots()
            .iter()
            .filter_map(|root| root.strip_prefix(dir).ok()?.components().next())
            .map(|next| dir.join(next))
            .collect();
        leading.dedup();
        if leading.is_empty() {
            return listed;
        }
        let mut listed = listed.unwrap_or_default();
        let observed_at = self.inner.clock.now();
        for path in leading {
            if listed.iter().all(|entry| entry.path != path) {
                listed.push(super::Listed {
                    path,
                    reading: super::PathReading::Known {
                        kind: super::EntryKind::Directory,
                        len: None,
                        modified: None,
                        identity: None,
                        links: None,
                        observed_at,
                    },
                });
            }
        }
        Ok(listed)
    }

    /// The folders of the mounted shares.
    pub fn network_share_roots(&self) -> Vec<PathBuf> {
        let mut roots = self.mounted_roots();
        roots.retain(|root| root.starts_with(NETWORK_ROOT));
        roots.sort();
        roots
    }

    /// Whether `path` lies on a mounted share. Read from the mounts alone.
    pub fn is_on_network_share(&self, path: &Path) -> bool {
        path.starts_with(NETWORK_ROOT)
            && self
                .mounted_roots()
                .iter()
                .any(|root| super::volume::path_is_under_configured_root(path, root))
    }

    /// The folder of the mounted share `path` lies on, or `None` when it lies
    /// on none. Read from the mounts alone.
    pub fn network_share_root_of(&self, path: &Path) -> Option<PathBuf> {
        if !path.starts_with(NETWORK_ROOT) {
            return None;
        }
        let mut roots = self.mounted_roots();
        roots.retain(|root| {
            root.starts_with(NETWORK_ROOT)
                && super::volume::path_is_under_configured_root(path, root)
        });
        roots.into_iter().max_by_key(|root| root.as_os_str().len())
    }

    /// Whether both paths lie on one mounted share, so that a rename or a
    /// hard link can join them; `false` for paths on two shares, and for any
    /// path on none. One server reached under two names is two shares here.
    /// Read from the mounts alone.
    pub fn on_same_network_share(&self, one: &Path, other: &Path) -> bool {
        self.network_share_root_of(one)
            .is_some_and(|root| self.network_share_root_of(other) == Some(root))
    }

    /// Whether `path`, which was found to name nothing, names something on a
    /// share that is not mounted, so that nothing is known of the file. A
    /// real folder can stand where shares appear, and what is missing from
    /// one is missing: only where the share's own folder is absent too is the
    /// share the reason. One probe of the local disk, and only for a path
    /// where shares appear that no mounted share holds.
    pub(crate) fn share_is_not_mounted(&self, path: &Path) -> bool {
        let Ok(below) = path.strip_prefix(NETWORK_ROOT) else {
            return false;
        };
        let mut parts = below.components();
        let (Some(Component::Normal(server)), Some(Component::Normal(share))) =
            (parts.next(), parts.next())
        else {
            return false;
        };
        if self.is_on_network_share(path) {
            return false;
        }
        let root = Path::new(NETWORK_ROOT).join(server).join(share);
        root == path
            || self
                .call("lstat", || self.inner.backend.lstat(&root))
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    }

    /// The outcome of a call on `path`, with "nothing is there" told as a
    /// share that cannot be reached where the path is on one that is not
    /// mounted: the file may well be there, so no reader may take it as gone.
    /// Probes as [`Self::share_is_not_mounted`], only after a "not found".
    pub(crate) fn unless_unmounted<T>(&self, path: &Path, outcome: io::Result<T>) -> io::Result<T> {
        match outcome {
            Err(error)
                if error.kind() == io::ErrorKind::NotFound && self.share_is_not_mounted(path) =>
            {
                Err(io::Error::new(
                    io::ErrorKind::HostUnreachable,
                    PathFaultCause::ShareNotConnected,
                ))
            }
            outcome => outcome,
        }
    }

    /// Connect to the share once, on a connection of its own, and read its
    /// size and how the connection is protected. Blocking, and bounded by the
    /// share timings' connect and call limits. Mounts nothing.
    pub fn check_network_share(share: &NetworkShare) -> Result<NetworkShareCheck, ShareProblem> {
        #[cfg(feature = "smb")]
        {
            super::share::check(share)
        }
        #[cfg(not(feature = "smb"))]
        {
            let _ = share;
            Err(ShareProblem::NotBuiltIn)
        }
    }

    /// The SMB servers that answer on the local network within `listen`,
    /// named ones first. Asked by mDNS and WS-Discovery over IPv4 on the
    /// networks this machine is on. An empty answer means that the question
    /// went out and nobody answered; [`ShareProblem::Unreachable`] that it
    /// could not be asked, as on a machine with no IPv4 network. Blocking for
    /// about `listen`. Nothing is dialled, and what is found is a suggestion:
    /// any machine can claim any name.
    pub fn find_network_servers(listen: Duration) -> Result<Vec<FoundServer>, ShareProblem> {
        #[cfg(feature = "smb")]
        {
            super::share::find_servers(listen)
        }
        #[cfg(not(feature = "smb"))]
        {
            let _ = listen;
            Err(ShareProblem::NotBuiltIn)
        }
    }

    /// The names of the server's shares the account can see, hidden ones
    /// left out. `share` in the description is not used. Blocking and
    /// bounded as [`Self::check_network_share`] is.
    pub fn list_network_shares(server: &NetworkShare) -> Result<Vec<String>, ShareProblem> {
        #[cfg(feature = "smb")]
        {
            super::share::list_shares(server)
        }
        #[cfg(not(feature = "smb"))]
        {
            let _ = server;
            Err(ShareProblem::NotBuiltIn)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn share(host: &str, port: u16, name: &str) -> Result<NetworkShare, ShareAddressRefused> {
        NetworkShare::new(host, port, name, "media", "secret", "")
    }

    #[test]
    fn a_share_appears_under_its_server_and_name() {
        let nas = share("NAS.local.", 445, " Media ").expect("a share");
        assert_eq!(nas.root(), PathBuf::from("/smb/nas.local/Media"));
        let other_port = share("192.168.1.20", 4450, "tv").expect("a share");
        assert_eq!(
            other_port.root(),
            PathBuf::from("/smb/192.168.1.20:4450/tv")
        );
    }

    #[test]
    fn a_description_that_is_not_one_server_and_one_share_is_refused() {
        for host in [
            "",
            " ",
            "..",
            "nas/evil",
            "nas\\evil",
            "na s",
            "a".repeat(254).as_str(),
        ] {
            assert_eq!(
                share(host, 445, "media").err(),
                Some(ShareAddressRefused::Host),
                "{host:?}"
            );
        }
        for name in [
            "",
            "..",
            ".",
            "a/b",
            "a\\b",
            "a\u{0}b",
            "c:",
            "a".repeat(81).as_str(),
        ] {
            assert_eq!(
                share("nas", 445, name).err(),
                Some(ShareAddressRefused::Share),
                "{name:?}"
            );
        }
        assert_eq!(
            share("nas", 0, "media").err(),
            Some(ShareAddressRefused::Port)
        );
        let long = "p".repeat(257);
        assert_eq!(
            NetworkShare::new("nas", 445, "media", "media", &long, "").err(),
            Some(ShareAddressRefused::Account)
        );
    }

    #[test]
    fn a_description_never_prints_its_account() {
        let nas = NetworkShare::new("nas", 445, "media", "jo", "hunter2", "HOME").expect("a share");
        let printed = format!("{nas:?}");
        assert!(
            !printed.contains("hunter2") && !printed.contains("jo"),
            "{printed}"
        );
    }
}
