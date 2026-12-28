use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use scryer_application::subtitles::scoring::{
    MOVIE_WEIGHTS, SERIES_WEIGHTS, SubtitleScoreKind, compute_verified_score,
    normalized_score_percent,
};
use scryer_application::subtitles::{
    SubtitleCommunityEntry, SubtitleFile, SubtitleMatch, SubtitleMediaKind, SubtitleQuery,
};
use scryer_application::{
    AppError, AppResult, ArchiveExtractorPluginProvider, ParsedReleaseMetadata,
    RateLimitCooldownAction, SubtitleGenerationInput, SubtitleProviderClient,
    SubtitleProviderValidationResult, parse_release_metadata,
};
use scryer_codec::base64::STANDARD as BASE64;
use scryer_domain::{PluginHostBindingId, SubtitleProviderConfig};
use scryer_plugin_sdk::command::{
    PluginCommand, PluginCommandRequest, PluginCommandResult, PluginSubtitleCommand,
    PluginSubtitleCommandResult,
};
use scryer_plugin_sdk::{IndexerSearchPluginError, PluginError, PluginErrorDetails, PluginResult};

use crate::loader::{allowed_hosts_for_descriptor, parse_config_json_entries};
use crate::runtime_backing::{PluginInstanceSpec, PluginRuntimeBacking, PreopenSpec};
use crate::types::{
    EXPORT_SUBTITLE_DOWNLOAD, EXPORT_SUBTITLE_GENERATE, EXPORT_SUBTITLE_SEARCH,
    EXPORT_VALIDATE_CONFIG, PluginDescriptor, SubtitleMatchHint, SubtitleMatchHintKind,
    SubtitlePluginCandidate, SubtitlePluginDownloadRequest, SubtitlePluginDownloadResponse,
    SubtitlePluginGenerateRequest, SubtitlePluginGenerateResponse, SubtitlePluginSearchRequest,
    SubtitlePluginSearchResponse, SubtitlePluginValidateConfigRequest,
    SubtitlePluginValidateConfigResponse, SubtitleProviderMode, SubtitleQueryMediaKind,
    SubtitleValidateConfigStatus, host_binding_to_domain,
};
use crate::wasmtime_host::held_payload::{HeldPayloads, PayloadError};
use crate::wasmtime_host::held_payload_host::open_payloads;
use crate::wasmtime_host::host_services::HostServices;
use crate::wasmtime_host::{SubtitleComponentInvocation, process_subtitle_component};

const GENERATOR_MAX_INPUT_SIZE_BYTES: i64 = 512 * 1024 * 1024;
const GENERATOR_MAX_DURATION_SECONDS: i64 = 4 * 60 * 60;
const GUEST_INPUT_ROOT: &str = "/input";
const GUEST_RESOURCE_ROOT: &str = "/resources";
const SUBTITLE_PLUGIN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
/// A generate call reads a whole film or track, so it gets its own, far larger
/// budget. The epoch deadline still interrupts a guest that runs past it.
const SUBTITLE_GENERATE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30 * 60);

/// A cleanup call runs every rule over a whole subtitle. The largest one a
/// plugin accepts takes tens of seconds, so it gets far more than a catalog
/// call.
const SUBTITLE_CLEANUP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5 * 60);

pub struct WasmSubtitleClient {
    /// The spec every catalog invocation is instantiated from. Components are
    /// instance-per-request, so the client retains the spec rather than an
    /// instance.
    spec: PluginInstanceSpec,
    wasm_bytes: Arc<Vec<u8>>,
    descriptor: PluginDescriptor,
    provider_name: String,
    config_name: String,
    config_json: String,
    settings: std::collections::BTreeMap<String, String>,
    host_bindings: HashMap<PluginHostBindingId, String>,
    missing_host_bindings: Vec<PluginHostBindingId>,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
}

impl WasmSubtitleClient {
    #[cfg(test)]
    fn new_with_archive_provider(
        wasm_bytes: impl Into<Arc<Vec<u8>>>,
        descriptor: PluginDescriptor,
        config: SubtitleProviderConfig,
        host_bindings: HashMap<PluginHostBindingId, String>,
        archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    ) -> Result<Self, AppError> {
        Self::new_with_plugin_settings(
            wasm_bytes,
            descriptor,
            config,
            host_bindings,
            archive_provider,
            Default::default(),
        )
    }

    pub(crate) fn new_with_plugin_settings(
        wasm_bytes: impl Into<Arc<Vec<u8>>>,
        descriptor: PluginDescriptor,
        config: SubtitleProviderConfig,
        host_bindings: HashMap<PluginHostBindingId, String>,
        archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
        settings: std::collections::BTreeMap<String, String>,
    ) -> Result<Self, AppError> {
        let wasm_bytes = wasm_bytes.into();
        let missing_host_bindings = missing_host_bindings(&descriptor, &host_bindings);
        let spec = build_subtitle_spec(
            &wasm_bytes,
            &descriptor,
            &config.config_json,
            &host_bindings,
            &[],
            archive_provider.clone(),
            &settings,
            SUBTITLE_PLUGIN_TIMEOUT,
        )?;
        // A file that is not a component is refused at provider construction
        // rather than at first search.
        PluginRuntimeBacking::for_artifact(&descriptor, &wasm_bytes)?;

        Ok(Self {
            spec,
            wasm_bytes,
            descriptor,
            provider_name: config.provider_type,
            config_name: config.name,
            config_json: config.config_json,
            settings,
            host_bindings,
            missing_host_bindings,
            archive_provider,
        })
    }

    fn missing_host_binding_error(&self) -> AppError {
        let binding_names = self
            .missing_host_bindings
            .iter()
            .map(|binding| binding.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        AppError::validation_refused(
            crate::error_reasons::PluginHostReason::SubtitleHostBindingRequired,
            format!(
                "subtitle provider '{}' is missing required host bindings: {binding_names}",
                self.provider_name
            ),
        )
    }

    fn missing_host_binding_validation(&self) -> SubtitleProviderValidationResult {
        SubtitleProviderValidationResult {
            status: subtitle_validate_status_string(
                SubtitleValidateConfigStatus::MissingHostBinding,
            ),
            message: Some(self.missing_host_binding_error().to_string()),
            retry_after_seconds: None,
        }
    }

    /// Run one `PluginSubtitleCommand` through the component world and return
    /// its family-matched result.
    async fn invoke_component(
        &self,
        spec: &PluginInstanceSpec,
        command: PluginSubtitleCommand,
        payloads: &HeldPayloads,
        operation: &'static str,
    ) -> AppResult<PluginSubtitleCommandResult> {
        let response = process_subtitle_component(
            spec,
            PluginCommandRequest::new(PluginCommand::Subtitle(command)),
            payloads.clone(),
            SubtitleComponentInvocation {
                plugin_id: &self.descriptor.id,
                plugin_version: &self.descriptor.version,
                operation,
            },
        )
        .await?;
        match response.response {
            PluginCommandResult::Subtitle(result) => Ok(result),
            _ => Err(AppError::Repository(format!(
                "subtitle provider plugin {} returned a response for another plugin family",
                self.descriptor.id
            ))),
        }
    }

    /// The store for one operation that has content.
    fn held_payloads(
        &self,
        spec: &PluginInstanceSpec,
        supplied_bytes: usize,
    ) -> AppResult<HeldPayloads> {
        open_payloads(&self.descriptor, &spec.host_services, supplied_bytes)
    }
}

/// The content of a reply, which either carries it in base64 or names what the
/// host holds. `payload` says which reply, for the error.
fn reply_content(
    content_base64: String,
    held_content: Option<u32>,
    payloads: &HeldPayloads,
    payload: &str,
) -> AppResult<Vec<u8>> {
    match held_content {
        None => BASE64.decode(content_base64).map_err(|_| {
            AppError::Repository(format!(
                "subtitle plugin returned invalid base64 {payload} payload"
            ))
        }),
        Some(_) if !content_base64.is_empty() => Err(AppError::Repository(format!(
            "subtitle plugin returned a {payload} payload both in the reply and on the host"
        ))),
        Some(id) => payloads.take(id).map(Vec::from).map_err(|error| {
            AppError::Repository(match error {
                PayloadError::NotAvailable => format!(
                    "subtitle plugin left its {payload} payload on the host without declaring it"
                ),
                PayloadError::UnknownPayload
                | PayloadError::ReadOnly
                | PayloadError::TooLarge { .. }
                | PayloadError::TooMany => {
                    format!("subtitle plugin named a {payload} payload the host does not hold")
                }
            })
        }),
    }
}

/// Unwrap a `PluginResult` from a component subtitle operation.
fn decode_component_result<T>(result: PluginResult<T>, context: &str) -> AppResult<T> {
    match result {
        PluginResult::Ok(value) => Ok(value),
        PluginResult::Err(error) => Err(subtitle_plugin_error(&error, context)),
    }
}

/// The error a subtitle plugin's own failure becomes.
///
/// A plugin whose pacing would run past the host's deadline answers with the
/// kit's typed deferral (`IndexerSearchPluginError::Deferred` in `details`).
/// That is a request to come back later, not a failure of the provider, so it
/// becomes a temporary error carrying the plugin's retry delay, which the
/// provider cooldown then honours. Everything else keeps its plugin reason.
fn subtitle_plugin_error(error: &PluginError, context: &str) -> AppError {
    let Some(PluginErrorDetails::IndexerSearch(IndexerSearchPluginError::Deferred {
        retry_after_seconds,
        ..
    })) = error.details.as_ref()
    else {
        return AppError::plugin_failed(error, context);
    };
    let retry_after = retry_after_seconds
        .or(error.retry_after_seconds)
        .and_then(|seconds| u64::try_from(seconds).ok())
        .filter(|seconds| *seconds > 0)
        .map(std::time::Duration::from_secs);
    AppError::rate_limited_temporary_unavailable(
        format!("{context}: plugin deferred: {}", error.public_message),
        retry_after,
        RateLimitCooldownAction::RecordFallback,
    )
}

fn wrong_operation_error(plugin_id: &str, expected: &str) -> AppError {
    AppError::Repository(format!(
        "subtitle provider plugin {plugin_id} answered a {expected} request with another operation"
    ))
}

#[async_trait]
impl SubtitleProviderClient for WasmSubtitleClient {
    async fn search(&self, query: &SubtitleQuery) -> AppResult<Vec<SubtitleMatch>> {
        if !self.missing_host_bindings.is_empty() {
            return Err(self.missing_host_binding_error());
        }

        let request = SubtitlePluginSearchRequest {
            media_kind: map_media_kind(query.media_kind),
            facet: query.facet.clone(),
            file_hash: query.file_hash.clone(),
            imdb_id: query.imdb_id.clone(),
            series_imdb_id: query.series_imdb_id.clone(),
            title: query.title.clone(),
            title_aliases: query.title_aliases.clone(),
            title_candidates: query.title_candidates.clone(),
            year: query.year,
            season: query.season,
            episode: query.episode,
            absolute_episode: query.absolute_episode,
            community_entry: query.community_entry.as_ref().map(map_community_entry),
            external_ids: query.external_ids.clone(),
            languages: query.languages.clone(),
            release_group: query.release_group.clone(),
            source: query.source.clone(),
            video_codec: query.video_codec.clone(),
            audio_codec: query.audio_codec.clone(),
            resolution: query.resolution.clone(),
            hearing_impaired: query.hearing_impaired,
            include_ai_translated: query.include_ai_translated,
            include_machine_translated: query.include_machine_translated,
        };
        let result = self
            .invoke_component(
                &self.spec,
                PluginSubtitleCommand::Search(request),
                &HeldPayloads::default(),
                "Search",
            )
            .await?;
        let PluginSubtitleCommandResult::Search(result) = result else {
            return Err(wrong_operation_error(&self.descriptor.id, "search"));
        };
        let response: SubtitlePluginSearchResponse =
            decode_component_result(result, EXPORT_SUBTITLE_SEARCH)?;

        let mut results = response
            .results
            .into_iter()
            .map(|candidate| map_candidate_to_match(&self.provider_name, query, candidate))
            .collect::<Vec<_>>();
        results.sort_by_key(|result| std::cmp::Reverse(result.score));
        Ok(results)
    }

