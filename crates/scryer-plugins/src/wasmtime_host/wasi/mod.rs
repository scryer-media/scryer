//! Everything that differs between generations of the WASI interfaces.
//!
//! A plugin component imports the interfaces of one WASI generation or of
//! several: a component built for `wasm32-wasip3` still names some 0.2
//! interfaces beside the 0.3 ones. The host therefore reads which generations
//! a component uses ([`WasiGenerations::detect`]) and serves each of them.
//!
//! This file is the only one that matches on [`WasiGeneration`], and the two
//! generation files are the only ones that name that generation's API. A new
//! generation is a new variant, a new file, and an answer at every `match`
//! here.

mod preview2;
mod preview3;

use std::fmt;
use std::future::Future;

use wasmtime::component::types::ComponentItem;
use wasmtime::component::{Component, Linker};
use wasmtime_wasi::{WasiCtxBuilder, WasiView};

use super::archive_filesystem_limits::LimitsFilesystem;
use crate::error_reasons::PluginHostReason;

/// One generation of the WASI interfaces a component can import.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WasiGeneration {
    /// `wasi:*@0.2.x`.
    Preview2,
    /// `wasi:*@0.3.x`.
    Preview3,
}

impl WasiGeneration {
    const ALL: [Self; 2] = [Self::Preview2, Self::Preview3];

    const fn bit(self) -> u8 {
        match self {
            Self::Preview2 => 1,
            Self::Preview3 => 1 << 1,
        }
    }

    /// The minor version shared by every release of this generation.
    const fn minor(self) -> u64 {
        match self {
            Self::Preview2 => 2,
            Self::Preview3 => 3,
        }
    }

    /// The generation whose interfaces carry `version`. A pre-release is not
    /// interchangeable with the release it precedes, so it has none.
    fn of_version(version: &str) -> Option<Self> {
        let version = semver::Version::parse(version).ok()?;
        Self::ALL.into_iter().find(|generation| {
            version.major == 0 && version.minor == generation.minor() && version.pre.is_empty()
        })
    }

    /// Whether this generation's filesystem calls must finish on the thread
    /// that makes them.
    ///
    /// Preview 3 filesystem calls are `async` functions, and a guest may reach
    /// them from an export that is not: the component model traps such a guest
    /// if the call does not finish the first time it is polled.
    const fn files_block_the_calling_thread(self) -> bool {
        match self {
            Self::Preview2 => false,
            Self::Preview3 => true,
        }
    }

    /// Whether a guest can read and write files only from an `async` export.
    ///
    /// A Preview 3 read or write ends with a future the guest waits for. The
    /// runtime delivers it from its event loop, since its error may carry a
    /// string, so it is never there on the first poll, whatever the host
    /// function does. The component model traps a guest that waits in an export
    /// that is not `async`.
    const fn files_need_an_async_export(self) -> bool {
        match self {
            Self::Preview2 => false,
            Self::Preview3 => true,
        }
    }
}

/// The WASI generations one component imports.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct WasiGenerations {
    /// Generations with any import, by [`WasiGeneration::bit`].
    used: u8,
    /// Generations whose filesystem is imported.
    files: u8,
}

impl WasiGenerations {
    /// Read the generations `component` uses from its imports.
    pub(crate) fn detect(component: &Component) -> Result<Self, UnsupportedWasi> {
        let component_type = component.component_type();
        Self::of_imports(
            component_type
                .imports(component.engine())
                .map(|(name, _)| name),
        )
    }

    fn of_imports<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<Self, UnsupportedWasi> {
        let mut generations = Self::default();
        for name in names {
            let Some(interface) = name.strip_prefix("wasi:") else {
                continue;
            };
            let generation = interface
                .split_once('@')
                .and_then(|(_, version)| WasiGeneration::of_version(version))
                .ok_or_else(|| UnsupportedWasi::version(name))?;
            generations.used |= generation.bit();
            if interface.starts_with("filesystem/") {
                generations.files |= generation.bit();
            }
        }
        Ok(generations)
    }

    pub(crate) fn contains(self, generation: WasiGeneration) -> bool {
        self.used & generation.bit() != 0
    }

