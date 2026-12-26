mod application_upgrade;
mod collections;
pub(crate) mod config;
mod discovery;
mod filesystem;
mod interactive_search;
pub(crate) mod library;
pub(crate) mod lifecycle_rules;
mod lists;
pub(crate) mod location;
pub(crate) mod notifications;
mod overlays;
pub(crate) mod quality_profiles;
mod recycle_bin;
pub(crate) mod request_rules;
pub(crate) mod rules;
pub(crate) mod subtitle;
pub(crate) mod titles;
mod toast_history;

use scryer_interface_acquisition::{
    DownloadMutations, GrabMutations, JobMutations, MediaRequestMutations, PostProcessingMutations,
    WantedMutations,
};
use scryer_interface_import::ExternalImportMutations;
use scryer_interface_security::UserMutations;
use scryer_interface_system::{BackupMutations, PluginMutations};

use graphql_turbo::MergedObject;
use scryer_interface_settings::SettingsMutations;

#[derive(MergedObject, Default)]
pub struct MutationRoot(
    application_upgrade::ApplicationUpgradeMutations,
    titles::TitleMutations,
    collections::CollectionMutations,
    DownloadMutations,
    JobMutations,
    config::ConfigMutations,
    SettingsMutations,
    UserMutations,
    library::LibraryMutations,
    location::LocationMutations,
    MediaRequestMutations,
    WantedMutations,
    GrabMutations,
    rules::RulesMutations,
    lifecycle_rules::LifecycleRuleMutations,
    request_rules::RequestRuleMutations,
    PluginMutations,
    notifications::NotificationMutations,
    BackupMutations,
    ExternalImportMutations,
    PostProcessingMutations,
    subtitle::SubtitleMutations,
    recycle_bin::RecycleBinMutations,
    filesystem::FilesystemMutations,
    interactive_search::InteractiveSearchMutations,
    scryer_interface_settings::IndexerClientMutations,
    scryer_interface_settings::WeaverLinkMutations,
    scryer_interface_settings::TranscodeProfileMutations,
    scryer_interface_settings::TranscodeWorkerMutations,
    scryer_interface_settings::TranscodeJobMutations,
    scryer_interface_settings::TranscodeExecutorMutations,
    scryer_interface_settings::NetworkShareMutations,
    scryer_interface_settings::OpticalMutations,
    scryer_interface_settings::SingleSignOnMutations,
    lists::ListMutations,
    overlays::OverlayMutations,
    quality_profiles::QualityProfileMutations,
    toast_history::ToastHistoryMutations,
    discovery::DiscoveryMutations,
);
