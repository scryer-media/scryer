use std::collections::HashSet;

use scryer_application::{ADVERTISED_WASI_TARGETS, WasiTarget};

pub const PLUGIN_REQUIRED_FEATURE_SIMD128: &str = "simd128";
pub const PLUGIN_REQUIRED_FEATURE_RELAXED_SIMD: &str = "relaxed-simd";

const SIMD128_PROBE_WASM: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/simd128.wasm"));
const RELAXED_SIMD_PROBE_WASM: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/relaxed_simd.wasm"));

/// Every capability token the catalog may match an artifact row against: the
/// WASI targets this host advertises and the wasm features it has, in one
/// namespace.
///
/// An artifact row is selectable when its `runtime` token is in this set and
/// its `required_features` are a subset of it. Target names (`wasm32-wasip*`)
/// and feature names (`simd128`, `relaxed-simd`) cannot collide.
///
/// A target is a declaration ([`ADVERTISED_WASI_TARGETS`]), not a probe: a wasm
/// feature either compiles on this CPU or does not, while a WASI target is a
/// property of the component hosts linked into this binary. The set says what
/// to ask the catalog for; an artifact that is already here is judged by the
/// WASI interfaces its component imports.
pub fn detect_plugin_runtime_capabilities() -> HashSet<String> {
    capabilities_with(ADVERTISED_WASI_TARGETS)
}

fn capabilities_with(targets: &[WasiTarget]) -> HashSet<String> {
    let mut capabilities = detect_supported_plugin_required_features();
    capabilities.extend(targets.iter().map(|target| target.as_str().to_string()));
    capabilities
}

pub fn detect_supported_plugin_required_features() -> HashSet<String> {
    detect_supported_plugin_required_features_with(supports_plugin_module)
}

fn detect_supported_plugin_required_features_with(
    mut supports: impl FnMut(&[u8]) -> bool,
) -> HashSet<String> {
    let mut features = HashSet::new();
    if !supports(SIMD128_PROBE_WASM) {
        return features;
    }

    features.insert(PLUGIN_REQUIRED_FEATURE_SIMD128.to_string());
    if supports(RELAXED_SIMD_PROBE_WASM) {
        features.insert(PLUGIN_REQUIRED_FEATURE_RELAXED_SIMD.to_string());
    }
    features
}

fn supports_plugin_module(wasm: &[u8]) -> bool {
    compile_plugin_module(wasm).is_ok()
}

fn compile_plugin_module(wasm: &[u8]) -> wasmtime::Result<()> {
    wasmtime::Module::new(crate::wasmtime_host::engine::shared_engine(), wasm).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn failed_simd_probe_degrades_to_baseline() {
        let features = detect_supported_plugin_required_features_with(|_| false);
        assert!(features.is_empty());
    }

    #[test]
    fn relaxed_simd_requires_simd128() {
        let mut calls = 0;
        let features = detect_supported_plugin_required_features_with(|_| {
            calls += 1;
            calls == 2
        });
        assert!(features.is_empty());
    }

    #[test]
    fn simd128_can_be_reported_without_relaxed_simd() {
        let mut calls = 0;
        let features = detect_supported_plugin_required_features_with(|_| {
            calls += 1;
            calls == 1
        });
        assert_eq!(
            features,
            HashSet::from([PLUGIN_REQUIRED_FEATURE_SIMD128.to_string()])
        );
    }

    #[test]
    fn reports_simd128_and_relaxed_simd_when_both_probes_pass() {
        let features = detect_supported_plugin_required_features_with(|_| true);
        assert_eq!(
            features,
            HashSet::from([
                PLUGIN_REQUIRED_FEATURE_SIMD128.to_string(),
                PLUGIN_REQUIRED_FEATURE_RELAXED_SIMD.to_string(),
            ])
        );
    }

    #[test]
    fn probes_require_the_features_they_advertise() {
        use wasmparser::{Validator, WasmFeatures};

        let simd_only = WasmFeatures::default() - WasmFeatures::RELAXED_SIMD;
        let baseline = simd_only - WasmFeatures::SIMD;
        let accepts = |features, wasm: &[u8]| {
            Validator::new_with_features(features)
                .validate_all(wasm)
                .is_ok()
        };

        assert!(!accepts(baseline, SIMD128_PROBE_WASM));
        assert!(accepts(simd_only, SIMD128_PROBE_WASM));
        assert!(!accepts(simd_only, RELAXED_SIMD_PROBE_WASM));
        assert!(accepts(WasmFeatures::default(), RELAXED_SIMD_PROBE_WASM));
    }

    #[test]
    fn wasmtime_runtime_accepts_probe_modules() {
        compile_plugin_module(SIMD128_PROBE_WASM).expect("simd128 probe should compile");
        compile_plugin_module(RELAXED_SIMD_PROBE_WASM).expect("relaxed-simd probe should compile");
    }

    #[test]
    fn detected_features_use_catalog_feature_tokens() {
        let features = detect_supported_plugin_required_features();
        for feature in &features {
            assert_matches!(
                feature.as_str(),
                PLUGIN_REQUIRED_FEATURE_SIMD128 | PLUGIN_REQUIRED_FEATURE_RELAXED_SIMD,
                "unexpected feature token {feature}"
            );
        }
        if features.contains(PLUGIN_REQUIRED_FEATURE_RELAXED_SIMD) {
            assert!(features.contains(PLUGIN_REQUIRED_FEATURE_SIMD128));
        }
    }

    #[test]
    fn capabilities_carry_the_advertised_targets_and_the_features() {
        let capabilities = detect_plugin_runtime_capabilities();
        let mut expected = detect_supported_plugin_required_features();
        expected.insert("wasm32-wasip2".to_string());
        assert_eq!(capabilities, expected);

        let with_both = capabilities_with(&[WasiTarget::Wasip2, WasiTarget::Wasip3]);
        expected.insert("wasm32-wasip3".to_string());
        assert_eq!(with_both, expected);
    }
}
