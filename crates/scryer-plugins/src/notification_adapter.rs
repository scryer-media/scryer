use std::collections::BTreeMap;

use async_trait::async_trait;
use scryer_application::{
    AppError, AppResult, NotificationClient, NotificationEpisodePayload,
    NotificationMediaUpdateTypePayload, NotificationPayload, NotificationSeverityPayload,
};
use scryer_domain::NotificationEventType as DomainNotificationEventType;
use scryer_plugin_sdk::command::{
    PluginActionRequest, PluginCommand, PluginCommandRequest, PluginCommandResult,
    PluginNotificationCommand, PluginNotificationCommandResult,
};
use scryer_plugin_sdk::{PluginError, PluginResult};
use tracing::warn;

use crate::runtime_backing::PluginInstanceSpec;
use crate::socket_host::SocketHost;
use crate::types::{
    EXPORT_NOTIFICATION_ACTION, EXPORT_NOTIFICATION_SEND, NotificationEventType, PluginDescriptor,
    PluginNotificationActor, PluginNotificationApp, PluginNotificationApplicationUpdate,
    PluginNotificationDownload, PluginNotificationEpisode, PluginNotificationExternalIds,
    PluginNotificationFile, PluginNotificationHealth, PluginNotificationImport,
    PluginNotificationManualInteraction, PluginNotificationMediaFile,
    PluginNotificationMediaRequest, PluginNotificationMediaUpdate, PluginNotificationRequest,
    PluginNotificationResponse, PluginNotificationTitle, PluginNotificationTitleMove,
};
use crate::wasmtime_host::held_payload::HeldPayloads;
use crate::wasmtime_host::held_payload_host::open_payloads;
use crate::wasmtime_host::{NotificationComponentInvocation, process_notification_component};

pub(crate) const NOTIFICATION_PLUGIN_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(30);

/// A channel of the `scryer:notification/notification` world, 1.0 or 1.1.
///
/// One runtime, one construction: the config, the allowed hosts, the timeout
/// and — the part that matters for this family — the `SocketHost` and
/// `ProcessHost` are all decided in `create_notification_client` in the loader
/// and reach the guest through the spec's `HostServices`.
pub struct WasmNotificationClient {
    spec: PluginInstanceSpec,
    /// One invocation at a time.
    ///
    /// The component is instance-per-request, but the channel's socket handle
    /// table is not: it lives in the `HostServices` and is torn down by
    /// `SocketHost::cleanup` after every send. Two concurrent sends would
    /// therefore close each other's sockets.
    invocation_lock: tokio::sync::Mutex<()>,
    descriptor: PluginDescriptor,
    channel_name: String,
    socket_host: Option<SocketHost>,
}

impl WasmNotificationClient {
    pub fn new_component(
        spec: PluginInstanceSpec,
        descriptor: PluginDescriptor,
        channel_name: String,
        socket_host: Option<SocketHost>,
    ) -> Self {
        Self {
            spec,
            invocation_lock: tokio::sync::Mutex::new(()),
            descriptor,
            channel_name,
            socket_host,
        }
    }

    /// Run one `PluginNotificationCommand` through the component world.
    ///
    /// The socket table is released after every invocation: the component's own
    /// `Store` is gone by then, but the handles are the channel's, not the
    /// store's.
    async fn invoke_component(
        &self,
        command: PluginNotificationCommand,
        payloads: HeldPayloads,
        operation: &'static str,
    ) -> AppResult<PluginNotificationCommandResult> {
        let _guard = self.invocation_lock.lock().await;
        let response = process_notification_component(
            &self.spec,
            PluginCommandRequest::new(PluginCommand::Notification(command)),
            payloads,
            NotificationComponentInvocation {
                plugin_id: &self.descriptor.id,
                plugin_version: &self.descriptor.version,
                operation,
            },
        )
        .await;
        if let Some(socket_host) = &self.socket_host {
            socket_host.cleanup();
        }
        match response?.response {
            PluginCommandResult::Notification(result) => Ok(result),
            _ => Err(AppError::Repository(format!(
                "notification plugin {} returned a response for another plugin family",
                self.descriptor.id
            ))),
        }
    }

