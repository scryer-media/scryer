#![cfg_attr(not(feature = "resolvers"), allow(unused))]

#[cfg(feature = "resolvers")]
mod resolve;
/// Stands in for the resolvers in the export.
#[cfg(not(feature = "resolvers"))]
mod resolve {}
mod downloads;
mod external;
mod grabs;
mod jobs;
mod media_requests;
mod post_processing;
mod wanted;

pub use downloads::DownloadMutations;
pub use grabs::GrabMutations;
pub use resolve::*;

pub use jobs::JobMutations;
pub use media_requests::MediaRequestMutations;
pub use post_processing::PostProcessingMutations;
pub use wanted::WantedMutations;
