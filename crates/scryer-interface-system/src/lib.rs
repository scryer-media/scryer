#![cfg_attr(not(feature = "resolvers"), allow(unused))]

#[cfg(feature = "resolvers")]
mod resolve;
/// Stands in for the resolvers in the export.
#[cfg(not(feature = "resolvers"))]
mod resolve {
    pub(crate) type PluginSettingsView = ();
}
mod backup;
mod plugins;

pub use backup::{BackupMutations, BackupQueries};
pub use plugins::PluginMutations;