    #[allow(dead_code)]
    pub async fn notification_action(
        &self,
        action: &str,
        query: BTreeMap<String, String>,
    ) -> AppResult<Option<serde_json::Value>> {
        let result = self
            .invoke_component(
                PluginNotificationCommand::Action(PluginActionRequest {
                    action: action.to_string(),
                    payload: serde_json::json!({ "query": query }),
                }),
                HeldPayloads::default(),
                "notification_action",
            )
            .await?;
        let PluginNotificationCommandResult::Action(result) = result else {
            return Err(AppError::Repository(format!(
                "notification plugin {} answered an action command with another operation",
                self.descriptor.id
            )));
        };
        match result {
            PluginResult::Ok(response) => Ok(Some(response.payload)),
            PluginResult::Err(error) => Err(notification_plugin_failure(
                &error,
                EXPORT_NOTIFICATION_ACTION,
            )),
        }
    }
}

#[async_trait]
impl NotificationClient for WasmNotificationClient {
    async fn send_notification(&self, payload: &NotificationPayload) -> AppResult<()> {
        let request = plugin_notification_request(payload);

        let plugin_name = self.descriptor.name.clone();
        let channel_name = self.channel_name.clone();

        let result = self
            .invoke_component(
                PluginNotificationCommand::Send(request),
                // The reply names no payload: whatever is left in the store
                // goes with it.
                open_payloads(&self.descriptor, &self.spec.host_services, 0)?,
                "notification_send",
            )
            .await?;
        let PluginNotificationCommandResult::Send(result) = result else {
            return Err(AppError::Repository(format!(
                "notification plugin {} answered a send command with another operation",
                self.descriptor.id
            )));
        };
        let response: PluginNotificationResponse = match result {
            PluginResult::Ok(response) => response,
            PluginResult::Err(error) => {
                return Err(notification_plugin_failure(
                    &error,
                    EXPORT_NOTIFICATION_SEND,
                ));
            }
        };

        for warning_message in &response.warnings {
            warn!(
                plugin = plugin_name.as_str(),
                channel = channel_name.as_str(),
                warning = warning_message.as_str(),
                "notification plugin returned warning"
            );
        }

        if !response.success {
            let err_msg = match (&response.error, &response.provider_status) {
                (Some(error), Some(provider_status)) => {
                    format!("{error} ({provider_status})")
                }
                (Some(error), None) => error.clone(),
                (None, Some(provider_status)) => provider_status.clone(),
                (None, None) => "unknown error".to_string(),
            };
            warn!(
                plugin = plugin_name.as_str(),
                channel = channel_name.as_str(),
                error = err_msg.as_str(),
                delivery_id = ?response.delivery_id,
                retry_after_seconds = ?response.retry_after_seconds,
                "notification plugin reported failure"
            );
            return Err(AppError::Repository(format!(
                "notification failed: {err_msg}"
            )));
        }

        Ok(())
    }
}

fn map_episode(episode: &NotificationEpisodePayload) -> PluginNotificationEpisode {
    PluginNotificationEpisode {
        id: episode.id.clone(),
        episode_ids: episode.episode_ids.clone(),
        media_file_id: episode.media_file_id.clone(),
        media_file_path: episode.media_file_path.clone(),
        display: episode.display.clone(),
        collection_id: episode.collection_id.clone(),
        season_number: episode.season_number.clone(),
        episode_number: episode.episode_number.clone(),
        absolute_number: episode.absolute_number.clone(),
        title: episode.title.clone(),
        overview: episode.overview.clone(),
        air_date: episode.air_date.clone(),
        air_date_utc: episode.air_date_utc.clone(),
        episode_type: episode.episode_type.clone(),
        finale_type: episode.finale_type.clone(),
        tvdb_id: episode.tvdb_id.clone(),
    }
}

fn map_severity(severity: NotificationSeverityPayload) -> crate::types::NotificationSeverity {
    match severity {
        NotificationSeverityPayload::Info => crate::types::NotificationSeverity::Info,
        NotificationSeverityPayload::Warning => crate::types::NotificationSeverity::Warning,
        NotificationSeverityPayload::Error => crate::types::NotificationSeverity::Error,
    }
}