    async fn download(&self, provider_file_id: &str) -> AppResult<SubtitleFile> {
        if !self.missing_host_bindings.is_empty() {
            return Err(self.missing_host_binding_error());
        }

        let request = SubtitlePluginDownloadRequest {
            provider_file_id: provider_file_id.to_string(),
        };

        let payloads = self.held_payloads(&self.spec, 0)?;
        let result = self
            .invoke_component(
                &self.spec,
                PluginSubtitleCommand::Download(request),
                &payloads,
                "Download",
            )
            .await?;
        let PluginSubtitleCommandResult::Download(result) = result else {
            return Err(wrong_operation_error(&self.descriptor.id, "download"));
        };
        let response: SubtitlePluginDownloadResponse =
            decode_component_result(result, EXPORT_SUBTITLE_DOWNLOAD)?;

        Ok(SubtitleFile {
            content: reply_content(
                response.content_base64,
                response.held_content,
                &payloads,
                "download",
            )?,
            format: response.format,
            filename: response.filename,
            content_type: response.content_type,
        })
    }

    async fn validate_connection(&self) -> AppResult<SubtitleProviderValidationResult> {
        if !self.missing_host_bindings.is_empty() {
            return Ok(self.missing_host_binding_validation());
        }

        let request = SubtitlePluginValidateConfigRequest {
            config_instance_name: Some(self.config_name.clone()),
        };

        let result = self
            .invoke_component(
                &self.spec,
                PluginSubtitleCommand::ValidateConfig(request),
                &HeldPayloads::default(),
                "ValidateConfig",
            )
            .await?;
        let PluginSubtitleCommandResult::ValidateConfig(result) = result else {
            return Err(wrong_operation_error(
                &self.descriptor.id,
                "validate config",
            ));
        };
        let response: SubtitlePluginValidateConfigResponse =
            decode_component_result(result, EXPORT_VALIDATE_CONFIG)?;

        Ok(SubtitleProviderValidationResult {
            status: subtitle_validate_status_string(response.status),
            message: response.message,
            retry_after_seconds: response.retry_after_seconds,
        })
    }

    async fn generate(&self, request: &SubtitleGenerationInput) -> AppResult<SubtitleFile> {
        if !self.missing_host_bindings.is_empty() {
            return Err(self.missing_host_binding_error());
        }

        let Some(subtitle) = self.descriptor.subtitle() else {
            return Err(AppError::Repository(format!(
                "subtitle provider '{}' does not declare subtitle capabilities",
                self.provider_name
            )));
        };
        if subtitle.capabilities.mode != SubtitleProviderMode::Generator {
            return Err(AppError::Repository(format!(
                "subtitle provider '{}' does not support subtitle generation",
                self.provider_name
            )));
        }
        check_generator_input_bounds(request)?;

        let guest_input_path = guest_input_path(&request.input_path)?;
        let image = match &request.image {
            Some(image) => {
                let codec = sdk_image_codec(image.codec);
                if !subtitle.capabilities.generates_from_image_codec(codec) {
                    return Err(AppError::validation_refused(
                        scryer_application::SubtitleReason::GenerateGeneratorUnavailable,
                        format!(
                            "subtitle provider '{}' does not read {} subtitle streams",
                            self.provider_name,
                            image.codec.as_str()
                        ),
                    ));
                }
                Some((image, codec))
            }
            None => None,
        };
        let input_root = generator_input_root(request)?;
        // The lease stays held until the call has answered.
        let (resource_dir, resources, _lease) = match self
            .stage_resources(
                &subtitle.capabilities.generator_resources,
                &request.languages,
            )
            .await?
        {
            Some((dir, resources, lease)) => (Some(dir), resources, Some(lease)),
            None => (None, Vec::new(), None),
        };
        let mut allowed_paths = vec![(input_root, GUEST_INPUT_ROOT)];
        if let Some(dir) = &resource_dir {
            allowed_paths.push((dir.as_path(), GUEST_RESOURCE_ROOT));
        }
        let spec = build_subtitle_spec(
            &self.wasm_bytes,
            &self.descriptor,
            &self.config_json,
            &self.host_bindings,
            &allowed_paths,
            self.archive_provider.clone(),
            &self.settings,
            SUBTITLE_GENERATE_TIMEOUT,
        )?;
        let (kind, image_codec, track, codec_header_path, codec_header_size_bytes) = match image {
            Some((image, codec)) => (
                crate::types::SubtitleGeneratorInputKind::ImageSubtitleStream,
                Some(codec),
                Some(crate::types::SubtitleGeneratorTrack {
                    language: image.track_language.clone(),
                    title: image.track_title.clone(),
                    forced: image.forced,
                    hearing_impaired: image.hearing_impaired,
                }),
                image
                    .header_path
                    .as_deref()
                    .map(self::guest_input_path)
                    .transpose()?,
                image.header_size_bytes,
            ),
            None => (
                crate::types::SubtitleGeneratorInputKind::MediaFile,
                None,
                None,
                None,
                None,
            ),
        };
        let generate_request = SubtitlePluginGenerateRequest {
            media_kind: match request.media_kind.as_str() {
                "episode" => SubtitleQueryMediaKind::Episode,
                _ => SubtitleQueryMediaKind::Movie,
            },
            facet: request.facet.clone(),
            input: crate::types::SubtitleGeneratorInputRef {
                path: guest_input_path,
                mime_type: request.mime_type.clone(),
                duration_seconds: request.duration_seconds,
                size_bytes: request.size_bytes,
                checksum: request.checksum.clone(),
                kind,
                image_codec,
                track,
                codec_header_path,
                codec_header_size_bytes,
            },
            languages: request.languages.clone(),
            resources,
        };

        // A generator invocation is the one subtitle operation with filesystem
        // authority: the spec built above carries the read-only input preopen,
        // so this invocation uses *that* spec rather than the client's ambient
        // one.
        let payloads = self.held_payloads(&spec, 0)?;
        let result = self
            .invoke_component(
                &spec,
                PluginSubtitleCommand::Generate(generate_request),
                &payloads,
                "Generate",
            )
            .await?;
        let PluginSubtitleCommandResult::Generate(result) = result else {
            return Err(wrong_operation_error(&self.descriptor.id, "generate"));
        };
        let response: SubtitlePluginGenerateResponse =
            decode_component_result(result, EXPORT_SUBTITLE_GENERATE)?;

        Ok(SubtitleFile {
            content: reply_content(
                response.content_base64,
                response.held_content,
                &payloads,
                "generation",
            )?,
            format: response.format,
            filename: None,
            content_type: None,
        })
    }

