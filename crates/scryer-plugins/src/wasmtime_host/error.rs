//! What can go wrong between an artifact and a plugin's answer, and the one
//! place where it becomes operator text.
//!
//! A cause stays a type until the edge: [`HostLoadError`] for an artifact that
//! cannot be made ready, [`RunFailure`] for a guest that ran and did not
//! answer. `AppError` has no timeout, resource-limit or protocol variant, so
//! [`to_app_error`] maps every category to `AppError::Repository` with a
//! message that names it.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use scryer_application::AppError;
use scryer_codec::json::JsonError;
use wasmtime::Trap;
use wasmtime_wasi::I32Exit;

use super::module_cache::ModuleFlavor;
use super::wasi::{UnsupportedWasi, WasiLinkError};

/// Why an artifact cannot be made ready to run on this host.
#[derive(Clone, Debug)]
pub(crate) enum ComponentLoadError {
    /// The component uses WASI in a way this host cannot serve.
    UnsupportedWasi(UnsupportedWasi),
    /// The host functions of a WASI generation could not be registered.
    WasiLink(Arc<WasiLinkError>),
    /// Any other step from the artifact's bytes to its descriptor or its first
    /// instance failed.
    Host(Arc<HostLoadError>),
}

impl fmt::Display for ComponentLoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedWasi(error) => error.fmt(formatter),
            Self::WasiLink(error) => error.fmt(formatter),
            Self::Host(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ComponentLoadError {}

impl From<UnsupportedWasi> for ComponentLoadError {
    fn from(error: UnsupportedWasi) -> Self {
        Self::UnsupportedWasi(error)
    }
}

impl From<WasiLinkError> for ComponentLoadError {
    fn from(error: WasiLinkError) -> Self {
        Self::WasiLink(Arc::new(error))
    }
}

impl From<HostLoadError> for ComponentLoadError {
    fn from(error: HostLoadError) -> Self {
        Self::Host(Arc::new(error))
    }
}

#[cfg(test)]
impl From<&str> for ComponentLoadError {
    fn from(message: &str) -> Self {
        HostLoadError::Compile(wasmtime::Error::msg(message.to_string())).into()
    }
}

/// An interface a family's host offers its guests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HostInterface {
    /// The encoded host-call door.
    Services,
    /// The typed runtime.
    Runtime,
    /// Content the host keeps.
    Payload,
    /// Extraction of a held archive.
    Archive,
    /// All imports of a family's contract 1.0.
    ContractV1_0,
    /// All imports of a family's contract 1.1.
    ContractV1_1,
    /// The row stream of a search.
    SearchRows,
}