/// The plugin SDK request a host notification payload is sent as.
fn plugin_notification_request(payload: &NotificationPayload) -> PluginNotificationRequest {
    PluginNotificationRequest {
        schema_version: payload.schema_version,
        event_type: map_event_type(payload.event_type),
        event_id: payload.event_id.clone(),
        occurred_at: payload.occurred_at.clone(),
        correlation_id: payload.correlation_id.clone(),
        actor: payload.actor.as_ref().map(|actor| PluginNotificationActor {
            user_id: actor.user_id.clone(),
        }),
        severity: payload.severity.map(map_severity),
        is_test: payload.is_test,
        summary_title: payload.summary_title.clone(),
        summary_message: payload.summary_message.clone(),
        app: PluginNotificationApp {
            name: payload.app.name.clone(),
            version: payload.app.version.clone(),
        },
        title: payload.title.as_ref().map(|title| PluginNotificationTitle {
            id: title.id.clone(),
            name: title.name.clone(),
            facet: title.facet.clone(),
            year: title.year,
            slug: title.slug.clone(),
            path: title.path.clone(),
            overview: title.overview.clone(),
            sort_title: title.sort_title.clone(),
            background_url: title.background_url.clone(),
            poster_url: title.poster_url.clone(),
            tags: title.tags.clone(),
            aliases: title.aliases.clone(),
            original_language: title.original_language.clone(),
            original_country: title.original_country.clone(),
            release_date: title.release_date.clone(),
            runtime_minutes: title.runtime_minutes,
            studio: title.studio.clone(),
            network: title.network.clone(),
            content_status: title.content_status.clone(),
            external_ids: PluginNotificationExternalIds {
                tmdb_id: title.external_ids.tmdb_id.clone(),
                imdb_id: title.external_ids.imdb_id.clone(),
                tvdb_id: title.external_ids.tvdb_id.clone(),
                anidb_id: title.external_ids.anidb_id.clone(),
                tvmaze_id: title.external_ids.tvmaze_id.clone(),
                anilist_ids: title.external_ids.anilist_ids.clone(),
                mal_ids: title.external_ids.mal_ids.clone(),
                kitsu_ids: title.external_ids.kitsu_ids.clone(),
                by_source: title.external_ids.by_source.clone(),
                by_source_key: title.external_ids.by_source_key.clone(),
            },
        }),
        episode: payload.episode.as_ref().map(map_episode),
        episodes: payload.episodes.iter().map(map_episode).collect(),
        release: payload
            .release
            .as_ref()
            .map(|release| crate::types::PluginNotificationRelease {
                source_title: release.source_title.clone(),
                source_hint: release.source_hint.clone(),
                quality: release.quality.clone(),
                provider: release.provider.clone(),
                language: release.language.clone(),
                release_group: release.release_group.clone(),
                protocol: release.protocol.clone(),
                indexer: release.indexer.clone(),
                languages: release.languages.clone(),
                custom_scores: release.custom_scores.clone(),
            }),
        download: payload
            .download
            .as_ref()
            .map(|download| PluginNotificationDownload {
                download_id: download.download_id.clone(),
                client_id: download.client_id.clone(),
                client_name: download.client_name.clone(),
                client_type: download.client_type.clone(),
                title: download.title.clone(),
                status: download.status.clone(),
                status_message: download.status_message.clone(),
                size_bytes: download.size_bytes,
                progress_percent: download.progress_percent,
                output_path: download.output_path.clone(),
            }),
        import: payload
            .import
            .as_ref()
            .map(|import| PluginNotificationImport {
                import_id: import.import_id.clone(),
                source_system: import.source_system.clone(),
                source_ref: import.source_ref.clone(),
                source_title: import.source_title.clone(),
                source_path: import.source_path.clone(),
                dest_path: import.dest_path.clone(),
                imported_count: import.imported_count,
                status: import.status.clone(),
                skipped_count: import.skipped_count,
                rejected_count: import.rejected_count,
                upgrade: import.upgrade,
                deleted_paths: import.deleted_paths.clone(),
                replaced_paths: import.replaced_paths.clone(),
            }),
        health: payload
            .health
            .as_ref()
            .map(|health| PluginNotificationHealth {
                status: health.status.clone(),
                message: health.message.clone(),
                severity: health.severity.clone(),
                code: health.code.clone(),
                details: health.details.clone(),
            }),
        file: payload.file.as_ref().map(|file| PluginNotificationFile {
            primary_path: file.primary_path.clone(),
            media_updates: file
                .media_updates
                .iter()
                .map(|update| PluginNotificationMediaUpdate {
                    path: update.path.clone(),
                    update_type: match update.update_type {
                        NotificationMediaUpdateTypePayload::Created => {
                            crate::types::NotificationMediaUpdateType::Created
                        }
                        NotificationMediaUpdateTypePayload::Modified => {
                            crate::types::NotificationMediaUpdateType::Modified
                        }
                        NotificationMediaUpdateTypePayload::Deleted => {
                            crate::types::NotificationMediaUpdateType::Deleted
                        }
                    },
                })
                .collect(),
        }),
        media_files: payload
            .media_files
            .iter()
            .map(|media_file| PluginNotificationMediaFile {
                id: media_file.id.clone(),
                path: media_file.path.clone(),
                previous_path: media_file.previous_path.clone(),
                recycle_bin_path: media_file.recycle_bin_path.clone(),
                size_bytes: media_file.size_bytes,
                quality: media_file.quality.clone(),
                release_group: media_file.release_group.clone(),
                scene_name: media_file.scene_name.clone(),
                audio_languages: media_file.audio_languages.clone(),
                subtitle_languages: media_file.subtitle_languages.clone(),
                video_codec: media_file.video_codec.clone(),
                audio_codec: media_file.audio_codec.clone(),
                audio_channels: media_file.audio_channels.clone(),
                video_width: media_file.video_width,
                video_height: media_file.video_height,
                video_bit_depth: media_file.video_bit_depth,
                video_hdr_format: media_file.video_hdr_format.clone(),
                video_frame_rate: media_file.video_frame_rate.clone(),
                container_format: media_file.container_format.clone(),
                edition: media_file.edition.clone(),
            })
            .collect(),
        application_update: payload.application_update.as_ref().map(|update| {
            PluginNotificationApplicationUpdate {
                current_version: update.current_version.clone(),
                target_version: update.target_version.clone(),
                status: update.status.clone(),
                summary: update.summary.clone(),
            }
        }),
        manual_interaction: payload.manual_interaction.as_ref().map(|manual| {
            PluginNotificationManualInteraction {
                kind: manual.kind.clone(),
                reason: manual.reason.clone(),
                link: manual.link.clone(),
            }
        }),
        media_request: payload.media_request.as_ref().map(|request| {
            PluginNotificationMediaRequest {
                request_id: request.request_id.clone(),
                library_id: request.library_id.clone(),
                status: request.status.clone(),
                facet: request.facet.clone(),
                requested_quality_profile_id: request.requested_quality_profile_id.clone(),
                requested_quality_profile_name: request.requested_quality_profile_name.clone(),
                requested_monitor_type: request.requested_monitor_type.clone(),
                approved_quality_profile_id: request.approved_quality_profile_id.clone(),
                approved_quality_profile_name: request.approved_quality_profile_name.clone(),
                created_title_id: request.created_title_id.clone(),
            }
        }),
        title_move: payload
            .title_move
            .as_ref()
            .map(|title_move| PluginNotificationTitleMove {
                operation_id: title_move.operation_id.clone(),
                operation_type: title_move.operation_type.clone(),
                mode: title_move.mode.clone(),
                source_library_id: title_move.source_library_id.clone(),
                source_library_name: title_move.source_library_name.clone(),
                destination_library_id: title_move.destination_library_id.clone(),
                destination_library_name: title_move.destination_library_name.clone(),
                source_path: title_move.source_path.clone(),
                destination_path: title_move.destination_path.clone(),
                completed_with_warnings: title_move.completed_with_warnings,
                detail: title_move.detail.clone(),
            }),
        quality_profile_name: payload.quality_profile_name.clone(),
    }
}

