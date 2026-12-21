//! The SSH session to an SSH transcode host, and the one place a tunnel
//! error becomes a reason code.
//!
//! The session is built from the proxy configuration the host names, through
//! the same path the SSH tunnels use ([`crate::tunnel_proxy::tunnel_spec`],
//! the host-key pin and the first-use ledger). Nothing here stores a
//! credential or connects any other way. A command runs as an argument
//! vector: the tunnel crate quotes it for the account's POSIX login shell,
//! so no argument is ever read by the shell.

use std::sync::Arc;

use scryer_tunnel::{SshTunnelProvider, TunnelError};

use super::refusal::TranscodeSshHostReason;
use super::{TranscodeSshHost, refusal};
use crate::{AppError, AppResult, ProxyConfigRepository};

/// The reason for a [`TunnelError`]. It goes by the error's variant; the
/// sentence is the tunnel crate's own, for people.
pub fn tunnel_error_reason(error: &TunnelError) -> TranscodeSshHostReason {
    match error {
        TunnelError::Configuration(_) => TranscodeSshHostReason::ProxyUnusable,
        TunnelError::HostKeyMismatch { .. } => TranscodeSshHostReason::HostKeyMismatch,
        TunnelError::Auth { .. } => TranscodeSshHostReason::AuthFailed,
        TunnelError::ExecRefused { .. } => TranscodeSshHostReason::ExecRefused,
        TunnelError::ChannelClosed { .. } => TranscodeSshHostReason::ChannelClosed,
        TunnelError::ConnectionLost { .. } => TranscodeSshHostReason::ConnectionLost,
        // Everything else is the session not coming up: the transport, a
        // channel to a destination, or the engine itself.
        TunnelError::Connect { .. }
        | TunnelError::Dial { .. }
        | TunnelError::WireGuardConnect { .. }
        | TunnelError::Http3Connect { .. }
        | TunnelError::Http3Tls { .. }
        | TunnelError::Http3ProxyStatus { .. }
        | TunnelError::AtCapacity { .. }
        | TunnelError::Engine(_)
        | TunnelError::ForwardRefused { .. }
        | TunnelError::RemoteExitStatus { .. }
        | TunnelError::RemoteExitSignal { .. } => TranscodeSshHostReason::ConnectFailed,
    }
}

/// A [`TunnelError`] as a coded refusal.
pub fn tunnel_error(error: &TunnelError) -> AppError {
    AppError::validation_refused(tunnel_error_reason(error).code(), error.to_string())
}

/// A session to the host, through the proxy configuration it names. Refuses
/// a configuration that is gone, is not an SSH tunnel, is turned off, or
/// cannot be turned into a session. Nothing connects until the session is
/// first used; it closes when it and everything started on it are dropped.
pub async fn ssh_session(
    proxy_configs: &dyn ProxyConfigRepository,
    host: &TranscodeSshHost,
) -> AppResult<Arc<SshTunnelProvider>> {
    let proxy = proxy_configs
        .get_by_id(&host.proxy_config_id)
        .await?
        .ok_or_else(|| {
            AppError::validation_refused(
                refusal::PROXY_NOT_FOUND,
                "The SSH tunnel proxy this host is reached through no longer exists.",
            )
        })?;
    if proxy.provider_type != scryer_domain::ProxyProviderType::SshTunnel {
        return Err(AppError::validation_refused(
            refusal::PROXY_NOT_SSH_TUNNEL,
            "An SSH transcode host is reached through an SSH tunnel proxy.",
        ));
    }
    if !proxy.is_enabled {
        return Err(AppError::validation_refused(
            refusal::PROXY_DISABLED,
            "The SSH tunnel proxy this host is reached through is turned off.",
        ));
    }
    let provider = crate::tunnel_proxy::ssh_command_provider(&proxy).map_err(|detail| {
        AppError::validation_refused(
            refusal::PROXY_UNUSABLE,
            format!("The SSH tunnel proxy cannot be used to reach this host: {detail}"),
        )
    })?;
    Ok(Arc::new(provider))
}
