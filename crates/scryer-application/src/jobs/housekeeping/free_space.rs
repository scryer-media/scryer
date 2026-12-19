//! Clearing the recycle bin early when its disk runs low on free space.
//!
//! Off unless an operator turns it on. A bin whose disk is under the
//! threshold loses its oldest committed entries, one at a time, until the
//! bytes they held cover the shortfall; the disk is then measured again and
//! the pass stops as soon as it reads at or above the threshold. Bins that
//! share a disk are cleared together, oldest entry first across all of them.
//!
//! Removing entries only helps when the disk gives their bytes back. Where it
//! does not (a snapshot still holds them, another name still links them, the
//! figure is another disk's), the pass stops as soon as a measurement shows
//! free space did not rise with what was removed, and leaves that disk alone
//! for a growing number of passes before it tries again.
//!
//! Every entry goes through the checks any purge makes: an upgrade's entry
//! is purged only while the library still holds a live file for what it
//! covered, and an entry an operator is restoring or purging is left alone.
//! An entry that fails the catalog's checks is skipped as it is, so the bin's
//! own retention still decides what happens to it. A pass that finds every
//! disk at or above the threshold lists no bin and writes nothing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use tracing::{debug, info, warn};

use super::UpgradePurgeContext;
use crate::disk::capacity::{STORAGE_CAPACITY_SAMPLE_TIMEOUT, StorageCapacity};
use crate::recycle_bin::{CommittedRecycleEntry, RecycleBinConfig};
use crate::{AppUseCase, DomainEventActor, RecycleBinFreeSpaceClearing};

/// How many times one pass measures a disk again after clearing what the
/// figures said would be enough. Files that share their bytes with another
/// name free less than their size, so the first figure can fall short; a disk
/// still short after this many rounds is left to the next pass.
const MAX_MEASURE_ROUNDS: u32 = 4;

/// Passes a short disk is left alone after one that found nothing in its
/// bins to clear, so a disk that stays short is listed about once an hour
/// and not after every sample.
const NOTHING_TO_CLEAR_WAIT_PASSES: u32 = 12;

/// Passes a disk is left alone after removing entries did not raise its free
/// space: about an hour the first time, doubling to about a day.
const STALLED_FIRST_WAIT_PASSES: u32 = 12;
const STALLED_MAX_WAIT_PASSES: u32 = 288;

/// What earlier passes learned about each short disk, kept in memory by
/// whoever runs the passes. Keyed by the disk's first bin.
#[derive(Debug, Default)]
pub(crate) struct FreeSpaceClearState {
    waits: HashMap<PathBuf, DiskWait>,
}

#[derive(Clone, Copy, Debug, Default)]
struct DiskWait {
    /// Passes still to sit out.
    remaining: u32,
    /// How long the last stall's wait was; zero when the disk has not
    /// stalled since it last made progress.
    stalled_wait: u32,
}

/// How clearing one short disk ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiskEnd {
    /// Measured at or above the threshold.
    Satisfied,
    /// Entries were removed and the disk gave their bytes back, but it is
    /// still short or was not measured.
    Progress,
    /// Nothing in its bins could be cleared.
    NothingToClear,
    /// Entries were removed and free space did not rise with them.
    Stalled,
}

/// A bin's disk as one reading saw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BinSpace {
    pub total_bytes: u64,
    pub available_bytes: u64,
    /// What identifies the disk, so bins on one disk are cleared together.
    /// A bin whose disk gives none is cleared on its own.
    pub filesystem: Option<(u64, u64)>,
}

/// Where the pass reads free space, so tests can script it.
#[async_trait]
pub(crate) trait BinSpaceSource: Send + Sync {
    /// The figure the pass decides on. `media_root` is empty for a custom
    /// bin, which is measured at `base_path` itself.
    async fn current(&self, media_root: &str, base_path: &Path) -> Option<BinSpace>;
    /// A figure taken after entries were removed, never one from before.
    async fn after_clearing(&self, media_root: &str, base_path: &Path) -> Option<BinSpace>;
}

