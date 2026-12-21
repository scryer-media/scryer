//! The built-in indexers. Each runs on the native Nab engine; none is a
//! WebAssembly component. Their descriptors and descriptions are tracked
//! beside the engine and versioned with it.

use scryer_nab::providers::NabProvider;

/// One built-in indexer: the engine provider that runs it, and the
/// descriptor and description the engine ships for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuiltinIndexer {
    pub engine: NabProvider,
}

impl BuiltinIndexer {
    pub const fn new(engine: NabProvider) -> Self {
        Self { engine }
    }

    pub fn descriptor_json(self) -> &'static str {
        self.engine.builtin_descriptor_json()
    }

    pub fn description(self) -> &'static str {
        self.engine.builtin_description()
    }
}

/// Built-in generic Newznab indexer.
pub const NEWZNAB: BuiltinIndexer = BuiltinIndexer::new(NabProvider::Newznab);

/// Built-in Torznab indexer.
pub const TORZNAB: BuiltinIndexer = BuiltinIndexer::new(NabProvider::Torznab);

pub const INDEXER_BUILTINS: &[BuiltinIndexer] = &[NEWZNAB, TORZNAB];

pub fn builtin_description_for_provider(provider_type: &str) -> Option<&'static str> {
    INDEXER_BUILTINS.iter().find_map(|builtin| {
        let descriptor = crate::loader::parse_builtin_descriptor(*builtin).ok()?;
        descriptor
            .provider_type()
            .eq_ignore_ascii_case(provider_type.trim())
            .then_some(builtin.description())
    })
}

#[cfg(test)]
#[path = "builtins_tests.rs"]
mod tests;
