#![cfg_attr(not(feature = "resolvers"), allow(unused))]

#[cfg(feature = "resolvers")]
mod resolve;
/// Stands in for the resolvers in the export.
#[cfg(not(feature = "resolvers"))]
mod resolve {}
mod indexer_clients;
mod mutation;
mod network_shares;
mod optical;
mod optical_imports;
mod optical_menus;
mod optical_read_cause;
mod optical_read_evidence;
mod single_sign_on;
mod transcode_executors;
mod transcode_jobs;
mod transcode_profiles;
mod transcode_records;
mod transcode_worker_capabilities;
mod transcode_worker_schedules;
mod transcode_workers;
mod weaver_links;

use chrono::{DateTime, Utc};
use graphql_turbo::{Context, ID, Object, Result as GqlResult};
pub use resolve::*;

use scryer_interface_media::types::*;

pub use indexer_clients::{IndexerClientMutations, IndexerClientQueries};
pub use mutation::SettingsMutations;
pub use network_shares::{NetworkShareMutations, NetworkShareQueries};
pub use optical::{OpticalMutations, OpticalQueries};

pub use optical_menus::{OPTICAL_IMPORTS_PATH, optical_preview_file_path};
pub use single_sign_on::{SingleSignOnMutations, SingleSignOnQueries};
pub use transcode_executors::{TranscodeExecutorMutations, TranscodeExecutorQueries};
pub use transcode_jobs::{TranscodeJobMutations, TranscodeJobQueries};
pub use transcode_profiles::{TranscodeProfileMutations, TranscodeProfileQueries};
pub use transcode_workers::{TranscodeWorkerMutations, TranscodeWorkerQueries};
pub use weaver_links::{WeaverLinkMutations, WeaverLinkQueries};

#[derive(Default)]
pub struct SettingsQueries;

fn parse_required_datetime(value: &str, field: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .unwrap_or_else(|error| panic!("invalid {field} timestamp: {error}"))
}

fn parse_optional_datetime(value: Option<String>, field: &str) -> Option<DateTime<Utc>> {
    value.map(|value| parse_required_datetime(&value, field))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_palettes_round_trip() {
        for palette in [
            UiPaletteValue::Classic,
            UiPaletteValue::ScryerDefault,
            UiPaletteValue::Slate,
            UiPaletteValue::Ocean,
            UiPaletteValue::Forest,
            UiPaletteValue::Plum,
            UiPaletteValue::Ember,
            UiPaletteValue::Graphite,
            UiPaletteValue::Papyrus,
            UiPaletteValue::Terminal,
            UiPaletteValue::Arctic,
            UiPaletteValue::HighContrast,
            UiPaletteValue::Dune,
            UiPaletteValue::Sequoia,
            UiPaletteValue::Dusk,
            UiPaletteValue::Lagoon,
            UiPaletteValue::Psychosis,
            UiPaletteValue::Neon,
            UiPaletteValue::Reactor,
            UiPaletteValue::Acid,
            UiPaletteValue::Synthwave,
        ] {
            let app = to_app_ui_palette(palette);
            assert!(from_ui_palette(app) == palette);
            assert_eq!(
                scryer_application::UiPalette::parse(app.as_str()),
                Some(app)
            );
        }
        assert_eq!(scryer_application::UiPalette::parse("CUSTOM"), None);
    }

    #[test]
    fn ui_styles_round_trip() {
        for style in [
            UiStyleValue::Standard,
            UiStyleValue::Square,
            UiStyleValue::Glass,
        ] {
            let app = to_app_ui_style(style);
            assert!(from_ui_style(app) == style);
            assert_eq!(scryer_application::UiStyle::parse(app.as_str()), Some(app));
        }
        assert_eq!(scryer_application::UiStyle::parse("ROUND"), None);
    }

    #[test]
    fn ui_theme_values_round_trip() {
        for theme in [
            UiThemeValue::Light,
            UiThemeValue::Dark,
            UiThemeValue::System,
        ] {
            assert!(from_ui_theme(to_app_ui_theme(theme)) == theme);
        }
    }

    #[test]
    fn external_auth_runtime_settings_maps_clean_connections() {
        let payload = from_external_auth_runtime_settings(
            scryer_application::ExternalAuthRuntimeSettings {
                login_providers: vec![scryer_domain::ExternalAccountProvider::Jellyfin],
                linking_providers: vec![scryer_domain::ExternalAccountProvider::Plex],
                connections: vec![
                    scryer_application::ExternalAuthRuntimeConnection {
                        id: "jellyfin-main".to_string(),
                        provider: scryer_domain::ExternalAccountProvider::Jellyfin,
                        display_name: "Main Jellyfin".to_string(),
                        login_enabled: true,
                        linking_enabled: false,
                        emby_connect_enabled: false,
                    },
                    scryer_application::ExternalAuthRuntimeConnection {
                        id: "plex-main".to_string(),
                        provider: scryer_domain::ExternalAccountProvider::Plex,
                        display_name: "Main Plex".to_string(),
                        login_enabled: false,
                        linking_enabled: true,
                        emby_connect_enabled: false,
                    },
                ],
            },
            true,
        );

        assert!(matches!(
            payload.login_providers.as_slice(),
            [ExternalAccountProviderValue::Jellyfin]
        ));
        assert!(matches!(
            payload.linking_providers.as_slice(),
            [ExternalAccountProviderValue::Plex]
        ));
        assert_eq!(payload.connections.len(), 2);
        assert_eq!(payload.connections[0].id, "jellyfin-main");
        assert!(matches!(
            payload.connections[0].provider,
            ExternalAccountProviderValue::Jellyfin
        ));
        assert_eq!(payload.connections[0].display_name, "Main Jellyfin");
        assert!(payload.connections[0].login_enabled);
        assert!(!payload.connections[0].linking_enabled);
    }

    #[test]
    fn external_auth_runtime_settings_hides_login_when_form_login_disabled() {
        let payload = from_external_auth_runtime_settings(
            scryer_application::ExternalAuthRuntimeSettings {
                login_providers: vec![scryer_domain::ExternalAccountProvider::Jellyfin],
                linking_providers: vec![scryer_domain::ExternalAccountProvider::Plex],
                connections: vec![scryer_application::ExternalAuthRuntimeConnection {
                    id: "jellyfin-main".to_string(),
                    provider: scryer_domain::ExternalAccountProvider::Jellyfin,
                    display_name: "Main Jellyfin".to_string(),
                    login_enabled: true,
                    linking_enabled: true,
                    emby_connect_enabled: false,
                }],
            },
            false,
        );

        assert!(payload.login_providers.is_empty());
        assert!(matches!(
            payload.linking_providers.as_slice(),
            [ExternalAccountProviderValue::Plex]
        ));
        assert_eq!(payload.connections.len(), 1);
        assert!(!payload.connections[0].login_enabled);
        assert!(payload.connections[0].linking_enabled);
    }
}

