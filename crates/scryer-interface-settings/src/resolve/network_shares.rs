use crate::network_shares::{
    LocalNetworkServerPayload, NetworkShareCheckPayload, NetworkShareInput, NetworkSharePayload,
    NetworkShareProtectionCauseValue, NetworkShareProtectionValue,
};
use graphql_turbo::Result as GqlResult;
use scryer_application::disk::network_shares::{
    FoundNetworkServer, NetworkShareDescription, NetworkShareRecord, NetworkShareSpace,
    ShareProtection, ShareProtectionCause,
};
use scryer_interface_core::to_gql_error;
use scryer_interface_media::types::Long;

pub(crate) fn network_share_payload(record: NetworkShareRecord) -> GqlResult<NetworkSharePayload> {
    let root = record.root().map_err(to_gql_error)?;
    Ok(NetworkSharePayload {
        id: record.id.into(),
        host: record.host,
        port: i32::from(record.port),
        share: record.share,
        username: record.username,
        domain: record.domain,
        require_encryption: record.require_encryption,
        root,
        created_at: record.created_at,
        updated_at: record.updated_at,
    })
}

impl From<ShareProtection> for NetworkShareProtectionValue {
    fn from(protection: ShareProtection) -> Self {
        match protection {
            ShareProtection::Encrypted => Self::Encrypted,
            ShareProtection::Signed => Self::Signed,
            ShareProtection::Unprotected => Self::Unprotected,
        }
    }
}

impl From<ShareProtectionCause> for NetworkShareProtectionCauseValue {
    fn from(cause: ShareProtectionCause) -> Self {
        match cause {
            ShareProtectionCause::RequiredHere => Self::RequiredHere,
            ShareProtectionCause::RequiredByServer => Self::RequiredByServer,
            ShareProtectionCause::FasterThanSigning => Self::FasterThanSigning,
            ShareProtectionCause::EncryptionNotAnswered => Self::EncryptionNotAnswered,
            ShareProtectionCause::NothingMoreAsked => Self::NothingMoreAsked,
            ShareProtectionCause::NoAccount => Self::NoAccount,
        }
    }
}

impl From<NetworkShareSpace> for NetworkShareCheckPayload {
    fn from(space: NetworkShareSpace) -> Self {
        Self {
            total_bytes: Long(i64::try_from(space.total_bytes).unwrap_or(i64::MAX)),
            available_bytes: Long(i64::try_from(space.available_bytes).unwrap_or(i64::MAX)),
            protection: space.protection.into(),
            protection_cause: space.protection_cause.into(),
        }
    }
}

impl From<NetworkShareInput> for NetworkShareDescription {
    fn from(input: NetworkShareInput) -> Self {
        Self {
            host: input.host,
            // A port out of range becomes 0, which is refused by its code.
            port: input.port.map(|port| u16::try_from(port).unwrap_or(0)),
            share: input.share,
            username: input.username,
            password: input.password,
            domain: input.domain,
            require_encryption: input.require_encryption,
        }
    }
}

impl From<FoundNetworkServer> for LocalNetworkServerPayload {
    fn from(server: FoundNetworkServer) -> Self {
        Self {
            name: server.name,
            address: server.address,
            addresses: server.addresses,
            port: i32::from(server.port),
            workgroup: server.workgroup,
            domain: server.domain,
        }
    }
}