    async fn cleanup(
        &self,
        request: &scryer_application::SubtitleCleanupInput,
    ) -> AppResult<scryer_application::SubtitleCleanupOutput> {
        let supported = self
            .descriptor
            .subtitle()
            .is_some_and(|subtitle| subtitle.capabilities.supports_text_cleanup);
        if !supported {
            return Err(AppError::Repository(format!(
                "subtitle provider '{}' does not support subtitle cleanup",
                self.provider_name
            )));
        }
        let spec = build_subtitle_spec(
            &self.wasm_bytes,
            &self.descriptor,
            &self.config_json,
            &self.host_bindings,
            &[],
            self.archive_provider.clone(),
            &self.settings,
            SUBTITLE_CLEANUP_TIMEOUT,
        )?;
        let payloads = self.held_payloads(&spec, request.content.len())?;
        let (content_base64, held_content) = match payloads.supply(request.content.clone()) {
            Ok(id) => (String::new(), Some(id)),
            Err(PayloadError::NotAvailable) => (BASE64.encode(&request.content), None),
            Err(
                error @ (PayloadError::UnknownPayload
                | PayloadError::ReadOnly
                | PayloadError::TooLarge { .. }
                | PayloadError::TooMany),
            ) => {
                return Err(AppError::Repository(format!(
                    "the subtitle to clean could not be held for the plugin: {error:?}"
                )));
            }
        };
        let cleanup_request = crate::types::SubtitlePluginCleanupRequest {
            content_base64,
            held_content,
            format: request.format.clone(),
            language: request.language.clone(),
            source: match request.source {
                scryer_application::SubtitleCleanupOrigin::Ocr => {
                    crate::types::SubtitleCleanupSource::Ocr
                }
                scryer_application::SubtitleCleanupOrigin::Download => {
                    crate::types::SubtitleCleanupSource::Download
                }
            },
        };
        let result = self
            .invoke_component(
                &spec,
                PluginSubtitleCommand::Cleanup(cleanup_request),
                &payloads,
                "Cleanup",
            )
            .await?;
        let PluginSubtitleCommandResult::Cleanup(result) = result else {
            return Err(wrong_operation_error(&self.descriptor.id, "cleanup"));
        };
        let response: crate::types::SubtitlePluginCleanupResponse =
            decode_component_result(result, "cleanup")?;
        Ok(scryer_application::SubtitleCleanupOutput {
            content: reply_content(
                response.content_base64,
                response.held_content,
                &payloads,
                "cleanup",
            )?,
            format: response.format,
            changes: response.changes,
        })
    }

