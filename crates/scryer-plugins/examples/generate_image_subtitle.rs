// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

//! Runs a subtitle generator plugin on a staged image subtitle the way
//! Scryer's host does: the same sandbox, limits, timeouts, resource cache
//! and cleanup call. For checking a plugin against the host.
//!
//! ```text
//! generate_image_subtitle <plugin.wasm> <cache-dir> <staged-dir> <pgs|vobsub> <language> <out.srt> [model-file]
//! ```
//!
//! `<staged-dir>` holds `track.stream` (and `track.idx` for VobSub), as the
//! `stage_image_subtitle` example of `scryer-application` writes them.
//! Nothing is fetched: a resource the plugin declares must already be in the
//! cache, or be given as `[model-file]`, which is copied into it.

use std::path::{Path, PathBuf};
use std::time::Instant;

use scryer_application::subtitles::image_input::ImageSubtitleCodec;
use scryer_application::{
    ExternalPluginWasm, PluginDescriptorLoader, SubtitleCleanupInput, SubtitleCleanupOrigin,
    SubtitleGenerationImage, SubtitleGenerationInput, SubtitlePluginProvider,
};
use scryer_plugins::resource_cache::ResourceCache;

fn fail(message: impl std::fmt::Display) -> ! {
    println!(
        "{}",
        serde_json::json!({ "ok": false, "message": message.to_string() })
    );
    std::process::exit(1);
}

fn file_len(path: &Path) -> i64 {
    std::fs::metadata(path)
        .map(|meta| i64::try_from(meta.len()).unwrap_or(i64::MAX))
        .unwrap_or_else(|error| fail(format!("{}: {error}", path.display())))
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 6 {
        fail(
            "usage: <plugin.wasm> <cache-dir> <staged-dir> <pgs|vobsub> <language> <out.srt> [model-file]",
        );
    }
    let wasm = std::fs::read(&args[0]).unwrap_or_else(|error| fail(error));
    let cache_dir = PathBuf::from(&args[1]);
    let staged_dir = PathBuf::from(&args[2]);
    let codec = match args[3].as_str() {
        "pgs" => ImageSubtitleCodec::Pgs,
        "vobsub" => ImageSubtitleCodec::Vobsub,
        other => fail(format!("unknown codec {other}")),
    };
    let language = args[4].clone();
    let out = PathBuf::from(&args[5]);

    scryer_plugins::initialize_wasm_runtime_at(cache_dir.join("wasmtime"))
        .unwrap_or_else(|error| fail(error));
    let descriptor = scryer_plugins::WasmPluginDescriptorLoader
        .load_descriptor_from_wasm_bytes(&wasm)
        .unwrap_or_else(|error| fail(error));
    let Some(subtitle) = descriptor.subtitle() else {
        fail("not a subtitle plugin");
    };

    // Resources are only ever read from the cache here.
    let resources = ResourceCache::new(cache_dir.join("plugin-resources"));
    for resource in &subtitle.capabilities.generator_resources {
        if !resource.serves_language(&language) {
            continue;
        }
        let path = resources
            .plugin_dir(&descriptor.id)
            .join(ResourceCache::relative_path(resource));
        if path.exists() {
            continue;
        }
        let Some(model) = args.get(6) else {
            fail(format!(
                "resource {} is not in the cache and no model file was given",
                resource.id
            ));
        };
        std::fs::create_dir_all(path.parent().expect("a resource has a directory"))
            .and_then(|()| std::fs::copy(model, &path))
            .unwrap_or_else(|error| fail(error));
    }

    let provider = scryer_plugins::build_subtitle_plugin_provider(
        &[ExternalPluginWasm {
            bytes: &wasm,
            first_party: true,
        }],
        &[],
    );
    let provider_type = descriptor.provider_type().trim().to_ascii_lowercase();
    let generators = provider.image_subtitle_generators();
    let Some(generator) = generators
        .iter()
        .find(|generator| generator.provider_type == provider_type)
    else {
        fail("the plugin is not offered as an image subtitle generator");
    };
    if !generator.codecs.contains(&codec) {
        fail("the plugin does not read this codec");
    }
    let Some(client) = provider.generator_client(&provider_type) else {
        fail("no generator client");
    };

    let stream = staged_dir.join("track.stream");
    let header = staged_dir.join("track.idx");
    let header = (codec == ImageSubtitleCodec::Vobsub).then_some(header);
    let bytes = std::fs::read(&stream).unwrap_or_else(|error| fail(error));
    let input = SubtitleGenerationInput {
        media_kind: "movie".to_string(),
        facet: Some("movie".to_string()),
        input_path: stream.clone(),
        mime_type: "application/octet-stream".to_string(),
        // A film longer than the whole-file generator bound, as staging
        // would send for one.
        duration_seconds: 5 * 60 * 60,
        size_bytes: file_len(&stream),
        checksum: blake3::hash(&bytes).to_hex().to_string(),
        languages: vec![language.clone()],
        image: Some(SubtitleGenerationImage {
            codec,
            header_size_bytes: header.as_deref().map(file_len),
            header_path: header,
            track_language: None,
            track_title: None,
            forced: false,
            hearing_impaired: false,
        }),
    };
    drop(bytes);

    let started = Instant::now();
    let generated = match client.generate(&input).await {
        Ok(generated) => generated,
        Err(error) => {
            println!(
                "{}",
                serde_json::json!({
                    "ok": false,
                    "stage": "generate",
                    "reason": error.validation_reason(),
                    "message": error.to_string(),
                    "generate_ms": started.elapsed().as_millis() as u64,
                })
            );
            std::process::exit(1);
        }
    };
    let generate_ms = started.elapsed().as_millis() as u64;
    let raw = out.with_extension("raw.srt");
    std::fs::write(&raw, &generated.content).unwrap_or_else(|error| fail(error));

    // The host cleans recognised text with the language's cleanup plugin,
    // then saves it. A second pass shows whether cleanup settles.
    let mut content = generated.content.clone();
    let mut cleanup = serde_json::Value::Null;
    if let Some(cleaner) = provider.text_cleanup_client(&language) {
        let mut passes = Vec::new();
        for _ in 0..2 {
            let started = Instant::now();
            match cleaner
                .cleanup(&SubtitleCleanupInput {
                    content: content.clone().into(),
                    format: generated.format.clone(),
                    language: language.clone(),
                    source: SubtitleCleanupOrigin::Ocr,
                })
                .await
            {
                Ok(cleaned) => {
                    passes.push(serde_json::json!({
                        "ms": started.elapsed().as_millis() as u64,
                        "changes": cleaned.changes,
                        "same_bytes": cleaned.content == content,
                    }));
                    content = cleaned.content;
                }
                Err(error) => {
                    passes.push(serde_json::json!({
                        "ms": started.elapsed().as_millis() as u64,
                        "error": error.to_string(),
                    }));
                    break;
                }
            }
        }
        cleanup = serde_json::Value::Array(passes);
    }
    std::fs::write(&out, &content).unwrap_or_else(|error| fail(error));
    println!(
        "{}",
        serde_json::json!({
            "ok": true,
            "format": generated.format,
            "generate_ms": generate_ms,
            "raw_bytes": generated.content.len(),
            "saved_bytes": content.len(),
            "cleanup": cleanup,
        })
    );
}
