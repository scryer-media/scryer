//! "Transcode on this machine" as one switch over the software it needs: the
//! managed ffmpeg and the managed transcode worker.
//!
//! Turning it on installs what is missing or older than this build needs;
//! turning it off stops Scryer's own worker and removes both. The switch is
//! stored first and everything else follows from it: each install and each
//! removal reads the switch while it holds the product's flight, so whichever
//! comes last leaves what the switch asks for, and what a stopped Scryer left
//! half done is finished at the next start.

use std::sync::atomic::Ordering;

use tracing::{info, warn};

use super::{
    Attempt, ManagedInstallStatus, Product, ReleaseVersion, is_stopped, pipeline, refused,
    update_target,
};
use crate::transcoding::executors::ExecutorRef;
use crate::transcoding::local_ffmpeg::LOCAL_FFMPEG_ENABLED_KEY;
use crate::transcoding::local_worker::LocalWorkerRestartRefusal;
use crate::{AppError, AppResult, AppUseCase, User};

/// "Transcode on this machine": the switch, the one auto-update setting and
/// the software it installs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeLocalStatus {
    pub enabled: bool,
    /// Whether newer releases of both are installed without being asked.
    pub auto_update: bool,
    /// Whether a build of both is made for Scryer's platform.
    pub available: bool,
    /// Whether the software is being removed after the switch was turned off.
    pub removing: bool,
    pub ffmpeg: ManagedInstallStatus,
    pub worker: ManagedInstallStatus,
}