/// The process's capacity owner. A bin under a library root reads the figure
/// the sampler already took of that root, so deciding costs no disk call; a
/// custom bin can sit on a disk no root is on and is asked itself.
struct SampledBinSpace(StorageCapacity);

#[async_trait]
impl BinSpaceSource for SampledBinSpace {
    async fn current(&self, media_root: &str, base_path: &Path) -> Option<BinSpace> {
        if media_root.is_empty() {
            self.0
                .refresh(base_path.to_path_buf(), STORAGE_CAPACITY_SAMPLE_TIMEOUT)
                .await
                .ok()?;
            return self.trusted(&base_path.to_string_lossy());
        }
        self.trusted(media_root)
    }

    async fn after_clearing(&self, media_root: &str, base_path: &Path) -> Option<BinSpace> {
        let measured = if media_root.is_empty() {
            base_path.to_path_buf()
        } else {
            Path::new(media_root).to_path_buf()
        };
        self.0
            .refresh_uncached(measured.clone(), STORAGE_CAPACITY_SAMPLE_TIMEOUT)
            .await
            .ok()?;
        self.trusted(&measured.to_string_lossy())
    }
}

impl SampledBinSpace {
    /// The path's own current figure, unless its reading says the figure may
    /// be another disk's: nothing is removed to free a disk that removing it
    /// would not free.
    fn trusted(&self, path: &str) -> Option<BinSpace> {
        if self.0.caveat(path).is_some() {
            return None;
        }
        self.0.current_bin_space(path)
    }
}

/// What one pass did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FreeSpaceClearOutcome {
    /// Entries permanently removed.
    pub purged: u32,
    /// The bytes their manifests said they held.
    pub freed_bytes: u64,
    /// Disks still under the threshold when the pass ended.
    pub disks_still_short: u32,
}

/// The bins on one disk, with the figure that put them under the threshold.
struct ShortDisk {
    filesystem: Option<(u64, u64)>,
    space: BinSpace,
    bins: Vec<(String, RecycleBinConfig)>,
}

impl AppUseCase {
    /// One pass with the stored setting and the process's capacity readings:
    /// what runs after each capacity sample. Does nothing while the setting
    /// is off.
    pub(crate) async fn clear_recycle_bins_for_free_space(
        &self,
        state: &mut FreeSpaceClearState,
    ) -> FreeSpaceClearOutcome {
        let clearing = self.recycle_bin_free_space_clearing().await;
        if !clearing.enabled {
            // Turning it on again starts from nothing learned.
            state.waits.clear();
            return FreeSpaceClearOutcome::default();
        }
        let space = SampledBinSpace(self.runtime.health.storage_capacity.clone());
        self.clear_recycle_bins_below(clearing, &space, state).await
    }