/// Counts cross a `u64` application boundary and a signed GraphQL one. Nothing
/// here can plausibly exceed `i32::MAX`, and saturating beats wrapping a title
/// count into a negative number on the one pathological catalog that could.
fn title_tag_count(value: u64) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#[allow(clippy::too_many_arguments)]
#[Object]
impl SettingsQueries {
    /// Returns the current subtitle settings available to the authenticated actor.
    async fn subtitle_settings(&self, ctx: &Context<'_>) -> GqlResult<SubtitleSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_subtitle_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_subtitle_settings(settings))
    }

    /// The installed plugins that make text subtitles from image subtitles.
    async fn subtitle_ocr_generators(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<SubtitleOcrGeneratorPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let generators = app
            .list_subtitle_ocr_generators(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(generators
            .into_iter()
            .map(SubtitleOcrGeneratorPayload::from_app)
            .collect())
    }

    /// Returns acquisition thresholds and polling settings for the authenticated actor.
    async fn acquisition_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<AcquisitionSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_acquisition_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        let movie_availability = app
            .get_movie_availability_facet_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_acquisition_settings(settings, movie_availability))
    }

    /// Returns system settings, effective image-cache limits, and trusted plugin certificates.
    async fn general_settings(&self, ctx: &Context<'_>) -> GqlResult<GeneralSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_general_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_general_settings(settings))
    }

    /// Returns the recycle-bin settings and the bin locations they resolve to.
    async fn recycle_bin_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<RecycleBinSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_recycle_bin_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_recycle_bin_settings(settings))
    }

    /// Returns the verification depth applied to download-client completed-download copies and to location operations (library moves, root changes, consolidations).
    async fn verification_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<VerificationSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_verification_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_verification_settings(settings))
    }

    /// Returns whether the scheduled plugin catalog refresh installs official patch updates automatically.
    async fn plugin_auto_update_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<PluginAutoUpdateSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_plugin_auto_update_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_plugin_auto_update_settings(settings))
    }

    /// Returns auto-backup scheduling metadata without exposing the backup key.
    async fn auto_backup_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<AutoBackupSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_auto_backup_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_auto_backup_settings(settings))
    }

    /// Returns configured, default, and effective backup paths.
    async fn backup_settings(&self, ctx: &Context<'_>) -> GqlResult<BackupSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app
            .get_backup_settings(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(from_backup_settings(settings))
    }

    /// Returns the current UI settings for the authenticated actor.
    async fn my_ui_settings(&self, ctx: &Context<'_>) -> GqlResult<UiSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let settings = app.get_my_ui_settings(&actor).await.map_err(to_gql_error)?;
        Ok(from_ui_settings(settings))
    }

    /// Returns the authenticated user's saved filters, ordered by name. Every saved filter applies on every page that filters titles.
    async fn my_saved_filters(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Only the filters saved on this page; omitted returns every saved filter."
        )]
        scope: Option<SavedFilterScopeValue>,
    ) -> GqlResult<Vec<SavedFilterPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let filters = app
            .list_my_saved_filters(&actor, scope.map(to_app_saved_filter_scope))
            .await
            .map_err(to_gql_error)?;
        Ok(filters.into_iter().map(from_saved_filter).collect())
    }

    /// Returns saved security settings together with effective and environment-overridden login state.
    async fn security_settings(&self, ctx: &Context<'_>) -> GqlResult<SecuritySettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let settings = app
            .get_security_settings(&actor)
            .await
            .map_err(to_gql_error)?;

        Ok(from_security_settings(settings, &auth_runtime.snapshot()))
    }

    /// Lists managed and administrator-created OAuth applications.
    async fn oauth_client_registrations(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<OAuthClientRegistrationPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_oauth_client_registrations(&actor)
            .await
            .map(|clients| {
                clients
                    .into_iter()
                    .map(from_oauth_client_registration)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Resolves the display name for an OAuth authorization request after validating its callback URL.
    async fn oauth_authorization_client(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "OAuth client identifier from the authorization request.")]
        client_id: String,
        #[graphql(desc = "Redirect URI from the authorization request.")] redirect_uri: String,
        #[graphql(desc = "Requested OAuth scopes, validated and canonicalized before display.")]
        scope: Option<String>,
    ) -> GqlResult<OAuthAuthorizationClientPayload> {
        let app = app_from_ctx(ctx)?;
        let form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        let client = app
            .validate_oauth_redirect_uri(&client_id, &redirect_uri)
            .await
            .map_err(to_gql_error)?;
        let scope = app
            .effective_oauth_authorization_scope(
                &client_id,
                &redirect_uri,
                scope.as_deref(),
                form_login_enabled,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(OAuthAuthorizationClientPayload {
            client_id: client.client_id,
            display_name: client.name,
            scope,
        })
    }

    /// Returns effective external-auth providers and connections, hiding login capability when form login is disabled.
    async fn external_auth_runtime_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<ExternalAuthRuntimeSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let effective_form_login_enabled = auth_runtime_from_ctx(ctx)
            .snapshot()
            .effective_form_login_enabled;
        app.get_external_auth_runtime_settings()
            .await
            .map(|settings| {
                from_external_auth_runtime_settings(settings, effective_form_login_enabled)
            })
            .map_err(to_gql_error)
    }

    /// Lists media-server connections, optionally restricted to one provider.
    async fn media_server_connections(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Optional provider filter; omit or pass null to list every connection.")]
        provider: Option<MediaServerProviderValue>,
    ) -> GqlResult<Vec<MediaServerConnectionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let connections = app
            .list_media_server_connections(
                &actor,
                provider.map(MediaServerProviderValue::into_domain),
            )
            .await
            .map_err(to_gql_error)?;
        // A store that cannot read the sweep state answers with none, so
        // `watchSignalSync` is null rather than the whole listing failing.
        let mut states = app
            .list_media_server_signal_sync_states(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(|status| (status.state.connection_id.clone(), status))
            .collect::<std::collections::HashMap<_, _>>();
        Ok(connections
            .into_iter()
            .map(|connection| {
                let state = states.remove(&connection.id);
                let mut payload = from_media_server_connection(connection);
                payload.watch_signal_sync = state.map(from_media_server_signal_sync_state);
                payload
            })
            .collect())
    }

    /// Lists users from the media-server connection identified by `connection_id`.
    async fn jellyfin_server_users(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the Jellyfin media-server connection to query.")] connection_id: ID,
        #[graphql(desc = "Optional user-name search; omit or pass null for no text filter.")]
        search: Option<String>,
    ) -> GqlResult<Vec<JellyfinServerUserPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_jellyfin_server_users(&actor, connection_id.as_ref(), search.as_deref())
            .await
            .map(|users| users.into_iter().map(from_jellyfin_server_user).collect())
            .map_err(to_gql_error)
    }

    /// Lists the accounts a Jellyfin or Emby connection's server knows, read
    /// with the connection's stored API key, so a user linking theirs can pick
    /// it instead of typing it. Requires the permission that manages
    /// media-server connections. Picking an account proves nothing; linking
    /// still signs in as it.
    async fn media_server_connection_accounts(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the Jellyfin or Emby media-server connection to list.")]
        connection_id: ID,
    ) -> GqlResult<Vec<MediaServerConnectionAccountPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let include_linked = ctx.look_ahead().field("linked").exists();
        app.list_media_server_connection_accounts(&actor, connection_id.as_ref(), include_linked)
            .await
            .map(|accounts| {
                accounts
                    .into_iter()
                    .map(from_media_server_connection_account)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Lists grouped media-server users, optionally filtered by search text.
    async fn media_server_users(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Optional user search; omit or pass null to return all groups.")]
        search: Option<String>,
    ) -> GqlResult<Vec<MediaServerUserGroupPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_media_server_users(&actor, search.as_deref())
            .await
            .map(|groups| {
                groups
                    .into_iter()
                    .map(from_media_server_user_group)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Devices paired with this instance, newest first. Only the screen of the app that runs this instance may ask.
    async fn paired_devices(&self, ctx: &Context<'_>) -> GqlResult<Vec<PairedDevicePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_paired_devices(&actor)
            .await
            .map(|devices| {
                devices
                    .into_iter()
                    .map(PairedDevicePayload::from_application)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Returns effective authentication and MFA requirements after runtime overrides are applied.
    async fn auth_runtime_state(&self, ctx: &Context<'_>) -> GqlResult<AuthRuntimeStatePayload> {
        let app = app_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        let security_settings = app.security_settings().await.map_err(to_gql_error)?;
        let setup = app
            .initial_authentication_state()
            .await
            .map_err(to_gql_error)?;
        let mut payload = from_auth_runtime_state(
            &auth_runtime.snapshot(),
            security_settings,
            default_persist_session_from_ctx(ctx),
        );
        payload.initial_authentication_stage = setup.as_ref().map(|state| state.stage().to_owned());
        payload.pairs_devices = auth_runtime.pairs_devices();
        payload.device_session = actor_from_ctx(ctx).is_ok_and(|actor| {
            actor.caller().authentication == scryer_domain::CallerAuthentication::DeviceSession
        });
        let choice_pending = matches!(
            setup,
            Some(scryer_application::initial_auth::SetupState::Choice)
        );
        payload.initial_authentication_code_required =
            choice_pending && auth_runtime.initial_authentication.code_required();
        if choice_pending {
            let bind = app.public_url_runtime().addressing().bind.clone();
            payload.bind_editable = bind.editable();
            payload.bind_pinned_by = bind.pinned_by.map(BindPinValue::from_application);
        }
        Ok(payload)
    }

    /// Lists the authenticated actor's passkey summaries without credential material.
    async fn my_passkeys(&self, ctx: &Context<'_>) -> GqlResult<Vec<PasskeySummaryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let auth_runtime = auth_runtime_from_ctx(ctx);
        app.list_my_passkeys(&actor, auth_runtime.snapshot().effective_form_login_enabled)
            .await
            .map(|passkeys| passkeys.into_iter().map(from_passkey_summary).collect())
            .map_err(to_gql_error)
    }

    /// Returns TOTP status and recovery-code count without exposing the shared secret or codes.
    async fn my_totp(&self, ctx: &Context<'_>) -> GqlResult<TotpStatusPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.totp_status(&actor)
            .await
            .map(from_totp_status)
            .map_err(to_gql_error)
    }

    /// Lists OAuth grants authorized by the authenticated actor without client secrets.
    async fn my_oauth_apps(&self, ctx: &Context<'_>) -> GqlResult<Vec<OAuthConnectedAppPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_oauth_connected_apps(&actor)
            .await
            .map(|apps| apps.into_iter().map(from_oauth_connected_app).collect())
            .map_err(to_gql_error)
    }

    /// Lists the interactive actor's API keys without returning their secrets.
    async fn my_api_keys(&self, ctx: &Context<'_>) -> GqlResult<Vec<ApiKeyPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = api_key_management_actor_from_ctx(ctx)?;
        let owner_username = actor.username.clone();
        app.list_api_keys(&actor)
            .await
            .map(|keys| {
                keys.into_iter()
                    .map(|key| from_api_key(key, &owner_username))
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Whether the interactive actor may create API keys under the active security policy.
    async fn can_create_my_api_keys(&self, ctx: &Context<'_>) -> GqlResult<bool> {
        let app = app_from_ctx(ctx)?;
        let actor = api_key_management_actor_from_ctx(ctx)?;
        app.can_create_api_key(&actor).await.map_err(to_gql_error)
    }

    /// Lists delay profiles with minute-based delays and their media-facet assignments.
    async fn delay_profiles(&self, ctx: &Context<'_>) -> GqlResult<Vec<DelayProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profiles = app.get_delay_profiles(&actor).await.map_err(to_gql_error)?;
        Ok(profiles.into_iter().map(from_delay_profile).collect())
    }

    /// Lists every administrator-defined title tag with the number of titles carrying it.
    ///
    /// Readable by any authenticated caller: the tag picker and the catalog
    /// filter both need the vocabulary, and the vocabulary says nothing about
    /// any particular title.
    async fn title_tag_definitions(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<TitleTagDefinitionPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.title_tag_definitions(&actor)
            .await
            .map(|definitions| {
                definitions
                    .into_iter()
                    .map(from_title_tag_summary)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Returns media settings for the requested content scope.
    async fn media_settings(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Content scope whose media settings should be returned.")]
        scope: ContentScopeValue,
    ) -> GqlResult<MediaSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_media_settings(&actor, scope.into_media_facet())
            .await
            .map(|settings| from_media_settings(scope, settings))
            .map_err(to_gql_error)
    }

    /// Returns the configured movie, series, and anime library paths.
    async fn library_paths(&self, ctx: &Context<'_>) -> GqlResult<LibraryPathsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_library_paths(&actor)
            .await
            .map(from_library_paths_settings)
            .map_err(to_gql_error)
    }

    /// Returns service TLS configuration and related settings.
    async fn service_settings(&self, ctx: &Context<'_>) -> GqlResult<ServiceSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_service_settings(&actor)
            .await
            .map(from_service_settings)
            .map_err(to_gql_error)
    }

    /// Previews saving a public URL, or clearing it, without saving: the
    /// stored form, any refusal, and the effect on passkeys after the next
    /// restart.
    async fn public_url_change_preview(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Proposed public URL; omit it and set reset to preview clearing.")]
        public_url: Option<String>,
        #[graphql(desc = "Preview clearing the saved public URL.")] reset: Option<bool>,
    ) -> GqlResult<PublicUrlChangePreviewPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.preview_public_url_change(&actor, public_url.as_deref(), reset.unwrap_or(false))
            .await
            .map(from_public_url_change_preview)
            .map_err(to_gql_error)
    }

    /// Returns quality profiles and the current global and facet selections.
    async fn quality_profile_settings(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<QualityProfileSettingsPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_quality_profile_settings(&actor)
            .await
            .map(from_quality_profile_settings)
            .map_err(to_gql_error)
    }

    /// Returns download-client routing entries for a content scope.
    async fn download_client_routing(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Content scope whose download-client routing should be returned.")]
        scope: ContentScopeValue,
    ) -> GqlResult<Vec<DownloadClientRoutingEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_download_client_routing(&actor, scope.as_scope_id())
            .await
            .map(|entries| {
                entries
                    .into_iter()
                    .map(from_download_client_routing_entry)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Returns indexer routing entries for a content scope.
    async fn indexer_routing(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Content scope whose indexer routing should be returned.")]
        scope: ContentScopeValue,
    ) -> GqlResult<Vec<IndexerRoutingEntryPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.get_indexer_routing(&actor, scope.as_scope_id())
            .await
            .map(|entries| {
                entries
                    .into_iter()
                    .map(from_indexer_routing_entry)
                    .collect()
            })
            .map_err(to_gql_error)
    }

    /// Lists indexer configurations and current query statistics, optionally filtered by provider type.
    async fn indexers(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Optional provider-type filter; omit or pass null to list every indexer."
        )]
        provider_type: Option<String>,
    ) -> GqlResult<Vec<IndexerConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let configs = app
            .list_indexer_configs(&actor, provider_type)
            .await
            .map_err(to_gql_error)?;
        let stats = app
            .indexer_query_stats(&actor)
            .await
            .map_err(to_gql_error)?;
        let mut payloads = Vec::with_capacity(configs.len());
        for config in configs {
            let config_fields = app.indexer_config_fields_for_config(&config).await;
            payloads.push(from_indexer_config_with_fields(config, &config_fields));
        }
        for payload in &mut payloads {
            if let Some(s) = stats.iter().find(|s| s.indexer_id == payload.id.as_ref()) {
                payload.last_query_at =
                    parse_optional_datetime(s.last_query_at.clone(), "indexer stats last_query_at");
            }
        }
        Ok(payloads)
    }

    /// Lists configured torrent seeding profiles.
    async fn seeding_profiles(&self, ctx: &Context<'_>) -> GqlResult<Vec<SeedingProfilePayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(app
            .list_seeding_profiles(&actor)
            .await
            .map_err(to_gql_error)?
            .into_iter()
            .map(from_seeding_profile)
            .collect())
    }

    /// Returns the seeding profile applied when nothing more specific matches.
    async fn default_seeding_profile(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<DefaultSeedingProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        Ok(DefaultSeedingProfilePayload {
            seeding_profile_id: app
                .get_default_seeding_profile_id(&actor)
                .await
                .map_err(to_gql_error)?
                .map(Into::into),
            minimum_seeders_floor: app
                .get_minimum_seeders_floor(&actor)
                .await
                .map_err(to_gql_error)?,
        })
    }

    /// Returns compatible download clients and indexers for routing configuration.
    async fn indexer_download_client_mapping_catalog(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<IndexerDownloadClientMappingCatalogPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let catalog = app
            .get_indexer_download_client_mapping_catalog(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(IndexerDownloadClientMappingCatalogPayload {
            clients: catalog
                .clients
                .into_iter()
                .map(|client| IndexerDownloadClientMappingClientPayload {
                    id: client.id.into(),
                    name: client.name,
                    client_type: client.client_type,
                    is_enabled: client.is_enabled,
                    health_status: client.health_status,
                })
                .collect(),
            indexers: catalog
                .indexers
                .into_iter()
                .map(|indexer| IndexerDownloadClientMappingIndexerPayload {
                    id: indexer.id.into(),
                    name: indexer.name,
                    download_client_id: indexer.download_client_id.map(Into::into),
                    protocol_families: indexer.protocol_families,
                    supports_mapping: indexer.supports_mapping,
                    compatible_client_ids: indexer
                        .compatible_client_ids
                        .into_iter()
                        .map(Into::into)
                        .collect(),
                })
                .collect(),
            provider_compatibility: catalog
                .provider_compatibility
                .into_iter()
                .map(
                    |provider| IndexerDownloadClientProviderCompatibilityPayload {
                        provider_type: provider.provider_type,
                        protocol_families: provider.protocol_families,
                        supports_mapping: provider.supports_mapping,
                        compatible_client_ids: provider
                            .compatible_client_ids
                            .into_iter()
                            .map(Into::into)
                            .collect(),
                    },
                )
                .collect(),
        })
    }

    /// Lists configured proxy settings.
    async fn proxy_configs(&self, ctx: &Context<'_>) -> GqlResult<Vec<ProxyConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        app.list_proxy_configs(&actor)
            .await
            .map(|configs| configs.into_iter().map(from_proxy_config).collect())
            .map_err(to_gql_error)
    }

    /// Lists root folders for a media facet.
    async fn root_folders(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Media facet whose root folders should be returned.")]
        facet: MediaFacetValue,
    ) -> GqlResult<Vec<RootFolderPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let media_facet = facet.into_domain();
        let entries = app
            .visible_root_folders_for_facet(&actor, &media_facet)
            .await
            .map_err(to_gql_error)?;
        Ok(entries
            .into_iter()
            .map(|e| RootFolderPayload {
                path: e.path,
                is_default: e.is_default,
            })
            .collect())
    }

    /// Lists download-client configurations with provider field metadata and redacted secrets.
    async fn download_client_configs(
        &self,
        ctx: &Context<'_>,
    ) -> GqlResult<Vec<DownloadClientConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let configs = app
            .list_download_client_configs(&actor, None)
            .await
            .map_err(to_gql_error)?;
        let field_map = app
            .available_download_client_provider_types()
            .into_iter()
            .map(|(provider_type, _, fields, _)| (provider_type, fields))
            .collect::<std::collections::HashMap<_, _>>();
        let statuses = app
            .list_download_client_statuses(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(configs
            .into_iter()
            .map(|config| {
                let fields = field_map
                    .get(config.client_type.as_str())
                    .map_or_default(Vec::as_slice);
                let status = statuses.get(config.id.as_str());
                from_download_client_config_with_fields(config, fields, status)
            })
            .collect())
    }

    /// One page of subtitle language profiles, the default first, then by
    /// name. Needs the catalog-settings permission or the manage-subtitles
    /// permission on a library.
    async fn subtitle_language_profiles(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Page size; defaults to 50 and clamps to 1 through 200.",
            default = 50
        )]
        limit: i32,
        #[graphql(
            desc = "Zero-based page offset; defaults to 0 and negative values become 0.",
            default = 0
        )]
        offset: i32,
    ) -> GqlResult<SubtitleLanguageProfilePagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selection = ctx.look_ahead();
        let parts = scryer_application::subtitles::profiles::SubtitleProfilePageParts {
            library_ids: selection.field("items").field("libraryIds").exists(),
            total: selection.field("totalCount").exists() || selection.field("hasMore").exists(),
            library_profiles: selection.field("libraryProfiles").exists(),
        };
        let offset = offset.max(0);
        let page = app
            .list_subtitle_profile_page(&actor, limit.max(1) as usize, offset as usize, parts)
            .await
            .map_err(to_gql_error)?;
        Ok(SubtitleLanguageProfilePagePayload {
            has_more: i64::from(offset).saturating_add(page.items.len() as i64) < page.total,
            total_count: page.total,
            items: page
                .items
                .into_iter()
                .map(|listing| {
                    SubtitleLanguageProfilePayload::from_profile(
                        listing.profile,
                        listing.library_ids,
                    )
                })
                .collect(),
            library_profiles: page
                .library_profiles
                .into_iter()
                .map(|library| LibrarySubtitleLanguageProfilePayload {
                    library_id: ID::from(library.library_id),
                    profile_id: ID::from(library.profile_id),
                    profile_name: library.profile_name,
                })
                .collect(),
        })
    }

    /// The subtitle language profile a title names, and the one it uses.
    async fn title_subtitle_language_profile(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Title to read.")] title_id: ID,
    ) -> GqlResult<TitleSubtitleProfilePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let profile = app
            .title_subtitle_profile(&actor, title_id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(TitleSubtitleProfilePayload {
            title_id,
            assigned_profile_id: profile.assigned_profile_id.map(ID::from),
            effective_profile_id: ID::from(profile.effective_profile_id),
            effective_profile_name: profile.effective_profile_name,
        })
    }

    /// One page of the monitored files that miss a wanted subtitle language,
    /// in the libraries the viewer may manage subtitles in: by library, then
    /// title, then season and episode.
    async fn subtitle_missing_files(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Keep files of these facets; null or empty keeps every facet.")]
        facets: Option<Vec<MediaFacetValue>>,
        #[graphql(desc = "Keep files of these libraries; null or empty keeps every library.")]
        library_ids: Option<Vec<ID>>,
        #[graphql(
            default,
            desc = "Keep files by their image subtitle OCR state; defaults to ANY."
        )]
        ocr_state: SubtitleMissingOcrFilterValue,
        #[graphql(desc = "The cursor of the page to read; null reads the first page.")]
        after: Option<String>,
        #[graphql(default = 50, desc = "Files to return, 1 to 200; defaults to 50.")] limit: i32,
    ) -> GqlResult<SubtitleMissingFilesPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let facets = facets
            .unwrap_or_default()
            .into_iter()
            .map(MediaFacetValue::into_domain)
            .collect::<Vec<_>>();
        let library_ids = library_ids
            .unwrap_or_default()
            .into_iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        // The libraries and the viewer's permissions are read once for the
        // page and its count.
        let libraries = app
            .subtitle_managed_library_ids(&actor, &facets, &library_ids)
            .await
            .map_err(to_gql_error)?;
        let ocr = ocr_state.into_application();
        let page = app
            .list_subtitle_missing_page_in(&libraries, ocr, after.as_deref(), limit.max(1) as usize)
            .await
            .map_err(to_gql_error)?;
        let total_count = if ctx.look_ahead().field("totalCount").exists() {
            Some(
                app.count_subtitle_missing_in(&libraries, ocr)
                    .await
                    .map_err(to_gql_error)?,
            )
        } else {
            None
        };
        let now = Utc::now();
        let items = page
            .rows
            .into_iter()
            // The store pages and counts only rows whose facet can be read.
            .filter_map(|entry| {
                let row = entry.row;
                let facet = scryer_domain::MediaFacet::from_stored(&row.facet).ok()?;
                let waiting = row.due_at > now;
                Some(SubtitleMissingFilePayload {
                    media_file_id: ID::from(row.media_file_id),
                    title_id: ID::from(row.title_id),
                    title_name: entry.title_name,
                    library_id: ID::from(row.library_id),
                    facet: MediaFacetValue::from_domain(facet),
                    file_name: std::path::Path::new(&entry.file_path)
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    missing: row.missing.into_iter().map(Into::into).collect(),
                    state: if waiting {
                        SubtitleMissingStateValue::NothingFound
                    } else {
                        SubtitleMissingStateValue::SearchDue
                    },
                    next_search_at: waiting.then_some(row.due_at),
                    ocr_state: row.ocr_state.map(Into::into),
                    ocr_failure_reason: row.ocr_failure_reason,
                })
            })
            .collect();
        Ok(SubtitleMissingFilesPayload {
            items,
            next_cursor: page.next_cursor,
            total_count,
        })
    }

    /// Lists subtitle-provider configurations, optionally filtered by provider type.
    async fn subtitle_provider_configs(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            desc = "Optional provider-type filter; matching is case-insensitive and null returns all providers."
        )]
        provider_type: Option<String>,
    ) -> GqlResult<Vec<SubtitleProviderConfigPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let configs = app
            .list_subtitle_provider_configs(&actor)
            .await
            .map_err(to_gql_error)?;
        Ok(configs
            .into_iter()
            .filter(|config| {
                provider_type.as_ref().is_none_or(|provider_type| {
                    config.provider_type.eq_ignore_ascii_case(provider_type)
                })
            })
            .map(|config| {
                let config_fields = app.subtitle_provider_config_fields(&config.provider_type);
                from_subtitle_provider_config(config, &config_fields)
            })
            .collect())
    }

    /// Lists groups by name with member counts. Needs Manage Users or Manage Permissions.
    async fn permission_groups(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Most groups to return; defaults to and is capped at 200.")] limit: Option<
            i32,
        >,
        #[graphql(desc = "Groups to skip before the page starts.")] offset: Option<i32>,
    ) -> GqlResult<PermissionGroupPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let selection = ctx.look_ahead();
        let groups = selection.field("groups");
        let parts = scryer_application::GroupListParts {
            total: selection.field("total").exists(),
            member_counts: groups.field("memberCount").exists(),
            library_rows: groups.field("group").field("libraryPermissions").exists(),
        };
        let page = app
            .list_permission_groups(
                &actor,
                limit.map(|limit| limit.max(1) as usize),
                offset.unwrap_or(0).max(0) as usize,
                parts,
            )
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_permission_group_page(
            page,
        ))
    }

    /// Reads one group. Needs Manage Users or Manage Permissions.
    async fn permission_group(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the group.")] id: ID,
    ) -> GqlResult<PermissionGroupPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let group = app
            .get_permission_group(&actor, id.as_str())
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_permission_group(
            group,
        ))
    }

    /// Lists a group's members by username, with where each membership comes from. Needs Manage Users or Manage Permissions.
    async fn permission_group_members(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "ID of the group.")] group_id: ID,
        #[graphql(desc = "Most members to return; defaults to and is capped at 200.")]
        limit: Option<i32>,
        #[graphql(desc = "Members to skip before the page starts.")] offset: Option<i32>,
    ) -> GqlResult<PermissionGroupMemberPagePayload> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let page = app
            .list_permission_group_members(
                &actor,
                group_id.as_str(),
                limit.map(|limit| limit.max(1) as usize),
                offset.unwrap_or(0).max(0) as usize,
                scryer_application::MemberListParts {
                    total: ctx.look_ahead().field("total").exists(),
                    sources: ctx.look_ahead().field("members").field("sources").exists(),
                },
            )
            .await
            .map_err(to_gql_error)?;
        Ok(scryer_interface_media::mappers::from_permission_group_member_page(page))
    }

    /// Lists users with authorization and authentication-factor status, excluding secret values.
    async fn users(&self, ctx: &Context<'_>) -> GqlResult<Vec<UserPayload>> {
        let app = app_from_ctx(ctx)?;
        let actor = actor_from_ctx(ctx)?;
        let users = app.list_users(&actor).await.map_err(to_gql_error)?;
        let users = app
            .attach_users_authorization(users)
            .await
            .map_err(to_gql_error)?;
        let user_ids: Vec<String> = users.iter().map(|user| user.id.clone()).collect();
        let statuses = app
            .users_auth_factor_status(&user_ids)
            .await
            .map_err(to_gql_error)?;
        Ok(users
            .into_iter()
            .map(|user| {
                let auth_factor_status = statuses.get(&user.id).cloned().unwrap_or_default();
                from_user_with_auth_factor_status(user, auth_factor_status)
            })
            .collect())
    }
}