impl AppUseCase {
    /// The state of transcoding on this machine. Reads the settings and
    /// memory only, and probes the installed files' own paths; it never looks
    /// a release up.
    pub async fn transcode_local_status(&self, actor: &User) -> AppResult<TranscodeLocalStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.load_transcode_local_status().await
    }

    async fn load_transcode_local_status(&self) -> AppResult<TranscodeLocalStatus> {
        let enabled = self.local_ffmpeg_enabled().await?;
        let auto_update = self.managed_auto_update().await?;
        Ok(TranscodeLocalStatus {
            enabled,
            auto_update,
            available: Product::ALL
                .iter()
                .all(|product| product.this_target().is_some()),
            removing: Product::ALL
                .iter()
                .any(|product| self.managed_state(*product).removing.load(Ordering::SeqCst)),
            ffmpeg: self
                .managed_status_with(Product::Ffmpeg, enabled, auto_update)
                .await?,
            worker: self
                .managed_status_with(Product::Worker, enabled, auto_update)
                .await?,
        })
    }

    /// Turn transcoding on this machine on or off. On installs the ffmpeg
    /// and the worker where they are missing, older than this build needs or
    /// gone from disk; doing it again retries an install that failed. Local
    /// jobs wait until both are in place. Off puts the jobs Scryer's own
    /// worker runs back in the queue, stops it, and removes both. Either way
    /// the work goes on in the background, and the status follows it.
    pub async fn set_transcode_local_enabled(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<TranscodeLocalStatus> {
        self.switch_transcode_local(actor, enabled).await?;
        self.load_transcode_local_status().await
    }

    /// Turn auto-update of the ffmpeg and the worker on or off.
    pub async fn set_transcode_local_auto_update(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<TranscodeLocalStatus> {
        self.store_managed_auto_update(actor, enabled).await?;
        self.load_transcode_local_status().await
    }

    /// Look the newest releases of the ffmpeg and the worker up now, unless
    /// they were looked up within the last minute.
    pub async fn check_transcode_local_update(
        &self,
        actor: &User,
    ) -> AppResult<TranscodeLocalStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        // Both are asked even when one fails, so each keeps its own answer.
        let (ffmpeg, worker) = tokio::join!(
            self.look_up_latest_managed(Product::Ffmpeg, super::ASKED_CHECK_FRESH_FOR),
            self.look_up_latest_managed(Product::Worker, super::ASKED_CHECK_FRESH_FOR),
        );
        ffmpeg.and(worker)?;
        self.load_transcode_local_status().await
    }

    /// Update the ffmpeg and the worker, whichever has a newer release or is
    /// not in place. The updates run in the background; what is installed
    /// stays in use until the new release is verified and in place. Refused
    /// while the switch is off, and when neither has anything to update.
    pub async fn update_transcode_local(&self, actor: &User) -> AppResult<TranscodeLocalStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        let mut started = false;
        let mut busy = None;
        for product in Product::ALL {
            let target = Self::this_platform(product)?;
            let flight = match self.take_install_flight(product) {
                Ok(flight) => flight,
                Err(error) => {
                    busy.get_or_insert(error);
                    continue;
                }
            };
            self.ensure_transcode_local_on().await?;
            if let Some(version) = self.newer_or_needed_version(product).await? {
                self.spawn_managed_install(flight, version, target);
                started = true;
            }
        }
        if !started {
            return Err(busy.unwrap_or_else(|| {
                refused(
                    Product::Ffmpeg.reasons().no_update,
                    "no release newer than the installed ones is known",
                )
            }));
        }
        self.load_transcode_local_status().await
    }

    /// The release an update installs: the newest known, when it is newer
    /// than the installed one, else what [`Self::needed_version`] says.
    async fn newer_or_needed_version(&self, product: Product) -> AppResult<Option<ReleaseVersion>> {
        if let Some((installed, _)) = self.installed_managed(product).await?
            && let Some(newer) = update_target(&installed, self.managed_latest_known(product))
        {
            return Ok(Some(newer));
        }
        self.needed_version(product).await
    }

    /// Refuse while transcoding on this machine is off.
    pub(super) async fn ensure_transcode_local_on(&self) -> AppResult<()> {
        if self.local_ffmpeg_enabled().await? {
            Ok(())
        } else {
            Err(LocalWorkerRestartRefusal::SwitchedOff.error())
        }
    }

    /// Store the switch, then bring the software in line with it.
    pub(in crate::transcoding::local_ffmpeg) async fn switch_transcode_local(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<()> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        if enabled {
            self.ensure_transcoding_allowed()?;
            for product in Product::ALL {
                Self::this_platform(product)?;
            }
        }
        let value = scryer_codec::json::to_string(&enabled)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        // Rings the queue: the next dispatch pass starts or stops the worker.
        self.store_local_ffmpeg_setting(actor, LOCAL_FFMPEG_ENABLED_KEY, value)
            .await?;
        info!(
            enabled,
            "saved whether Scryer transcodes on its own machine"
        );
        if enabled {
            self.ensure_transcode_local().await;
        } else {
            for product in Product::ALL {
                let state = self.managed_state(product);
                state.removing.store(true, Ordering::SeqCst);
                state.stop_install();
                self.settle_in_background(product);
            }
        }
        Ok(())
    }

    /// While transcoding on this machine is on, install the ffmpeg and the
    /// worker where they are missing, older than this build needs or gone
    /// from disk. Run at startup and when the operator turns the switch on.
    /// Local jobs wait while either is missing, and an older worker is not
    /// started in the meantime; the status shows an install's progress or its
    /// failure. Returns whether an install was started.
    pub async fn ensure_transcode_local(&self) -> bool {
        let mut started = false;
        for product in Product::ALL {
            started |= self.ensure_managed(product).await;
        }
        started
    }

    /// [`Self::ensure_transcode_local`] for one product.
    pub(super) async fn ensure_managed(&self, product: Product) -> bool {
        let Ok(flight) = self.take_install_flight(product) else {
            // An install already running puts it in place; anything else that
            // holds the flight (a removal, an install asked to stop) is
            // waited for in the background.
            if !self.managed_state(product).is_installing() {
                self.settle_in_background(product);
            }
            return false;
        };
        match self.local_ffmpeg_enabled().await {
            Ok(true) => {}
            Ok(false) => return false,
            Err(error) => {
                warn!(error = %error, "could not read whether Scryer transcodes on its own machine");
                return false;
            }
        }
        let Some((version, target)) = self.install_to_make(product).await else {
            return false;
        };
        self.spawn_managed_install(flight, version, target);
        true
    }

    /// The install that puts `product` in place while the switch is on;
    /// `None` when there is none to make. What is in place already is made
    /// the active release again where a removal that did not go through had
    /// let go of it. The caller holds the flight.
    async fn install_to_make(&self, product: Product) -> Option<(ReleaseVersion, &'static str)> {
        if self.transcoding_disabled_by_environment() {
            return None;
        }
        let target = product.this_target()?;
        match self.needed_version(product).await {
            Ok(Some(version)) => {
                info!(version = %version, product = product.label(), "installing a managed program");
                return Some((version, target));
            }
            Ok(None) => {}
            Err(error) => {
                warn!(error = %error, product = product.label(), "could not read the installed managed release");
                return None;
            }
        }
        self.managed_state(product).with(|live| {
            live.last_failure
                .take_if(|failure| matches!(failure.attempt, Attempt::Remove));
        });
        if self.managed_binary(product).active().is_none() {
            if let Err(error) = self.load_managed(product).await {
                warn!(error = %error, product = product.label(), "could not load the installed managed release");
            }
            self.ring_transcode_queue();
        }
        None
    }

    /// Bring `product` in line with the switch once whatever holds its flight
    /// is done. One task waits at a time: it reads the switch only when its
    /// turn comes, so it carries out the newest choice.
    fn settle_in_background(&self, product: Product) {
        if self
            .managed_state(product)
            .settling
            .swap(true, Ordering::SeqCst)
        {
            return;
        }
        let app = self.clone();
        self.spawn_local_task(async move {
            let flight = app.wait_for_install_flight(product).await;
            app.managed_state(product)
                .settling
                .store(false, Ordering::SeqCst);
            app.settle_managed(product, flight).await;
        });
    }

    /// Install or remove `product`, as the switch says, while holding its
    /// flight. A switch that cannot be read changes nothing.
    async fn settle_managed(&self, product: Product, flight: tokio::sync::OwnedMutexGuard<()>) {
        let state = self.managed_state(product);
        match self.local_ffmpeg_enabled().await {
            Ok(true) => {
                state.removing.store(false, Ordering::SeqCst);
                if let Some((version, target)) = self.install_to_make(product).await {
                    self.run_managed_install(flight, version, target).await;
                    return;
                }
            }
            Ok(false) => {
                state.removing.store(true, Ordering::SeqCst);
                self.remove_managed(product).await;
                state.removing.store(false, Ordering::SeqCst);
            }
            Err(error) => {
                state.removing.store(false, Ordering::SeqCst);
                warn!(error = %error, "could not read whether Scryer transcodes on its own machine");
            }
        }
        drop(flight);
        self.transcode_queue().local.worker.ring();
    }

    /// Remove what is installed of `product`: stop the local worker and wait
    /// for it, remove every release and staging file from the managed folder
    /// by the exact names Scryer builds, then clear the record. The caller
    /// holds the flight and has read the switch as off. When the worker does
    /// not end or a file stays, the record stays too, the failure is on the
    /// status, and a later pass or the next start tries again.
    async fn remove_managed(&self, product: Product) {
        let state = self.managed_state(product);
        let reasons = product.reasons();
        self.managed_binary(product).set_active(None);
        let outcome = async {
            if !self.end_local_worker().await {
                return Err(refused(
                    reasons.remove_failed,
                    "the local transcode worker did not stop in time",
                ));
            }
            if !pipeline::sweep_leftovers(product, &self.managed_dir(product), None).await {
                return Err(refused(
                    reasons.remove_failed,
                    format!("not every file of {} could be removed", product.label()),
                ));
            }
            // Nothing recorded: nothing is written.
            if self.managed_is_recorded(product).await {
                self.store_managed_record(product, None)
                    .await
                    .map_err(|error| {
                        refused(
                            reasons.remove_failed,
                            format!("the removal could not be recorded: {error}"),
                        )
                    })?;
                info!(product = product.label(), "removed a managed program");
            }
            Ok(())
        }
        .await;
        match outcome {
            Ok(()) => state.with(|live| live.last_failure = None),
            Err(error) => {
                warn!(product = product.label(), error = %error, "a managed program could not be removed");
                state.fail(Attempt::Remove, &error);
            }
        }
    }

    /// Whether a release of `product` is recorded as installed. A record that
    /// cannot be read counts as one.
    async fn managed_is_recorded(&self, product: Product) -> bool {
        self.installed_managed(product).await.is_err()
            || self
                .managed_state(product)
                .with(|live| !matches!(live.installed, Some(None)))
    }

    /// One pass over the software of transcoding on this machine. While the
    /// switch is on: a worker held back as older than this build needs, as
    /// after a start-up install that failed, is installed again, once a pass;
    /// otherwise what is installed is auto-updated where that is on. While it
    /// is off nothing is looked up or installed; a removal that did not go
    /// through is tried again. With nothing to do a pass makes no request and
    /// writes nothing.
    pub async fn managed_auto_update_pass(&self) {
        // While the host turned transcoding off, nothing is looked up,
        // downloaded or installed.
        if self.transcoding_disabled_by_environment() {
            return;
        }
        match self.local_ffmpeg_enabled().await {
            Ok(true) => {}
            Ok(false) => {
                for product in Product::ALL {
                    self.retry_removal(product).await;
                }
                return;
            }
            Err(error) => {
                warn!(error = %error, "could not read whether Scryer transcodes on its own machine");
                return;
            }
        }
        let auto_update = match self.managed_auto_update().await {
            Ok(auto_update) => auto_update,
            Err(error) => {
                warn!(error = %error, "could not read whether the managed programs update themselves");
                return;
            }
        };
        for product in Product::ALL {
            let held = matches!(
                self.installed_managed(product).await,
                Ok(Some((installed, _))) if is_stopped(&installed)
            );
            if held {
                self.ensure_managed(product).await;
            } else if auto_update {
                self.auto_update_managed(product).await;
            }
        }
    }

    async fn retry_removal(&self, product: Product) {
        let state = self.managed_state(product);
        let failed = state.with(|live| {
            live.last_failure
                .as_ref()
                .is_some_and(|failure| matches!(failure.attempt, Attempt::Remove))
        });
        if !failed && !self.managed_is_recorded(product).await {
            return;
        }
        if let Ok(flight) = self.take_install_flight(product) {
            self.settle_managed(product, flight).await;
        }
    }

    /// At startup, once the installed releases are loaded. While transcoding
    /// on this machine is off, all of the managed ffmpeg and worker goes: a
    /// removal that was cut short is finished, and software an older Scryer
    /// kept installed with the switch off is removed. While it is on, what
    /// earlier runs left goes: staging files, releases no record names and
    /// folders of installs that were cut short; the recorded release stays, a
    /// worker held back as outdated included: an install replaces it. Either
    /// way only by the exact names Scryer builds. Skipped for a product while
    /// an install holds its flight, or when the switch or its record cannot
    /// be read.
    pub async fn sweep_managed_installs(&self) {
        for product in Product::ALL {
            let Ok(flight) = self.take_install_flight(product) else {
                continue;
            };
            match self.local_ffmpeg_enabled().await {
                Ok(true) => {}
                Ok(false) => {
                    self.settle_managed(product, flight).await;
                    continue;
                }
                Err(error) => {
                    warn!(error = %error, "could not read whether Scryer transcodes on its own machine; its managed folders are not swept");
                    continue;
                }
            }
            let keep = match self.installed_managed(product).await {
                Ok(installed) => installed.map(|(version, _)| version),
                Err(error) => {
                    warn!(error = %error, product = product.label(), "could not read the installed managed release; its folder is not swept");
                    continue;
                }
            };
            pipeline::sweep_leftovers(product, &self.managed_dir(product), keep.as_ref()).await;
            drop(flight);
        }
    }

    /// Run `work` in the background until it ends or Scryer stops.
    pub(super) fn spawn_local_task(&self, work: impl Future<Output = ()> + Send + 'static) {
        self.transcode_queue().local.spawn(work);
    }
}