/// Where the way from an artifact's bytes to a usable plugin ended.
#[derive(Debug)]
pub(crate) enum HostLoadError {
    /// The bytes are not a component the engine compiles.
    Compile(wasmtime::Error),
    /// The cached component belongs to an engine the caller does not use.
    DifferentEngine(ModuleFlavor),
    /// An interface could not be offered to the guest.
    Register {
        family: ModuleFlavor,
        interface: HostInterface,
        error: wasmtime::Error,
    },
    /// The component imports something the host does not offer.
    Preinstantiate {
        family: ModuleFlavor,
        error: wasmtime::Error,
    },
    /// The exports are not those of `contract`, the revision its imports or
    /// its `process` name.
    Exports {
        family: ModuleFlavor,
        contract: &'static str,
        error: wasmtime::Error,
    },
    /// The exports fit none of `contracts`, which share one binding.
    ExportsOfSharedBinding {
        family: ModuleFlavor,
        contracts: &'static str,
        error: wasmtime::Error,
    },
    /// The exports fit neither of two revisions that were both tried.
    ExportsOfEither {
        family: ModuleFlavor,
        later: (&'static str, wasmtime::Error),
        earlier: (&'static str, wasmtime::Error),
    },
    /// The thread that describes a component got no runtime of its own.
    DescribeRuntime {
        family: ModuleFlavor,
        error: std::io::Error,
    },
    DescribePanicked(ModuleFlavor),
    Instantiate {
        family: ModuleFlavor,
        error: wasmtime::Error,
    },
    DescribeInstantiate {
        family: ModuleFlavor,
        failure: RunFailure,
    },
    DescribeFailed {
        family: ModuleFlavor,
        failure: RunFailure,
        stderr_tail: String,
    },
    InvalidDescriptor {
        family: ModuleFlavor,
        error: JsonError,
    },
    /// The task that compiles and links the component did not finish.
    PreparationTask {
        family: ModuleFlavor,
        error: tokio::task::JoinError,
    },
    PreparationTimedOut {
        family: ModuleFlavor,
        waited: Duration,
    },
}

impl fmt::Display for HostLoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compile(error) => {
                write!(formatter, "failed to compile plugin component: {error:#}")
            }
            Self::DifferentEngine(family) => write!(
                formatter,
                "{} component cache returned an artifact for a different engine",
                family.noun()
            ),
            Self::Register {
                family,
                interface,
                error,
            } => {
                formatter.write_str("failed to register ")?;
                let noun = family.noun();
                match (interface, family) {
                    (HostInterface::Services, _)
                    | (HostInterface::Runtime, ModuleFlavor::ListProvider) => {
                        write!(formatter, "{noun} component host")?;
                    }
                    (HostInterface::Runtime, _) => write!(formatter, "{noun} runtime host")?,
                    (HostInterface::Payload, ModuleFlavor::Indexer) => {
                        formatter.write_str("the held payload host")?;
                    }
                    (HostInterface::Payload, _) => write!(formatter, "{noun} payload host")?,
                    (HostInterface::Archive, _) => write!(formatter, "{noun} archive host")?,
                    (HostInterface::ContractV1_0, _) => {
                        write!(formatter, "{noun} 1.0 component host")?;
                    }
                    (HostInterface::ContractV1_1, _) => {
                        write!(formatter, "{noun} 1.1 component host")?;
                    }
                    (HostInterface::SearchRows, _) => {
                        formatter.write_str("the search row host")?;
                    }
                }
                write!(formatter, ": {error:#}")
            }
            Self::Preinstantiate { family, error } => write!(
                formatter,
                "failed to preinstantiate {} component: {error:#}",
                family.noun()
            ),
            Self::Exports {
                family,
                contract,
                error,
            } => write!(
                formatter,
                "{} component exports do not match {contract}: {error:#}",
                family.noun()
            ),
            Self::ExportsOfSharedBinding {
                family,
                contracts,
                error,
            } => write!(
                formatter,
                "{} component exports are incompatible with {contracts} ({error:#})",
                family.noun()
            ),
            Self::ExportsOfEither {
                family,
                later: (later, later_error),
                earlier: (earlier, earlier_error),
            } => write!(
                formatter,
                "{} component exports are incompatible with {later} ({later_error:#}) and {earlier} ({earlier_error:#})",
                family.noun()
            ),
            Self::DescribeRuntime { family, error } => write!(
                formatter,
                "failed to start {} component describe runtime: {error}",
                family.noun()
            ),
            Self::DescribePanicked(family) => write!(
                formatter,
                "{} component describe thread panicked",
                family.noun()
            ),
            Self::Instantiate { family, error } => write!(
                formatter,
                "failed to instantiate {} component: {error:#}",
                family.noun()
            ),
            Self::DescribeInstantiate { family, failure } => write!(
                formatter,
                "failed to instantiate {} component for describe ({:?}): {}",
                family.noun(),
                failure.kind,
                failure.detail
            ),
            Self::DescribeFailed {
                family,
                failure,
                stderr_tail,
            } => {
                write!(
                    formatter,
                    "{} component describe failed ({:?}): {}",
                    family.noun(),
                    failure.kind,
                    failure.detail
                )?;
                if stderr_tail.is_empty() {
                    return Ok(());
                }
                write!(formatter, "; guest stderr: {stderr_tail}")
            }
            Self::InvalidDescriptor { family, error } => write!(
                formatter,
                "{} component describe returned invalid PluginDescriptor JSON: {error}",
                family.noun()
            ),
            Self::PreparationTask { family, error } => write!(
                formatter,
                "{} component preparation task failed: {error}",
                family.noun()
            ),
            Self::PreparationTimedOut { family, waited } => write!(
                formatter,
                "timed out waiting for {} component rehydration after {} ms",
                family.noun(),
                waited.as_millis()
            ),
        }
    }
}

impl std::error::Error for HostLoadError {}