    fn name(&self) -> &str {
        self.provider_name.as_str()
    }
}

/// The directory a call opens for its resources, what is in it, and the claim
/// that keeps it there.
type StagedResources = (
    PathBuf,
    Vec<crate::types::StagedPluginResource>,
    crate::resource_cache::ResourceLease,
);

impl WasmSubtitleClient {
    /// Fetches, or finds in the cache, the declared resources that serve one
    /// of `languages`, and says where the plugin reads them. The lease keeps
    /// them cached and is held until the call ends. `None` when no resource
    /// serves the call.
    async fn stage_resources(
        &self,
        declared: &[crate::types::PluginResource],
        languages: &[String],
    ) -> AppResult<Option<StagedResources>> {
        let wanted: Vec<_> = declared
            .iter()
            .filter(|resource| {
                languages.is_empty()
                    || languages
                        .iter()
                        .any(|language| resource.serves_language(language))
            })
            .collect();
        if wanted.is_empty() {
            return Ok(None);
        }
        let unavailable = |message: String| {
            AppError::validation_refused(
                scryer_application::SubtitleReason::GenerateResourceUnavailable,
                message,
            )
        };
        let cache = crate::resource_cache::shared()
            .ok_or_else(|| unavailable("the plugin resource cache is not configured".into()))?;
        let lease = cache.lease(&self.descriptor.id);
        let mut staged = Vec::with_capacity(wanted.len());
        for resource in wanted {
            cache
                .ensure(
                    &self.descriptor.id,
                    resource,
                    &crate::resource_cache::EgressTransport,
                )
                .await
                .map_err(|error| {
                    unavailable(format!(
                        "plugin resource '{}' is not available: {error}",
                        resource.id
                    ))
                })?;
            staged.push(crate::types::StagedPluginResource {
                id: resource.id.clone(),
                path: PathBuf::from(crate::guest_path::guest_child_path(
                    GUEST_RESOURCE_ROOT,
                    &crate::resource_cache::ResourceCache::relative_path(resource),
                )),
                size_bytes: resource.size_bytes,
                blake3: resource.blake3.clone(),
            });
        }
        Ok(Some((cache.plugin_dir(&self.descriptor.id), staged, lease)))
    }
}

fn sdk_image_codec(
    codec: scryer_application::subtitles::image_input::ImageSubtitleCodec,
) -> crate::types::SubtitleImageCodec {
    use scryer_application::subtitles::image_input::ImageSubtitleCodec;
    match codec {
        ImageSubtitleCodec::Pgs => crate::types::SubtitleImageCodec::Pgs,
        ImageSubtitleCodec::Vobsub => crate::types::SubtitleImageCodec::Vobsub,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_subtitle_spec(
    wasm_bytes: &Arc<Vec<u8>>,
    descriptor: &PluginDescriptor,
    config_json: &str,
    host_bindings: &HashMap<PluginHostBindingId, String>,
    allowed_paths: &[(&Path, &str)],
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    settings: &std::collections::BTreeMap<String, String>,
    timeout: std::time::Duration,
) -> AppResult<PluginInstanceSpec> {
    let mut config = std::collections::BTreeMap::new();
    match parse_config_json_entries(config_json) {
        Ok(entries) => {
            for (key, value) in entries {
                config.insert(key, value);
            }
        }
        Err(error) => {
            return Err(AppError::validation_refused(
                crate::error_reasons::PluginHostReason::SubtitleConfigNotObject,
                format!("subtitle provider config_json must be a JSON object: {error}"),
            ));
        }
    }

    let allowed_hosts = allowed_hosts_for_descriptor(descriptor, None, config.values());

    for field in descriptor.config_fields() {
        if let Some(binding) = field.host_binding
            && let Some(value) = host_bindings.get(&host_binding_to_domain(binding))
        {
            config.insert(field.key.clone(), value.clone());
        }
    }

    crate::loader::bind_plugin_settings(&mut config, settings);
    let mut preopens = Vec::new();
    for (host_path, guest_root) in allowed_paths {
        preopens.push(PreopenSpec::read_only(host_path.to_path_buf(), *guest_root));
    }

    Ok(PluginInstanceSpec {
        wasm: Arc::clone(wasm_bytes),
        preopens,
        timeout,
        memory_max_bytes: None,
        host_services: HostServices::with_archive_provider(
            descriptor.id.clone(),
            config,
            allowed_hosts,
            scryer_outbound_http::PluginEgressPolicy::default(),
            timeout,
            None,
            archive_provider,
        ),
    })
}

fn missing_host_bindings(
    descriptor: &PluginDescriptor,
    host_bindings: &HashMap<PluginHostBindingId, String>,
) -> Vec<PluginHostBindingId> {
    let mut seen = HashSet::new();
    let mut missing = Vec::new();
    for field in descriptor.config_fields() {
        let Some(binding) = field.host_binding else {
            continue;
        };
        let domain_binding = host_binding_to_domain(binding);
        if host_bindings.contains_key(&domain_binding) || !seen.insert(domain_binding) {
            continue;
        }
        missing.push(domain_binding);
    }
    missing
}

fn subtitle_validate_status_string(status: SubtitleValidateConfigStatus) -> String {
    match status {
        SubtitleValidateConfigStatus::Valid => "valid",
        SubtitleValidateConfigStatus::InvalidConfig => "invalid_config",
        SubtitleValidateConfigStatus::AuthFailed => "auth_failed",
        SubtitleValidateConfigStatus::RateLimited => "rate_limited",
        SubtitleValidateConfigStatus::Unreachable => "unreachable",
        SubtitleValidateConfigStatus::Unsupported => "unsupported",
        SubtitleValidateConfigStatus::MissingHostBinding => "missing_host_binding",
    }
    .to_string()
}

fn map_media_kind(kind: SubtitleMediaKind) -> SubtitleQueryMediaKind {
    match kind {
        SubtitleMediaKind::Movie => SubtitleQueryMediaKind::Movie,
        SubtitleMediaKind::Episode => SubtitleQueryMediaKind::Episode,
    }
}

fn map_community_entry(
    entry: &SubtitleCommunityEntry,
) -> scryer_plugin_sdk::SubtitleCommunityEntry {
    scryer_plugin_sdk::SubtitleCommunityEntry {
        season: entry.season,
        episode: entry.episode,
        anilist_id: entry.anilist_id,
        anidb_id: entry.anidb_id,
        mal_id: entry.mal_id,
        titles: entry.titles.clone(),
    }
}

fn map_candidate_to_match(
    provider_name: &str,
    query: &SubtitleQuery,
    candidate: SubtitlePluginCandidate,
) -> SubtitleMatch {
    let mut matches = HashSet::new();

    for hint in &candidate.match_hints {
        apply_match_hint(query, &mut matches, hint);
    }

    if let Some(parsed_release) = candidate
        .release_info
        .as_deref()
        .map(parse_release_metadata)
    {
        if let Some(year) = parsed_release.year
            && query.year == Some(year)
        {
            matches.insert("year".to_string());
        }
        if release_metadata_title_matches(&parsed_release, query) {
            match query.media_kind {
                SubtitleMediaKind::Movie => {
                    matches.insert("title".to_string());
                }
                SubtitleMediaKind::Episode => {
                    matches.insert("series".to_string());
                }
            }
        }
        if release_group_matches(
            query.release_group.as_deref(),
            parsed_release.release_group.as_deref(),
        ) {
            matches.insert("release_group".to_string());
        }
        if source_matches(
            query.source.as_deref(),
            parsed_release.source.as_ref().map(|source| source.as_str()),
        ) {
            matches.insert("source".to_string());
        }
        if resolution_matches(
            query.resolution.as_deref(),
            parsed_release.quality.as_deref(),
        ) {
            matches.insert("resolution".to_string());
        }
        if video_codec_matches(
            query.video_codec.as_deref(),
            parsed_release
                .video_codec
                .as_ref()
                .map(scryer_application::VideoCodec::as_str),
        ) {
            matches.insert("video_codec".to_string());
        }
        if audio_codec_matches(query.audio_codec.as_deref(), &parsed_release) {
            matches.insert("audio_codec".to_string());
        }
    }

    if let Some(preferred_hi) = query.hearing_impaired
        && preferred_hi == candidate.hearing_impaired
    {
        matches.insert("hearing_impaired".to_string());
    }

    let (weights, kind) = match query.media_kind {
        SubtitleMediaKind::Movie => (MOVIE_WEIGHTS.weights(), SubtitleScoreKind::Movie),
        SubtitleMediaKind::Episode => (SERIES_WEIGHTS.weights(), SubtitleScoreKind::Episode),
    };
    let score = compute_verified_score(&weights, kind, &matches, query.season == Some(0));
    let score_percent = normalized_score_percent(kind, score);

    SubtitleMatch {
        provider: provider_name.to_string(),
        provider_file_id: candidate.provider_file_id,
        language: candidate.language,
        release_info: candidate.release_info,
        score,
        score_percent,
        hearing_impaired: candidate.hearing_impaired,
        forced: candidate.forced,
        ai_translated: candidate.ai_translated,
        machine_translated: candidate.machine_translated,
        uploader: candidate.uploader,
        download_count: candidate.download_count,
        hash_matched: matches.contains("hash"),
        provider_config_id: None,
    }
}

fn apply_match_hint(
    query: &SubtitleQuery,
    matches: &mut HashSet<String>,
    hint: &SubtitleMatchHint,
) {
    match hint.kind {
        SubtitleMatchHintKind::Hash => {
            matches.insert("hash".to_string());
        }
        SubtitleMatchHintKind::ImdbId => {
            matches.insert("imdb_id".to_string());
        }
        SubtitleMatchHintKind::SeriesImdbId => {
            matches.insert("series_imdb_id".to_string());
        }
        SubtitleMatchHintKind::ExternalId => {
            if let Some(value) = hint.value.as_deref()
                && external_id_matches(query, value)
            {
                matches.insert("external_id".to_string());
            }
        }
        SubtitleMatchHintKind::AbsoluteEpisode => {
            let hint_matches = hint
                .value
                .as_deref()
                .and_then(|value| value.trim().parse::<i32>().ok())
                .is_none_or(|value| query.absolute_episode == Some(value));
            if query.absolute_episode.is_some() && hint_matches {
                matches.insert("absolute_episode".to_string());
                matches.insert("episode".to_string());
            }
        }
        SubtitleMatchHintKind::Title => match query.media_kind {
            SubtitleMediaKind::Movie => {
                matches.insert("title".to_string());
            }
            SubtitleMediaKind::Episode => {
                matches.insert("series".to_string());
            }
        },
        SubtitleMatchHintKind::SeasonEpisode => {
            match hint.value.as_deref().and_then(parse_season_episode_hint) {
                None => {
                    if query.season.is_some() {
                        matches.insert("season".to_string());
                    }
                    if query.episode.is_some() {
                        matches.insert("episode".to_string());
                    }
                }
                Some((claimed_season, claimed_episode)) => {
                    let community = query.community_entry.as_ref();
                    let episode_accepted = [
                        query.episode,
                        community.map(|entry| entry.episode),
                        query.absolute_episode,
                    ]
                    .contains(&Some(claimed_episode));
                    if !episode_accepted {
                        return;
                    }
                    matches.insert("episode".to_string());
                    let season_accepted = claimed_season.is_none_or(|season| {
                        query.season == Some(season)
                            || community.is_some_and(|entry| entry.season == season)
                    });
                    if query.season.is_some() && season_accepted {
                        matches.insert("season".to_string());
                    }
                }
            }
        }
        SubtitleMatchHintKind::Release | SubtitleMatchHintKind::Language => {}
    }
}

/// Parses a season/episode hint value into an optional season claim and an
/// episode claim. Accepts a bare episode number ("12"), "S02E12" in any case
/// with optional zero padding, and "2x12". Returns `None` when the value
/// carries no recognizable episode claim.
fn parse_season_episode_hint(value: &str) -> Option<(Option<i32>, i32)> {
    let value = value.trim();
    if let Ok(episode) = value.parse::<i32>() {
        return Some((None, episode));
    }
    let lower = value.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix('s')
        && let Some((season, episode)) = rest.split_once('e')
        && let (Ok(season), Ok(episode)) = (season.parse::<i32>(), episode.parse::<i32>())
    {
        return Some((Some(season), episode));
    }
    if let Some((season, episode)) = lower.split_once('x')
        && let (Ok(season), Ok(episode)) = (season.parse::<i32>(), episode.parse::<i32>())
    {
        return Some((Some(season), episode));
    }
    None
}

fn external_id_matches(query: &SubtitleQuery, hint_value: &str) -> bool {
    let Some((source, value)) = hint_value.split_once(':') else {
        return false;
    };
    let source = source.trim().to_ascii_lowercase();
    let value = value.trim();
    if source.is_empty() || value.is_empty() {
        return false;
    }

    query
        .external_ids
        .get(&source)
        .is_some_and(|values| values.iter().any(|candidate| candidate == value))
}

fn collect_title_candidates(query: &SubtitleQuery) -> Vec<String> {
    let mut candidates =
        Vec::with_capacity(query.title_candidates.len() + query.title_aliases.len() + 1);
    let mut seen = HashSet::new();

    for candidate in query
        .title_candidates
        .iter()
        .chain(std::iter::once(&query.title))
        .chain(query.title_aliases.iter())
    {
        let normalized = normalize_title_for_match(candidate);
        if normalized.is_empty() || !seen.insert(normalized) {
            continue;
        }
        candidates.push(candidate.trim().to_string());
    }

    candidates
}

fn normalize_title_for_match(title: &str) -> String {
    let normalized = title
        .chars()
        .fold(String::with_capacity(title.len()), |mut acc, ch| {
            if ch.is_alphanumeric() {
                acc.push(ch.to_ascii_lowercase());
            } else if ch == '&' {
                acc.push_str(" and ");
            } else if ch.is_whitespace() || matches!(ch, '.' | '-' | '_') {
                acc.push(' ');
            }
            acc
        });

    collapse_title_initialisms(normalized.split_whitespace().collect::<Vec<_>>()).join(" ")
}

fn collapse_title_initialisms(tokens: Vec<&str>) -> Vec<String> {
    let mut collapsed = Vec::with_capacity(tokens.len());
    let mut idx = 0;

    while idx < tokens.len() {
        if tokens[idx].len() == 1 && tokens[idx].chars().all(|ch| ch.is_ascii_alphabetic()) {
            let start = idx;
            while idx < tokens.len()
                && tokens[idx].len() == 1
                && tokens[idx].chars().all(|ch| ch.is_ascii_alphabetic())
            {
                idx += 1;
            }

            if idx - start > 1 {
                collapsed.push(tokens[start..idx].concat());
                continue;
            }

            idx = start;
        }

        collapsed.push(tokens[idx].to_string());
        idx += 1;
    }

    collapsed
}

fn release_metadata_title_matches(parsed: &ParsedReleaseMetadata, query: &SubtitleQuery) -> bool {
    let mut release_titles = if parsed.normalized_title_variants.is_empty() {
        vec![parsed.normalized_title.clone()]
    } else {
        parsed.normalized_title_variants.clone()
    };
    if release_titles.is_empty() {
        release_titles.push(parsed.normalized_title.clone());
    }

    let candidate_titles = collect_title_candidates(query);
    release_titles.into_iter().any(|release_title| {
        let normalized_release = normalize_title_for_match(&release_title);
        candidate_titles
            .iter()
            .any(|candidate| normalize_title_for_match(candidate) == normalized_release)
    })
}

fn normalize_compare_token(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_uppercase())
        .collect()
}

fn release_group_matches(left: Option<&str>, right: Option<&str>) -> bool {
    const EQUIVALENT_RELEASE_GROUPS: &[&[&str]] = &[
        &["FRAMESTOR", "W4NK3R", "BHDSTUDIO"],
        &["LOL", "DIMENSION"],
        &["ASAP", "IMMERSE", "FLEET"],
        &["AVS", "SVA"],
    ];

    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };

    let left = normalize_compare_token(left);
    let right = normalize_compare_token(right);
    if left.is_empty() || right.is_empty() {
        return false;
    }
    if left == right {
        return true;
    }

    EQUIVALENT_RELEASE_GROUPS.iter().any(|group| {
        let members: HashSet<String> = group
            .iter()
            .map(|member| normalize_compare_token(member))
            .collect();
        members.contains(&left) && members.contains(&right)
    })
}

fn source_matches(left: Option<&str>, right: Option<&str>) -> bool {
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    normalize_source_family(left) == normalize_source_family(right)
}

fn resolution_matches(left: Option<&str>, right: Option<&str>) -> bool {
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    normalize_compare_token(left) == normalize_compare_token(right)
}

fn normalize_video_codec(value: &str) -> String {
    match normalize_compare_token(value).as_str() {
        "H264" | "X264" | "AVC" => "H264".to_string(),
        "H265" | "X265" | "HEVC" => "H265".to_string(),
        "XVID" => "XVID".to_string(),
        "AV1" => "AV1".to_string(),
        other => other.to_string(),
    }
}

fn video_codec_matches(left: Option<&str>, right: Option<&str>) -> bool {
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    normalize_video_codec(left) == normalize_video_codec(right)
}

fn normalize_audio_codec(value: &str) -> String {
    let token = strip_audio_channel_suffix(&normalize_compare_token(value));
    match token.as_str() {
        "DDP"
        | "DDPLUS"
        | "DDPLUSATMOS"
        | "EAC3"
        | "EAC3ATMOS"
        | "EC3"
        | "DOLBYDIGITALPLUS"
        | "DOLBYDIGITALPLUSATMOS" => "DDP".to_string(),
        "DD" | "AC3" | "DOLBYDIGITAL" => "DD".to_string(),
        "AAC" | "AACLC" | "HEAAC" => "AAC".to_string(),
        "FLAC" => "FLAC".to_string(),
        "DTS" | "DTSHD" | "DTSHDMA" | "DTSMA" | "DTSX" | "DTSHDHRA" => "DTS".to_string(),
        "TRUEHD" | "TRUEHDATMOS" | "DOLBYTRUEHD" | "DOLBYTRUEHDATMOS" => "TRUEHD".to_string(),
        other if other.starts_with("AAC") => "AAC".to_string(),
        other if other.starts_with("DTS") => "DTS".to_string(),
        other if other.starts_with("FLAC") => "FLAC".to_string(),
        other if other.starts_with("OPUS") => "OPUS".to_string(),
        other if other.starts_with("VORBIS") => "VORBIS".to_string(),
        other if other.starts_with("LPCM") || other.starts_with("PCM") => "PCM".to_string(),
        other => other.to_string(),
    }
}

fn normalize_source_family(value: &str) -> String {
    match normalize_compare_token(value).as_str() {
        "WEB" | "WEBDL" | "WEBRIP" | "WEBHD" | "WEBCAP" => "WEB".to_string(),
        "HDTV" | "SDTV" | "AHDTV" | "ULTRAHDTV" => "TV".to_string(),
        "SATRIP" | "DVB" | "PPV" | "DIGITALTV" => "AIR".to_string(),
        "HDDVD" | "BLURAY" | "BLURAYREMUX" | "BD" | "BDMV" | "BDRIP" | "BRRIP" | "UHDBLURAY"
        | "ULTRAHDBLURAY" => "DISKHD".to_string(),
        "DVD" | "DVDRIP" | "VHS" => "DISKSD".to_string(),
        other => other.to_string(),
    }
}

fn strip_audio_channel_suffix(token: &str) -> String {
    const CHANNEL_SUFFIXES: &[&str] = &["10", "20", "51", "61", "71", "81"];

    CHANNEL_SUFFIXES
        .iter()
        .find_map(|suffix| token.strip_suffix(suffix))
        .filter(|stripped| !stripped.is_empty())
        .unwrap_or(token)
        .to_string()
}

fn audio_codec_matches(left: Option<&str>, parsed: &ParsedReleaseMetadata) -> bool {
    let Some(left) = left else {
        return false;
    };
    let wanted = normalize_audio_codec(left);

    if let Some(audio) = parsed.audio.as_ref()
        && normalize_audio_codec(audio.as_str()) == wanted
    {
        return true;
    }

    parsed
        .audio_codecs
        .iter()
        .any(|codec| normalize_audio_codec(codec.as_str()) == wanted)
}

/// The directory a generator sees as its input root. Scryer stages an image
/// subtitle stream alone in a private scratch directory and preopens that
/// directory. A request without a staged image stream is refused: a media
/// file cannot be preopened as a directory, and its own folder is the
/// operator's library.
fn generator_input_root(request: &SubtitleGenerationInput) -> AppResult<&Path> {
    if request.image.is_none() {
        return Err(AppError::validation_refused(
            crate::error_reasons::PluginHostReason::SubtitleInputNotStaged,
            "subtitle generators read only image subtitle streams Scryer has staged".to_string(),
        ));
    }
    request.input_path.parent().ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::PluginHostReason::SubtitleInputFilenameRequired,
            "staged subtitle input has no directory".to_string(),
        )
    })
}

