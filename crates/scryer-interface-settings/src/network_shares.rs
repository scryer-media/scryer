use crate::resolve::*;
use chrono::{DateTime, Utc};
use graphql_turbo::{Context, Enum, ID, InputObject, Object, Result as GqlResult, SimpleObject};
use scryer_interface_media::types::Long;

/// A network share Scryer serves as a folder. A library root, a download
/// folder or the recycle bin may be put anywhere under `root`.
#[derive(SimpleObject)]
#[graphql(name = "NetworkShare")]
pub struct NetworkSharePayload {
    /// The share's id.
    pub(crate) id: ID,
    /// The server's host name or address.
    pub(crate) host: String,
    /// The server's port.
    pub(crate) port: i32,
    /// The share's name on the server.
    pub(crate) share: String,
    /// The account name the share is opened with; empty for a guest.
    pub(crate) username: String,
    /// The account's domain or workgroup; empty when it has none.
    pub(crate) domain: String,
    /// Whether the connection must be encrypted.
    pub(crate) require_encryption: bool,
    /// The folder the share's files appear under.
    pub(crate) root: String,
    /// When the share was added.
    pub(crate) created_at: DateTime<Utc>,
    /// When its account was last changed.
    pub(crate) updated_at: DateTime<Utc>,
}

/// What one connection to a share found.
#[derive(SimpleObject)]
#[graphql(name = "NetworkShareCheck")]
pub struct NetworkShareCheckPayload {
    /// The share's size in bytes.
    pub(crate) total_bytes: Long,
    /// The space left on the share in bytes.
    pub(crate) available_bytes: Long,
    /// What kept others on the network from this connection.
    pub(crate) protection: NetworkShareProtectionValue,
    /// Why the connection had that protection.
    pub(crate) protection_cause: NetworkShareProtectionCauseValue,
}

/// What keeps others on the network from a share's traffic.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum NetworkShareProtectionValue {
    /// Nobody else can read or change it.
    Encrypted,
    /// Nobody else can change it; anyone on the way can read it.
    Signed,
    /// Anyone on the way can read and change it.
    Unprotected,
}

/// Why a connection to a share has the protection it has.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum NetworkShareProtectionCauseValue {
    /// Encrypted, because the share is set to require it.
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
    /// Unprotected, because a session without an account has no key.
    NoAccount,
}

/// A network share, described.
#[derive(InputObject)]
pub struct NetworkShareInput {
    /// The server's host name or address.
    pub(crate) host: String,
    /// The server's port, 1 to 65535; 445 when omitted.
    pub(crate) port: Option<i32>,
    /// The share's name on the server. Ignored when listing a server's shares.
    #[graphql(default)]
    pub(crate) share: String,
    /// The account name; empty for a guest.
    #[graphql(default)]
    pub(crate) username: String,
    /// The account's password.
    #[graphql(default, secret)]
    pub(crate) password: String,
    /// The account's domain or workgroup.
    #[graphql(default)]
    pub(crate) domain: String,
    /// Refuse a server that cannot encrypt the connection.
    #[graphql(default)]
    pub(crate) require_encryption: bool,
}

/// The account a stored share is opened with.
#[derive(InputObject)]
pub struct NetworkShareAccountInput {
    /// The account name; empty for a guest.
    #[graphql(default)]
    username: String,
    /// A new password; the stored one is kept when omitted.
    #[graphql(secret)]
    password: Option<String>,
    /// The account's domain or workgroup.
    #[graphql(default)]
    domain: String,
    /// Refuse a server that cannot encrypt the connection.
    #[graphql(default)]
    require_encryption: bool,
}

/// The id of a removed network share.
#[derive(SimpleObject)]
pub struct RemoveNetworkSharePayload {
    /// The removed share's id.
    id: ID,
}

/// An SMB server that answered a search of the local network. Any machine
/// on the network can claim any name: show it, and send an account only to
/// one the operator chose.
#[derive(SimpleObject)]
#[graphql(name = "LocalNetworkServer")]
pub struct LocalNetworkServerPayload {
    /// The name the server gave; null when it gave none.
    pub(crate) name: Option<String>,
    /// The address to reach it at, as a network share's `host`.
    pub(crate) address: String,
    /// Every address it answered from. At most 8.
    pub(crate) addresses: Vec<String>,
    /// The port it serves shares on.
    pub(crate) port: i32,
    /// The workgroup it says it is in; null when it names none.
    pub(crate) workgroup: Option<String>,
    /// The domain it says it is joined to; null when it names none.
    pub(crate) domain: Option<String>,
}

#[derive(Default)]
pub struct NetworkShareQueries;

#[Object]
impl NetworkShareQueries {
    /// Every network share, oldest first. At most 64.
    async fn network_shares(&self, ctx: &Context<'_>) -> GqlResult<Vec<NetworkSharePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_network_shares(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(network_share_payload)
            .collect()
    }

    /// The file servers that answer on the instance's local network, named
    /// ones first. One search takes about three seconds, connects to none
    /// of them, and finds nothing where the instance cannot reach the
    /// network's multicast (a container on a bridge network, for one). At
    /// most 256.
    async fn local_network_servers(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<LocalNetworkServerPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .find_network_servers(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(Into::into)
            .collect())
    }
}

#[derive(Default)]
pub struct NetworkShareMutations;

#[Object]
impl NetworkShareMutations {
    /// Connect to a described share once and read its size. Stores nothing.
    async fn check_network_share(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The server, share and account to try.")] input: NetworkShareInput,
    ) -> GqlResult<NetworkShareCheckPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.check_network_share(&actor, input.into())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// Connect to a stored share once and read its size.
    async fn check_stored_network_share(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The network share's id.")] id: ID,
    ) -> GqlResult<NetworkShareCheckPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.check_stored_network_share(&actor, id.as_str())
            .await
            .map(Into::into)
            .map_err(to_gql_error)
    }

    /// The names of the shares a server offers the account, by name. At
    /// most 512.
    async fn list_network_server_shares(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The server and account; the share name is ignored.")]
        input: NetworkShareInput,
    ) -> GqlResult<Vec<String>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_server_shares(&actor, input.into())
            .await
            .map_err(to_gql_error)
    }

    /// Check a share, store it, and serve it as a folder.
    async fn add_network_share(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The server, share and account.")] input: NetworkShareInput,
    ) -> GqlResult<NetworkSharePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let record = app
            .add_network_share(&actor, input.into())
            .await
            .map_err(to_gql_error)?;
        network_share_payload(record)
    }

    /// Change the account a stored share is opened with. The new account is
    /// checked before it is stored.
    async fn update_network_share_account(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The network share's id.")] id: ID,
        #[graphql(desc = "The account to open the share with.")] input: NetworkShareAccountInput,
    ) -> GqlResult<NetworkSharePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let record = app
            .update_network_share_account(
                &actor,
                id.as_str(),
                NetworkShareAccount {
                    username: input.username,
                    password: input.password,
                    domain: input.domain,
                    require_encryption: input.require_encryption,
                },
            )
            .await
            .map_err(to_gql_error)?;
        network_share_payload(record)
    }

    /// Stop serving a network share and forget its account. Refused while a
    /// library root or the recycle bin is on it. No file is touched.
    async fn remove_network_share(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "The network share's id.")] id: ID,
    ) -> GqlResult<RemoveNetworkSharePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.remove_network_share(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(RemoveNetworkSharePayload { id })
    }
}