/// The refusal for an artifact that uses WASI in a way this host cannot serve.
pub(crate) fn unsupported_wasi_refusal(error: &UnsupportedWasi) -> AppError {
    AppError::validation_refused(error.reason(), error.to_string())
}

impl ComponentLoadError {
    /// The failure of an invocation whose artifact could not be made ready.
    /// `plugin` names the plugin, for example `list provider plugin a@1.0.0`.
    pub(crate) fn into_app_error(self, plugin: &str) -> AppError {
        match self {
            Self::UnsupportedWasi(error) => unsupported_wasi_refusal(&error),
            Self::WasiLink(_) | Self::Host(_) => {
                AppError::Repository(format!("{plugin} failed to prepare: {self}"))
            }
        }
    }
}

/// The answer of a guest that ran and has no reply, as every contract
/// revision of every family spells it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ComponentInvocationError {
    Failed,
    Cancelled,
    InvalidResponse,
}

impl fmt::Display for ComponentInvocationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::InvalidResponse => "invalid-response",
        })
    }
}

/// Convert the `invocation-error` that each contract revision generates.
macro_rules! contract_invocation_errors {
    ($($contract:ident),+ $(,)?) => {
        $(
            impl From<$contract::InvocationError>
                for $crate::wasmtime_host::error::ComponentInvocationError
            {
                fn from(error: $contract::InvocationError) -> Self {
                    match error {
                        $contract::InvocationError::Failed => Self::Failed,
                        $contract::InvocationError::Cancelled => Self::Cancelled,
                        $contract::InvocationError::InvalidResponse => Self::InvalidResponse,
                    }
                }
            }
        )+
    };
}
pub(super) use contract_invocation_errors;

/// The invocation failure categories, kept as a discriminated value so the
/// classification logic can be unit-tested without a running guest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailureKind {
    /// Epoch deadline fired — the guest exceeded its wall-clock budget.
    Timeout,
    /// The store limiter denied a memory allocation (cap exceeded / OOM).
    ResourceLimit,
    /// Non-zero `proc_exit`, or any other trap: a guest-side fault.
    PluginFailure,
    /// The guest answered, but its response is missing or malformed.
    Protocol,
}

/// A classified invocation failure, before message formatting.
#[derive(Debug)]
pub(crate) struct RunFailure {
    pub(crate) kind: FailureKind,
    /// What happened, within its category.
    pub(crate) detail: FailureDetail,
}

/// What ended an invocation without a usable reply.
#[derive(Debug)]
pub(crate) enum FailureDetail {
    MemoryCapExceeded,
    /// The guest left through `proc_exit`.
    GuestExit(i32),
    DeadlineExceeded,
    GuestTrap(Trap),
    /// The runtime's own words for a failure it gives no type.
    Runtime(String),
    /// The guest said so itself.
    Reported {
        family: ModuleFlavor,
        error: ComponentInvocationError,
    },
    InvalidReply {
        family: ModuleFlavor,
        document: ReplyDocument,
        error: JsonError,
    },
    UnsupportedAbi {
        family: ModuleFlavor,
        version: u16,
    },
    /// The descriptor asks for held payloads, and `contract` has no way to
    /// reach one.
    HeldPayloadNotInContract {
        family: ModuleFlavor,
        contract: &'static str,
    },
}

/// The JSON document a family's `process` answers with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReplyDocument {
    PluginCommandResponse,
    ArchivePluginProcessResponse,
}

impl fmt::Display for ReplyDocument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::PluginCommandResponse => "PluginCommandResponse",
            Self::ArchivePluginProcessResponse => "ArchivePluginProcessResponse",
        })
    }
}

impl fmt::Display for FailureDetail {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MemoryCapExceeded => {
                formatter.write_str("guest exceeded the configured memory cap")
            }
            Self::GuestExit(status) => write!(formatter, "guest exited with status {status}"),
            Self::DeadlineExceeded => formatter.write_str("epoch deadline exceeded"),
            Self::GuestTrap(trap) => write!(formatter, "guest trapped: {trap}"),
            Self::Runtime(message) => formatter.write_str(message),
            Self::Reported { family, error } => {
                write!(formatter, "{} component reported {error}", family.noun())
            }
            Self::InvalidReply {
                family,
                document,
                error,
            } => write!(
                formatter,
                "{} component returned invalid {document} JSON: {error}",
                family.noun()
            ),
            Self::UnsupportedAbi { family, version } => write!(
                formatter,
                "{} component response used unsupported ABI version {version}",
                family.noun()
            ),
            Self::HeldPayloadNotInContract { family, contract } => write!(
                formatter,
                "{} declares host_held_payload but implements {contract}",
                family.noun()
            ),
        }
    }
}