/// Refuses a generator input over the host's bounds. The duration bound is
/// for generators that decode a whole media file; an image subtitle stream is
/// bounded by its staged size alone, since a long film's subtitle track is
/// still a small stream.
fn check_generator_input_bounds(request: &SubtitleGenerationInput) -> AppResult<()> {
    if request.size_bytes > GENERATOR_MAX_INPUT_SIZE_BYTES {
        return Err(AppError::validation_refused(
            crate::error_reasons::PluginHostReason::SubtitleInputTooLarge,
            format!(
                "subtitle generator input exceeds size limit ({} > {})",
                request.size_bytes, GENERATOR_MAX_INPUT_SIZE_BYTES
            ),
        ));
    }
    if request.image.is_none() && request.duration_seconds > GENERATOR_MAX_DURATION_SECONDS {
        return Err(AppError::validation_refused(
            crate::error_reasons::PluginHostReason::SubtitleInputTooLong,
            format!(
                "subtitle generator input exceeds duration limit ({} > {})",
                request.duration_seconds, GENERATOR_MAX_DURATION_SECONDS
            ),
        ));
    }
    Ok(())
}

fn guest_input_path(input_path: &Path) -> AppResult<PathBuf> {
    // The SDK field is a `PathBuf`, but its contents are the guest's
    // `/`-separated spelling, never a host join.
    let file_name = input_path.file_name().ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::PluginHostReason::SubtitleInputFilenameRequired,
            format!(
                "subtitle generator input path '{}' has no file name",
                input_path.display()
            ),
        )
    })?;
    Ok(PathBuf::from(crate::guest_path::guest_child_path(
        GUEST_INPUT_ROOT,
        Path::new(file_name),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generation_input(input_path: PathBuf, staged: bool) -> SubtitleGenerationInput {
        SubtitleGenerationInput {
            media_kind: "movie".to_string(),
            facet: None,
            input_path,
            mime_type: "application/octet-stream".to_string(),
            duration_seconds: 0,
            size_bytes: 0,
            checksum: String::new(),
            languages: vec!["eng".to_string()],
            image: staged.then_some(scryer_application::SubtitleGenerationImage {
                codec: scryer_application::subtitles::image_input::ImageSubtitleCodec::Pgs,
                header_path: None,
                header_size_bytes: None,
                track_language: None,
                track_title: None,
                forced: false,
                hearing_impaired: false,
            }),
        }
    }

    #[test]
    fn a_staged_image_stream_preopens_only_its_scratch_directory() {
        let scratch = std::env::temp_dir().join("synthetic-generate-scratch");
        let request = generation_input(scratch.join("stream.sup"), true);
        assert_eq!(
            generator_input_root(&request).expect("input root"),
            scratch.as_path()
        );
    }

    #[test]
    fn a_long_film_does_not_bound_its_staged_image_stream() {
        let scratch = std::env::temp_dir().join("synthetic-generate-scratch");
        let mut staged = generation_input(scratch.join("stream.sup"), true);
        staged.duration_seconds = GENERATOR_MAX_DURATION_SECONDS + 1;
        assert!(check_generator_input_bounds(&staged).is_ok());
        staged.size_bytes = GENERATOR_MAX_INPUT_SIZE_BYTES + 1;
        assert_eq!(
            check_generator_input_bounds(&staged)
                .expect_err("an oversized stream is refused")
                .validation_reason(),
            Some(crate::error_reasons::PluginHostReason::SubtitleInputTooLarge.code())
        );

        let mut media = generation_input(scratch.join("synthetic-feature.mkv"), false);
        media.duration_seconds = GENERATOR_MAX_DURATION_SECONDS + 1;
        assert_eq!(
            check_generator_input_bounds(&media)
                .expect_err("an overlong media file is refused")
                .validation_reason(),
            Some(crate::error_reasons::PluginHostReason::SubtitleInputTooLong.code())
        );
    }

    #[test]
    fn a_media_file_is_refused_rather_than_preopened() {
        let video = std::env::temp_dir()
            .join("Synthetic Library")
            .join("synthetic-feature.mkv");
        let error = generator_input_root(&generation_input(video, false))
            .expect_err("unstaged input is refused");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::PluginHostReason::SubtitleInputNotStaged.code())
        );
    }

    #[test]
    fn generator_input_guest_path_uses_forward_slashes_on_every_host() {
        let host_path = std::env::temp_dir()
            .join("Synthetic Library")
            .join("synthetic-feature.mkv");
        let guest = guest_input_path(&host_path).expect("guest path");
        assert_eq!(guest.to_str(), Some("/input/synthetic-feature.mkv"));
    }

    #[cfg(windows)]
    #[test]
    fn generator_input_guest_path_from_a_windows_path_uses_forward_slashes() {
        let guest = guest_input_path(Path::new(r"C:\Synthetic Library\synthetic-feature.mkv"))
            .expect("guest path");
        assert_eq!(guest.to_str(), Some("/input/synthetic-feature.mkv"));
    }

    #[test]
    fn a_failed_subtitle_call_names_the_plugin_reason() {
        let error = decode_component_result::<()>(
            PluginResult::Err(scryer_plugin_sdk::PluginError {
                code: scryer_plugin_sdk::PluginErrorCode::from("quota_exceeded"),
                public_message: "the daily download allowance is used up".to_string(),
                debug_message: None,
                retry_after_seconds: None,
                details: None,
            }),
            EXPORT_SUBTITLE_DOWNLOAD,
        )
        .expect_err("a plugin error fails the call");
        let failure = error.plugin_failure().expect("a typed plugin failure");
        assert_eq!(failure.reason.as_str(), "PLUGIN_QUOTA_EXCEEDED");
        assert_eq!(
            failure.detail.as_deref(),
            Some("the daily download allowance is used up")
        );
    }

    #[test]
    fn a_deadline_deferral_is_temporary_and_carries_its_cooldown() {
        let error = decode_component_result::<()>(
            PluginResult::Err(PluginError {
                code: scryer_plugin_sdk::PluginErrorCode::UpstreamUnavailable,
                public_message: "search deferred by upstream pacing".to_string(),
                debug_message: None,
                retry_after_seconds: Some(45),
                details: Some(PluginErrorDetails::IndexerSearch(
                    IndexerSearchPluginError::Deferred {
                        reason: scryer_plugin_sdk::IndexerSearchIncompleteReason::RateLimited,
                        retry_after_seconds: Some(45),
                    },
                )),
            }),
            EXPORT_SUBTITLE_SEARCH,
        )
        .expect_err("a deferral fails this call");
        match &error {
            AppError::TemporaryUnavailable {
                retry_after,
                rate_limit_cooldown,
                ..
            } => {
                assert_eq!(*retry_after, Some(std::time::Duration::from_secs(45)));
                assert_eq!(
                    *rate_limit_cooldown,
                    RateLimitCooldownAction::RecordFallback
                );
            }
            other => panic!("expected a temporary error, got {other:?}"),
        }
        let signal = scryer_application::RateLimitSignal::from_error(&error)
            .expect("the provider cooldown sees the deferral");
        assert_eq!(signal.retry_after, Some(std::time::Duration::from_secs(45)));
        assert!(
            error.plugin_failure().is_none(),
            "not a permanent plugin failure"
        );
    }

    #[test]
    fn a_permanent_error_without_the_deferral_detail_stays_permanent() {
        // The deferral sentence alone is not a signal: the host never reads it.
        let error = decode_component_result::<()>(
            PluginResult::Err(PluginError {
                code: scryer_plugin_sdk::PluginErrorCode::Permanent,
                public_message:
                    "the operation deadline expires before the next upstream request may start"
                        .to_string(),
                debug_message: None,
                retry_after_seconds: None,
                details: None,
            }),
            EXPORT_SUBTITLE_SEARCH,
        )
        .expect_err("a plugin error fails the call");
        let failure = error.plugin_failure().expect("a typed plugin failure");
        assert_eq!(failure.reason.as_str(), "PLUGIN_PERMANENT_FAILURE");
    }

    fn movie_query() -> SubtitleQuery {
        SubtitleQuery {
            media_kind: SubtitleMediaKind::Movie,
            facet: Some("movie".into()),
            file_hash: None,
            imdb_id: Some("tt2024544".into()),
            series_imdb_id: None,
            title: "Movie Title".into(),
            title_aliases: vec![],
            title_candidates: vec![],
            year: Some(2024),
            season: None,
            episode: None,
            absolute_episode: None,
            community_entry: None,
            external_ids: Default::default(),
            languages: vec!["eng".into()],
            release_group: Some("GROUP".into()),
            source: Some("WEB".into()),
            video_codec: Some("H.264".into()),
            audio_codec: Some("EAC3 Atmos".into()),
            resolution: Some("1080p".into()),
            hearing_impaired: Some(false),
            include_ai_translated: false,
            include_machine_translated: false,
        }
    }

    #[test]
    fn source_matching_uses_bazarr_source_families() {
        assert!(source_matches(Some("WEB"), Some("WEB-DL")));
        assert!(source_matches(Some("BluRay"), Some("Ultra HD Blu-ray")));
        assert!(source_matches(Some("HDTV"), Some("SDTV")));
        assert!(!source_matches(Some("WEB"), Some("BluRay")));
    }

    #[test]
    fn title_normalization_handles_trailing_single_letter_token() {
        assert_eq!(normalize_title_for_match("Mystery I"), "mystery i");
        assert_eq!(normalize_title_for_match("Mystery U.S.A."), "mystery usa");
    }

    #[test]
    fn audio_matching_accepts_media_analysis_and_release_name_forms() {
        let parsed = parse_release_metadata("Movie.Title.2024.1080p.WEB-DL.DDP5.1.H.264-GROUP");

        assert!(audio_codec_matches(Some("EAC3 Atmos"), &parsed));
        assert!(audio_codec_matches(Some("Dolby Digital Plus"), &parsed));
        assert!(!audio_codec_matches(Some("TrueHD"), &parsed));
    }

    #[test]
    fn plugin_scoring_uses_bazarr_metadata_fields() {
        let query = movie_query();
        let stronger = map_candidate_to_match(
            "opensubtitles",
            &query,
            SubtitlePluginCandidate {
                provider_file_id: "1".into(),
                language: "eng".into(),
                release_info: Some("Movie.Title.2024.1080p.WEB-DL.DDP5.1.H.264-GROUP".into()),
                hearing_impaired: false,
                forced: false,
                ai_translated: false,
                machine_translated: false,
                uploader: None,
                download_count: None,
                match_hints: vec![],
            },
        );
        let weaker = map_candidate_to_match(
            "opensubtitles",
            &query,
            SubtitlePluginCandidate {
                provider_file_id: "2".into(),
                language: "eng".into(),
                release_info: Some("Movie.Title.2024.1080p.BluRay.TrueHD.x265-GROUP".into()),
                hearing_impaired: false,
                forced: false,
                ai_translated: false,
                machine_translated: false,
                uploader: None,
                download_count: None,
                match_hints: vec![],
            },
        );

        assert_eq!(stronger.score, MOVIE_WEIGHTS.weights().max_score());
        assert!(stronger.score > weaker.score);
    }

    fn episode_query() -> SubtitleQuery {
        SubtitleQuery {
            media_kind: SubtitleMediaKind::Episode,
            facet: Some("anime".into()),
            imdb_id: None,
            series_imdb_id: None,
            title: "Synthetic Harbor Tales".into(),
            year: None,
            season: Some(1),
            episode: Some(12),
            absolute_episode: None,
            community_entry: None,
            release_group: None,
            source: None,
            video_codec: None,
            audio_codec: None,
            resolution: None,
            hearing_impaired: None,
            ..movie_query()
        }
    }

    fn season_episode_hint(value: Option<&str>) -> SubtitleMatchHint {
        SubtitleMatchHint {
            kind: SubtitleMatchHintKind::SeasonEpisode,
            value: value.map(str::to_string),
        }
    }

    fn hint_matches(query: &SubtitleQuery, value: Option<&str>) -> HashSet<String> {
        let mut matches = HashSet::new();
        apply_match_hint(query, &mut matches, &season_episode_hint(value));
        matches
    }

    fn episode_candidate(id: &str, value: Option<&str>) -> SubtitlePluginCandidate {
        SubtitlePluginCandidate {
            provider_file_id: id.into(),
            language: "eng".into(),
            release_info: None,
            hearing_impaired: false,
            forced: false,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            download_count: None,
            match_hints: vec![season_episode_hint(value)],
        }
    }

    fn season_and_episode() -> HashSet<String> {
        ["season".to_string(), "episode".to_string()].into()
    }

    #[test]
    fn season_episode_hint_without_value_is_trusted() {
        assert_eq!(hint_matches(&episode_query(), None), season_and_episode());
    }

    #[test]
    fn season_episode_hint_accepts_matching_bare_episode() {
        assert_eq!(
            hint_matches(&episode_query(), Some("12")),
            season_and_episode()
        );
    }

    #[test]
    fn season_episode_hint_rejects_mismatching_bare_episode() {
        let query = episode_query();
        assert!(hint_matches(&query, Some("3")).is_empty());

        let matching =
            map_candidate_to_match("fixture", &query, episode_candidate("1", Some("12")));
        let mismatching =
            map_candidate_to_match("fixture", &query, episode_candidate("2", Some("3")));
        assert!(matching.score > mismatching.score);
    }

    #[test]
    fn season_episode_hint_checks_season_and_episode_values() {
        let query = episode_query();
        assert_eq!(hint_matches(&query, Some("S01E12")), season_and_episode());
        assert_eq!(hint_matches(&query, Some("s1e12")), season_and_episode());
        assert_eq!(hint_matches(&query, Some("1x12")), season_and_episode());
        assert!(hint_matches(&query, Some("S01E05")).is_empty());
        assert_eq!(
            hint_matches(&query, Some("S02E12")),
            ["episode".to_string()].into()
        );
    }

    #[test]
    fn season_episode_hint_accepts_community_entry_numbering() {
        let query = SubtitleQuery {
            season: Some(1),
            episode: Some(17),
            community_entry: Some(SubtitleCommunityEntry {
                season: 2,
                episode: 5,
                ..Default::default()
            }),
            ..episode_query()
        };
        assert_eq!(hint_matches(&query, Some("5")), season_and_episode());
        assert_eq!(hint_matches(&query, Some("S02E05")), season_and_episode());
        assert!(hint_matches(&query, Some("6")).is_empty());
    }

    #[test]
    fn season_episode_hint_accepts_absolute_episode() {
        let query = SubtitleQuery {
            episode: Some(4),
            absolute_episode: Some(28),
            ..episode_query()
        };
        assert_eq!(hint_matches(&query, Some("28")), season_and_episode());
    }

    #[test]
    fn season_episode_hint_with_unparseable_value_is_trusted() {
        let query = episode_query();
        assert_eq!(hint_matches(&query, Some("finale")), season_and_episode());
        assert_eq!(hint_matches(&query, Some("")), season_and_episode());
        assert_eq!(hint_matches(&query, Some("SxxE")), season_and_episode());
    }
}