fn map_event_type(event_type: DomainNotificationEventType) -> NotificationEventType {
    match event_type {
        DomainNotificationEventType::Grab => NotificationEventType::Grab,
        DomainNotificationEventType::Download => NotificationEventType::Download,
        DomainNotificationEventType::Upgrade => NotificationEventType::Upgrade,
        DomainNotificationEventType::ImportComplete => NotificationEventType::ImportComplete,
        DomainNotificationEventType::ImportRejected => NotificationEventType::ImportRejected,
        DomainNotificationEventType::Rename => NotificationEventType::Rename,
        DomainNotificationEventType::TitleAdded => NotificationEventType::TitleAdded,
        DomainNotificationEventType::TitleDeleted => NotificationEventType::TitleDeleted,
        DomainNotificationEventType::FileDeleted => NotificationEventType::FileDeleted,
        DomainNotificationEventType::FileDeletedForUpgrade => {
            NotificationEventType::FileDeletedForUpgrade
        }
        DomainNotificationEventType::FileRestored => NotificationEventType::FileRestored,
        DomainNotificationEventType::PostProcessingCompleted => {
            NotificationEventType::PostProcessingCompleted
        }
        DomainNotificationEventType::SubtitleDownloaded => {
            NotificationEventType::SubtitleDownloaded
        }
        DomainNotificationEventType::SubtitleSearchFailed => {
            NotificationEventType::SubtitleSearchFailed
        }
        DomainNotificationEventType::MediaRequestSubmitted => {
            NotificationEventType::MediaRequestSubmitted
        }
        DomainNotificationEventType::MediaRequestApproved => {
            NotificationEventType::MediaRequestApproved
        }
        DomainNotificationEventType::MediaRequestRejected => {
            NotificationEventType::MediaRequestRejected
        }
        DomainNotificationEventType::MediaRequestCanceled => {
            NotificationEventType::MediaRequestCanceled
        }
        DomainNotificationEventType::HealthIssue => NotificationEventType::HealthIssue,
        DomainNotificationEventType::HealthRestored => NotificationEventType::HealthRestored,
        DomainNotificationEventType::ApplicationUpdate => NotificationEventType::ApplicationUpdate,
        DomainNotificationEventType::ManualInteractionRequired => {
            NotificationEventType::ManualInteractionRequired
        }
        DomainNotificationEventType::TitleMoved => NotificationEventType::TitleMoved,
        DomainNotificationEventType::ListTitleAdded => NotificationEventType::ListTitleAdded,
        DomainNotificationEventType::ListRequestSubmitted => {
            NotificationEventType::ListRequestSubmitted
        }
        DomainNotificationEventType::ListItemHeld => NotificationEventType::ListItemHeld,
        DomainNotificationEventType::ListTitleLeft => NotificationEventType::ListTitleLeft,
        DomainNotificationEventType::ListSyncFailed => NotificationEventType::ListSyncFailed,
        DomainNotificationEventType::ListUnfollowed => NotificationEventType::ListUnfollowed,
        DomainNotificationEventType::LifecycleRuleNotified => {
            NotificationEventType::LifecycleRuleNotified
        }
        DomainNotificationEventType::Test => NotificationEventType::Test,
    }
}