#[cfg(test)]
impl From<&str> for FailureDetail {
    fn from(message: &str) -> Self {
        Self::Runtime(message.to_string())
    }
}

#[cfg(test)]
impl FailureDetail {
    fn contains(&self, part: char) -> bool {
        self.to_string().contains(part)
    }
}

impl RunFailure {
    fn new(kind: FailureKind, detail: impl Into<FailureDetail>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }

    /// The guest was refused memory, whatever it did next.
    pub(crate) fn memory_cap_exceeded() -> Self {
        Self::new(FailureKind::ResourceLimit, FailureDetail::MemoryCapExceeded)
    }
}

/// The kind of plugin a failed invocation ran, which names it in the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PluginHostKind {
    ArchiveExtractor,
    DownloadClient,
    List,
    Notification,
    Subtitle,
}

impl PluginHostKind {
    const fn label(self) -> &'static str {
        match self {
            Self::ArchiveExtractor => "archive extractor plugin",
            Self::DownloadClient => "download client plugin",
            Self::List => "list plugin",
            Self::Notification => "notification plugin",
            Self::Subtitle => "subtitle provider plugin",
        }
    }

    /// The name in the message about an artifact that could not be made ready.
    pub(crate) const fn load_label(self) -> &'static str {
        match self {
            Self::List => "list provider plugin",
            Self::ArchiveExtractor | Self::DownloadClient | Self::Notification | Self::Subtitle => {
                self.label()
            }
        }
    }
}

/// Context threaded into the operator-facing message.
pub(crate) struct InvocationContext<'a> {
    pub(crate) plugin_kind: PluginHostKind,
    pub(crate) plugin_id: &'a str,
    pub(crate) plugin_version: &'a str,
    pub(crate) operation: &'a str,
    /// Wall-clock budget for the run (names the timeout in the message).
    pub(crate) budget: Duration,
    /// Size-capped tail of guest stderr, if any.
    pub(crate) stderr_tail: &'a str,
}

/// Classify a wasmtime error raised while a guest is instantiated or called.
///
/// `memory_denied` is checked first: a limiter denial surfaces downstream as a
/// trap (or as a non-zero exit once the guest aborts), but the resource limit is
/// the root cause we want to report.
pub(crate) fn classify_error(error: &wasmtime::Error, memory_denied: bool) -> RunFailure {
    if memory_denied {
        return RunFailure::memory_cap_exceeded();
    }
    if let Some(exit) = error.downcast_ref::<I32Exit>() {
        return RunFailure::new(FailureKind::PluginFailure, FailureDetail::GuestExit(exit.0));
    }
    if let Some(trap) = error.downcast_ref::<Trap>() {
        if *trap == Trap::Interrupt {
            return RunFailure::new(FailureKind::Timeout, FailureDetail::DeadlineExceeded);
        }
        return RunFailure::new(FailureKind::PluginFailure, FailureDetail::GuestTrap(*trap));
    }
    RunFailure::new(
        FailureKind::PluginFailure,
        FailureDetail::Runtime(format!("{error:#}")),
    )
}

/// A malformed / absent response after an otherwise clean run.
pub(crate) fn protocol_failure(detail: impl Into<FailureDetail>) -> RunFailure {
    RunFailure::new(FailureKind::Protocol, detail)
}

