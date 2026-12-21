//! How much hardware the host gives Scryer for heavy background work, such
//! as encoding title artwork: a small device (a NAS, a single-board
//! computer, a tightly limited container) or a standard machine. Read once
//! per process.

use std::sync::OnceLock;

/// At or below this much memory available to the process, the host is
/// [`HostTier::Small`].
pub const SMALL_HOST_MAX_MEMORY_BYTES: u64 = 8 << 30;
/// At or below this many usable cores, the host is [`HostTier::Small`].
pub const SMALL_HOST_MAX_CPUS: usize = 4;

/// The host's tier for heavy background work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostTier {
    /// Little memory or few cores: work runs one item at a time and holds
    /// as little memory as it can, at the cost of time.
    Small,
    /// Everything else: work runs several items at once and favours speed.
    Standard,
}

impl HostTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Standard => "standard",
        }
    }

    /// How many artwork images are processed at once on this tier, before
    /// the cap at the host's cores.
    pub fn artwork_workers(self) -> usize {
        match self {
            Self::Small => 1,
            Self::Standard => 4,
        }
    }

    /// Whether this host may transcode on its own hardware, in the Scryer
    /// process or with an ffmpeg Scryer runs here. A small host may not; its
    /// transcodes run on remote workers and SSH hosts only.
    pub fn transcodes_locally(self) -> bool {
        match self {
            Self::Small => false,
            Self::Standard => true,
        }
    }
}

/// The tier for `memory` bytes available to the process (`None` when it
/// cannot be read) and `cpus` usable cores. Small when either is at or below
/// its limit; with memory unknown, the cores alone decide.
pub fn host_tier_for(memory: Option<u64>, cpus: usize) -> HostTier {
    let small_memory = memory.is_some_and(|bytes| bytes <= SMALL_HOST_MAX_MEMORY_BYTES);
    if small_memory || cpus <= SMALL_HOST_MAX_CPUS {
        HostTier::Small
    } else {
        HostTier::Standard
    }
}

/// [`host_tier_for`] this host: the memory available to the process
/// (container limits count) and its usable cores. Read and logged once per
/// process.
pub fn host_tier() -> HostTier {
    static TIER: OnceLock<HostTier> = OnceLock::new();
    *TIER.get_or_init(|| {
        let memory_bytes = crate::host_memory::memory_available_to_process_bytes();
        let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
        let tier = host_tier_for(memory_bytes, cpus);
        tracing::info!(memory_bytes, cpus, tier = tier.as_str(), "host tier set");
        tier
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;

    #[test]
    fn small_when_memory_or_cores_are_at_or_below_their_limit() {
        use HostTier::{Small, Standard};
        let cases: &[(Option<u64>, usize, HostTier)] = &[
            (Some(16 * GIB), 8, Standard),
            (Some(8 * GIB + 1), 5, Standard),
            (Some(8 * GIB), 8, Small),
            (Some(8 * GIB - 1), 64, Small),
            (Some(2 * GIB), 16, Small),
            (Some(64 * GIB), 4, Small),
            (Some(64 * GIB), 1, Small),
            (Some(64 * GIB), 0, Small),
            (Some(0), 16, Small),
            (None, 5, Standard),
            (None, 4, Small),
            (None, 1, Small),
        ];
        for &(memory, cpus, want) in cases {
            assert_eq!(
                host_tier_for(memory, cpus),
                want,
                "{memory:?} bytes, {cpus} cores"
            );
        }
    }

    #[test]
    fn small_hosts_process_one_artwork_image_at_a_time() {
        assert_eq!(HostTier::Small.artwork_workers(), 1);
        assert_eq!(HostTier::Standard.artwork_workers(), 4);
    }

    #[test]
    fn only_standard_hosts_transcode_locally() {
        assert!(!HostTier::Small.transcodes_locally());
        assert!(HostTier::Standard.transcodes_locally());
    }

    #[test]
    fn the_host_tier_is_read_once() {
        assert_eq!(host_tier(), host_tier());
    }
}
