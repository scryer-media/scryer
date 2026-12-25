impl AppUseCase {
    /// Returns all available indexer provider types with their config field schemas.
    /// Tuple: (provider_type, name, config_fields, default_base_url)
    pub fn available_indexer_provider_types(
        &self,
    ) -> Vec<(
        String,
        String,
        Vec<scryer_domain::ConfigFieldDef>,
        Option<String>,
    )> {
        let Some(provider) = self.services.integrations.plugin_provider.available() else {
            return vec![];
        };
        let mut seen = std::collections::HashSet::new();
        provider
            .available_provider_types()
            .into_iter()
            .filter(|pt| seen.insert(pt.clone()))
            .map(|pt| {
                let name = provider
                    .plugin_name_for_provider(&pt)
                    .unwrap_or_else(|| pt.clone());
                let fields = provider.config_fields_for_provider(&pt);
                let default_base_url = provider.default_base_url_for_provider(&pt);
                (pt, name, fields, default_base_url)
            })
            .collect()
    }
}
impl AppUseCase {
    pub fn available_download_client_provider_types(
        &self,
    ) -> Vec<(
        String,
        String,
        Vec<scryer_domain::ConfigFieldDef>,
        Option<String>,
    )> {
        let Some(provider) = self
            .services
            .integrations
            .download_client_plugin_provider
            .available()
        else {
            return vec![];
        };
        let mut seen = std::collections::HashSet::new();
        provider
            .available_provider_types()
            .into_iter()
            .filter(|pt| seen.insert(pt.clone()))
            .map(|pt| {
                let name = provider
                    .plugin_name_for_provider(&pt)
                    .unwrap_or_else(|| pt.clone());
                let fields = provider.config_fields_for_provider(&pt);
                let default_base_url = provider.default_base_url_for_provider(&pt);
                (pt, name, fields, default_base_url)
            })
            .collect()
    }
}
impl AppUseCase {
    /// Whether a download-client provider type works through folders on
    /// Scryer's host rather than a server, as its plugin declares.
    ///
    /// The plugin's `host_fs_required` flag is read as "works through host
    /// folders and has no server address": the client's form then takes no
    /// host, port, URL base or SSL. A plugin that needs both host folders and
    /// a server address must not set it.
    pub fn download_client_provider_requires_host_fs(&self, provider_type: &str) -> bool {
        self.services
            .integrations
            .download_client_plugin_provider
            .available()
            .is_some_and(|provider| provider.host_fs_required_for_provider(provider_type))
    }
}
impl AppUseCase {
    /// Probe a download client. When the test names a stored client and the
    /// client answers, its failure run ends the way an answering refresh ends
    /// it, so a corrected client is routed again without waiting out its
    /// backoff. A failed test leaves the failure run as it was.
    pub async fn test_download_client_connection(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        config_json: &str,
        proxy_config_id: Option<&str>,
    ) -> AppResult<()> {
        let client_id = client_id.map(str::trim).filter(|id| !id.is_empty());
        self.probe_download_client_connection(
            actor,
            client_id,
            client_type,
            config_json,
            proxy_config_id,
        )
        .await?;
        if let Some(client_id) = client_id {
            self.end_download_client_failure_run(client_id).await;
        }
        Ok(())
    }

    async fn probe_download_client_connection(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        config_json: &str,
        proxy_config_id: Option<&str>,
    ) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        self.ensure_provider_plugin_not_blocked(client_type).await?;

        // A connection test that dialled differently from live traffic would
        // pass for a client that cannot actually be reached, so the assigned
        // proxy is resolved and used here too.
        let proxy_config = self
            .resolve_download_client_test_proxy(proxy_config_id)
            .await?;

        let client_type = client_type.trim().to_lowercase();
        if client_type == crate::weaver_link::WEAVER_CLIENT_TYPE
            && let Some(client_id) = client_id
            && let Some(access) = self
                .linked_weaver_access(client_id, config_json, proxy_config.as_ref())
                .await?
        {
            return self
                .services
                .integrations
                .builtin_download_client_connection_tester
                .test_linked_weaver(config_json, proxy_config.as_ref(), access)
                .await
                .map_err(map_native_download_client_test_error);
        }
        if crate::NATIVE_DOWNLOAD_CLIENT_TYPES.contains(&client_type.as_str()) {
            return self
                .dial_native_download_client(&client_type, config_json, proxy_config.as_ref())
                .await;
        }

