//! Optical import policy and navigation inspection.

#[cfg(feature = "runtime-media-analysis")]
mod inspection;
pub mod inventory;
#[cfg(feature = "runtime-media-analysis")]
mod navigation;
pub mod refusal;
pub mod settings;

#[cfg(feature = "runtime-media-analysis")]
pub use navigation::{NavigationProbe, probe_navigation_blocking};
