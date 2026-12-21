#[derive(Clone, Copy, Debug)]
pub struct BuiltinPluginAsset {
    pub wasm_zstd: &'static [u8],
    pub descriptor_json: &'static str,
    pub description: &'static str,
    /// The native engine that reproduces this exact artifact, when there is
    /// one. Set only on an embedded artifact, pinned to its release.
    pub native_indexer: Option<NativeIndexerPin>,
}

/// The release of an embedded indexer artifact whose behaviour the native
/// engine reproduces. An artifact sync that changes the release, or the bytes
/// the release pin records, no longer matches and runs as a component until
/// the native engine is brought to the same release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeIndexerPin {
    pub provider: scryer_nab::providers::NabProvider,
    /// The plugin version the embedded descriptor reports.
    pub version: &'static str,
    /// BLAKE3 of the decompressed component, as the builtin pin records it.
    pub wasm_blake3: &'static str,
}

/// Built-in generic Newznab indexer plugin asset pair.
pub const NEWZNAB: BuiltinPluginAsset = BuiltinPluginAsset {
    wasm_zstd: include_bytes!("../builtins/newznab_indexer.wasm.zst"),
    descriptor_json: include_str!("../builtins/newznab_indexer.descriptor.json"),
    description: include_str!("../builtins/newznab_indexer.description.txt"),
    native_indexer: Some(NativeIndexerPin {
        provider: scryer_nab::providers::NabProvider::Newznab,
        version: "3.2.3",
        wasm_blake3: "df39dc134ce05301e8d959d38a59860ff46eab4f2bf269a13ce90fb817871463",
    }),
};

/// Built-in Torznab indexer plugin asset pair.
pub const TORZNAB: BuiltinPluginAsset = BuiltinPluginAsset {
    wasm_zstd: include_bytes!("../builtins/torznab_indexer.wasm.zst"),
    descriptor_json: include_str!("../builtins/torznab_indexer.descriptor.json"),
    description: include_str!("../builtins/torznab_indexer.description.txt"),
    native_indexer: Some(NativeIndexerPin {
        provider: scryer_nab::providers::NabProvider::Torznab,
        version: "3.2.3",
        wasm_blake3: "ee0ad6a8e6e8c65a07614af2d1d7489ef22e3977263142f631a7868ad8d94dbd",
    }),
};

pub const INDEXER_BUILTINS: &[BuiltinPluginAsset] = &[NEWZNAB, TORZNAB];
pub const SUBTITLE_BUILTINS: &[BuiltinPluginAsset] = &[];
pub const DOWNLOAD_CLIENT_BUILTINS: &[BuiltinPluginAsset] = &[];
pub const NOTIFICATION_BUILTINS: &[BuiltinPluginAsset] = &[];
pub const LIST_BUILTINS: &[BuiltinPluginAsset] = &[];

pub fn decode_builtin_wasm(asset: BuiltinPluginAsset) -> Result<Vec<u8>, String> {
    zstd::decode_all(asset.wasm_zstd)
        .map_err(|error| format!("failed to decompress built-in WASM asset: {error}"))
}

pub fn builtin_description_for_provider(provider_type: &str) -> Option<&'static str> {
    let key = provider_type.trim().to_ascii_lowercase();
    INDEXER_BUILTINS
        .iter()
        .chain(SUBTITLE_BUILTINS.iter())
        .chain(DOWNLOAD_CLIENT_BUILTINS.iter())
        .chain(NOTIFICATION_BUILTINS.iter())
        .chain(LIST_BUILTINS.iter())
        .find_map(|asset| {
            let descriptor: serde_json::Value =
                scryer_codec::json::from_str(asset.descriptor_json).ok()?;
            let provider = descriptor.get("provider")?;
            let actual = provider.get("provider_type")?.as_str()?;
            (actual.eq_ignore_ascii_case(&key)).then_some(asset.description.trim())
        })
}

#[cfg(test)]
mod native_pin_tests {
    use super::*;

    /// A built-in resync that changes the embedded artifact must review the
    /// native engine: the pin names exactly the release the artifact ships.
    #[test]
    fn native_pins_match_the_embedded_artifacts() {
        let versions: serde_json::Value =
            serde_json::from_str(include_str!("../builtin-versions.json")).expect("pin file");
        for (key, asset) in [("newznab", NEWZNAB), ("torznab", TORZNAB)] {
            let pin = asset.native_indexer.expect("pinned built-in");
            let recorded = &versions["plugins"][key];
            assert_eq!(recorded["version"].as_str(), Some(pin.version), "{key}");
            assert_eq!(
                recorded["wasm_blake3"].as_str(),
                Some(pin.wasm_blake3),
                "{key}"
            );
            let wasm = decode_builtin_wasm(asset).expect("embedded wasm");
            assert_eq!(
                blake3::hash(&wasm).to_hex().as_str(),
                pin.wasm_blake3,
                "{key}"
            );
            let descriptor: serde_json::Value =
                serde_json::from_str(asset.descriptor_json).expect("descriptor");
            assert_eq!(descriptor["version"].as_str(), Some(pin.version), "{key}");
        }
    }
}
