// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
mod catalog_paging;
mod emby;
pub mod external_identity;
mod jellyfin;
/// Poster overlay uploads to Jellyfin, Emby and Silo.
pub mod jellyfin_posters;
/// Season posters and episode title cards on media servers.
pub mod media_server_item_artwork;
/// Lifecycle safety: live playback observation.
pub mod media_server_playback;
/// Poster overlay uploads to Plex.
pub mod media_server_posters;
/// Provider adapters for media-server watch signals.
pub mod media_server_signals;
pub mod oauth;
pub mod users;

pub use scryer_infrastructure_crypto::EncryptionKey;

pub mod queries {
    pub use scryer_infrastructure_sql::runtime as sql_runtime;
}

pub mod settings {
    pub mod crypto {
        pub use scryer_infrastructure_crypto::config::*;
    }
}

pub mod workflow {
    pub use scryer_infrastructure_workflow::workflow::*;
}

mod error_reasons;