    fn iter(self) -> impl Iterator<Item = WasiGeneration> {
        WasiGeneration::ALL
            .into_iter()
            .filter(move |generation| self.contains(*generation))
    }

    /// Whether every file operation of a component with these imports runs on
    /// the thread that polls the guest. The generations share one context, so
    /// one of them needing it decides it for all.
    fn files_block_the_calling_thread(self) -> bool {
        self.iter()
            .any(WasiGeneration::files_block_the_calling_thread)
    }

    /// Refuse `component`, whose generations these are, when its work export
    /// cannot reach the files it imports.
    ///
    /// The export decides, not the family: `process` is a plain function in
    /// the archive contracts before 1.3 and in the first subtitle,
    /// download-client and notification contracts, and an `async` one in the
    /// later ones. The work exports of an indexer are `async` in every contract.
    pub(crate) fn check_files(self, component: &Component) -> Result<(), UnsupportedWasi> {
        let plain_process = process_is_async(component) == Some(false);
        self.check_files_of(plain_process)
    }

    fn check_files_of(self, plain_process: bool) -> Result<(), UnsupportedWasi> {
        let stuck = plain_process
            && WasiGeneration::ALL.into_iter().any(|generation| {
                self.files & generation.bit() != 0 && generation.files_need_an_async_export()
            });
        if stuck {
            return Err(UnsupportedWasi::Files);
        }
        Ok(())
    }
}

/// Whether the `process` export of `component` is an `async` function, or
/// `None` when it exports no such function.
pub(super) fn process_is_async(component: &Component) -> Option<bool> {
    component
        .component_type()
        .exports(component.engine())
        .find_map(|(name, export)| match export.ty {
            ComponentItem::ComponentFunc(function) if name == "process" => Some(function.async_()),
            _ => None,
        })
}

/// A component uses WASI in a way this host cannot serve.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum UnsupportedWasi {
    /// It imports an interface of a version the host does not serve.
    Version { interface: String },
    /// Its files do not work from the exports of the contract it implements.
    Files,
}

impl UnsupportedWasi {
    /// Longest interface name repeated in the refusal; the name is the
    /// artifact's own text.
    const MAX_INTERFACE_CHARS: usize = 96;

    fn version(interface: &str) -> Self {
        Self::Version {
            interface: interface.chars().take(Self::MAX_INTERFACE_CHARS).collect(),
        }
    }

    pub(crate) const fn reason(&self) -> PluginHostReason {
        match self {
            Self::Version { .. } => PluginHostReason::WasiVersionUnsupported,
            Self::Files => PluginHostReason::WasiFilesUnsupported,
        }
    }
}

impl fmt::Display for UnsupportedWasi {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version { interface } => write!(
                formatter,
                "the plugin needs {interface}, a WASI version this version of Scryer does not support"
            ),
            Self::Files => formatter.write_str(
                "the plugin was built for a WASI version whose files cannot be used with the plugin contract it implements",
            ),
        }
    }
}

impl std::error::Error for UnsupportedWasi {}

/// The host functions of one generation could not be registered.
#[derive(Debug)]
pub(crate) enum WasiLinkError {
    Preview2(wasmtime::Error),
    Preview3(wasmtime::Error),
    Preview2FilesystemLimits(wasmtime::Error),
    Preview3FilesystemLimits(wasmtime::Error),
}

impl fmt::Display for WasiLinkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (what, error) = match self {
            Self::Preview2(error) => ("WASI Preview 2", error),
            Self::Preview3(error) => ("WASI Preview 3", error),
            Self::Preview2FilesystemLimits(error) => ("WASI Preview 2 filesystem limits", error),
            Self::Preview3FilesystemLimits(error) => ("WASI Preview 3 filesystem limits", error),
        };
        write!(formatter, "failed to register {what}: {error:#}")
    }
}

impl std::error::Error for WasiLinkError {}

