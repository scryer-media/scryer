//! The WASI build targets of plugin components, and which of them this host
//! runs and asks the catalog for.

/// A WebAssembly target a plugin component is built for, in rank order: a host
/// that asks for more than one takes the greatest a release offers.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum WasiTarget {
    Wasip2,
    Wasip3,
}

/// The targets whose components this host can instantiate. A component that is
/// already here (installed or uploaded) is judged by the interfaces it imports,
/// never by a target name.
pub const RUNNABLE_WASI_TARGETS: &[WasiTarget] = &[WasiTarget::Wasip2, WasiTarget::Wasip3];

/// The targets this host asks the catalog for: release selection, automatic
/// updates and the compatibility of a release go by this list alone. It is a
/// subset of [`RUNNABLE_WASI_TARGETS`].
///
/// The list covers every plugin family. An archive extractor that uses the files
/// of `wasm32-wasip3` is refused when it loads, so with that target in the list a
/// release offering both builds of an extractor would select one that fails.
pub const ADVERTISED_WASI_TARGETS: &[WasiTarget] = &[WasiTarget::Wasip2];

impl WasiTarget {
    /// The target spelled as the catalog spells an artifact's `runtime`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wasip2 => "wasm32-wasip2",
            Self::Wasip3 => "wasm32-wasip3",
        }
    }

    /// The target a catalog `runtime` names, or `None` for one this host has
    /// no component host for.
    pub fn parse(runtime: &str) -> Option<Self> {
        [Self::Wasip2, Self::Wasip3]
            .into_iter()
            .find(|target| runtime.trim().eq_ignore_ascii_case(target.as_str()))
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;

    #[test]
    fn every_target_converts_both_ways() {
        for target in RUNNABLE_WASI_TARGETS {
            assert_eq!(WasiTarget::parse(target.as_str()), Some(*target));
        }
        assert_eq!(WasiTarget::parse("wasm32-wasip1"), None);
        assert_eq!(WasiTarget::parse("wasm32-wasip4"), None);
    }

    #[test]
    fn this_host_runs_both_targets_and_advertises_only_wasip2() {
        assert_eq!(
            RUNNABLE_WASI_TARGETS,
            [WasiTarget::Wasip2, WasiTarget::Wasip3]
        );
        assert_eq!(ADVERTISED_WASI_TARGETS, [WasiTarget::Wasip2]);
        assert!(
            ADVERTISED_WASI_TARGETS
                .iter()
                .all(|target| RUNNABLE_WASI_TARGETS.contains(target))
        );
    }
}