    pub(crate) async fn clear_recycle_bins_below(
        &self,
        clearing: RecycleBinFreeSpaceClearing,
        space: &dyn BinSpaceSource,
        state: &mut FreeSpaceClearState,
    ) -> FreeSpaceClearOutcome {
        let (bins, _) = self.resolve_all_recycle_configs_with_libraries().await;
        let mut disks: Vec<ShortDisk> = Vec::new();
        for (media_root, config, _) in bins {
            if !config.enabled || !config.cleanup_enabled || config.validation_error.is_some() {
                continue;
            }
            let Some(measured) = space.current(&media_root, &config.base_path).await else {
                continue;
            };
            let shared = measured.filesystem.and_then(|filesystem| {
                disks
                    .iter_mut()
                    .find(|disk| disk.filesystem == Some(filesystem))
            });
            match shared {
                Some(disk) => disk.bins.push((media_root, config)),
                None => disks.push(ShortDisk {
                    filesystem: measured.filesystem,
                    space: measured,
                    bins: vec![(media_root, config)],
                }),
            }
        }

        let mut outcome = FreeSpaceClearOutcome::default();
        for mut disk in disks {
            let key = disk.bins[0].1.base_path.clone();
            // Bins the pass could not tell were on one disk are separate
            // here. Once anything was removed, an earlier figure may be out
            // of date for them, so each is measured again first.
            if outcome.purged > 0 {
                let (media_root, config) = &disk.bins[0];
                match space.after_clearing(media_root, &config.base_path).await {
                    Some(measured) => disk.space = measured,
                    None => continue,
                }
            }
            let required = clearing.required_free_bytes(disk.space.total_bytes);
            if required >= disk.space.total_bytes {
                // No amount of clearing reaches a threshold the disk is too
                // small for; emptying the bin for it would help nothing.
                debug!(
                    recycle_bin = %key.display(),
                    "the recycle bin's free-space threshold is larger than its disk; nothing is cleared"
                );
                state.waits.remove(&key);
                continue;
            }
            let shortfall =
                clearing.shortfall_bytes(disk.space.total_bytes, disk.space.available_bytes);
            if shortfall == 0 {
                state.waits.remove(&key);
                continue;
            }
            let wait = state.waits.entry(key.clone()).or_default();
            if wait.remaining > 0 {
                wait.remaining -= 1;
                outcome.disks_still_short += 1;
                continue;
            }
            let end = self
                .clear_short_disk(clearing, space, disk, shortfall, &mut outcome)
                .await;
            let wait = state.waits.entry(key).or_default();
            match end {
                DiskEnd::Satisfied | DiskEnd::Progress => *wait = DiskWait::default(),
                DiskEnd::NothingToClear => wait.remaining = NOTHING_TO_CLEAR_WAIT_PASSES - 1,
                DiskEnd::Stalled => {
                    wait.stalled_wait = (wait.stalled_wait * 2)
                        .clamp(STALLED_FIRST_WAIT_PASSES, STALLED_MAX_WAIT_PASSES);
                    wait.remaining = wait.stalled_wait - 1;
                }
            }
            if end != DiskEnd::Satisfied {
                outcome.disks_still_short += 1;
            }
        }
        outcome
    }