/// A notification plugin's failure, keeping the reason it named so a client
/// can say why in its own language.
fn notification_plugin_failure(error: &PluginError, export: &str) -> AppError {
    AppError::plugin_failed(error, &format!("notification {export} failed"))
}

#[cfg(test)]
mod plugin_failure_tests {
    use super::*;
    use scryer_plugin_sdk::PluginErrorCode;

    #[test]
    fn a_failed_send_names_the_plugin_reason_and_keeps_its_sentence() {
        let error = notification_plugin_failure(
            &PluginError {
                code: PluginErrorCode::from("invalid_api_key"),
                public_message: "the service rejected the token".to_string(),
                debug_message: Some("token=example-secret".to_string()),
                retry_after_seconds: None,
                details: None,
            },
            EXPORT_NOTIFICATION_SEND,
        );
        let failure = error.plugin_failure().expect("a typed plugin failure");
        assert_eq!(failure.reason.as_str(), "PLUGIN_INVALID_API_KEY");
        assert_eq!(
            failure.detail.as_deref(),
            Some("the service rejected the token")
        );
        assert_eq!(
            error.to_string(),
            format!(
                "notification {EXPORT_NOTIFICATION_SEND} failed: plugin error invalid_api_key: \
                 the service rejected the token"
            )
        );
        assert!(!error.to_string().contains("example-secret"));
    }
}