        self.test_plugin_download_client_connection(
            actor,
            &client_type,
            config_json,
            proxy_config.as_ref(),
        )
        .await
    }

    /// Dial a built-in download client type the way a connection test does.
    /// The caller has checked the actor may run this test.
    pub(crate) async fn dial_native_download_client(
        &self,
        client_type: &str,
        config_json: &str,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<()> {
        self.services
            .integrations
            .builtin_download_client_connection_tester
            .test_connection(client_type, config_json, proxy_config)
            .await
            .map_err(map_native_download_client_test_error)
    }

    /// Resolve the proxy a connection test should dial through.
    ///
    /// An id that names nothing, or names a disabled proxy, is an error: a test
    /// that silently ignored the assignment would report a reachability the
    /// saved client will not have.
    pub(crate) async fn resolve_download_client_test_proxy(
        &self,
        proxy_config_id: Option<&str>,
    ) -> AppResult<Option<scryer_domain::ProxyConfig>> {
        let Some(id) = proxy_config_id else {
            return Ok(None);
        };
        let config = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(id)
            .await?
            .ok_or_else(|| AppError::validation_refused(crate::error_reasons::plugins::PROXY_CONFIGURATION_NOT_FOUND, "Proxy configuration was not found."))?;
        if !config.is_enabled {
            return Err(AppError::validation_refused(crate::error_reasons::plugins::PROXY_DISABLED_DOWNLOAD_CLIENT, "Proxy is disabled for this download client."));
        }
        Ok(Some(config))
    }
}
impl AppUseCase {
    pub async fn test_plugin_download_client_connection(
        &self,
        actor: &User,
        client_type: &str,
        config_json: &str,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let provider = self
            .services
            .integrations
            .download_client_plugin_provider
            .available()
            .ok_or_else(|| {
                AppError::validation_refused(crate::error_reasons::plugins::TEST_CONNECTION_UNSUPPORTED, format!(
                    "test connection is not supported for client type '{}'",
                    client_type.trim()
                ))
            })?;

        let client_type = client_type.trim().to_lowercase();
        let config_json = config_json.trim();
        let config_json = if config_json.is_empty() {
            "{}".to_string()
        } else {
            scryer_codec::json::to_string(
                &scryer_codec::json::from_str::<serde_json::Value>(config_json).map_err(|error| {
                    AppError::validation_refused(crate::error_reasons::plugins::CLIENT_CONFIG_JSON_INVALID, format!("invalid client config_json: {error}"))
                })?,
            )
            .map_err(|error| AppError::validation_refused(crate::error_reasons::plugins::CLIENT_CONFIG_JSON_INVALID, format!("invalid client config_json: {error}")))?
        };

        let now = chrono::Utc::now();
        let config = DownloadClientConfig {
            id: "test-download-client".to_string(),
            name: "Test Download Client".to_string(),
            client_type: client_type.clone(),
            config_json,
            client_priority: 0,
            is_enabled: true,
            status: scryer_domain::DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            created_at: now,
            updated_at: now,
            proxy_config_id: None,
        };
        let client = provider
            .client_for_config_with_proxy(&config, proxy_config)
            .ok_or_else(|| {
                AppError::validation_refused(crate::error_reasons::plugins::TEST_CONNECTION_UNSUPPORTED, format!(
                    "test connection is not supported for client type '{client_type}'"
                ))
            })?;
        client.test_connection().await?;
        Ok(())
    }
}
/// The test is the one answer an operator reads directly, and everything a
/// built-in client's test reports describes the remote client, not Scryer.
/// The client has already classified what it could into a typed failure; what
/// it could not classify becomes a coded refusal here, never a `Repository`
/// error the GraphQL boundary would mask as "Internal server error".
fn map_native_download_client_test_error(error: AppError) -> AppError {
    match error {
        // Kinds that already carry their own code. Re-wrapping them would only
        // bury what they say.
        AppError::Validation(_)
        | AppError::ValidationRefused { .. }
        | AppError::ValidationRefusedWithCount { .. }
        | AppError::Unauthorized(_)
        | AppError::UnauthorizedReason { .. }
        | AppError::NotFound(_)
        | AppError::NotFoundReason { .. }
        | AppError::Canceled(_)
        | AppError::TemporaryUnavailable { .. } => error,
        // Keeps the reason the client named; only the sentence says it was
        // the test.
        AppError::PluginFailed { message, failure } => AppError::PluginFailed {
            message: format!("download client connection test failed: {message}"),
            failure,
        },
        error => {
            // `Repository`'s Display prepends "repository: ", which is noise in
            // a toast, so unwrap it to the message the client wrote.
            let message = match error {
                AppError::Repository(message)
                | AppError::RepositoryFailure { message, .. }
                | AppError::RepositoryFailed { message, .. } => message,
                other => other.to_string(),
            };
            AppError::validation_refused(
                crate::error_reasons::integration::DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED,
                crate::url_redaction::redact_url_credentials(&format!(
                    "download client connection test failed: {message}"
                )),
            )
        }
    }
}

fn indexer_config_can_be_auto_created(fields: &[scryer_domain::ConfigFieldDef]) -> bool {
    !fields.iter().any(|field| {
        field.required
            && field.value_source == scryer_domain::ConfigFieldValueSource::User
            && field.host_binding.is_none()
            && field.role != Some(scryer_domain::ConfigFieldRole::ConnectionUrl)
            && field
                .default_value
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
    })
}
