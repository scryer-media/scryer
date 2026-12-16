//! A good-faith estimate of the disk space overlays take in one library,
//! shown before an operator switches poster or episode overlays on. It is a
//! fixed average per item, baked into the binary, times the library's size;
//! nothing on the instance is measured.

use scryer_domain::{MediaFacet, User};

use super::service::episode_overlays_offered;
use crate::{AppError, AppResult, AppUseCase};

/// Average disk space one title's poster overlay takes: the stored master
/// and the in-app copies. Measured.
pub const POSTER_OVERLAY_BYTES_PER_TITLE: u64 = 340 * 1024;

/// Average disk space one episode's overlay takes: about 152.5 KiB for the
/// master and 13 KiB for the small copy, rounded. An estimate, measured on
/// fanart images served through the image proxy rather than on rendered
/// episode overlays; replace it once those are measured.
pub const EPISODE_OVERLAY_BYTES_PER_EPISODE: u64 = 165 * 1024;

/// Which parts of the estimate a request reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayDiskEstimateParts {
    pub posters: bool,
    pub episodes: bool,
}

/// Items an overlay is kept for, and the space they are estimated to take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayDiskUsage {
    pub items: u64,
    pub bytes: u64,
}

impl OverlayDiskUsage {
    fn of(items: u64, bytes_per_item: u64) -> Self {
        Self {
            items,
            bytes: items.saturating_mul(bytes_per_item),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverlayDiskEstimate {
    pub library_id: String,
    /// Titles in the library. Default when not asked for.
    pub posters: OverlayDiskUsage,
    /// Episodes with a file. `None` when the library does not take episode
    /// overlays or this part was not asked for.
    pub episodes: Option<OverlayDiskUsage>,
}

impl AppUseCase {
    /// The disk space poster and episode overlays are estimated to take in
    /// one library, reading only the `parts` asked for.
    pub async fn poster_overlay_disk_estimate(
        &self,
        actor: &User,
        library_id: &str,
        parts: OverlayDiskEstimateParts,
    ) -> AppResult<OverlayDiskEstimate> {
        self.require_library_settings_read_permission(actor).await?;
        let overlays = self.require_poster_overlays()?;
        let repository = &overlays.repository;
        let library = repository
            .list_library_configs()
            .await?
            .into_iter()
            .find(|library| library.library_id == library_id)
            .ok_or_else(|| AppError::NotFoundReason {
                message: format!("library {library_id}"),
                reason: super::reasons::LIBRARY_NOT_FOUND,
            })?;
        let posters = match parts.posters {
            true => OverlayDiskUsage::of(
                repository.count_library_titles(library_id).await?,
                POSTER_OVERLAY_BYTES_PER_TITLE,
            ),
            false => OverlayDiskUsage::default(),
        };
        let offered = MediaFacet::parse(&library.facet)
            .as_ref()
            .is_some_and(episode_overlays_offered);
        let episodes = match parts.episodes && offered {
            true => Some(OverlayDiskUsage::of(
                repository
                    .count_library_episodes_with_file(library_id)
                    .await?,
                EPISODE_OVERLAY_BYTES_PER_EPISODE,
            )),
            false => None,
        };
        Ok(OverlayDiskEstimate {
            library_id: library.library_id,
            posters,
            episodes,
        })
    }
}