#[cfg(test)]
mod component_routing_tests {
    use super::*;
    use crate::held_guest_tests::{FAULT, GuestReply, GuestWorld, HeldPart, HeldStep, guest};
    use crate::process_host::ProcessHost;
    use crate::wasmtime_host::host_services::HostServices;
    use crate::wasmtime_host::notification_component_host::tests::{
        echo_listener, loopback_permission, notification_descriptor, socket_fixture_component,
    };
    use scryer_application::{NotificationAppPayload, NotificationPayload};
    use scryer_plugin_sdk::command::PluginCommandResponse;

    /// The channel a component notifier is built from, wired exactly as the
    /// loader wires it: one `SocketHost` reaching the `HostServices` service
    /// arms.
    fn component_channel(
        descriptor: &PluginDescriptor,
        port: u16,
    ) -> (WasmNotificationClient, SocketHost) {
        let socket_host = SocketHost::from_descriptor(descriptor, None);
        let host_services = HostServices::for_notification(
            descriptor.id.clone(),
            std::collections::BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            NOTIFICATION_PLUGIN_TIMEOUT,
            None,
            None,
            socket_host.clone(),
            ProcessHost::disabled(),
        );
        let spec = PluginInstanceSpec {
            wasm: std::sync::Arc::new(socket_fixture_component(descriptor, port)),
            preopens: Vec::new(),
            timeout: NOTIFICATION_PLUGIN_TIMEOUT,
            memory_max_bytes: None,
            host_services,
        };
        (
            WasmNotificationClient::new_component(
                spec,
                descriptor.clone(),
                "Fixture Channel".to_string(),
                Some(socket_host.clone()),
            ),
            socket_host,
        )
    }

    fn test_payload() -> NotificationPayload {
        NotificationPayload {
            schema_version: 1,
            event_type: scryer_domain::NotificationEventType::Test,
            event_id: None,
            occurred_at: None,
            correlation_id: None,
            actor: None,
            severity: None,
            is_test: true,
            summary_title: "fixture".to_string(),
            summary_message: "fixture".to_string(),
            app: NotificationAppPayload {
                name: "scryer".to_string(),
                version: "0.0.0".to_string(),
            },
            title: None,
            episode: None,
            episodes: Vec::new(),
            release: None,
            download: None,
            import: None,
            health: None,
            file: None,
            media_files: Vec::new(),
            application_update: None,
            manual_interaction: None,
            media_request: None,
            title_move: None,
            quality_profile_name: None,
        }
    }

    /// A component channel answers a real `NotificationClient` trait call
    /// through the component host, and the socket authority the loader gave it
    /// reaches the guest.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_component_channel_sends_through_the_component_host() {
        let (port, listener) = echo_listener();
        let descriptor = notification_descriptor(vec![loopback_permission(port)]);
        let (client, _socket_host) = component_channel(&descriptor, port);