/// Flatten a classified failure into the operator-facing `AppError`.
pub(crate) fn to_app_error(failure: &RunFailure, ctx: &InvocationContext<'_>) -> AppError {
    let plugin = format!(
        "{} {}@{}",
        ctx.plugin_kind.label(),
        ctx.plugin_id,
        ctx.plugin_version
    );
    let stderr = if ctx.stderr_tail.trim().is_empty() {
        String::new()
    } else {
        format!(" (stderr: {})", ctx.stderr_tail.trim())
    };
    let message = match failure.kind {
        FailureKind::Timeout => format!(
            "{plugin} timed out during {} after {:?}: {}",
            ctx.operation, ctx.budget, failure.detail
        ),
        FailureKind::ResourceLimit => format!(
            "{plugin} exceeded its memory limit during {}: {}{stderr}",
            ctx.operation, failure.detail
        ),
        FailureKind::PluginFailure => format!(
            "{plugin} failed during {}: {}{stderr}",
            ctx.operation, failure.detail
        ),
        FailureKind::Protocol => format!(
            "{plugin} returned a malformed response during {}: {}{stderr}",
            ctx.operation, failure.detail
        ),
    };
    AppError::Repository(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonzero_exit_is_plugin_failure_with_code() {
        let err = wasmtime::Error::from(I32Exit(3));
        let failure = classify_error(&err, false);
        assert_eq!(failure.kind, FailureKind::PluginFailure);
        assert!(
            failure.detail.contains('3'),
            "detail should name the exit code: {}",
            failure.detail
        );
    }

    #[test]
    fn epoch_interrupt_is_timeout() {
        let err = wasmtime::Error::from(Trap::Interrupt);
        let failure = classify_error(&err, false);
        assert_eq!(failure.kind, FailureKind::Timeout);
    }

    #[test]
    fn memory_denied_wins_over_symptom() {
        // Even if the symptom is a generic trap, a limiter denial reports the
        // resource limit as the root cause.
        let err = wasmtime::Error::from(Trap::MemoryOutOfBounds);
        let failure = classify_error(&err, true);
        assert_eq!(failure.kind, FailureKind::ResourceLimit);

        // ...and a denial supersedes even a zero exit, which would otherwise
        // read as an ordinary guest completion.
        let clean_exit = wasmtime::Error::from(I32Exit(0));
        assert_eq!(
            classify_error(&clean_exit, true).kind,
            FailureKind::ResourceLimit
        );
    }

    #[test]
    fn other_trap_is_plugin_failure() {
        let err = wasmtime::Error::from(Trap::UnreachableCodeReached);
        let failure = classify_error(&err, false);
        assert_eq!(failure.kind, FailureKind::PluginFailure);
    }

    #[test]
    fn generic_error_is_plugin_failure() {
        let err = wasmtime::Error::msg("module has no start function");
        let failure = classify_error(&err, false);
        assert_eq!(failure.kind, FailureKind::PluginFailure);
    }

    #[test]
    fn app_error_messages_are_categorized() {
        let ctx = InvocationContext {
            plugin_kind: PluginHostKind::ArchiveExtractor,
            plugin_id: "com.scryer.archive",
            plugin_version: "1.2.3",
            operation: "ExtractArchive",
            budget: std::time::Duration::from_hours(1),
            stderr_tail: "boom",
        };
        let timeout = to_app_error(
            &RunFailure::new(FailureKind::Timeout, "epoch deadline exceeded"),
            &ctx,
        );
        let AppError::Repository(message) = timeout else {
            panic!("expected Repository");
        };
        assert!(message.contains("timed out"));
        assert!(message.contains("com.scryer.archive@1.2.3"));

        let protocol = to_app_error(&protocol_failure("expected value at line 1"), &ctx);
        let AppError::Repository(message) = protocol else {
            panic!("expected Repository");
        };
        assert!(message.contains("malformed response"));
        assert!(message.contains("stderr: boom"));
    }

    #[test]
    fn the_message_names_the_kind_of_plugin_that_failed() {
        let failure = RunFailure::new(FailureKind::Timeout, "epoch deadline exceeded");
        for (plugin_kind, plugin_id, label) in [
            (
                PluginHostKind::Subtitle,
                "com.example.subtitles",
                "subtitle provider plugin com.example.subtitles@2.0.0 timed out",
            ),
            (
                PluginHostKind::ArchiveExtractor,
                "com.example.archive",
                "archive extractor plugin com.example.archive@2.0.0 timed out",
            ),
            (
                PluginHostKind::Notification,
                "com.example.notify",
                "notification plugin com.example.notify@2.0.0 timed out",
            ),
        ] {
            let ctx = InvocationContext {
                plugin_kind,
                plugin_id,
                plugin_version: "2.0.0",
                operation: "Search",
                budget: std::time::Duration::from_secs(30),
                stderr_tail: "",
            };
            let AppError::Repository(message) = to_app_error(&failure, &ctx) else {
                panic!("expected Repository");
            };
            assert!(message.starts_with(label), "{message}");
        }
    }
}
