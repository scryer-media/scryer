//! What the host reads from a compiled component's type, once, when it
//! compiles it.
//!
//! The WASI generations a component uses, the contract revision it speaks and
//! whether its files can work at all are all decided from its imports and
//! exports. One pass over each feeds all three, and nothing later looks at the
//! component's type again.

use wasmtime::component::Component;
use wasmtime::component::types::ComponentItem;

use super::wasi::{UnsupportedWasi, WasiGenerations};

/// An import that tells contract revisions apart: only a guest of a later
/// revision names it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ContractImport {
    /// The typed, family-neutral runtime.
    RuntimeHost,
    /// The payload of a download client's add.
    DownloadClientPayload,
    /// Content the host keeps.
    HeldPayload,
    /// Extraction of a held archive.
    HeldArchive,
    /// The row stream of an indexer search.
    IndexerResults,
}

impl ContractImport {
    fn of_name(name: &str) -> Option<Self> {
        match name {
            "scryer:runtime/host@1.0.0" => Some(Self::RuntimeHost),
            "scryer:download-client/payload@1.1.0" => Some(Self::DownloadClientPayload),
            "scryer:payload/held@1.0.0" => Some(Self::HeldPayload),
            "scryer:payload/archive@1.0.0" => Some(Self::HeldArchive),
            "scryer:indexer/results@1.3.0" => Some(Self::IndexerResults),
            _ => None,
        }
    }

    const fn bit(self) -> u8 {
        match self {
            Self::RuntimeHost => 1,
            Self::DownloadClientPayload => 1 << 1,
            Self::HeldPayload => 1 << 2,
            Self::HeldArchive => 1 << 3,
            Self::IndexerResults => 1 << 4,
        }
    }
}

/// The [`ContractImport`]s one component names.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct ContractImports(u8);

impl ContractImports {
    fn note(&mut self, name: &str) {
        if let Some(import) = ContractImport::of_name(name) {
            self.0 |= import.bit();
        }
    }
}

/// The facts of one compiled component that later steps decide from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ComponentFacts {
    /// The WASI generations it imports.
    pub(super) wasi: WasiGenerations,
    contract_imports: ContractImports,
    /// Whether its `process` export is an `async func`, or `None` when it
    /// exports no such function.
    process_is_async: Option<bool>,
    /// Whether it exports the strategy plan of the later indexer contracts.
    exports_search_plan: bool,
}

impl ComponentFacts {
    /// Read `component`, and refuse it when it uses WASI in a way this host
    /// cannot serve.
    pub(super) fn read(component: &Component) -> Result<Self, UnsupportedWasi> {
        let component_type = component.component_type();
        let mut contract_imports = ContractImports::default();
        let wasi = WasiGenerations::of_imports(
            component_type
                .imports(component.engine())
                .map(|(name, _)| name)
                .inspect(|name| contract_imports.note(name)),
        )?;
        let mut process_is_async = None;
        let mut exports_search_plan = false;
        for (name, export) in component_type.exports(component.engine()) {
            if let ComponentItem::ComponentFunc(function) = export.ty {
                match name {
                    "process" => process_is_async = Some(function.async_()),
                    "search-plan" => exports_search_plan = true,
                    _ => {}
                }
            }
        }
        wasi.check_files_of(process_is_async == Some(false))?;
        Ok(Self {
            wasi,
            contract_imports,
            process_is_async,
            exports_search_plan,
        })
    }

    pub(super) fn imports(&self, import: ContractImport) -> bool {
        self.contract_imports.0 & import.bit() != 0
    }

    pub(super) fn exports_search_plan(&self) -> bool {
        self.exports_search_plan
    }

    pub(super) fn exports_async_process(&self) -> bool {
        self.process_is_async == Some(true)
    }
}