#[cfg(test)]
mod component_routing_tests {
    use super::*;
    use crate::held_guest_tests::{self, FAULT, GuestReply, GuestWorld, HeldStep, guest};
    use crate::wasmtime_host::subtitle_component_host::tests::fixture_component;

    fn subtitle_descriptor() -> PluginDescriptor {
        PluginDescriptor {
            settings: Vec::new(),
            id: "fixture-subtitle".to_string(),
            name: "Fixture Subtitle".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: crate::types::SDK_VERSION.to_string(),
            sdk_constraint: crate::types::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider: crate::types::ProviderDescriptor::Subtitle(
                crate::types::SubtitleDescriptor {
                    provider_type: "fixture-subtitles".to_string(),
                    provider_aliases: Vec::new(),
                    config_fields: Vec::new(),
                    default_base_url: None,
                    allowed_hosts: Vec::new(),
                    capabilities: crate::types::SubtitleCapabilities::default(),
                },
            ),
        }
    }

    fn provider_config() -> SubtitleProviderConfig {
        let now = chrono::Utc::now();
        SubtitleProviderConfig {
            id: "config-1".to_string(),
            name: "Fixture".to_string(),
            provider_type: "fixture-subtitles".to_string(),
            config_json: "{\"api_key\":\"fixture-host-call-secret\"}".to_string(),
            enabled_facets: Default::default(),
            is_enabled: true,
            last_health_status: None,
            last_error: None,
            last_error_at: None,
            disabled_until: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn client_for(wasm: Vec<u8>) -> WasmSubtitleClient {
        WasmSubtitleClient::new_with_archive_provider(
            wasm,
            subtitle_descriptor(),
            provider_config(),
            HashMap::new(),
            None,
        )
        .expect("subtitle client must build")
    }

    /// A component artifact builds a client whose spec carries the
    /// descriptor-scoped `HostServices` and this family's sandbox decisions.
    #[test]
    fn a_component_artifact_builds_a_component_spec() {
        let client = client_for(fixture_component());

        assert!(
            client.spec.preopens.is_empty(),
            "catalog operations need no filesystem authority"
        );
        assert_eq!(client.spec.timeout, SUBTITLE_PLUGIN_TIMEOUT);
    }

    /// A file that is not a component is refused at provider construction, not
    /// accepted and then failed at first search.
    #[test]
    fn a_file_that_is_not_a_component_is_refused_at_construction() {
        let core_module =
            wat::parse_str("(module (memory (export \"memory\") 1))").expect("core module WAT");

        let Err(error) = WasmSubtitleClient::new_with_archive_provider(
            core_module,
            subtitle_descriptor(),
            provider_config(),
            HashMap::new(),
            None,
        ) else {
            panic!("only a component becomes a subtitle provider");
        };

        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::PluginHostReason::ArtifactNotComponent.code())
        );
    }