        client
            .send_notification(&test_payload())
            .await
            .expect("the component channel must complete a send");
        listener.join().ok();
    }

    /// The per-send socket teardown: the channel's handle table is empty once
    /// the send returns, even though the guest never closed its socket.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_component_send_releases_the_channels_sockets() {
        let (port, listener) = echo_listener();
        let descriptor = notification_descriptor(vec![loopback_permission(port)]);
        let (client, socket_host) = component_channel(&descriptor, port);

        client
            .send_notification(&test_payload())
            .await
            .expect("the component channel must complete a send");
        listener.join().ok();

        assert_eq!(
            socket_host.open_socket_count(),
            0,
            "a completed send must leave no socket open on the channel",
        );
    }

    /// A channel over a guest that runs `steps` in every operation, and answers
    /// `failed` when the host refuses one.
    fn held_channel(
        world: GuestWorld,
        steps: &[HeldStep<'_>],
        failed: PluginNotificationCommandResult,
    ) -> WasmNotificationClient {
        let mut descriptor = notification_descriptor(Vec::new());
        let crate::types::ProviderDescriptor::Notification(channel) = &mut descriptor.provider
        else {
            panic!("the fixture is a notification channel");
        };
        channel.capabilities.host_held_payload = !steps.is_empty();
        let encode = |result| {
            serde_json::to_string(&PluginCommandResponse::new(
                PluginCommandResult::Notification(result),
            ))
            .expect("the reply serializes")
        };
        let sent = encode(PluginNotificationCommandResult::Send(PluginResult::Ok(
            serde_json::from_value(serde_json::json!({ "success": true })).expect("a reply"),
        )));
        let wasm = guest(
            world,
            &descriptor,
            steps,
            GuestReply::whole(&sent),
            &encode(failed),
        );
        let host_services = HostServices::for_notification(
            descriptor.id.clone(),
            std::collections::BTreeMap::new(),
            vec!["127.0.0.1".to_string()],
            scryer_outbound_http::PluginEgressPolicy::default(),
            NOTIFICATION_PLUGIN_TIMEOUT,
            None,
            None,
            SocketHost::from_descriptor(&descriptor, None),
            ProcessHost::disabled(),
        );
        WasmNotificationClient::new_component(
            PluginInstanceSpec {
                wasm: std::sync::Arc::new(wasm),
                preopens: Vec::new(),
                timeout: NOTIFICATION_PLUGIN_TIMEOUT,
                memory_max_bytes: None,
                host_services,
            },
            descriptor,
            "Fixture Channel".to_string(),
            None,
        )
    }

    fn refused() -> PluginError {
        PluginError {
            code: scryer_plugin_sdk::PluginErrorCode::Permanent,
            public_message: format!("refused {FAULT}"),
            debug_message: None,
            retry_after_seconds: None,
            details: None,
        }
    }

    /// The picture is payload 0: it goes from one server to the other without
    /// entering the guest.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_channel_can_send_a_picture_on_from_the_host() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(
                wiremock::ResponseTemplate::new(200).set_body_bytes(b"picture".as_slice()),
            )
            .expect(1)
            .mount(&server)
            .await;
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .and(wiremock::matchers::body_bytes(b"<picture>".as_slice()))
            .respond_with(wiremock::ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        let url = format!("{}/poster.jpg", server.uri());
        let client = held_channel(
            GuestWorld::Notification,
            &[
                HeldStep::Http {
                    url: &url,
                    body: &[],
                    max_response_bytes: None,
                },
                HeldStep::Http {
                    url: &url,
                    body: &[
                        HeldPart::Bytes(b"<"),
                        HeldPart::Payload(0),
                        HeldPart::Bytes(b">"),
                    ],
                    max_response_bytes: None,
                },
            ],
            PluginNotificationCommandResult::Send(PluginResult::Err(refused())),
        );

        client
            .send_notification(&test_payload())
            .await
            .expect("the channel sends");
        server.verify().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_channel_action_holds_no_payload() {
        let client = held_channel(
            GuestWorld::Notification,
            &[HeldStep::Create],
            PluginNotificationCommandResult::Action(PluginResult::Err(refused())),
        );
        let error = client
            .notification_action("list-rooms", BTreeMap::new())
            .await
            .expect_err("the interface must not be available");
        assert!(error.to_string().contains("refused aa"), "{error}");
    }

    /// Both revisions of the world without the import: 1.0, and an artifact of
    /// 1.1 that has no use for it.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_channel_without_held_payloads_sends_as_before() {
        for world in [GuestWorld::NotificationV1_0, GuestWorld::Notification] {
            held_channel(
                world,
                &[],
                PluginNotificationCommandResult::Send(PluginResult::Err(refused())),
            )
            .send_notification(&test_payload())
            .await
            .expect("the channel sends");
        }
    }
}

#[cfg(test)]
mod request_mapping_tests {
    use super::*;
    use scryer_application::{
        NotificationAppPayload, NotificationExternalIdsPayload, NotificationFilePayload,
        NotificationMediaUpdatePayload, NotificationTitleMovePayload, NotificationTitlePayload,
    };