/// Register the WASI imports of every generation the component uses.
pub(crate) fn add_to_linker<T: WasiView + 'static>(
    generations: WasiGenerations,
    linker: &mut Linker<T>,
) -> Result<(), WasiLinkError> {
    for generation in generations.iter() {
        match generation {
            WasiGeneration::Preview2 => {
                preview2::add_to_linker(linker).map_err(WasiLinkError::Preview2)?;
            }
            WasiGeneration::Preview3 => {
                preview3::add_to_linker(linker).map_err(WasiLinkError::Preview3)?;
            }
        }
    }
    Ok(())
}

/// Put the store's [`FilesystemLimits`] in front of every filesystem function
/// that can grow a folder, for every generation the component uses. Call it
/// after [`add_to_linker`]. The generations charge one shared budget.
///
/// [`FilesystemLimits`]: super::archive_filesystem_limits::FilesystemLimits
pub(super) fn add_filesystem_limits_to_linker<T: LimitsFilesystem + 'static>(
    generations: WasiGenerations,
    linker: &mut Linker<T>,
) -> Result<(), WasiLinkError> {
    for generation in generations.iter() {
        match generation {
            WasiGeneration::Preview2 => preview2::add_filesystem_limits_to_linker(linker)
                .map_err(WasiLinkError::Preview2FilesystemLimits)?,
            WasiGeneration::Preview3 => preview3::add_filesystem_limits_to_linker(linker)
                .map_err(WasiLinkError::Preview3FilesystemLimits)?,
        }
    }
    Ok(())
}

/// Wait for the file writes the guest left queued, so that what is read from
/// its folders afterwards is complete.
pub(super) async fn settle_filesystem_writes<T: LimitsFilesystem>(
    generations: WasiGenerations,
    ctx: &mut T,
) -> wasmtime::Result<()> {
    for generation in generations.iter() {
        match generation {
            WasiGeneration::Preview2 => preview2::settle_filesystem_writes(ctx).await?,
            // A Preview 3 write reaches the file while the guest is being
            // driven, on the thread that drives it. What a guest left unread
            // in an open stream when its call ended is never written, so
            // nothing is queued here to wait for.
            WasiGeneration::Preview3 => {}
        }
    }
    Ok(())
}

/// What a guest wrote to one of its output streams, kept in memory up to a
/// fixed capacity. One buffer serves the output interfaces of every
/// generation.
#[derive(Clone)]
pub(crate) struct CapturedOutput(preview2::OutputPipe);

impl CapturedOutput {
    pub(crate) fn new(capacity_bytes: usize) -> Self {
        Self(preview2::OutputPipe::new(capacity_bytes))
    }

    pub(crate) fn contents(&self) -> bytes::Bytes {
        self.0.contents()
    }
}

/// Start the context of one guest: stdin is empty, the outputs are captured,
/// and file operations run where the component's generations need them to.
pub(crate) fn context_builder(
    generations: WasiGenerations,
    stdout: &CapturedOutput,
    stderr: &CapturedOutput,
) -> WasiCtxBuilder {
    let mut builder = WasiCtxBuilder::new();
    builder
        .allow_blocking_current_thread(generations.files_block_the_calling_thread())
        .stdin(preview2::empty_input())
        .stdout(stdout.0.clone())
        .stderr(stderr.0.clone());
    builder
}

/// Drive `guest`, an instantiation or a call of a component with these
/// imports, without letting its file operations stall other tasks: where they
/// run on the polling thread, that thread is first given up as an async worker.
pub(crate) async fn run_guest<F: Future>(generations: WasiGenerations, guest: F) -> F::Output {
    if !generations.files_block_the_calling_thread() {
        return guest.await;
    }
    let mut guest = std::pin::pin!(guest);
    std::future::poll_fn(|context| {
        // A current-thread runtime has no other worker to hand its tasks to.
        // The host uses one only on a private thread that runs nothing else.
        let shares_workers = tokio::runtime::Handle::try_current().is_ok_and(|runtime| {
            runtime.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread
        });
        if shares_workers {
            tokio::task::block_in_place(|| guest.as_mut().poll(context))
        } else {
            guest.as_mut().poll(context)
        }
    })
    .await
}

#[cfg(test)]
mod generation_tests;
#[cfg(test)]
mod tests;