    fn step_failed() -> String {
        reply(PluginSubtitleCommandResult::Download(PluginResult::Err(
            PluginError {
                code: scryer_plugin_sdk::PluginErrorCode::Permanent,
                public_message: format!("refused {FAULT}"),
                debug_message: None,
                retry_after_seconds: None,
                details: None,
            },
        )))
    }

    fn reply(result: PluginSubtitleCommandResult) -> String {
        serde_json::to_string(&scryer_plugin_sdk::command::PluginCommandResponse::new(
            PluginCommandResult::Subtitle(result),
        ))
        .expect("the reply serializes")
    }

    fn download_reply(content_base64: &str, held_content: Option<u32>) -> String {
        reply(PluginSubtitleCommandResult::Download(PluginResult::Ok(
            SubtitlePluginDownloadResponse {
                content_base64: content_base64.to_string(),
                held_content,
                format: "srt".to_string(),
                filename: None,
                content_type: None,
            },
        )))
    }

    fn cleanup_reply(content_base64: &str, held_content: Option<u32>) -> String {
        reply(PluginSubtitleCommandResult::Cleanup(PluginResult::Ok(
            crate::types::SubtitlePluginCleanupResponse {
                content_base64: content_base64.to_string(),
                held_content,
                format: "srt".to_string(),
                changes: 2,
            },
        )))
    }