    fn payload(event_type: DomainNotificationEventType) -> NotificationPayload {
        NotificationPayload {
            schema_version: 1,
            event_type,
            event_id: None,
            occurred_at: None,
            correlation_id: None,
            actor: None,
            severity: None,
            is_test: false,
            summary_title: "fixture".to_string(),
            summary_message: "fixture".to_string(),
            app: NotificationAppPayload {
                name: "scryer".to_string(),
                version: "0.0.0".to_string(),
            },
            title: None,
            episode: None,
            episodes: Vec::new(),
            release: None,
            download: None,
            import: None,
            health: None,
            file: None,
            media_files: Vec::new(),
            application_update: None,
            manual_interaction: None,
            media_request: None,
            title_move: None,
            quality_profile_name: None,
        }
    }

    #[test]
    fn title_moved_notification_carries_move_and_file_paths_to_the_plugin() {
        let mut payload = payload(DomainNotificationEventType::TitleMoved);
        payload.file = Some(NotificationFilePayload {
            primary_path: Some("/root-b/Example Film (2020)/film.mkv".to_string()),
            media_updates: vec![
                NotificationMediaUpdatePayload {
                    path: "/root-a/Example Film (2020)/film.mkv".to_string(),
                    update_type: NotificationMediaUpdateTypePayload::Deleted,
                },
                NotificationMediaUpdatePayload {
                    path: "/root-b/Example Film (2020)/film.mkv".to_string(),
                    update_type: NotificationMediaUpdateTypePayload::Created,
                },
            ],
        });
        payload.title_move = Some(NotificationTitleMovePayload {
            operation_id: Some("operation-1".to_string()),
            operation_type: Some("cross_library_transfer".to_string()),
            mode: Some("move_with_scryer".to_string()),
            source_library_id: Some("library-a".to_string()),
            source_library_name: Some("Library A".to_string()),
            destination_library_id: Some("library-b".to_string()),
            destination_library_name: Some("Library B".to_string()),
            source_path: Some("/root-a/Example Film (2020)".to_string()),
            destination_path: Some("/root-b/Example Film (2020)".to_string()),
            completed_with_warnings: true,
            detail: Some("kept both copies".to_string()),
        });

        let request = plugin_notification_request(&payload);
        let json = serde_json::to_value(&request).expect("request serializes");

        assert_eq!(json["event_type"], "title_moved");
        assert_eq!(json["title_move"]["source_library_name"], "Library A");
        assert_eq!(json["title_move"]["destination_library_name"], "Library B");
        assert_eq!(
            json["title_move"]["destination_path"],
            "/root-b/Example Film (2020)"
        );
        assert_eq!(json["title_move"]["completed_with_warnings"], true);
        assert_eq!(
            json["file"]["media_updates"],
            serde_json::json!([
                {"path": "/root-a/Example Film (2020)/film.mkv", "update_type": "deleted"},
                {"path": "/root-b/Example Film (2020)/film.mkv", "update_type": "created"},
            ])
        );
    }

    #[test]
    fn notification_without_move_omits_the_move_object() {
        let request =
            plugin_notification_request(&payload(DomainNotificationEventType::TitleDeleted));
        let json = serde_json::to_value(&request).expect("request serializes");
        assert_eq!(json["event_type"], "title_deleted");
        assert!(json.get("title_move").is_none());
    }

    #[test]
    fn title_metadata_reaches_the_plugin_payload() {
        let mut payload = payload(DomainNotificationEventType::ImportComplete);
        payload.title = Some(NotificationTitlePayload {
            id: Some("title-1".to_string()),
            name: "Example".to_string(),
            facet: "movie".to_string(),
            year: Some(2024),
            slug: None,
            path: None,
            overview: None,
            sort_title: None,
            poster_url: None,
            background_url: None,
            tags: Vec::new(),
            aliases: Vec::new(),
            original_language: None,
            original_country: None,
            release_date: Some("2024-01-02".to_string()),
            runtime_minutes: Some(95),
            studio: Some("Studio".to_string()),
            network: None,
            content_status: Some("Ended".to_string()),
            external_ids: NotificationExternalIdsPayload::default(),
        });

        let request = plugin_notification_request(&payload);
        let json = serde_json::to_value(&request).expect("request serializes");
        assert_eq!(json["title"]["release_date"], "2024-01-02");
        assert_eq!(json["title"]["runtime_minutes"], 95);
        assert_eq!(json["title"]["studio"], "Studio");
        assert_eq!(json["title"]["content_status"], "Ended");
        assert!(json["title"].get("network").is_none());
    }
}