    async fn clear_short_disk(
        &self,
        clearing: RecycleBinFreeSpaceClearing,
        space: &dyn BinSpaceSource,
        disk: ShortDisk,
        shortfall: u64,
        outcome: &mut FreeSpaceClearOutcome,
    ) -> DiskEnd {
        // Each bin is listed once. Its listing also gives the upgrades its
        // entries record, which validating them reads.
        let mut upgrades = Vec::with_capacity(disk.bins.len());
        let mut candidates: Vec<(DateTime<Utc>, usize, CommittedRecycleEntry)> = Vec::new();
        for (index, (media_root, config)) in disk.bins.iter().enumerate() {
            match crate::recycle_bin::list_committed_entries_with_upgrade_links(config).await {
                Ok(listing) => {
                    upgrades.push(UpgradePurgeContext::listed(listing.upgrade_links));
                    candidates.extend(listing.committed.into_iter().filter_map(|entry| {
                        // An entry whose time cannot be read has no place in
                        // the order and is left to an operator.
                        let recycled_at = entry.manifest.recycled_at_utc()?;
                        Some((recycled_at, index, entry))
                    }));
                }
                Err(error) => {
                    warn!(
                        media_root = %media_root,
                        error = %error,
                        "could not list a recycle bin to clear it for free space"
                    );
                    upgrades.push(UpgradePurgeContext::unlisted(config));
                }
            }
        }
        candidates.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.2.entry_dir.cmp(&b.2.entry_dir))
        });

        let (first_root, first_config) = &disk.bins[0];
        let mut target = shortfall;
        let mut available = disk.space.available_bytes;
        let mut freed_this_round = 0u64;
        let mut rounds = 0u32;
        let mut purged = 0u32;
        let mut freed = 0u64;
        let mut end = DiskEnd::NothingToClear;
        for (_, index, entry) in candidates {
            // A recycled link holds no bytes of its own: removing it frees
            // nothing, so it is never taken for space.
            if entry.manifest.link_target.is_some() {
                continue;
            }
            let (media_root, config) = &disk.bins[index];
            if !self
                .purge_recycle_entry_for_free_space(
                    media_root,
                    config,
                    &entry,
                    &mut upgrades[index],
                )
                .await
            {
                continue;
            }
            purged += 1;
            end = DiskEnd::Progress;
            let size = entry.manifest.size_bytes;
            freed = freed.saturating_add(size);
            freed_this_round = freed_this_round.saturating_add(size);
            // An entry that records no size says nothing about what it
            // freed, so the disk is asked after each one.
            if size > 0 && freed_this_round < target {
                continue;
            }
            // What was removed should cover the shortfall. The disk says
            // whether it did; without its answer nothing more is removed.
            let Some(measured) = space
                .after_clearing(first_root, &first_config.base_path)
                .await
            else {
                break;
            };
            rounds += 1;
            target = clearing.shortfall_bytes(measured.total_bytes, measured.available_bytes);
            if target == 0 {
                end = DiskEnd::Satisfied;
                break;
            }
            // Free space has to rise with what was removed. When it does
            // not, removing more would empty the bin for nothing.
            let rose = measured.available_bytes.saturating_sub(available);
            if rose < (freed_this_round / 2).max(1) {
                end = DiskEnd::Stalled;
                break;
            }
            if rounds >= MAX_MEASURE_ROUNDS {
                break;
            }
            available = measured.available_bytes;
            freed_this_round = 0;
        }
        let satisfied = end == DiskEnd::Satisfied;

        outcome.purged += purged;
        outcome.freed_bytes = outcome.freed_bytes.saturating_add(freed);
        if purged > 0 {
            info!(
                recycle_bin = %first_config.base_path.display(),
                bins = disk.bins.len(),
                purged,
                freed_bytes = freed,
                shortfall_bytes = shortfall,
                still_short = !satisfied,
                free_space_did_not_rise = end == DiskEnd::Stalled,
                "cleared the oldest recycled items for free space"
            );
        } else {
            debug!(
                recycle_bin = %first_config.base_path.display(),
                shortfall_bytes = shortfall,
                "disk is under the recycle bin's free-space threshold and the bin holds nothing that can be cleared"
            );
        }
        end
    }

    /// Purges one entry when every check a purge makes passes, and records
    /// it. An entry the catalog's checks refuse is left exactly as it is. The
    /// purge itself still sets aside an entry whose folder it cannot trust,
    /// as every purge does, and removes nothing of it.
    async fn purge_recycle_entry_for_free_space(
        &self,
        media_root: &str,
        config: &RecycleBinConfig,
        entry: &CommittedRecycleEntry,
        upgrades: &mut UpgradePurgeContext,
    ) -> bool {
        let Some(entry_id) = entry.manifest.entry_id.as_deref() else {
            return false;
        };
        let guard_key = format!("recycle-entry:{entry_id}");
        let Some(_move_guard) = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&guard_key)
            .await
        else {
            return false;
        };
        if let Err(reason) = self
            .validate_recycle_entry_before_permanent_delete(&entry.manifest, upgrades)
            .await
        {
            debug!(
                media_root = %media_root,
                path = %entry.entry_dir.display(),
                reason = %reason,
                "recycle entry kept: it cannot be cleared for free space"
            );
            return false;
        }
        match crate::recycle_bin::purge_committed_entry(config, entry).await {
            Ok(true) => {
                self.record_recycle_entry_purged_event(DomainEventActor::system(), &entry.manifest)
                    .await;
                true
            }
            Ok(false) => false,
            Err(error) => {
                warn!(
                    media_root = %media_root,
                    path = %entry.entry_dir.display(),
                    error = %error,
                    "failed to clear a recycle entry for free space"
                );
                false
            }
        }
    }
}