    /// A client of a guest that runs `steps` in every operation.
    fn guest_client(
        host_held_payload: bool,
        mode: SubtitleProviderMode,
        steps: &[HeldStep<'_>],
        reply: GuestReply<'_>,
    ) -> WasmSubtitleClient {
        guest_client_with_extractor(host_held_payload, mode, steps, reply, None)
    }

    fn guest_client_with_extractor(
        host_held_payload: bool,
        mode: SubtitleProviderMode,
        steps: &[HeldStep<'_>],
        reply: GuestReply<'_>,
        extractor: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    ) -> WasmSubtitleClient {
        let mut descriptor = subtitle_descriptor();
        let crate::types::ProviderDescriptor::Subtitle(subtitle) = &mut descriptor.provider else {
            panic!("the fixture is a subtitle provider");
        };
        subtitle.allowed_hosts = vec!["127.0.0.1".to_string()];
        subtitle.capabilities.mode = mode;
        subtitle.capabilities.supports_text_cleanup = true;
        subtitle.capabilities.host_held_payload = host_held_payload;
        subtitle.capabilities.generator_inputs =
            vec![scryer_plugin_sdk::SubtitleGeneratorInputKind::ImageSubtitleStream];
        subtitle.capabilities.image_subtitle_codecs =
            vec![scryer_plugin_sdk::SubtitleImageCodec::Pgs];
        let wasm = guest(
            GuestWorld::Subtitle,
            &descriptor,
            steps,
            reply,
            &step_failed(),
        );
        WasmSubtitleClient::new_with_archive_provider(
            wasm,
            descriptor,
            provider_config(),
            HashMap::new(),
            extractor,
        )
        .expect("the guest builds a client")
    }

    fn fetch(url: &str) -> HeldStep<'_> {
        HeldStep::Http {
            url,
            body: &[],
            max_response_bytes: None,
        }
    }

    fn dirty_subtitle() -> scryer_application::SubtitleCleanupInput {
        scryer_application::SubtitleCleanupInput {
            content: b"I Iike it".as_slice().into(),
            format: "srt".to_string(),
            language: "eng".to_string(),
            source: scryer_application::SubtitleCleanupOrigin::Download,
        }
    }

    #[tokio::test]
    async fn a_download_names_the_content_the_host_holds() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::any())
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_bytes(b"cue".as_slice()))
            .expect(1)
            .mount(&server)
            .await;
        let url = format!("{}/subtitle.srt", server.uri());
        let client = guest_client(
            true,
            SubtitleProviderMode::Catalog,
            &[fetch(&url)],
            GuestReply::whole(&download_reply("", Some(0))),
        );
        let file = client.download("1").await.expect("the download");
        assert_eq!(file.content, b"cue");
        assert_eq!(file.format, "srt");
    }

    /// Extracts every archive into one subtitle.
    struct OneSubtitlePack;

    #[async_trait]
    impl scryer_application::ArchiveExtractorClient for OneSubtitlePack {
        async fn process(
            &self,
            request: scryer_plugin_sdk::ArchivePluginProcessRequest,
        ) -> AppResult<scryer_plugin_sdk::ArchivePluginProcessResponse> {
            let scryer_plugin_sdk::ArchivePluginOperation::ExtractArchive {
                archive_path,
                output_dir,
                ..
            } = &request.operation
            else {
                panic!("the host asks for an extraction");
            };
            assert_eq!(std::fs::read(archive_path).expect("staged"), b"pack");
            std::fs::write(Path::new(output_dir).join("one.srt"), b"cue").expect("extracted");
            Ok(scryer_plugin_sdk::ArchivePluginProcessResponse {
                status: scryer_plugin_sdk::ArchivePluginStatus::Ok,
                files: Vec::new(),
                replaced_source_paths: Vec::new(),
                processed_recovery_paths: Vec::new(),
                expanded_bytes: None,
                copied_bytes: None,
                staged_bytes: None,
                error_code: None,
                message: None,
            })
        }
    }

    impl ArchiveExtractorPluginProvider for OneSubtitlePack {
        fn client_for_format(
            &self,
            _: scryer_plugin_sdk::ArchivePluginFormat,
        ) -> Option<Arc<dyn scryer_application::ArchiveExtractorClient>> {
            Some(Arc::new(Self))
        }

        fn available_provider_types(&self) -> Vec<String> {
            vec!["one-subtitle-pack".to_string()]
        }
    }

    /// The archive is payload 0 and its one file payload 1.
    #[tokio::test]
    async fn a_subtitle_can_come_out_of_a_held_archive() {
        let steps = [
            HeldStep::Create,
            HeldStep::Append {
                payload: 0,
                bytes: b"pack",
            },
            HeldStep::Extract { archive: 0 },
            HeldStep::Release { payload: 0 },
        ];
        let reply = download_reply("", Some(1));
        let client = guest_client_with_extractor(
            true,
            SubtitleProviderMode::Catalog,
            &steps,
            GuestReply::whole(&reply),
            Some(Arc::new(OneSubtitlePack)),
        );
        assert_eq!(client.download("1").await.expect("read").content, b"cue");

        // Without an extractor the guest learns that, the third case.
        let client = guest_client(
            true,
            SubtitleProviderMode::Catalog,
            &steps,
            GuestReply::whole(&reply),
        );
        let error = client.download("1").await.expect_err("no extractor");
        assert!(error.to_string().contains("refused c"), "{error}");
    }

    #[tokio::test]
    async fn a_generated_subtitle_can_stay_on_the_host() {
        let input = tempfile::tempdir().expect("an input folder");
        let path = input.path().join("stream.sup");
        std::fs::write(&path, b"audio").expect("the input");
        let client = guest_client(
            true,
            SubtitleProviderMode::Generator,
            &[
                HeldStep::Create,
                HeldStep::Append {
                    payload: 0,
                    bytes: b"one ",
                },
                HeldStep::Append {
                    payload: 0,
                    bytes: b"two",
                },
            ],
            GuestReply::whole(&reply(PluginSubtitleCommandResult::Generate(
                PluginResult::Ok(SubtitlePluginGenerateResponse {
                    content_base64: String::new(),
                    held_content: Some(0),
                    format: "srt".to_string(),
                }),
            ))),
        );
        let file = client
            .generate(&SubtitleGenerationInput {
                media_kind: "movie".to_string(),
                facet: None,
                input_path: path,
                mime_type: "application/octet-stream".to_string(),
                duration_seconds: 0,
                size_bytes: 5,
                checksum: String::new(),
                languages: vec!["eng".to_string()],
                image: Some(scryer_application::SubtitleGenerationImage {
                    codec: scryer_application::subtitles::image_input::ImageSubtitleCodec::Pgs,
                    header_path: None,
                    header_size_bytes: None,
                    track_language: None,
                    track_title: None,
                    forced: false,
                    hearing_impaired: false,
                }),
            })
            .await
            .expect("the generated subtitle");
        assert_eq!(file.content, b"one two");
    }

    /// The guest builds its answer from payload 0, which is the subtitle the
    /// host supplied.
    #[tokio::test]
    async fn cleanup_reads_and_answers_content_on_the_host() {
        let client = guest_client(
            true,
            SubtitleProviderMode::Catalog,
            &[
                HeldStep::Create,
                HeldStep::Append {
                    payload: 1,
                    bytes: b"> ",
                },
                HeldStep::Copy { from: 0, to: 1 },
            ],
            GuestReply::whole(&cleanup_reply("", Some(1))),
        );
        let cleaned = client.cleanup(&dirty_subtitle()).await.expect("cleaned");
        assert_eq!(cleaned.content, b"> I Iike it");
        assert_eq!(cleaned.changes, 2);

        // An unchanged subtitle is answered with the number it came under.
        let client = guest_client(
            true,
            SubtitleProviderMode::Catalog,
            &[],
            GuestReply::whole(&cleanup_reply("", Some(0))),
        );
        let cleaned = client.cleanup(&dirty_subtitle()).await.expect("cleaned");
        assert_eq!(cleaned.content, b"I Iike it");
    }

    /// Released plugins carry the content in the reply.
    #[tokio::test]
    async fn a_plugin_without_held_payloads_exchanges_base64_as_before() {
        let client = guest_client(
            false,
            SubtitleProviderMode::Catalog,
            &[],
            GuestReply::whole(&download_reply("Y3Vl", None)),
        );
        assert_eq!(client.download("1").await.expect("read").content, b"cue");

        let client = guest_client(
            false,
            SubtitleProviderMode::Catalog,
            &[],
            GuestReply::whole(&cleanup_reply("Y3Vl", None)),
        );
        let cleaned = client.cleanup(&dirty_subtitle()).await.expect("cleaned");
        assert_eq!(cleaned.content, b"cue");
    }

    #[tokio::test]
    async fn nothing_is_held_without_the_capability_or_outside_a_content_operation() {
        let client = guest_client(
            false,
            SubtitleProviderMode::Catalog,
            &[HeldStep::Create],
            GuestReply::whole(&download_reply("", Some(0))),
        );
        let error = client.download("1").await.expect_err("not declared");
        assert!(error.to_string().contains("refused a"), "{error}");

        // The failure is a download result, which validation does not accept,
        // so the step was refused there too.
        let client = guest_client(
            true,
            SubtitleProviderMode::Catalog,
            &[HeldStep::Create],
            GuestReply::whole(&reply(PluginSubtitleCommandResult::ValidateConfig(
                PluginResult::Ok(SubtitlePluginValidateConfigResponse {
                    status: SubtitleValidateConfigStatus::Valid,
                    message: None,
                    retry_after_seconds: None,
                }),
            ))),
        );
        client
            .validate_connection()
            .await
            .expect_err("validation holds nothing");
    }

    #[test]
    fn a_reply_with_two_contents_or_an_unknown_one_is_refused() {
        let held = || {
            let payloads = HeldPayloads::open(8);
            payloads
                .supply(b"cue".as_slice().into())
                .expect("the content fits");
            payloads
        };
        assert_eq!(
            reply_content(String::new(), Some(0), &held(), "download").expect("held"),
            b"cue"
        );
        reply_content("Y3Vl".to_string(), Some(0), &held(), "download").expect_err("two contents");
        reply_content(String::new(), Some(1), &held(), "download").expect_err("an unknown number");
        reply_content(String::new(), Some(0), &HeldPayloads::default(), "download")
            .expect_err("not declared");
    }

    /// Prints what the host holds at its peak during one download.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "a measurement, not a check"]
    async fn measure_a_subtitle_download() {
        const KIB: usize = 1024;
        for raw in [192 * KIB, 9 * KIB * KIB] {
            let whole = download_reply("ICAg", None);
            let at = whole.find("ICAg").expect("the content");
            let reply = GuestReply {
                head: &whole[..at],
                unit: "ICAg",
                count: raw / 3,
                tail: &whole[at + 4..],
            };
            let client = guest_client(false, SubtitleProviderMode::Catalog, &[], reply);
            let (file, peak) = held_guest_tests::peak_while(client.download("1")).await;
            assert_eq!(file.expect("the download").content.len(), raw);
            println!(
                "MEASURE subtitle download contract=1.1 reply=base64 (without its fetch) raw={raw} peak={peak} ({:.2} x raw)",
                peak as f64 / raw as f64
            );

            let (url, server) = held_guest_tests::serve_once(raw);
            let client = guest_client(
                true,
                SubtitleProviderMode::Catalog,
                &[fetch(&url)],
                GuestReply::whole(&download_reply("", Some(0))),
            );
            let (file, peak) = held_guest_tests::peak_while(client.download("1")).await;
            assert_eq!(file.expect("the download").content.len(), raw);
            server.join().expect("the server finishes");
            println!(
                "MEASURE subtitle download contract=1.2 fetched and held raw={raw} peak={peak} ({:.2} x raw)",
                peak as f64 / raw as f64
            );
        }
    }
}
