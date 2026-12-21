/// Validate persisted configuration without rewriting the operator's values.
/// Startup compatibility checks and runtime routing share these invariants.
pub fn validate_persisted_proxy_config(config: &scryer_domain::ProxyConfig) -> AppResult<()> {
    normalize_proxy_name(&config.name)?;
    let endpoint = normalize_proxy_endpoint(config.provider_type, &config.base_url)?;
    validate_proxy_timeout(config.request_timeout_seconds)?;
    let protocol = resolve_new_proxy_protocol(config.provider_type, config.protocol)?;
    if protocol != config.protocol {
        return Err(AppError::validation_refused(crate::error_reasons::integration::STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER, "Stored proxy protocol does not match its provider"));
    }
    validate_proxy_credentials(
        config.provider_type,
        config.username_encrypted.as_deref(),
        config.password_encrypted.as_deref(),
    )?;
    resolve_remote_dns(
        config.provider_type,
        Some(config.remote_dns),
        endpoint.scheme_remote_dns,
    )?;
    validate_tunnel_auth(
        config.provider_type,
        &TunnelAuthFields {
            username: config.username_encrypted.as_deref(),
            password: config.password_encrypted.as_deref(),
            private_key: config.private_key_encrypted.as_deref(),
            private_key_passphrase: config.private_key_passphrase_encrypted.as_deref(),
            peer_public_key: config.peer_public_key.as_deref(),
            preshared_key: config.preshared_key_encrypted.as_deref(),
            tunnel_addresses: &config.tunnel_addresses,
            tunnel_dns_servers: &config.tunnel_dns_servers,
            tunnel_mtu: config.tunnel_mtu,
            tunnel_keepalive_seconds: config.tunnel_keepalive_seconds,
        },
    )?;
    if let Some(reach_through_id) = config.reach_through_proxy_config_id.as_deref() {
        if !config.is_challenge_solver() {
            return Err(reach_through_requires_solver());
        }
        if reach_through_id == config.id {
            return Err(reach_through_self());
        }
    }
    Ok(())
}

fn reach_through_requires_solver() -> AppError {
    AppError::validation_refused(
        crate::error_reasons::integration::PROXY_REACH_THROUGH_REQUIRES_SOLVER,
        "only a challenge solver can be reached through another proxy",
    )
}

fn reach_through_self() -> AppError {
    AppError::validation_refused(
        crate::error_reasons::integration::PROXY_REACH_THROUGH_SELF,
        "a challenge solver cannot be reached through itself",
    )
}

/// Trim an operator-supplied reach-through id; blank means "directly".
fn normalize_reach_through_id(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

impl AppUseCase {
    /// Refuse a reach-through a solver could not use: one on a config that is
    /// not a solver, one naming the solver itself, and one naming a config
    /// that is missing, disabled, or another solver. Callers hold the proxy
    /// assignment lock, so the target cannot change before the write lands.
    async fn validate_solver_reach_through(
        &self,
        solver_id: Option<&str>,
        provider_type: scryer_domain::ProxyProviderType,
        reach_through_id: Option<&str>,
    ) -> AppResult<()> {
        let Some(reach_through_id) = reach_through_id else {
            return Ok(());
        };
        if !provider_type.is_challenge_solver() {
            return Err(reach_through_requires_solver());
        }
        if solver_id == Some(reach_through_id) {
            return Err(reach_through_self());
        }
        let target = self
            .services
            .integrations
            .proxy_configs
            .get_for_edit(reach_through_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::integration::PROXY_REACH_THROUGH_NOT_FOUND,
                    format!("proxy config '{reach_through_id}' to reach the solver through was not found"),
                )
            })?;
        if target.is_challenge_solver() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROXY_REACH_THROUGH_IS_SOLVER,
                "a challenge solver can only be reached through a transport proxy or tunnel",
            ));
        }
        if !target.is_enabled {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::PROXY_REACH_THROUGH_DISABLED,
                "the proxy to reach the solver through is disabled",
            ));
        }
        Ok(())
    }

    /// Refuse to delete, or to disable, a config that solvers are reached
    /// through. Refusing rather than clearing the reference follows the
    /// indexer and download client guards: a solver silently falling back to
    /// the direct route is the worse outcome.
    async fn refuse_if_solvers_reach_through(&self, id: &str, enabled_only: bool) -> AppResult<()> {
        let solvers = self
            .services
            .integrations
            .proxy_configs
            .count_solvers_reaching_through(id, enabled_only)
            .await?;
        if solvers == 0 {
            return Ok(());
        }
        let message = if enabled_only {
            format!("proxy config is how {solvers} enabled challenge solver(s) are reached")
        } else {
            format!("proxy config is how {solvers} challenge solver(s) are reached")
        };
        Err(AppError::validation_refused_with_facts(
            crate::error_reasons::integration::PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS,
            message,
            vec![crate::RefusalFact::new(
                crate::error_reasons::integration::PROXY_REACHED_THROUGH_SOLVER_COUNT_FACT,
                solvers.to_string(),
            )],
        ))
    }

    pub async fn list_proxy_configs(
        &self,
        actor: &User,
    ) -> AppResult<Vec<scryer_domain::ProxyConfig>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.services.integrations.proxy_configs.list(None).await
    }

    pub async fn create_proxy_config(
        &self,
        actor: &User,
        input: NewProxyConfig,
    ) -> AppResult<scryer_domain::ProxyConfig> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let provider_type = input.provider_type;
        let name = normalize_proxy_name(&input.name)?;
        let endpoint = normalize_proxy_endpoint(provider_type, &input.base_url)?;
        let request_timeout_seconds =
            validate_proxy_timeout(input.request_timeout_seconds.unwrap_or(60))?;
        let protocol = resolve_new_proxy_protocol(provider_type, input.protocol)?;
        let username = normalize_proxy_credential(input.username);
        let password = normalize_proxy_credential(input.password);
        validate_proxy_credentials(provider_type, username.as_deref(), password.as_deref())?;
        let private_key = normalize_proxy_private_key(input.private_key);
        let private_key_passphrase = normalize_proxy_credential(input.private_key_passphrase);
        let peer_public_key =
            normalize_config_value(input.peer_public_key, PEER_PUBLIC_KEY_CONFIG_KEYS);
        let preshared_key = normalize_config_value(input.preshared_key, PRESHARED_KEY_CONFIG_KEYS);
        let tunnel_addresses = normalize_tunnel_list(input.tunnel_addresses).unwrap_or_default();
        let tunnel_dns_servers =
            normalize_tunnel_list(input.tunnel_dns_servers).unwrap_or_default();
        validate_tunnel_auth(
            provider_type,
            &TunnelAuthFields {
                username: username.as_deref(),
                password: password.as_deref(),
                private_key: private_key.as_deref(),
                private_key_passphrase: private_key_passphrase.as_deref(),
                peer_public_key: peer_public_key.as_deref(),
                preshared_key: preshared_key.as_deref(),
                tunnel_addresses: &tunnel_addresses,
                tunnel_dns_servers: &tunnel_dns_servers,
                tunnel_mtu: input.tunnel_mtu,
                tunnel_keepalive_seconds: input.tunnel_keepalive_seconds,
            },
        )?;
        let tunnel_public_key = derive_tunnel_public_key(provider_type, private_key.as_deref())?;
        let remote_dns =
            resolve_remote_dns(provider_type, input.remote_dns, endpoint.scheme_remote_dns)?;
        let reach_through_proxy_config_id =
            normalize_reach_through_id(input.reach_through_proxy_config_id);
        // Held only when a reference is set, so the target cannot be disabled
        // or deleted between this check and the insert.
        let proxy_assignment = match reach_through_proxy_config_id.as_deref() {
            Some(_) => Some(
                self.services
                    .integrations
                    .proxy_assignment_lock
                    .lock()
                    .await,
            ),
            None => None,
        };
        self.validate_solver_reach_through(
            None,
            provider_type,
            reach_through_proxy_config_id.as_deref(),
        )
        .await?;
        let now = Utc::now();
        let config = scryer_domain::ProxyConfig {
            id: Id::new().0,
            name,
            provider_type,
            protocol,
            base_url: endpoint.base_url,
            request_timeout_seconds,
            is_enabled: input.is_enabled,
            username_encrypted: username,
            password_encrypted: password,
            remote_dns,
            last_health_status: Some(scryer_domain::ProxyHealthStatus::Unknown),
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
            // A host key is pinned on the first successful connect, never
            // supplied by the operator, so a new row always starts unpinned.
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            private_key_encrypted: private_key,
            private_key_passphrase_encrypted: private_key_passphrase,
            peer_public_key,
            preshared_key_encrypted: preshared_key,
            tunnel_public_key,
            tunnel_addresses,
            tunnel_dns_servers,
            tunnel_mtu: input.tunnel_mtu,
            tunnel_keepalive_seconds: input.tunnel_keepalive_seconds,
            reach_through_proxy_config_id,
            reach_through: None,
        };
        let config = self
            .services
            .integrations
            .proxy_configs
            .create(config)
            .await?;
        drop(proxy_assignment);
        Ok(config)
    }

    pub async fn update_proxy_config(
        &self,
        actor: &User,
        update: ProxyConfigUpdate,
    ) -> AppResult<scryer_domain::ProxyConfig> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let id = update.id.trim();
        if id.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ID_REQUIRED, "proxy config id is required"));
        }
        if !update.has_changes() {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_FIELD_REQUIRED, "at least one proxy field must be provided"));
        }

        let proxy_assignment = self
            .services
            .integrations
            .proxy_assignment_lock
            .lock()
            .await;
        let mut config = self
            .services
            .integrations
            .proxy_configs
            .get_for_edit(id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::integration::PROXY_CONFIG_NOT_FOUND, format!("proxy config '{id}' not found")))?;
        let reached_before = crate::transcoding::ssh_workers::ssh_reach(&config);
        if let Some(name) = update.name {
            config.name = normalize_proxy_name(&name)?;
        }
        // Only a base URL supplied by *this* patch can imply remote DNS; the
        // stored flag is otherwise left to `update.remote_dns` alone.
        let mut scheme_remote_dns = None;
        if let Some(base_url) = update.base_url {
            let endpoint = normalize_proxy_endpoint(config.provider_type, &base_url)?;
            config.base_url = endpoint.base_url;
            scheme_remote_dns = endpoint.scheme_remote_dns;
        }
        if let Some(timeout) = update.request_timeout_seconds {
            config.request_timeout_seconds = validate_proxy_timeout(timeout)?;
        }
        // Credentials are write-only: an omitted field keeps the stored secret,
        // an explicit null clears it.
        if let Some(username) = update.username {
            config.username_encrypted = normalize_proxy_credential(username);
        }
        if let Some(password) = update.password {
            config.password_encrypted = normalize_proxy_credential(password);
        }
        let private_key_changed = update.private_key.is_some();
        if let Some(private_key) = update.private_key {
            config.private_key_encrypted = normalize_proxy_private_key(private_key);
        }
        if let Some(passphrase) = update.private_key_passphrase {
            config.private_key_passphrase_encrypted = normalize_proxy_credential(passphrase);
        }
        // The peer's public key is not a secret and not optional, so it has no
        // "clear it" state: omission keeps what is stored.
        if let Some(peer_public_key) = update.peer_public_key {
            config.peer_public_key =
                normalize_config_value(Some(peer_public_key), PEER_PUBLIC_KEY_CONFIG_KEYS);
        }
        if let Some(preshared_key) = update.preshared_key {
            config.preshared_key_encrypted =
                normalize_config_value(preshared_key, PRESHARED_KEY_CONFIG_KEYS);
        }
        if let Some(addresses) = normalize_tunnel_list(update.tunnel_addresses) {
            config.tunnel_addresses = addresses;
        }
        if let Some(dns_servers) = normalize_tunnel_list(update.tunnel_dns_servers) {
            config.tunnel_dns_servers = dns_servers;
        }
        if let Some(mtu) = update.tunnel_mtu {
            config.tunnel_mtu = mtu;
        }
        if let Some(keepalive) = update.tunnel_keepalive_seconds {
            config.tunnel_keepalive_seconds = keepalive;
        }
        validate_proxy_credentials(
            config.provider_type,
            config.username_encrypted.as_deref(),
            config.password_encrypted.as_deref(),
        )?;
        validate_tunnel_auth(
            config.provider_type,
            &TunnelAuthFields {
                username: config.username_encrypted.as_deref(),
                password: config.password_encrypted.as_deref(),
                private_key: config.private_key_encrypted.as_deref(),
                private_key_passphrase: config.private_key_passphrase_encrypted.as_deref(),
                peer_public_key: config.peer_public_key.as_deref(),
                preshared_key: config.preshared_key_encrypted.as_deref(),
                tunnel_addresses: &config.tunnel_addresses,
                tunnel_dns_servers: &config.tunnel_dns_servers,
                tunnel_mtu: config.tunnel_mtu,
                tunnel_keepalive_seconds: config.tunnel_keepalive_seconds,
            },
        )?;
        // Our own public key is derived, never supplied. Re-deriving it on
        // every private-key write is what stops the operator-visible value
        // drifting away from the key it belongs to; a patch that leaves the
        // key alone leaves the derived value alone too.
        if private_key_changed {
            config.tunnel_public_key = derive_tunnel_public_key(
                config.provider_type,
                config.private_key_encrypted.as_deref(),
            )?;
        }
        if update.remote_dns.is_some() || scheme_remote_dns.is_some() {
            config.remote_dns =
                resolve_remote_dns(config.provider_type, update.remote_dns, scheme_remote_dns)?;
        }
        // The route is checked when this patch sets it, and again when it
        // enables a solver that kept one, so an enabled solver never names a
        // route that has since gone or been disabled.
        // A patch that repeats the stored route changes nothing and is not
        // re-checked, so a disabled solver stays editable while its route is
        // disabled too.
        let mut reach_through_changed = false;
        if let Some(reach_through) = update.reach_through_proxy_config_id {
            let reach_through = normalize_reach_through_id(reach_through);
            reach_through_changed = reach_through != config.reach_through_proxy_config_id;
            config.reach_through_proxy_config_id = reach_through;
        }
        if reach_through_changed || (update.is_enabled == Some(true) && !config.is_enabled) {
            self.validate_solver_reach_through(
                Some(&config.id),
                config.provider_type,
                config.reach_through_proxy_config_id.as_deref(),
            )
            .await?;
        }
        if update.is_enabled == Some(false) && config.is_enabled {
            self.refuse_if_solvers_reach_through(id, true).await?;
            self.refuse_if_transcode_ssh_hosts_use(id, true).await?;
            let assigned_count = self
                .services
                .integrations
                .indexer_configs
                .list(None)
                .await?
                .into_iter()
                .filter(|indexer| {
                    indexer.is_enabled && indexer.proxy_config_id.as_deref() == Some(id)
                })
                .count();
            if assigned_count > 0 {
                return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S, format!(
                    "proxy config is assigned to {assigned_count} enabled indexer(s)"
                )));
            }
            // Download clients are consumers on exactly the same terms, so the
            // same guard applies: disabling a proxy out from under live traffic
            // would silently route it somewhere the operator did not choose.
            let assigned_clients = self
                .services
                .integrations
                .download_client_configs
                .list(None)
                .await?
                .into_iter()
                .filter(|client| client.is_enabled && client.proxy_config_id.as_deref() == Some(id))
                .count();
            if assigned_clients > 0 {
                return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S, format!(
                    "proxy config is assigned to {assigned_clients} enabled download client(s)"
                )));
            }
        }
        if let Some(is_enabled) = update.is_enabled {
            config.is_enabled = is_enabled;
        }
        validate_persisted_proxy_config(&config)?;
        config.updated_at = Utc::now();

        let config = self
            .services
            .integrations
            .proxy_configs
            .update(config)
            .await?;
        drop(proxy_assignment);
        crate::tunnel_proxy::activate_tunnel_config(&config);
        if config.provider_type == scryer_domain::ProxyProviderType::SshTunnel {
            crate::tunnel_proxy::TunnelHostKeyLedger::shared()
                .register(&config)
                .map_err(AppError::Repository)?;
            // Only a change to how the host is reached starts its worker
            // again: a rename does not cut a running pass.
            if crate::transcoding::ssh_workers::ssh_reach(&config) != reached_before {
                self.restart_ssh_workers_after_proxy_change(&config.id).await;
            }
        }
        Ok(config)
    }

    pub async fn delete_proxy_config(&self, actor: &User, id: &str) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let id = id.trim();
        if id.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ID_REQUIRED, "proxy config id is required"));
        }
        let proxy_assignment = self
            .services
            .integrations
            .proxy_assignment_lock
            .lock()
            .await;
        let assigned = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await?
            .into_iter()
            .any(|indexer| indexer.proxy_config_id.as_deref() == Some(id));
        if assigned {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS, "proxy config is assigned to one or more indexers"));
        }
        // Same rule for the other consumer family. Deletion refuses rather than
        // clearing assignments, which is how the indexer side has always
        // behaved: silently unproxying live traffic is the worse outcome.
        let assigned_clients = self
            .services
            .integrations
            .download_client_configs
            .list(None)
            .await?
            .into_iter()
            .any(|client| client.proxy_config_id.as_deref() == Some(id));
        if assigned_clients {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS, "proxy config is assigned to one or more download clients"));
        }
        self.refuse_if_solvers_reach_through(id, false).await?;
        self.refuse_if_transcode_ssh_hosts_use(id, false).await?;
        self.services.integrations.proxy_configs.delete(id).await?;
        drop(proxy_assignment);
        // Reject retained snapshots as well as closing the current front.
        crate::tunnel_proxy::forget_tunnel_config(id);
        crate::tunnel_proxy::TunnelHostKeyLedger::shared().forget(id);
        Ok(())
    }

    /// Forget the pinned tunnel host key so the next connect trusts the server
    /// afresh.
    ///
    /// Trust-on-first-use is only usable if there is a way back: a legitimate
    /// server rekey would otherwise leave the operator with a proxy that hard-
    /// fails forever. Clearing is deliberately explicit and operator-driven,
    /// never automatic on a mismatch.
    pub async fn reset_proxy_host_key(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<scryer_domain::ProxyConfig> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let id = id.trim();
        if id.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ID_REQUIRED, "proxy config id is required"));
        }
        let config = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::integration::PROXY_CONFIG_NOT_FOUND, format!("proxy config '{id}' not found")))?;
        if !config.is_tunnel() || config.provider_type == scryer_domain::ProxyProviderType::Http3 {
            return Err(AppError::validation_refused(crate::error_reasons::integration::ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY, "only SSH tunnel proxies pin a host key"));
        }
        // WireGuard is a tunnel with no trust-on-first-use step: the peer's
        // public key *is* its identity and the operator configured it, so
        // there is nothing learned to forget.
        if config.provider_type == scryer_domain::ProxyProviderType::WireGuard {
            return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_TUNNELS_NO_HOST_KEY_RESET, "WireGuard tunnels have no host key to reset"));
        }
        crate::tunnel_proxy::TunnelHostKeyLedger::shared()
            .begin_reset(&config)
            .map_err(AppError::Repository)?;
        self.services
            .integrations
            .proxy_configs
            .clear_host_key(&config.id)
            .await?;
        let config = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(&config.id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::integration::PROXY_CONFIG_NOT_FOUND, format!("proxy config '{id}' not found")))?;
        crate::tunnel_proxy::TunnelHostKeyLedger::shared()
            .register(&config)
            .map_err(AppError::Repository)?;
        crate::tunnel_proxy::stop_tunnel(&config.id);
        self.restart_ssh_workers_after_proxy_change(&config.id).await;
        Ok(config)
    }

    /// Fetch an operator-selected URL without treating destination failures as proxy health changes.
    pub async fn test_proxy_url(
        &self,
        actor: &User,
        id: &str,
        url: &str,
    ) -> AppResult<ProxyTestResult> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let url = normalize_proxy_test_url(url)?;
        let config = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(id.trim())
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::integration::PROXY_CONFIG_NOT_FOUND, "proxy config not found"))?;
        if !config.is_enabled {
            return Err(AppError::validation_refused(crate::error_reasons::integration::ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE, "Enable this proxy before testing its outbound route."));
        }
        let started = std::time::Instant::now();
        let timeout = crate::transport_proxy::transport_proxy_request_timeout(&config);
        let result = tokio::time::timeout(timeout, async {
            // Keep the existing SSH handshake diagnostics and atomic host-key pinning.
            let config = if config.provider_type == scryer_domain::ProxyProviderType::SshTunnel {
                self.probe_ssh_handshake(&config).await?.0
            } else {
                config
            };
            fetch_proxy_test_url(&config, &url).await
        })
        .await
        .unwrap_or_else(|_| Err(AppError::Repository("Proxy URL test timed out.".into())));
        let duration_ms = Some(started.elapsed().as_millis().min(u64::MAX as u128) as u64);
        Ok(match result {
            Ok((status, body)) => proxy_url_test_result(status, &body, duration_ms),
            Err(error) => ProxyTestResult {
                ok: false,
                status: scryer_domain::ProxyHealthStatus::Unhealthy,
                message: Some(crate::challenge_solver::sanitize_proxy_error(
                    &error.to_string(),
                )),
                duration_ms,
                observed_ip: None,
                http_status: None,
            },
        })
    }

    pub async fn test_proxy_config(&self, actor: &User, id: &str) -> AppResult<ProxyTestResult> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let id = id.trim();
        if id.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_CONFIG_ID_REQUIRED, "proxy config id is required"));
        }
        let config = self
            .services
            .integrations
            .proxy_configs
            .get_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::integration::PROXY_CONFIG_NOT_FOUND, format!("proxy config '{id}' not found")))?;

        let started = std::time::Instant::now();
        let result = match config.kind() {
            scryer_domain::ProxyKind::ChallengeSolver => probe_solver_health(&config).await,
            scryer_domain::ProxyKind::Transport => {
                let destination = self.transport_proxy_probe_destination(&config).await;
                probe_transport_proxy_health(&config, destination.as_deref()).await
            }
            scryer_domain::ProxyKind::Tunnel => {
                let destination = self.transport_proxy_probe_destination(&config).await;
                self.probe_tunnel_proxy_health(&config, destination.as_deref())
                    .await
            }
        };
        let duration_ms = started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        let test_result = match result {
            Ok(message) => ProxyTestResult {
                ok: true,
                status: scryer_domain::ProxyHealthStatus::Healthy,
                message: Some(message),
                duration_ms: Some(duration_ms),
                observed_ip: None,
                http_status: None,
            },
            Err(error) => ProxyTestResult {
                ok: false,
                status: scryer_domain::ProxyHealthStatus::Unhealthy,
                message: Some(crate::challenge_solver::sanitize_proxy_error(
                    &error.to_string(),
                )),
                duration_ms: Some(duration_ms),
                observed_ip: None,
                http_status: None,
            },
        };

        // Health-only write: `record_health` leaves `updated_at` (the plugin
        // client cache revision) untouched.
        let error_message = (!test_result.ok)
            .then(|| test_result.message.clone())
            .flatten();
        let error_at = (!test_result.ok).then(Utc::now);
        if let Err(error) = self
            .services
            .integrations
            .proxy_configs
            .record_health(&config.id, test_result.status, error_message, error_at)
            .await
        {
            tracing::warn!(
                proxy_config_id = config.id.as_str(),
                error = %error,
                "failed to persist proxy test result"
            );
        }

        Ok(test_result)
    }

    /// Probe a tunnel: establish an SSH session, authenticate, settle the host
    /// key, and — when a consumer is assigned — fetch its base URL through the
    /// tunnel, exactly as the transport probe does.
    ///
    /// The handshake is deliberately its own connection rather than a reuse of
    /// a running tunnel: a probe must report the *real* reason a tunnel will
    /// not come up (bad password, changed host key, unsupported key type)
    /// rather than the generic "proxy unreachable" an egress site would see.
    async fn probe_tunnel_proxy_health(
        &self,
        config: &scryer_domain::ProxyConfig,
        destination: Option<&str>,
    ) -> AppResult<String> {
        // The handshake differs per family; everything after it does not.
        let (config, mut message) =
            if config.provider_type == scryer_domain::ProxyProviderType::WireGuard {
                (
                    config.clone(),
                    self.probe_wireguard_handshake(config).await?,
                )
            } else if config.provider_type == scryer_domain::ProxyProviderType::Http3 {
                if destination.is_none() {
                    return Err(AppError::validation_refused(crate::error_reasons::integration::ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION, "Assign an indexer to test HTTP/3 CONNECT through its destination"));
                }
                (config.clone(), "HTTP/3 CONNECT".to_string())
            } else {
                self.probe_ssh_handshake(config).await?
            };

        let Some(destination) = destination else {
            message.push_str("; assign an indexer to this proxy to test a request through it");
            return Ok(message);
        };

        let request_timeout =
            scryer_outbound_http::effective_proxy_request_timeout(config.request_timeout_seconds);
        // The same factory live traffic uses, so this exercises the loopback
        // SOCKS5 front and the tunnel, not a probe-only code path.
        let client = crate::transport_proxy::transport_proxied_reqwest_client(&config, "")
            .map_err(AppError::Repository)?;
        let response = tokio::time::timeout(request_timeout, client.get(destination).send())
            .await
            .map_err(|_| {
                AppError::Repository(format!(
                    "{TRANSPORT_PROXY_DOWNSTREAM_MESSAGE}: {destination} timed out"
                ))
            })?
            .map_err(|error| {
                AppError::Repository(format!(
                    "{TRANSPORT_PROXY_DOWNSTREAM_MESSAGE}: {destination}: {error}"
                ))
            })?;
        message.push_str(&format!(
            "; carried a request to {destination} (HTTP {})",
            response.status().as_u16()
        ));
        Ok(message)
    }

    /// The WireGuard half of the probe: bring a tunnel up, report what the
    /// handshake established, and tear it down.
    ///
    /// There is nothing to pin — WireGuard has no trust-on-first-use step — so
    /// this touches no repository. What it does report is *our* public key,
    /// because "the handshake did not complete" is almost always the server's
    /// `[Peer]` section naming a different one, and that is the only value the
    /// operator can go and compare.
    async fn probe_wireguard_handshake(
        &self,
        config: &scryer_domain::ProxyConfig,
    ) -> AppResult<String> {
        let handshake = crate::tunnel_proxy::probe_wireguard_handshake(config)
            .await
            .map_err(AppError::Repository)?;
        let peer = handshake
            .peer_public_key
            .chars()
            .take(8)
            .collect::<String>();
        Ok(format!(
            "WireGuard handshake with {peer}… at {} completed in {} ms; this tunnel's public key \
             is {}",
            handshake.endpoint,
            handshake.handshake_at.as_millis(),
            handshake.our_public_key
        ))
    }

    /// The SSH half of the probe, including the trust-on-first-use pin.
    ///
    /// Returns the configuration the through-request should use: on a first
    /// use that is a clone carrying the pin just written, so the tunnel this
    /// probe then starts does not TOFU a second time.
    async fn probe_ssh_handshake(
        &self,
        config: &scryer_domain::ProxyConfig,
    ) -> AppResult<(scryer_domain::ProxyConfig, String)> {
        let handshake = crate::tunnel_proxy::probe_tunnel_handshake(config)
            .await
            .map_err(AppError::Repository)?;

        // Trust on first use: the probe owns a repository handle, so it pins
        // directly instead of queueing on the ledger the egress paths use.
        let mut config = config.clone();
        let message = if handshake.newly_pinned {
            let pinned_at = Utc::now();
            let pin = crate::tunnel_proxy::PendingHostKeyPin {
                proxy_config_id: config.id.clone(),
                fingerprint: handshake.fingerprint.clone(),
                pinned_at,
                updated_at: config.updated_at,
            };
            if !self
                .services
                .integrations
                .proxy_configs
                .pin_host_key(
                    &config.id,
                    &handshake.fingerprint,
                    pinned_at,
                    config.updated_at,
                )
                .await?
            {
                crate::tunnel_proxy::TunnelHostKeyLedger::shared().reject(&pin);
                return Err(AppError::Repository("SSH host key pin conflicts with the current configuration; retry with the current settings".into()));
            }
            // The handshake also queued this pin on the ledger the egress paths
            // use; take it back rather than leave a duplicate write for the
            // next flush.
            crate::tunnel_proxy::TunnelHostKeyLedger::shared()
                .take_revision(&config.id, config.updated_at);
            config.host_key_fingerprint = Some(handshake.fingerprint.clone());
            config.host_key_pinned_at = Some(pinned_at);
            format!(
                "SSH tunnel authenticated as {}; pinned host key {} on first use",
                handshake.endpoint, handshake.fingerprint
            )
        } else {
            format!(
                "SSH tunnel authenticated as {}; host key {} matches the pinned fingerprint",
                handshake.endpoint, handshake.fingerprint
            )
        };
        Ok((config, message))
    }

    /// The URL a transport-proxy test should fetch *through* the proxy.
    ///
    /// The operator's own assigned indexer is the only destination we know is
    /// meant to be reachable this way, so the probe borrows it. With nothing
    /// assigned there is no honest destination to pick and the probe falls
    /// back to checking the proxy endpoint alone.
    async fn transport_proxy_probe_destination(
        &self,
        config: &scryer_domain::ProxyConfig,
    ) -> Option<String> {
        let indexers = match self.services.integrations.indexer_configs.list(None).await {
            Ok(indexers) => indexers,
            Err(error) => {
                tracing::warn!(
                    proxy_config_id = config.id.as_str(),
                    error = %error,
                    "could not list indexers for the transport proxy probe"
                );
                return None;
            }
        };
        let mut assigned: Vec<_> = indexers
            .into_iter()
            .filter(|indexer| {
                indexer.proxy_config_id.as_deref() == Some(config.id.as_str())
                    && !indexer.base_url.trim().is_empty()
            })
            .collect();
        // Prefer an enabled indexer, then keep the repository's own ordering so
        // repeated tests probe the same destination.
        assigned.sort_by_key(|indexer| !indexer.is_enabled);
        assigned
            .into_iter()
            .next()
            .map(|indexer| indexer.base_url.trim().to_string())
    }
}

fn normalize_proxy_test_url(raw: &str) -> AppResult<String> {
    let mut url = url::Url::parse(raw.trim()).map_err(|_| {
        AppError::validation_refused(crate::error_reasons::integration::TEST_URL_INVALID, "Test URL must be an absolute HTTP or HTTPS URL.")
    })?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(AppError::validation_refused(crate::error_reasons::integration::TEST_URL_INVALID, "Test URL must use HTTP or HTTPS and contain no credentials."));
    }
    url.set_fragment(None);
    Ok(url.to_string())
}

/// Both routes use the same transport as normal requests; neither falls back to direct egress.
async fn fetch_proxy_test_url(
    config: &scryer_domain::ProxyConfig,
    url: &str,
) -> AppResult<(u16, String)> {
    if config.kind() == scryer_domain::ProxyKind::ChallengeSolver {
        let timeout = crate::transport_proxy::transport_proxy_request_timeout(config);
        let client = solver_probe_client(config, timeout)?;
        let response = send_solver_probe_request(
            client
                .post(crate::challenge_solver::solver_solve_endpoint(
                    &config.base_url,
                ))
                .json(&crate::challenge_solver::solver_solve_request(
                    config.provider_type,
                    url,
                    config.request_timeout_seconds,
                )),
            config.provider_type,
            tokio::time::Instant::now() + timeout,
        )
        .await?;
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "Solver service returned HTTP {}.",
                response.status().as_u16()
            )));
        }
        let body = read_solver_health_body_bounded(response, config.provider_type).await?;
        let solution = crate::challenge_solver::parse_solver_solution(&body)
            .map_err(|error| AppError::Repository(error.message(config.provider_type).into()))?;
        let status = solution
            .status
            .filter(|status| (100..=599).contains(status))
            .ok_or_else(|| {
                AppError::Repository("Solver did not return a destination HTTP status.".into())
            })?;
        let body = solution.response.ok_or_else(|| {
            AppError::Repository("Solver did not return destination content.".into())
        })?;
        Ok((status, body))
    } else {
        let client = crate::transport_proxy::transport_proxied_reqwest_client(config, "")
            .map_err(AppError::Repository)?;
        let response = client
            .get(url)
            .send()
            .await
            .map_err(|error| AppError::Repository(error.without_url().to_string()))?;
        let status = response.status().as_u16();
        let body =
            scryer_outbound_http::read_body_bounded(response, SOLVER_HEALTH_RESPONSE_MAX_BYTES)
                .await
                .map_err(|error| match error {
                    scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
                        AppError::Repository("Test response exceeds the 1 MiB limit.".into())
                    }
                    scryer_outbound_http::BoundedBodyError::Read(error) => {
                        AppError::Repository(error.without_url().to_string())
                    }
                })?;
        // Lossy on purpose: the test page is any site the operator names, and
        // its text is only searched for the address it reports.
        Ok((status, scryer_codec::text::utf8_owned_lossy(body)))
    }
}

fn observed_proxy_ip(body: &str) -> Option<String> {
    fn parse_payload(text: &str) -> Option<String> {
        if let Ok(ip) = text.trim().parse::<std::net::IpAddr>() {
            return Some(ip.to_string());
        }
        let json: serde_json::Value = scryer_codec::json::from_str(text.trim()).ok()?;
        json.get("ip")?
            .as_str()?
            .trim()
            .parse::<std::net::IpAddr>()
            .ok()
            .map(|ip| ip.to_string())
    }
    if let Some(ip) = parse_payload(body) {
        return Some(ip);
    }
    // Browser solvers wrap text/JSON responses in a <pre> element. Only accept
    // a complete IP payload there, never an arbitrary address embedded in a page.
    static PRE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?is)<pre(?:\s[^>]*)?>(.*?)</pre\s*>").expect("valid pre expression")
    });
    let captures = PRE.captures(body)?;
    let text = captures
        .get(1)?
        .as_str()
        .replace("&quot;", "\"")
        .replace("&#34;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    parse_payload(&text)
}

fn proxy_url_test_result(status: u16, body: &str, duration_ms: Option<u64>) -> ProxyTestResult {
    let ok = (200..300).contains(&status);
    let observed_ip = ok.then(|| observed_proxy_ip(body)).flatten();
    let message = if !ok {
        format!("Destination returned HTTP {status}.")
    } else if observed_ip.is_none() {
        "Response did not contain a recognizable IP.".to_string()
    } else {
        "Outbound IP resolved successfully.".to_string()
    };
    ProxyTestResult {
        ok,
        status: if ok {
            scryer_domain::ProxyHealthStatus::Healthy
        } else {
            scryer_domain::ProxyHealthStatus::Unhealthy
        },
        message: Some(message),
        duration_ms,
        observed_ip,
        http_status: Some(status),
    }
}

fn normalize_proxy_name(raw: &str) -> AppResult<String> {
    let name = raw.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_NAME_REQUIRED, "proxy name is required"));
    }
    Ok(name)
}

/// Attribute names a WireGuard configuration uses for the fields we accept, so
/// a pasted `Key = value` line is worth exactly as much as the bare value.
const ENDPOINT_CONFIG_KEYS: &[&str] = &["endpoint"];
const PRIVATE_KEY_CONFIG_KEYS: &[&str] = &["privatekey"];
const PEER_PUBLIC_KEY_CONFIG_KEYS: &[&str] = &["publickey", "peerpublickey"];
const PRESHARED_KEY_CONFIG_KEYS: &[&str] = &["presharedkey"];
/// Both list fields answer to either name: a stray `DNS =` pasted into the
/// address box is still an operator pasting a line, and stripping it is kinder
/// than refusing it.
const TUNNEL_LIST_CONFIG_KEYS: &[&str] = &["address", "addresses", "dns"];

/// Everything from an unquoted `#` or `;` is a comment in a `wg` file.
///
/// Only applied to single-line values that cannot legitimately contain one: an
/// endpoint, a base64 key, an address list. A password can contain anything,
/// so it is deliberately never run through this.
fn strip_trailing_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(byte, b'#' | b';') && (index == 0 || bytes[index - 1].is_ascii_whitespace()) {
            return line[..index].trim_end();
        }
    }
    line
}

/// Take the value out of a `Key = value` line when the key is one this field
/// answers to, and hand back anything else untouched.
///
/// An operator has their WireGuard configuration open in front of them, so
/// pasting `Endpoint = vpn.example.com:51820` into the endpoint box is at least
/// as likely as pasting the value alone. Matching the key by name is what makes
/// this safe: a base64 key ends in `=` as well, but `xJ4...` is not an attribute
/// name, so such a value is kept whole. A multi-line value is a PEM block rather
/// than an assignment and is returned as it arrived.
fn strip_config_assignment<'a>(raw: &'a str, keys: &[&str]) -> &'a str {
    let trimmed = raw.trim();
    if trimmed.contains('\n') {
        return trimmed;
    }
    let value = strip_trailing_comment(trimmed);
    let Some((name, rest)) = value.split_once('=') else {
        return value;
    };
    if keys.iter().any(|key| name.trim().eq_ignore_ascii_case(key)) {
        rest.trim()
    } else {
        value
    }
}

/// Trim a pasted value, strip an assignment off it, and drop it when nothing
/// is left.
fn normalize_config_value(raw: Option<String>, keys: &[&str]) -> Option<String> {
    raw.map(|value| strip_config_assignment(&value, keys).to_string())
        .filter(|value| !value.is_empty())
}

/// The URL scheme a provider's endpoint has to carry.
fn default_proxy_scheme(provider_type: scryer_domain::ProxyProviderType) -> &'static str {
    use scryer_domain::ProxyProviderType as Provider;
    match provider_type {
        Provider::Byparr | Provider::Trawl | Provider::Http => "http",
        Provider::Socks4 => "socks4",
        Provider::Socks5 => "socks5",
        Provider::SshTunnel => "ssh",
        Provider::Http3 => "https",
        Provider::WireGuard => "wireguard",
    }
}

fn has_url_scheme(value: &str) -> bool {
    value.split_once("://").is_some_and(|(scheme, _)| {
        scheme.starts_with(|character: char| character.is_ascii_alphabetic())
            && scheme.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
            })
    })
}

/// Supply the provider's own scheme when the operator pasted a bare authority.
///
/// `vpn.example.com:51820` is what a WireGuard configuration contains and what
/// an operator naturally types; refusing that with "relative URL without a
/// base" teaches nobody anything. A bare IPv6 literal is bracketed on the way
/// through, because `fd00::1` is a host and only `[fd00::1]:51820` can also
/// carry a port.
fn ensure_url_scheme(scheme: &str, value: &str) -> String {
    if has_url_scheme(value) {
        return value.to_string();
    }
    if !value.starts_with('[') && value.matches(':').count() >= 2 {
        return format!("{scheme}://[{value}]");
    }
    format!("{scheme}://{value}")
}

fn normalize_proxy_base_url(raw: &str) -> AppResult<String> {
    let stripped = strip_config_assignment(raw, ENDPOINT_CONFIG_KEYS).trim_end_matches('/');
    if stripped.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_REQUIRED, "proxy base URL is required"));
    }
    // A solver is addressed as an ordinary URL, so a pasted `localhost:8191`
    // means http.
    let trimmed = ensure_url_scheme("http", stripped);
    let parsed = url::Url::parse(&trimmed)
        .map_err(|error| AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_INVALID, format!("invalid proxy base URL: {error}")))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_INVALID, "proxy base URL must use http or https"));
    }
    if parsed.host_str().is_none_or(|host| host.trim().is_empty()) {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_HOST_REQUIRED, "proxy base URL must include a host"));
    }
    Ok(trimmed)
}

/// A validated proxy endpoint plus whatever its scheme said about remote DNS.
#[derive(Debug)]
struct NormalizedProxyEndpoint {
    base_url: String,
    /// `Some(true)` when the operator wrote `socks5h://` or `socks4a://`.
    /// `None` when the scheme says nothing about DNS.
    scheme_remote_dns: Option<bool>,
}

/// Validate a proxy endpoint against what its provider actually is.
///
/// Challenge solvers keep the original http/https rule untouched. Transport
/// and tunnel providers additionally have to match their own scheme, because a
/// `socks5` row whose URL says `http` would be silently unusable at egress
/// time.
fn normalize_proxy_endpoint(
    provider_type: scryer_domain::ProxyProviderType,
    raw: &str,
) -> AppResult<NormalizedProxyEndpoint> {
    use scryer_domain::ProxyProviderType as Provider;

    if provider_type.is_challenge_solver() {
        return Ok(NormalizedProxyEndpoint {
            base_url: normalize_proxy_base_url(raw)?,
            scheme_remote_dns: None,
        });
    }

    let stripped = strip_config_assignment(raw, ENDPOINT_CONFIG_KEYS).trim_end_matches('/');
    if stripped.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_REQUIRED, "proxy base URL is required"));
    }
    let trimmed = ensure_url_scheme(default_proxy_scheme(provider_type), stripped);
    let parsed = url::Url::parse(&trimmed)
        .map_err(|error| AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_INVALID, format!("invalid proxy base URL: {error}")))?;
    if parsed.host_str().is_none_or(|host| host.trim().is_empty()) {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_HOST_REQUIRED, "proxy base URL must include a host"));
    }
    // Credentials belong in the username/password fields, which are encrypted
    // at rest. The base URL is stored in the clear.
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_URL_CREDENTIALS_FORBIDDEN, "proxy base URL must not embed credentials; use the username and password fields"
                ));
    }

    match (provider_type, parsed.scheme()) {
        (Provider::Http3, "https") => {
            if !matches!(parsed.path(), "" | "/")
                || parsed.query().is_some()
                || parsed.fragment().is_some()
                || parsed.port() == Some(0)
            {
                return Err(AppError::validation_refused(crate::error_reasons::integration::HTTP_3_CONNECT_ENDPOINT_INVALID, "HTTP/3 CONNECT endpoint must be https://host[:port] without a path, query or fragment"));
            }
            Ok(NormalizedProxyEndpoint {
                base_url: trimmed,
                scheme_remote_dns: None,
            })
        }
        (Provider::Http3, _) => Err(AppError::validation_refused(crate::error_reasons::integration::HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT, "HTTP/3 CONNECT requires an https endpoint")),
        (Provider::Http, "http" | "https") => Ok(NormalizedProxyEndpoint {
            base_url: trimmed,
            scheme_remote_dns: None,
        }),
        // An SSH endpoint is a host and a port and nothing else: there is no
        // resource to address, so a path is a sign the operator pasted the
        // wrong thing.
        (Provider::SshTunnel, "ssh") => {
            if !matches!(parsed.path(), "" | "/") {
                return Err(AppError::validation_refused(crate::error_reasons::integration::SSH_TUNNEL_BASE_URL_INVALID, "SSH tunnel base URL must be ssh://host[:port] with no path"));
            }
            if parsed.query().is_some() || parsed.fragment().is_some() {
                return Err(AppError::validation_refused(crate::error_reasons::integration::SSH_TUNNEL_BASE_URL_INVALID, "SSH tunnel base URL must be ssh://host[:port] with no query or fragment"
                        ));
            }
            Ok(NormalizedProxyEndpoint {
                base_url: trimmed,
                scheme_remote_dns: None,
            })
        }
        // A WireGuard endpoint is the peer's UDP `Endpoint` line and nothing
        // else, so the same rule as SSH: host, optional port, no resource.
        (Provider::WireGuard, "wireguard") => {
            if !matches!(parsed.path(), "" | "/") {
                return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_BASE_URL_INVALID, "WireGuard base URL must be wireguard://host[:port] with no path"));
            }
            if parsed.query().is_some() || parsed.fragment().is_some() {
                return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_BASE_URL_INVALID, "WireGuard base URL must be wireguard://host[:port] with no query or fragment"
                        ));
            }
            Ok(NormalizedProxyEndpoint {
                base_url: trimmed,
                scheme_remote_dns: None,
            })
        }
        (Provider::Socks4, "socks4") | (Provider::Socks5, "socks5") => {
            Ok(NormalizedProxyEndpoint {
                base_url: trimmed,
                scheme_remote_dns: None,
            })
        }
        // `socks5h` / `socks4a` are the same proxy with proxy-side name
        // resolution. Store the canonical local-DNS URL and carry the
        // difference in `remote_dns` so there is one place that answers "where
        // is DNS resolved?".
        (Provider::Socks4, "socks4a") | (Provider::Socks5, "socks5h") => {
            let canonical_scheme = match provider_type {
                Provider::Socks4 => "socks4",
                _ => "socks5",
            };
            let mut canonical = parsed.clone();
            canonical.set_scheme(canonical_scheme).map_err(|_| {
                AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_INVALID, format!("invalid {} proxy base URL", parsed.scheme()))
            })?;
            Ok(NormalizedProxyEndpoint {
                base_url: canonical.as_str().trim_end_matches('/').to_string(),
                scheme_remote_dns: Some(true),
            })
        }
        (Provider::Http, _) => Err(AppError::validation_refused(crate::error_reasons::integration::HTTP_PROXY_BASE_URL_INVALID, "HTTP proxy base URL must use http or https")),
        (Provider::Socks4, _) => Err(AppError::validation_refused(crate::error_reasons::integration::SOCKS4_PROXY_BASE_URL_INVALID, "SOCKS4 proxy base URL must use socks4 or socks4a")),
        (Provider::Socks5, _) => Err(AppError::validation_refused(crate::error_reasons::integration::SOCKS5_PROXY_BASE_URL_INVALID, "SOCKS5 proxy base URL must use socks5 or socks5h")),
        (Provider::SshTunnel, _) => Err(AppError::validation_refused(crate::error_reasons::integration::SSH_TUNNEL_BASE_URL_INVALID, "SSH tunnel base URL must use ssh")),
        (Provider::WireGuard, _) => Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_BASE_URL_INVALID, "WireGuard base URL must use wireguard")),
        (Provider::Byparr | Provider::Trawl, _) => unreachable!("handled by the solver branch"),
    }
}

/// Solver providers take the one protocol Scryer speaks; transport providers
/// take none at all, and being handed one means the caller is confused about
/// what it is configuring.
fn resolve_new_proxy_protocol(
    provider_type: scryer_domain::ProxyProviderType,
    requested: Option<scryer_domain::ChallengeSolverProtocol>,
) -> AppResult<Option<scryer_domain::ChallengeSolverProtocol>> {
    match provider_type.kind() {
        scryer_domain::ProxyKind::ChallengeSolver => Ok(Some(
            requested.unwrap_or(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
        )),
        scryer_domain::ProxyKind::Transport | scryer_domain::ProxyKind::Tunnel
            if requested.is_some() =>
        {
            Err(AppError::validation_refused(crate::error_reasons::integration::PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL, format!(
                "{} proxies do not use a challenge-solver protocol",
                provider_type.as_str()
            )))
        }
        scryer_domain::ProxyKind::Transport | scryer_domain::ProxyKind::Tunnel => Ok(None),
    }
}

fn normalize_proxy_credential(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn validate_proxy_credentials(
    provider_type: scryer_domain::ProxyProviderType,
    username: Option<&str>,
    password: Option<&str>,
) -> AppResult<()> {
    if provider_type.is_challenge_solver() && (username.is_some() || password.is_some()) {
        return Err(AppError::validation_refused(crate::error_reasons::integration::CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD, "challenge-solver proxies do not accept a username or password"));
    }
    // SOCKS4 authentication is not wired in our HTTP client (reqwest builds its
    // SOCKS4 connector without `with_auth`, so a username would be silently
    // dropped on the wire). Rejecting is honest; accepting would promise an
    // authenticated hop that never happens.
    if provider_type == scryer_domain::ProxyProviderType::Socks4
        && (username.is_some() || password.is_some())
    {
        return Err(AppError::validation_refused(crate::error_reasons::integration::SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS, "SOCKS4 proxies do not carry credentials; use SOCKS5 for an authenticated proxy"));
    }
    if provider_type == scryer_domain::ProxyProviderType::Http3
        && let Some(username) = username
    {
        scryer_tunnel::Http3ProxyCredentials::new(
            username.into(),
            password.unwrap_or_default().into(),
        )
        .map_err(|error| AppError::validation_refused(crate::error_reasons::integration::PROXY_CREDENTIALS_INVALID, error.to_string()))?;
    }
    if password.is_some() && username.is_none() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_PASSWORD_REQUIRES_USERNAME, "proxy password requires a username"));
    }
    Ok(())
}

/// A pasted private key is normalized like any other secret, but keeps its
/// internal newlines: a PEM body is line-structured and trimming only the ends
/// is what makes a copy-pasted block usable.
fn normalize_proxy_private_key(raw: Option<String>) -> Option<String> {
    normalize_config_value(raw, PRIVATE_KEY_CONFIG_KEYS)
}

/// Structural PEM check, ahead of the real parse in `validate_tunnel_auth`.
///
/// Rejecting something that is plainly not a PEM block first keeps the message
/// for an obvious paste mistake simple; the engine's parser then decides
/// whether what was pasted is a usable Ed25519 or ML-DSA key.
fn validate_private_key_pem(pem: &str) -> AppResult<()> {
    let trimmed = pem.trim();
    let malformed = || {
        AppError::validation_refused(crate::error_reasons::integration::PRIVATE_KEY_INVALID, "private key must be a PEM block beginning with -----BEGIN and ending with -----"
                .to_string())
    };
    if !trimmed.starts_with("-----BEGIN") {
        return Err(malformed());
    }
    let last_line = trimmed.lines().next_back().unwrap_or_default().trim();
    if !(last_line.starts_with("-----END") && last_line.ends_with("-----")) {
        return Err(malformed());
    }
    Ok(())
}

/// Every field the two tunnel families draw on, gathered so the rules can be
/// stated in one place instead of spread across a ten-argument call.
///
/// The two families overlap in what they *reject*, not in what they use: an
/// SSH tunnel has a user and may have a passphrase; a WireGuard tunnel has
/// neither and instead carries a peer key, addresses and link settings. Every
/// field belonging to one is refused by the other, and all of them are refused
/// by the non-tunnel providers.
#[derive(Default)]
struct TunnelAuthFields<'a> {
    username: Option<&'a str>,
    password: Option<&'a str>,
    private_key: Option<&'a str>,
    private_key_passphrase: Option<&'a str>,
    peer_public_key: Option<&'a str>,
    preshared_key: Option<&'a str>,
    tunnel_addresses: &'a [String],
    tunnel_dns_servers: &'a [String],
    tunnel_mtu: Option<u16>,
    tunnel_keepalive_seconds: Option<u16>,
}

impl TunnelAuthFields<'_> {
    /// True when any WireGuard-only field carries a value.
    fn has_wireguard_fields(&self) -> bool {
        self.peer_public_key.is_some()
            || self.preshared_key.is_some()
            || !self.tunnel_addresses.is_empty()
            || !self.tunnel_dns_servers.is_empty()
            || self.tunnel_mtu.is_some()
            || self.tunnel_keepalive_seconds.is_some()
    }
}

/// Authentication rules for the tunnel family, and the rejections that keep
/// each family's fields off every other family.
fn validate_tunnel_auth(
    provider_type: scryer_domain::ProxyProviderType,
    fields: &TunnelAuthFields<'_>,
) -> AppResult<()> {
    use scryer_domain::ProxyProviderType as Provider;

    // Fields that belong to exactly one provider, refused everywhere else.
    // Stated before the per-family rules so a value in the wrong field is
    // always reported as the wrong field rather than as a missing one.
    if provider_type != Provider::WireGuard && fields.has_wireguard_fields() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_FIELDS_WRONG_TUNNEL_KIND, "only WireGuard tunnels take a peer public key, preshared key, tunnel addresses, \
             DNS servers, MTU or keepalive"
                ));
    }
    if provider_type != Provider::SshTunnel && fields.private_key_passphrase.is_some() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE, "only SSH tunnels take a private key passphrase"));
    }
    if !matches!(provider_type, Provider::SshTunnel | Provider::WireGuard)
        && fields.private_key.is_some()
    {
        return Err(AppError::validation_refused(crate::error_reasons::integration::ONLY_TUNNELS_TAKE_PRIVATE_KEY, "only tunnels take a private key"));
    }

    match provider_type {
        Provider::SshTunnel => validate_ssh_tunnel_auth(fields),
        Provider::WireGuard => validate_wireguard_auth(fields),
        _ => Ok(()),
    }
}

fn validate_ssh_tunnel_auth(fields: &TunnelAuthFields<'_>) -> AppResult<()> {
    if fields.username.is_none() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::SSH_TUNNELS_REQUIRE_USERNAME, "SSH tunnels require a username"));
    }
    if fields.password.is_some() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS, "SSH tunnels do not accept passwords; use an Ed25519 or ML-DSA private key"));
    }
    let Some(private_key) = fields.private_key else {
        return Err(AppError::validation_refused(crate::error_reasons::integration::SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY, "SSH tunnels require an Ed25519 or ML-DSA private key"));
    };
    validate_private_key_pem(private_key)?;
    // Parse with the engine so an unsupported key, unreadable paste or wrong
    // passphrase is refused at save time.
    scryer_tunnel::validate_private_key(private_key, fields.private_key_passphrase)
        .map_err(|error| AppError::validation_refused(crate::error_reasons::integration::SSH_PRIVATE_KEY_INVALID, error.to_string()))?;
    Ok(())
}

/// WireGuard has no user and no password: both halves of a key pair are the
/// whole of the authentication, so both are required and the SSH-shaped fields
/// are refused rather than ignored.
fn validate_wireguard_auth(fields: &TunnelAuthFields<'_>) -> AppResult<()> {
    if fields.username.is_some() || fields.password.is_some() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD, "WireGuard tunnels authenticate with keys, not a username or password"));
    }
    let Some(private_key) = fields.private_key else {
        return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY, format!(
            "WireGuard tunnels require a private key; {}",
            crate::tunnel_proxy::WIREGUARD_KEY_MESSAGE
        )));
    };
    let Some(peer_public_key) = fields.peer_public_key else {
        return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION, "WireGuard tunnels require the peer's public key from the `[Peer]` section"));
    };
    // The same parser the connect path uses, so a key refused here is refused
    // for exactly the reason it would have failed later, and the message names
    // which of the three keys is wrong.
    scryer_tunnel::validate_wireguard_keys(private_key, peer_public_key, fields.preshared_key)
        .map_err(|error| AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_KEYS_INVALID, error.to_string()))?;

    if fields.tunnel_addresses.is_empty() {
        return Err(AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_ADDRESS_REQUIRED, "WireGuard tunnels require at least one interface address; copy the `Address` line \
             from the WireGuard configuration (for example `10.6.0.2/32`)"
                ));
    }
    for address in fields.tunnel_addresses {
        address
            .parse::<scryer_tunnel::IpCidr>()
            .map_err(|error| AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_ADDRESS_INVALID, error.to_string()))?;
    }
    for server in fields.tunnel_dns_servers {
        server.parse::<std::net::IpAddr>().map_err(|_| {
            AppError::validation_refused(crate::error_reasons::integration::NOT_DNS_SERVER_ADDRESS, format!(
                "`{server}` is not a DNS server address; the `DNS` line takes IP addresses"
            ))
        })?;
    }
    if let Some(mtu) = fields.tunnel_mtu
        && !(scryer_tunnel::MIN_WIREGUARD_MTU..=scryer_tunnel::MAX_WIREGUARD_MTU).contains(&mtu)
    {
        return Err(AppError::validation_refused(crate::error_reasons::integration::TUNNEL_MTU_OUT_OF_RANGE, format!(
            "the tunnel MTU must be between {} and {}; {mtu} is outside that range",
            scryer_tunnel::MIN_WIREGUARD_MTU,
            scryer_tunnel::MAX_WIREGUARD_MTU
        )));
    }
    // Keepalive needs no range check beyond the type: 0 switches it off and
    // 65535 is the widest interval the protocol field can express, so every
    // `u16` is a legal setting.
    Ok(())
}

/// Trim an operator-supplied address or DNS list into its individual entries.
///
/// A `wg` config writes these as one comma-separated line, and an operator
/// pasting one line into one field is at least as likely as filling a repeated
/// input, so commas split here as well. That also makes the comma-separated
/// storage lossless: nothing that survives this can contain a comma.
fn normalize_tunnel_list(raw: Option<Vec<String>>) -> Option<Vec<String>> {
    raw.map(|values| {
        values
            .iter()
            // A `wg` file writes one comma-separated line; an operator is at
            // least as likely to paste one entry per line, or the whole
            // `Address = ...` line, or several lines at once. All of those mean
            // the same list.
            .flat_map(|value| value.lines())
            .map(|line| strip_config_assignment(line, TUNNEL_LIST_CONFIG_KEYS))
            .flat_map(|line| line.split(','))
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .map(str::to_string)
            .collect()
    })
}

/// Derive the public half of a WireGuard private key, for the
/// `tunnel_public_key` column.
///
/// Computed on every write of the private key rather than on read, so nothing
/// above this layer needs the tunnel crate to show an operator the line they
/// must paste into their server's `[Peer]` section. `None` for every other
/// provider, and for a WireGuard row with no key yet.
fn derive_tunnel_public_key(
    provider_type: scryer_domain::ProxyProviderType,
    private_key: Option<&str>,
) -> AppResult<Option<String>> {
    if provider_type != scryer_domain::ProxyProviderType::WireGuard {
        return Ok(None);
    }
    private_key
        .map(|key| crate::tunnel_proxy::wireguard_public_key(key).map_err(|message| AppError::validation_refused(crate::error_reasons::integration::WIREGUARD_KEYS_INVALID, message)))
        .transpose()
}

/// Resolve the stored remote-DNS flag from what the operator asked for and
/// what the URL scheme implied.
fn resolve_remote_dns(
    provider_type: scryer_domain::ProxyProviderType,
    requested: Option<bool>,
    scheme_remote_dns: Option<bool>,
) -> AppResult<bool> {
    if scheme_remote_dns == Some(true) && requested == Some(false) {
        return Err(AppError::validation_refused(crate::error_reasons::integration::SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY, "socks5h:// and socks4a:// resolve names at the proxy; use socks5:// or socks4:// to resolve them locally"
                ));
    }
    let resolved = requested.or(scheme_remote_dns).unwrap_or(false);
    // SOCKS is the only family where Scryer chooses: reqwest expresses
    // proxy-side resolution as `socks5h` / `socks4a`. An HTTP CONNECT proxy
    // always receives the destination as a name and resolves it itself, so
    // there is no flag to set, and a solver fetches the page entirely on its
    // own side.
    if resolved
        && !matches!(
            provider_type,
            scryer_domain::ProxyProviderType::Socks4 | scryer_domain::ProxyProviderType::Socks5
        )
    {
        return Err(AppError::validation_refused(crate::error_reasons::integration::REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES, "remote DNS applies only to SOCKS proxies"));
    }
    Ok(resolved)
}

fn validate_proxy_timeout(timeout: u32) -> AppResult<u32> {
    if !(1..=scryer_outbound_http::MAX_PROXY_TIMEOUT_SECONDS).contains(&timeout) {
        return Err(AppError::validation_refused(crate::error_reasons::integration::PROXY_TIMEOUT_OUT_OF_RANGE, format!(
            "proxy timeout must be between 1 and {} seconds",
            scryer_outbound_http::MAX_PROXY_TIMEOUT_SECONDS
        )));
    }
    Ok(timeout)
}

const SOLVER_HEALTH_RESPONSE_MAX_BYTES: usize = 1024 * 1024;

async fn read_solver_health_body_bounded(
    response: reqwest::Response,
    provider: scryer_domain::ProxyProviderType,
) -> AppResult<Vec<u8>> {
    scryer_outbound_http::read_body_bounded(response, SOLVER_HEALTH_RESPONSE_MAX_BYTES)
        .await
        .map_err(|_| {
            AppError::Repository(
                crate::challenge_solver::solver_error_message(
                    provider,
                    crate::challenge_solver::SolverErrorKind::Unreadable,
                )
                .into(),
            )
        })
}

async fn send_solver_probe_request(
    request: reqwest::RequestBuilder,
    provider: scryer_domain::ProxyProviderType,
    deadline: tokio::time::Instant,
) -> AppResult<reqwest::Response> {
    // The probe is bounded by the solver's own timeout. A client built for the
    // route the solver is reached through carries the route's timeout, which
    // must not cut a slow solve short.
    let request =
        request.timeout(deadline.saturating_duration_since(tokio::time::Instant::now()));
    tokio::time::timeout_at(
        deadline,
        scryer_outbound_http::send_reqwest_request_with_cooldown_budget(
            request,
            Some(std::time::Duration::ZERO),
        ),
    )
    .await
    .map_err(|_| {
        AppError::Repository(
            crate::challenge_solver::solver_error_message(
                provider,
                crate::challenge_solver::SolverErrorKind::Timeout,
            )
            .into(),
        )
    })?
    .map_err(|error| {
        let kind = match error {
            scryer_outbound_http::AsyncOutboundHttpError::Request(error) if error.is_timeout() => {
                crate::challenge_solver::SolverErrorKind::Timeout
            }
            scryer_outbound_http::AsyncOutboundHttpError::Request(_) => {
                crate::challenge_solver::SolverErrorKind::Unreachable
            }
            scryer_outbound_http::AsyncOutboundHttpError::CooldownBudgetExceeded { .. } => {
                crate::challenge_solver::SolverErrorKind::Unavailable
            }
        };
        AppError::Repository(crate::challenge_solver::solver_error_message(provider, kind).into())
    })
}

/// The client a solver's health probe and URL test post with: direct, as
/// always, or dialling through the proxy or tunnel the solver is reached
/// through. A route that cannot be used is an error, never a direct probe that
/// would report a health the solver's real traffic does not have.
fn solver_probe_client(
    config: &scryer_domain::ProxyConfig,
    request_timeout: std::time::Duration,
) -> AppResult<reqwest::Client> {
    match crate::transport_proxy::solver_reach_through(config).map_err(AppError::Repository)? {
        Some(route) => crate::transport_proxy::transport_proxied_reqwest_client(route, "")
            .map_err(AppError::Repository),
        None => scryer_outbound_http::proxy_health_reqwest_client(request_timeout).map_err(|_| {
            AppError::Repository(
                crate::challenge_solver::solver_error_message(
                    config.provider_type,
                    crate::challenge_solver::SolverErrorKind::Unreachable,
                )
                .into(),
            )
        }),
    }
}

async fn probe_solver_health(config: &scryer_domain::ProxyConfig) -> AppResult<String> {
    let provider_name = crate::challenge_solver::solver_provider_name(config.provider_type);
    let base_url = config.base_url.trim_end_matches('/');
    let health_url = format!("{base_url}/health");
    let request_timeout =
        scryer_outbound_http::effective_proxy_request_timeout(config.request_timeout_seconds);
    let client = solver_probe_client(config, request_timeout)?;
    let health_deadline = tokio::time::Instant::now() + request_timeout;
    let response = send_solver_probe_request(
        client.get(&health_url),
        config.provider_type,
        health_deadline,
    )
    .await?;
    let status = response.status();
    if status.is_success() {
        return Ok(format!(
            "{provider_name} health probe returned HTTP {}",
            status.as_u16()
        ));
    }
    if status != reqwest::StatusCode::NOT_FOUND && status != reqwest::StatusCode::METHOD_NOT_ALLOWED
    {
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
            return Err(AppError::Repository(
                crate::challenge_solver::solver_error_message(
                    config.provider_type,
                    crate::challenge_solver::SolverErrorKind::Unavailable,
                )
                .into(),
            ));
        }
        return Err(AppError::Repository(format!(
            "{provider_name} health probe returned HTTP {}",
            status.as_u16()
        )));
    }

    let probe_url = crate::challenge_solver::solver_solve_endpoint(base_url);
    let probe_deadline = tokio::time::Instant::now() + request_timeout;
    let response = send_solver_probe_request(
        client
            .post(&probe_url)
            .json(&crate::challenge_solver::solver_solve_request(
                config.provider_type,
                "https://example.com/",
                config.request_timeout_seconds,
            )),
        config.provider_type,
        probe_deadline,
    )
    .await?;
    let status = response.status();
    if !status.is_success() {
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
            return Err(AppError::Repository(
                crate::challenge_solver::solver_error_message(
                    config.provider_type,
                    crate::challenge_solver::SolverErrorKind::Unavailable,
                )
                .into(),
            ));
        }
        return Err(AppError::Repository(format!(
            "{provider_name} v1 probe returned HTTP {}",
            status.as_u16()
        )));
    }
    let body = tokio::time::timeout_at(
        probe_deadline,
        read_solver_health_body_bounded(response, config.provider_type),
    )
    .await
    .map_err(|_| {
        AppError::Repository(
            crate::challenge_solver::solver_error_message(
                config.provider_type,
                crate::challenge_solver::SolverErrorKind::Timeout,
            )
            .into(),
        )
    })??;
    crate::challenge_solver::parse_solver_solution(&body)
        .map_err(|error| AppError::Repository(error.message(config.provider_type).into()))?;
    Ok(format!(
        "{provider_name} v1 probe returned HTTP {}",
        status.as_u16()
    ))
}

/// Marker phrases that let an operator (and the UI) tell "we could not even
/// reach the proxy" apart from "the proxy is there, the far end is not".
pub const TRANSPORT_PROXY_UNREACHABLE_MESSAGE: &str = "transport proxy is unreachable";
pub const TRANSPORT_PROXY_TIMEOUT_MESSAGE: &str = "transport proxy did not answer in time";
pub const TRANSPORT_PROXY_DOWNSTREAM_MESSAGE: &str =
    "transport proxy answered, but the request through it failed";

fn transport_proxy_name(provider_type: scryer_domain::ProxyProviderType) -> &'static str {
    match provider_type {
        scryer_domain::ProxyProviderType::Http => "HTTP proxy",
        scryer_domain::ProxyProviderType::Http3 => "HTTP/3 CONNECT proxy",
        scryer_domain::ProxyProviderType::Socks4 => "SOCKS4 proxy",
        scryer_domain::ProxyProviderType::Socks5 => "SOCKS5 proxy",
        scryer_domain::ProxyProviderType::SshTunnel => "SSH tunnel",
        scryer_domain::ProxyProviderType::WireGuard => "WireGuard tunnel",
        scryer_domain::ProxyProviderType::Byparr | scryer_domain::ProxyProviderType::Trawl => {
            "challenge solver"
        }
    }
}

/// Default port for a proxy family whose scheme the URL crate has no default
/// for: SOCKS listens on 1080, SSH on 22.
fn proxy_default_port(provider_type: scryer_domain::ProxyProviderType) -> Option<u16> {
    match provider_type {
        scryer_domain::ProxyProviderType::Socks4 | scryer_domain::ProxyProviderType::Socks5 => {
            Some(1080)
        }
        scryer_domain::ProxyProviderType::SshTunnel => Some(22),
        scryer_domain::ProxyProviderType::Http3 => Some(443),
        // WireGuard's own default listen port, and what every `wg-quick`
        // server config uses unless the operator changed it.
        scryer_domain::ProxyProviderType::WireGuard => Some(51820),
        // http/https already have a known default, and a solver is addressed
        // as an ordinary URL.
        scryer_domain::ProxyProviderType::Http
        | scryer_domain::ProxyProviderType::Byparr
        | scryer_domain::ProxyProviderType::Trawl => None,
    }
}

/// Split a stored transport-proxy base URL into the host and port to dial.
pub(crate) fn transport_proxy_endpoint(
    config: &scryer_domain::ProxyConfig,
) -> AppResult<(String, u16)> {
    let parsed = url::Url::parse(config.base_url.trim())
        .map_err(|error| AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_INVALID, format!("invalid proxy base URL: {error}")))?;
    let host = parsed
        .host_str()
        .map(str::to_string)
        .filter(|host| !host.trim().is_empty())
        .ok_or_else(|| AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_HOST_REQUIRED, "proxy base URL must include a host".to_string()))?;
    // SOCKS and ssh URLs carry no scheme-implied default in the URL crate, so
    // supply the same defaults our clients would.
    let port = parsed
        .port_or_known_default()
        .or_else(|| proxy_default_port(config.provider_type))
        .ok_or_else(|| AppError::validation_refused(crate::error_reasons::integration::PROXY_BASE_URL_INVALID, "proxy base URL must include a port".to_string()))?;
    Ok((host, port))
}

/// Confirm the proxy endpoint itself is listening.
///
/// This is a TCP connect, not a protocol handshake: it proves the operator's
/// host and port are right and something is accepting there, which is exactly
/// the failure this separates out from "the request through the proxy failed".
async fn probe_transport_proxy_reachable(
    config: &scryer_domain::ProxyConfig,
    timeout: std::time::Duration,
) -> AppResult<(String, u16)> {
    let (host, port) = transport_proxy_endpoint(config)?;
    let stream = tokio::time::timeout(
        timeout,
        tokio::net::TcpStream::connect((host.as_str(), port)),
    )
    .await
    .map_err(|_| {
        AppError::Repository(format!("{TRANSPORT_PROXY_TIMEOUT_MESSAGE} ({host}:{port})"))
    })?
    .map_err(|error| {
        AppError::Repository(format!(
            "{TRANSPORT_PROXY_UNREACHABLE_MESSAGE} ({host}:{port}): {error}"
        ))
    })?;
    drop(stream);
    Ok((host, port))
}

/// Health-check a transport proxy.
///
/// Reachability of the proxy endpoint is always checked first so a failure can
/// be attributed. When the operator has an indexer assigned to this proxy, its
/// base URL is then fetched *through* the proxy; any HTTP answer proves the
/// tunnel carries traffic, so the status code is reported rather than judged —
/// this is a test of the proxy, not of the indexer's credentials.
async fn probe_transport_proxy_health(
    config: &scryer_domain::ProxyConfig,
    destination: Option<&str>,
) -> AppResult<String> {
    let proxy_name = transport_proxy_name(config.provider_type);
    let request_timeout =
        scryer_outbound_http::effective_proxy_request_timeout(config.request_timeout_seconds);
    let (host, port) = probe_transport_proxy_reachable(config, request_timeout).await?;

    let Some(destination) = destination else {
        return Ok(format!(
            "{proxy_name} accepted a connection on {host}:{port}; assign an indexer to this proxy to test a request through it"
        ));
    };

    let client = scryer_outbound_http::transport_proxy_reqwest_client(
        &effective_transport_proxy_url(config),
        transport_proxy_credentials(config),
        request_timeout,
    )
    .map_err(|error| {
        AppError::Repository(format!(
            "{TRANSPORT_PROXY_UNREACHABLE_MESSAGE} ({host}:{port}): {error}"
        ))
    })?;
    let response = tokio::time::timeout(request_timeout, client.get(destination).send())
        .await
        .map_err(|_| {
            AppError::Repository(format!(
                "{TRANSPORT_PROXY_DOWNSTREAM_MESSAGE}: {destination} timed out"
            ))
        })?
        .map_err(|error| {
            AppError::Repository(format!(
                "{TRANSPORT_PROXY_DOWNSTREAM_MESSAGE}: {destination}: {error}"
            ))
        })?;
    Ok(format!(
        "{proxy_name} carried a request to {destination} (HTTP {})",
        response.status().as_u16()
    ))
}

use crate::transport_proxy::{
    transport_proxy_credentials, transport_proxy_egress_url as effective_transport_proxy_url,
};

#[cfg(test)]
mod proxy_tests {
    use super::*;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use scryer_domain::ProxyProviderType as Provider;

    #[test]
    fn proxy_url_test_validates_http_destinations() {
        assert_eq!(
            normalize_proxy_test_url(" https://example.com/ip?q=1#fragment ").unwrap(),
            "https://example.com/ip?q=1"
        );
        for url in [
            "",
            "/ip",
            "file:///etc/hosts",
            "ftp://example.com",
            "https://user:secret@example.com",
        ] {
            assert!(normalize_proxy_test_url(url).is_err(), "{url}");
        }
    }

    #[test]
    fn proxy_url_test_recognizes_only_complete_ip_payloads() {
        for body in [
            " 203.0.113.42\n",
            r#"{"ip":"203.0.113.42"}"#,
            r#"<html><body><pre style="color: black">{"ip":"203.0.113.42"}</pre></body></html>"#,
            "<PRE>{&quot;ip&quot;:&quot;203.0.113.42&quot;}</PRE>",
        ] {
            assert_eq!(observed_proxy_ip(body).as_deref(), Some("203.0.113.42"));
        }
        assert_eq!(
            observed_proxy_ip("2001:db8::42").as_deref(),
            Some("2001:db8::42")
        );
        for body in [
            "<p>Contact 203.0.113.42</p>",
            "203.0.113.42, 203.0.113.43",
            "999.1.1.1",
            r#"{"ip":"not an IP"}"#,
            "<pre>Access denied for 203.0.113.42</pre>",
        ] {
            assert_eq!(observed_proxy_ip(body), None, "{body}");
        }
    }

    #[test]
    fn proxy_url_test_reports_http_failure_and_success_without_ip() {
        let failed = proxy_url_test_result(403, "203.0.113.42", Some(25));
        assert!(!failed.ok);
        assert_eq!(failed.http_status, Some(403));
        assert_eq!(failed.observed_ip, None);
        let page = proxy_url_test_result(200, "<html>A regular page</html>", Some(25));
        assert!(page.ok);
        assert_eq!(page.observed_ip, None);
        assert_eq!(
            page.message.as_deref(),
            Some("Response did not contain a recognizable IP.")
        );
    }

    #[tokio::test]
    async fn proxy_url_test_uses_saved_http_proxy_and_credentials() {
        let proxy = MockServer::start().await;
        Mock::given(method("GET"))
            .and(wiremock::matchers::header(
                "proxy-authorization",
                "Basic dXNlcjpwYXNz",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ip":"203.0.113.42"}"#))
            .expect(1)
            .mount(&proxy)
            .await;
        let mut config = transport_config(Provider::Http, &proxy.uri());
        config.username_encrypted = Some("user".into());
        config.password_encrypted = Some("pass".into());
        let (status, body) = fetch_proxy_test_url(&config, "http://unresolvable.invalid/ip")
            .await
            .unwrap();
        assert_eq!(status, 200);
        assert_eq!(observed_proxy_ip(&body).as_deref(), Some("203.0.113.42"));
    }

    #[tokio::test]
    async fn proxy_url_test_never_falls_back_to_direct() {
        let target = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&target)
            .await;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let config = transport_config(Provider::Http, &format!("http://{address}"));
        assert!(fetch_proxy_test_url(&config, &target.uri()).await.is_err());
    }

    #[tokio::test]
    async fn proxy_url_test_fetches_through_each_solver_even_when_health_is_good() {
        for (provider, timeout) in [(Provider::Byparr, 60), (Provider::Trawl, 60_000)] {
            let solver = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/health"))
                .respond_with(ResponseTemplate::new(200))
                .expect(0)
                .mount(&solver)
                .await;
            Mock::given(method("POST")).and(path("/v1"))
                .and(body_json(serde_json::json!({"cmd":"request.get", "url":"https://example.com/ip", "maxTimeout":timeout})))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "status":"ok", "solution":{"status":200, "response":"<html><pre>2001:db8::42</pre></html>"}
                }))).expect(1).mount(&solver).await;
            let (status, body) =
                fetch_proxy_test_url(&test_config(&solver, provider), "https://example.com/ip")
                    .await
                    .unwrap();
            assert_eq!(status, 200);
            assert_eq!(observed_proxy_ip(&body).as_deref(), Some("2001:db8::42"));
        }
    }

    #[tokio::test]
    async fn proxy_url_test_rejects_oversized_responses_and_incomplete_solutions() {
        let proxy = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("x".repeat(SOLVER_HEALTH_RESPONSE_MAX_BYTES + 1)),
            )
            .mount(&proxy)
            .await;
        assert!(
            fetch_proxy_test_url(
                &transport_config(Provider::Http, &proxy.uri()),
                "http://unresolvable.invalid/ip"
            )
            .await
            .is_err()
        );
        for solution in [
            serde_json::json!({"status":200}),
            serde_json::json!({"response":"203.0.113.42"}),
        ] {
            let solver = MockServer::start().await;
            Mock::given(method("POST"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(serde_json::json!({"status":"ok", "solution":solution})),
                )
                .mount(&solver)
                .await;
            assert!(
                fetch_proxy_test_url(
                    &test_config(&solver, Provider::Trawl),
                    "https://example.com/ip"
                )
                .await
                .is_err()
            );
        }
    }

    #[test]
    fn proxy_timeout_validation_uses_indexer_ceiling() {
        assert_eq!(validate_proxy_timeout(120).unwrap(), 120);
        assert!(validate_proxy_timeout(0).is_err());
        assert!(validate_proxy_timeout(121).is_err());
    }

    #[test]
    fn solver_endpoints_keep_the_original_http_rule() {
        let endpoint = normalize_proxy_endpoint(Provider::Trawl, " http://solver:8191/ ")
            .expect("solver URLs are unchanged");
        assert_eq!(endpoint.base_url, "http://solver:8191");
        assert_eq!(endpoint.scheme_remote_dns, None);
        assert!(normalize_proxy_endpoint(Provider::Byparr, "socks5://solver:1080").is_err());
    }

    #[test]
    fn transport_endpoints_must_match_their_provider_scheme() {
        assert_eq!(
            normalize_proxy_endpoint(Provider::Http, "http://gateway:3128")
                .expect("http proxy")
                .base_url,
            "http://gateway:3128"
        );
        assert_eq!(
            normalize_proxy_endpoint(Provider::Socks5, "socks5://gateway:1080")
                .expect("socks5 proxy")
                .base_url,
            "socks5://gateway:1080"
        );
        assert!(normalize_proxy_endpoint(Provider::Http, "socks5://gateway:1080").is_err());
        assert!(normalize_proxy_endpoint(Provider::Socks5, "http://gateway:3128").is_err());
    }

    #[test]
    fn socks5h_is_stored_as_socks5_plus_remote_dns() {
        let endpoint = normalize_proxy_endpoint(Provider::Socks5, "socks5h://gateway:1080")
            .expect("socks5h is accepted");
        assert_eq!(endpoint.base_url, "socks5://gateway:1080");
        assert_eq!(endpoint.scheme_remote_dns, Some(true));
        assert!(resolve_remote_dns(Provider::Socks5, None, Some(true)).expect("implied"));
        // Asking for local DNS while writing socks5h:// is a contradiction.
        assert!(resolve_remote_dns(Provider::Socks5, Some(false), Some(true)).is_err());
    }

    #[test]
    fn transport_endpoints_reject_credentials_in_the_url() {
        let error = normalize_proxy_endpoint(Provider::Socks5, "socks5://u:p@gateway:1080")
            .expect_err("credentials belong in the encrypted fields");
        assert!(error.to_string().contains("must not embed credentials"));
    }

    #[test]
    fn remote_dns_is_only_meaningful_for_socks() {
        assert!(!resolve_remote_dns(Provider::Http, Some(false), None).expect("off is fine"));
        // An HTTP CONNECT proxy always forwards a hostname; there is no flag to
        // set, so asking for one is a configuration error rather than a no-op.
        assert!(resolve_remote_dns(Provider::Http, Some(true), None).is_err());
        assert!(resolve_remote_dns(Provider::Trawl, Some(true), None).is_err());
        assert!(resolve_remote_dns(Provider::Socks5, Some(true), None).expect("socks5 allows it"));
        // reqwest speaks socks4a, so SOCKS4 gets proxy-side DNS as well.
        assert!(resolve_remote_dns(Provider::Socks4, Some(true), None).expect("socks4a"));
    }

    #[test]
    fn socks4_endpoints_round_trip_like_socks5() {
        assert_eq!(
            normalize_proxy_endpoint(Provider::Socks4, "socks4://gateway:1080")
                .expect("socks4 proxy")
                .base_url,
            "socks4://gateway:1080"
        );
        let endpoint = normalize_proxy_endpoint(Provider::Socks4, "socks4a://gateway:1080")
            .expect("socks4a is accepted");
        assert_eq!(endpoint.base_url, "socks4://gateway:1080");
        assert_eq!(endpoint.scheme_remote_dns, Some(true));
        assert!(normalize_proxy_endpoint(Provider::Socks4, "socks5://gateway:1080").is_err());
        assert!(normalize_proxy_endpoint(Provider::Socks5, "socks4://gateway:1080").is_err());
    }

    /// reqwest builds its SOCKS4 connector without `with_auth`, so a username
    /// would be dropped on the wire. Rejecting is honest; silently accepting
    /// would promise an authenticated hop that never happens.
    #[test]
    fn socks4_rejects_credentials_it_cannot_send() {
        assert!(validate_proxy_credentials(Provider::Socks4, None, None).is_ok());
        let error = validate_proxy_credentials(Provider::Socks4, Some("operator"), None)
            .expect_err("socks4 cannot carry a username");
        assert!(error.to_string().contains("SOCKS4"), "{error}");
        assert!(
            validate_proxy_credentials(Provider::Socks5, Some("operator"), Some("s3cret")).is_ok()
        );
        assert!(
            validate_proxy_credentials(Provider::Http, Some("operator"), Some("s3cret")).is_ok()
        );
    }

    #[test]
    fn ssh_tunnel_endpoints_are_host_and_port_only() {
        assert_eq!(
            normalize_proxy_endpoint(Provider::SshTunnel, "ssh://seedbox.test:2222")
                .expect("ssh endpoint")
                .base_url,
            "ssh://seedbox.test:2222"
        );
        // The port is optional in the URL; 22 is supplied when the endpoint is
        // dialled rather than being written into the stored value.
        assert_eq!(
            normalize_proxy_endpoint(Provider::SshTunnel, "ssh://seedbox.test")
                .expect("default port")
                .base_url,
            "ssh://seedbox.test"
        );
        assert_eq!(proxy_default_port(Provider::SshTunnel), Some(22));
        // Everything else about the URL is a sign of a bad paste.
        assert!(normalize_proxy_endpoint(Provider::SshTunnel, "ssh://seedbox.test/path").is_err());
        assert!(normalize_proxy_endpoint(Provider::SshTunnel, "ssh://seedbox.test?x=1").is_err());
        assert!(
            normalize_proxy_endpoint(Provider::SshTunnel, "ssh://user:pw@seedbox.test").is_err()
        );
        assert!(normalize_proxy_endpoint(Provider::SshTunnel, "socks5://seedbox.test").is_err());
        assert!(normalize_proxy_endpoint(Provider::Socks5, "ssh://seedbox.test").is_err());
        // A trailing slash is the one path form that survives, because it names
        // no resource.
        assert_eq!(
            normalize_proxy_endpoint(Provider::SshTunnel, "ssh://seedbox.test:22/")
                .expect("trailing slash")
                .base_url,
            "ssh://seedbox.test:22"
        );
    }

    /// The SSH-shaped subset of the tunnel fields, so a test about SSH
    /// authentication does not have to spell out six WireGuard fields it has
    /// no opinion about.
    fn ssh_auth<'a>(
        username: Option<&'a str>,
        password: Option<&'a str>,
        private_key: Option<&'a str>,
        private_key_passphrase: Option<&'a str>,
    ) -> TunnelAuthFields<'a> {
        TunnelAuthFields {
            username,
            password,
            private_key,
            private_key_passphrase,
            ..TunnelAuthFields::default()
        }
    }

    /// The WireGuard-shaped subset, with the two required keys up front.
    fn wireguard_auth<'a>(
        private_key: Option<&'a str>,
        peer_public_key: Option<&'a str>,
        tunnel_addresses: &'a [String],
    ) -> TunnelAuthFields<'a> {
        TunnelAuthFields {
            private_key,
            peer_public_key,
            tunnel_addresses,
            ..TunnelAuthFields::default()
        }
    }

    #[test]
    fn ssh_tunnels_require_a_username_and_key_and_reject_passwords() {
        const PEM: &str = scryer_tunnel::test_support::CLIENT_ED25519_PEM;

        // Username is not optional: there is no "current user" to fall back to.
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(None, Some("s3cret"), None, None)
            )
            .is_err()
        );
        // Neither a password nor a key means nothing to authenticate with.
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(Some("operator"), None, None, None)
            )
            .is_err()
        );
        // Passwords are rejected even if a valid key is supplied.
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(Some("operator"), Some("s3cret"), None, None)
            )
            .is_err()
        );
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(Some("operator"), None, Some(PEM), None)
            )
            .is_ok()
        );
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(
                    Some("operator"),
                    Some("s3cret"),
                    Some(scryer_tunnel::test_support::CLIENT_ED25519_PEM_WITH_PASSPHRASE),
                    Some(scryer_tunnel::test_support::CLIENT_ED25519_PEM_PASSPHRASE)
                )
            )
            .is_err()
        );
        // A passphrase without a key protects nothing.
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(Some("operator"), Some("s3cret"), None, Some("phrase"))
            )
            .is_err()
        );
        // Not a PEM block at all: the structural check names the shape.
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(Some("operator"), None, Some("not a key"), None)
            )
            .is_err()
        );
        assert!(validate_private_key_pem(PEM).is_ok());
        assert!(validate_private_key_pem("-----BEGIN X-----\nbody").is_err());
        // A well-formed PEM that is not an Ed25519 key is refused at save time
        // with the same sentence the connect path and the probe use.
        let error = validate_tunnel_auth(
            Provider::SshTunnel,
            &ssh_auth(
                Some("operator"),
                None,
                Some(scryer_tunnel::test_support::ECDSA_P256_PEM),
                None,
            ),
        )
        .expect_err("only Ed25519 keys are accepted");
        assert!(
            error
                .to_string()
                .contains(crate::tunnel_proxy::ED25519_ONLY_PRIVATE_KEY_MESSAGE),
            "{error}"
        );
        // A passphrase-protected key needs its passphrase to be usable.
        assert!(
            validate_tunnel_auth(
                Provider::SshTunnel,
                &ssh_auth(
                    Some("operator"),
                    None,
                    Some(scryer_tunnel::test_support::CLIENT_ED25519_PEM_WITH_PASSPHRASE),
                    None
                )
            )
            .is_err()
        );
    }

    #[test]
    fn ssh_tunnels_accept_an_mldsa_key_where_they_accept_an_ed25519_key() {
        use scryer_tunnel::test_support::{
            CLIENT_MLDSA_PEM, CLIENT_MLDSA_PEM_PASSPHRASE, CLIENT_MLDSA_PEM_WITH_PASSPHRASE,
        };

        validate_tunnel_auth(
            Provider::SshTunnel,
            &ssh_auth(Some("operator"), None, Some(CLIENT_MLDSA_PEM.as_str()), None),
        )
        .expect("an ML-DSA key is accepted");
        validate_tunnel_auth(
            Provider::SshTunnel,
            &ssh_auth(
                Some("operator"),
                None,
                Some(CLIENT_MLDSA_PEM_WITH_PASSPHRASE.as_str()),
                Some(CLIENT_MLDSA_PEM_PASSPHRASE),
            ),
        )
        .expect("an ML-DSA key with its passphrase is accepted");
        // Without its passphrase it is refused, as an Ed25519 key would be.
        let error = validate_tunnel_auth(
            Provider::SshTunnel,
            &ssh_auth(
                Some("operator"),
                None,
                Some(CLIENT_MLDSA_PEM_WITH_PASSPHRASE.as_str()),
                None,
            ),
        )
        .expect_err("a protected key needs its passphrase");
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::integration::SSH_PRIVATE_KEY_INVALID)
        );
    }

    #[test]
    fn only_tunnels_take_key_material() {
        const PEM: &str = scryer_tunnel::test_support::CLIENT_ED25519_PEM;
        for provider in [
            Provider::Http,
            Provider::Socks4,
            Provider::Socks5,
            Provider::Trawl,
        ] {
            assert!(
                validate_tunnel_auth(provider, &ssh_auth(Some("operator"), None, Some(PEM), None))
                    .is_err(),
                "{provider:?} must reject a private key"
            );
            assert!(
                validate_tunnel_auth(
                    provider,
                    &ssh_auth(Some("operator"), None, None, Some("phrase"))
                )
                .is_err(),
                "{provider:?} must reject a passphrase"
            );
            assert!(
                validate_tunnel_auth(provider, &ssh_auth(Some("operator"), None, None, None))
                    .is_ok()
            );
        }
    }

    /// Deterministic base64 key material for the WireGuard rules below. Any 32
    /// bytes is a valid X25519 key, so a public key printed from a fixed seed
    /// is as good a private key as any and nothing real is committed.
    fn wg_key(seed: u8) -> String {
        scryer_tunnel::public_key_of(&scryer_tunnel::test_support::test_key(seed))
    }

    #[test]
    fn wireguard_endpoints_take_their_own_scheme_and_default_port() {
        let endpoint = normalize_proxy_endpoint(Provider::WireGuard, "wireguard://vpn.test:51820/")
            .expect("a wireguard endpoint");
        assert_eq!(endpoint.base_url, "wireguard://vpn.test:51820");
        assert_eq!(endpoint.scheme_remote_dns, None);

        // An endpoint is a host and a port and nothing else.
        assert!(normalize_proxy_endpoint(Provider::WireGuard, "wireguard://vpn.test/wg0").is_err());
        assert!(normalize_proxy_endpoint(Provider::WireGuard, "wireguard://vpn.test?a=1").is_err());
        assert!(
            normalize_proxy_endpoint(Provider::WireGuard, "wireguard://vpn.test#peer").is_err()
        );
        assert!(
            normalize_proxy_endpoint(Provider::WireGuard, "wireguard://user:pw@vpn.test").is_err()
        );
        // The scheme has to match the provider, both ways round.
        assert!(normalize_proxy_endpoint(Provider::WireGuard, "ssh://vpn.test").is_err());
        assert!(normalize_proxy_endpoint(Provider::SshTunnel, "wireguard://vpn.test").is_err());

        let mut config = transport_config(Provider::WireGuard, "wireguard://vpn.test");
        assert_eq!(
            transport_proxy_endpoint(&config).expect("wireguard default port"),
            ("vpn.test".to_string(), 51820)
        );
        config.base_url = "wireguard://vpn.test:51821".to_string();
        assert_eq!(
            transport_proxy_endpoint(&config).expect("explicit port"),
            ("vpn.test".to_string(), 51821)
        );
    }

    #[test]
    fn wireguard_tunnels_require_both_keys_and_an_interface_address() {
        let private_key = wg_key(1);
        let peer = wg_key(2);
        let addresses = vec!["10.6.0.2/32".to_string()];

        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &wireguard_auth(Some(&private_key), Some(&peer), &addresses)
            )
            .is_ok()
        );
        // Each of the three is individually required.
        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &wireguard_auth(None, Some(&peer), &addresses)
            )
            .is_err()
        );
        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &wireguard_auth(Some(&private_key), None, &addresses)
            )
            .is_err()
        );
        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &wireguard_auth(Some(&private_key), Some(&peer), &[])
            )
            .is_err()
        );

        // The key parser is the engine's own, so a bad paste is refused here
        // with the same words it would have failed with at connect time, and
        // the message says *which* key.
        let error = validate_tunnel_auth(
            Provider::WireGuard,
            &wireguard_auth(Some("not base64"), Some(&peer), &addresses),
        )
        .expect_err("an unreadable private key");
        assert!(error.to_string().contains("private key"), "{error}");
        let error = validate_tunnel_auth(
            Provider::WireGuard,
            &wireguard_auth(Some(&private_key), Some("not base64"), &addresses),
        )
        .expect_err("an unreadable peer key");
        assert!(error.to_string().contains("peer public key"), "{error}");

        // Pasting our own public key into the peer field is the common
        // mistake, and it can never handshake.
        let own_public = scryer_tunnel::public_key_of(
            &scryer_tunnel::parse_key(&private_key).expect("valid key"),
        );
        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &wireguard_auth(Some(&private_key), Some(&own_public), &addresses)
            )
            .is_err()
        );

        // Addresses and DNS servers are parsed the way the engine will.
        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &wireguard_auth(
                    Some(&private_key),
                    Some(&peer),
                    &["not-an-address".to_string()]
                )
            )
            .is_err()
        );
        let dns = vec!["10.6.0.1".to_string()];
        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &TunnelAuthFields {
                    tunnel_dns_servers: &dns,
                    ..wireguard_auth(Some(&private_key), Some(&peer), &addresses)
                }
            )
            .is_ok()
        );
        let bad_dns = vec!["resolver.test".to_string()];
        assert!(
            validate_tunnel_auth(
                Provider::WireGuard,
                &TunnelAuthFields {
                    tunnel_dns_servers: &bad_dns,
                    ..wireguard_auth(Some(&private_key), Some(&peer), &addresses)
                }
            )
            .is_err(),
            "the `DNS` line takes addresses, not names"
        );
    }

    #[test]
    fn wireguard_link_settings_are_range_checked_and_keepalive_zero_is_legal() {
        let private_key = wg_key(3);
        let peer = wg_key(4);
        let addresses = vec!["10.6.0.2/32".to_string()];
        let with = |mtu: Option<u16>, keepalive: Option<u16>| {
            validate_tunnel_auth(
                Provider::WireGuard,
                &TunnelAuthFields {
                    tunnel_mtu: mtu,
                    tunnel_keepalive_seconds: keepalive,
                    ..wireguard_auth(Some(&private_key), Some(&peer), &addresses)
                },
            )
        };
        assert!(with(None, None).is_ok(), "both may be left to the engine");
        assert!(with(Some(scryer_tunnel::MIN_WIREGUARD_MTU), None).is_ok());
        assert!(with(Some(scryer_tunnel::MAX_WIREGUARD_MTU), None).is_ok());
        assert!(with(Some(scryer_tunnel::MIN_WIREGUARD_MTU - 1), None).is_err());
        assert!(with(Some(scryer_tunnel::MAX_WIREGUARD_MTU + 1), None).is_err());
        // Zero is not out of range: it is how an operator switches keepalive
        // off, and it has to survive validation to reach the column.
        assert!(with(None, Some(0)).is_ok());
        assert!(with(None, Some(u16::MAX)).is_ok());
    }

    #[test]
    fn each_tunnel_family_rejects_the_other_families_fields() {
        const PEM: &str = scryer_tunnel::test_support::CLIENT_ED25519_PEM;
        let private_key = wg_key(5);
        let peer = wg_key(6);
        let addresses = vec!["10.6.0.2/32".to_string()];

        // WireGuard has no user, no password and no passphrase.
        for fields in [
            TunnelAuthFields {
                username: Some("operator"),
                ..wireguard_auth(Some(&private_key), Some(&peer), &addresses)
            },
            TunnelAuthFields {
                password: Some("s3cret"),
                ..wireguard_auth(Some(&private_key), Some(&peer), &addresses)
            },
            TunnelAuthFields {
                private_key_passphrase: Some("phrase"),
                ..wireguard_auth(Some(&private_key), Some(&peer), &addresses)
            },
        ] {
            assert!(validate_tunnel_auth(Provider::WireGuard, &fields).is_err());
        }
        // And remote DNS is a SOCKS concept, so it is refused for WireGuard by
        // the same rule that refuses it for SSH.
        assert!(resolve_remote_dns(Provider::WireGuard, Some(true), None).is_err());

        // Every other provider — SSH included — refuses the WireGuard fields.
        for provider in [
            Provider::Http,
            Provider::Socks4,
            Provider::Socks5,
            Provider::Trawl,
            Provider::SshTunnel,
        ] {
            let base = TunnelAuthFields {
                username: Some("operator"),
                private_key: (provider == Provider::SshTunnel).then_some(PEM),
                ..TunnelAuthFields::default()
            };
            for fields in [
                TunnelAuthFields {
                    peer_public_key: Some(&peer),
                    ..TunnelAuthFields { ..base }
                },
                TunnelAuthFields {
                    preshared_key: Some(&peer),
                    ..TunnelAuthFields { ..base }
                },
                TunnelAuthFields {
                    tunnel_addresses: &addresses,
                    ..TunnelAuthFields { ..base }
                },
                TunnelAuthFields {
                    tunnel_mtu: Some(1420),
                    ..TunnelAuthFields { ..base }
                },
                TunnelAuthFields {
                    tunnel_keepalive_seconds: Some(25),
                    ..TunnelAuthFields { ..base }
                },
            ] {
                assert!(
                    validate_tunnel_auth(provider, &fields).is_err(),
                    "{provider:?} must reject the WireGuard-only fields"
                );
            }
        }
    }

    #[test]
    fn the_tunnel_public_key_is_derived_from_the_private_key_and_only_for_wireguard() {
        let private_key = wg_key(7);
        assert_eq!(
            derive_tunnel_public_key(Provider::WireGuard, Some(&private_key)).expect("derives"),
            Some(scryer_tunnel::public_key_of(
                &scryer_tunnel::parse_key(&private_key).expect("valid key")
            ))
        );
        // No key yet, nothing to derive.
        assert_eq!(
            derive_tunnel_public_key(Provider::WireGuard, None).expect("no key"),
            None
        );
        // An SSH private key is a PEM block, not a WireGuard key, so this
        // column stays empty for every other provider.
        assert_eq!(
            derive_tunnel_public_key(
                Provider::SshTunnel,
                Some(scryer_tunnel::test_support::CLIENT_ED25519_PEM)
            )
            .expect("not a wireguard row"),
            None
        );
    }

    #[test]
    fn a_pasted_address_line_splits_on_its_commas() {
        // `wg` writes `Address = 10.6.0.2/32, fd00::2/128` on one line, and an
        // operator pasting that whole line into one field is at least as likely
        // as filling a repeated input.
        assert_eq!(
            normalize_tunnel_list(Some(vec!["10.6.0.2/32, fd00::2/128".to_string()])),
            Some(vec!["10.6.0.2/32".to_string(), "fd00::2/128".to_string()])
        );
        // Blank entries are dropped, so a trailing comma is not an address.
        assert_eq!(
            normalize_tunnel_list(Some(vec!["10.6.0.2/32,".to_string(), "  ".to_string()])),
            Some(vec!["10.6.0.2/32".to_string()])
        );
        // Omission and clearing stay distinguishable.
        assert_eq!(normalize_tunnel_list(None), None);
        assert_eq!(normalize_tunnel_list(Some(Vec::new())), Some(Vec::new()));
    }

    /// An operator has their `wg` configuration open in front of them, so every
    /// field takes the whole line as readily as the value.
    #[test]
    fn every_field_accepts_a_pasted_configuration_line() {
        assert_eq!(
            normalize_proxy_endpoint(Provider::WireGuard, "Endpoint = vpn.test:51820")
                .expect("a pasted endpoint line")
                .base_url,
            "wireguard://vpn.test:51820"
        );
        assert_eq!(
            normalize_config_value(
                Some("PublicKey = cGVlcg==".to_string()),
                PEER_PUBLIC_KEY_CONFIG_KEYS,
            ),
            Some("cGVlcg==".to_string())
        );
        assert_eq!(
            normalize_config_value(
                Some("PresharedKey=cHNr".to_string()),
                PRESHARED_KEY_CONFIG_KEYS,
            ),
            Some("cHNr".to_string())
        );
        assert_eq!(
            normalize_proxy_private_key(Some("  privatekey = c2VjcmV0  ".to_string())),
            Some("c2VjcmV0".to_string())
        );
        // The whole `[Interface]` block's worth of lines, pasted into the two
        // list fields, means the list it names.
        assert_eq!(
            normalize_tunnel_list(Some(vec![
                "Address = 10.6.0.2/32, fd00::2/128\n# spare\nDNS = 10.6.0.1".to_string(),
            ])),
            Some(vec![
                "10.6.0.2/32".to_string(),
                "fd00::2/128".to_string(),
                "10.6.0.1".to_string(),
            ])
        );

        // A bare value is still a value: the key has to be a *name* this field
        // answers to, so a base64 key that merely ends in `=` is kept whole.
        assert_eq!(
            normalize_config_value(Some("cGVlcg==".to_string()), PEER_PUBLIC_KEY_CONFIG_KEYS),
            Some("cGVlcg==".to_string())
        );
        assert_eq!(
            normalize_config_value(
                Some("Name = value".to_string()),
                PEER_PUBLIC_KEY_CONFIG_KEYS
            ),
            Some("Name = value".to_string())
        );
        // A PEM block is multi-line and is never read as an assignment.
        let pem = "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----";
        assert_eq!(
            normalize_proxy_private_key(Some(pem.to_string())),
            Some(pem.to_string())
        );
        // Comment stripping is for the fields that cannot contain a `#`; a
        // password can contain anything and is left exactly as typed.
        assert_eq!(
            normalize_proxy_credential(Some("hunter2 # not a comment".to_string())),
            Some("hunter2 # not a comment".to_string())
        );
    }

    /// The endpoint field takes what the operator's configuration says, which
    /// is an authority and not a URL.
    #[test]
    fn an_endpoint_without_a_scheme_takes_the_providers_own() {
        for (provider, pasted, expected) in [
            (
                Provider::WireGuard,
                "vpn.test:51820",
                "wireguard://vpn.test:51820",
            ),
            (
                Provider::SshTunnel,
                "seedbox.test:2222",
                "ssh://seedbox.test:2222",
            ),
            (
                Provider::Socks5,
                "127.0.0.1:1080",
                "socks5://127.0.0.1:1080",
            ),
            (
                Provider::Socks4,
                "127.0.0.1:1080",
                "socks4://127.0.0.1:1080",
            ),
            (Provider::Http, "127.0.0.1:3128", "http://127.0.0.1:3128"),
            (Provider::Byparr, "localhost:8191", "http://localhost:8191"),
        ] {
            assert_eq!(
                normalize_proxy_endpoint(provider, pasted)
                    .unwrap_or_else(|error| panic!("{pasted} for {provider:?}: {error:?}"))
                    .base_url,
                expected
            );
        }
        // A bare IPv6 literal is a host, so it is bracketed rather than read as
        // a host and a nonsense port.
        assert_eq!(
            normalize_proxy_endpoint(Provider::WireGuard, "Endpoint = fd00::1")
                .expect("a v6 endpoint")
                .base_url,
            "wireguard://[fd00::1]"
        );
        assert_eq!(
            normalize_proxy_endpoint(Provider::WireGuard, "[fd00::1]:51820")
                .expect("a bracketed v6 endpoint")
                .base_url,
            "wireguard://[fd00::1]:51820"
        );
        // Supplying the missing scheme is forgiveness; rewriting a scheme the
        // operator actually wrote would hide a real mistake.
        assert!(normalize_proxy_endpoint(Provider::WireGuard, "https://vpn.test").is_err());
    }

    #[test]
    fn tunnels_speak_no_solver_protocol_and_choose_no_dns() {
        assert_eq!(
            resolve_new_proxy_protocol(Provider::SshTunnel, None).expect("no protocol"),
            None
        );
        assert!(
            resolve_new_proxy_protocol(
                Provider::SshTunnel,
                Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1)
            )
            .is_err()
        );
        assert!(resolve_remote_dns(Provider::SshTunnel, Some(true), None).is_err());
        assert!(!resolve_remote_dns(Provider::SshTunnel, Some(false), None).expect("off is fine"));
    }

    #[test]
    fn protocol_is_required_for_solvers_and_forbidden_for_transports() {
        assert_eq!(
            resolve_new_proxy_protocol(Provider::Trawl, None).expect("solver default"),
            Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1)
        );
        assert_eq!(
            resolve_new_proxy_protocol(Provider::Socks5, None).expect("transports carry none"),
            None
        );
        assert!(
            resolve_new_proxy_protocol(
                Provider::Http,
                Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
            )
            .is_err()
        );
    }

    #[test]
    fn http3_requires_https_and_accepts_only_optional_basic_credentials() {
        let config = transport_config(Provider::Http3, "https://proxy.example");
        assert!(validate_persisted_proxy_config(&config).is_ok());
        assert_eq!(
            transport_proxy_endpoint(&config).unwrap(),
            ("proxy.example".into(), 443)
        );
        for endpoint in [
            "http://proxy.example",
            "https://proxy.example/path",
            "https://proxy.example?key=secret",
            "https://user:pass@proxy.example",
            "https://proxy.example:0",
        ] {
            assert!(
                normalize_proxy_endpoint(Provider::Http3, endpoint).is_err(),
                "{endpoint}"
            );
        }
        assert!(validate_proxy_credentials(Provider::Http3, Some("user"), Some("secret")).is_ok());
        assert!(validate_proxy_credentials(Provider::Http3, None, Some("secret")).is_err());
        assert!(validate_proxy_credentials(Provider::Http3, Some("user:other"), None).is_err());
        let mut config = config;
        config.private_key_encrypted = Some("not applicable".into());
        assert!(validate_persisted_proxy_config(&config).is_err());
    }

    #[test]
    fn credentials_are_transport_only_and_need_a_username() {
        assert!(validate_proxy_credentials(Provider::Socks5, Some("user"), Some("pass")).is_ok());
        assert!(validate_proxy_credentials(Provider::Trawl, None, None).is_ok());
        assert!(validate_proxy_credentials(Provider::Trawl, Some("user"), None).is_err());
        assert!(validate_proxy_credentials(Provider::Http, None, Some("pass")).is_err());
        assert_eq!(normalize_proxy_credential(Some("  ".into())), None);
        assert_eq!(
            normalize_proxy_credential(Some(" user ".into())),
            Some("user".to_string())
        );
    }

    /// An SSH host's worker is started again when how the host is reached
    /// changes, and not when the configuration is only renamed or saved.
    #[test]
    fn renaming_an_ssh_tunnel_leaves_how_its_hosts_are_reached_alone() {
        use crate::transcoding::ssh_workers::ssh_reach;
        let mut config = transport_config(Provider::SshTunnel, "ssh://127.0.0.1:2222");
        config.username_encrypted = Some("operator".into());
        config.private_key_encrypted = Some("synthetic private key".into());
        let before = ssh_reach(&config);
        assert!(before.is_some());

        let mut renamed = config.clone();
        renamed.name = "Renamed".into();
        renamed.updated_at = config.updated_at + chrono::Duration::seconds(5);
        assert!(ssh_reach(&renamed) == before);

        let mut slower = config.clone();
        slower.request_timeout_seconds = 45;
        assert!(ssh_reach(&slower) != before);
        let mut moved = config.clone();
        moved.base_url = "ssh://127.0.0.1:2223".into();
        assert!(ssh_reach(&moved) != before);
        let mut rekeyed = config.clone();
        rekeyed.private_key_encrypted = Some("another private key".into());
        assert!(ssh_reach(&rekeyed) != before);
    }

    fn transport_config(provider_type: Provider, base_url: &str) -> scryer_domain::ProxyConfig {
        let now = Utc::now();
        scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "transport-1".into(),
            name: "Transport".into(),
            provider_type,
            protocol: None,
            base_url: base_url.to_string(),
            request_timeout_seconds: 5,
            is_enabled: true,
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
        }
    }

    #[test]
    fn remote_dns_selects_the_socks5h_scheme_for_the_client() {
        let mut config = transport_config(Provider::Socks5, "socks5://gateway:1080");
        assert_eq!(
            effective_transport_proxy_url(&config),
            "socks5://gateway:1080"
        );
        config.remote_dns = true;
        assert_eq!(
            effective_transport_proxy_url(&config),
            "socks5h://gateway:1080"
        );
    }

    #[test]
    fn socks_endpoints_default_to_port_1080() {
        let config = transport_config(Provider::Socks5, "socks5://gateway");
        assert_eq!(
            transport_proxy_endpoint(&config).expect("socks default port"),
            ("gateway".to_string(), 1080)
        );
        let config = transport_config(Provider::Http, "http://gateway");
        assert_eq!(
            transport_proxy_endpoint(&config).expect("http default port"),
            ("gateway".to_string(), 80)
        );
    }

    fn tunnel_probe_config(id: &str, base_url: String) -> scryer_domain::ProxyConfig {
        let mut config = crate::tunnel_proxy::tests::tunnel_config();
        config.id = id.to_string();
        config.base_url = base_url;
        config
    }

    /// The probe replaces the earlier "arrives with the tunnel engine" refusal: it
    /// really handshakes, and it reports the fingerprint it learned so the
    /// operator can compare it against their server.
    #[tokio::test(flavor = "multi_thread")]
    async fn the_tunnel_probe_handshakes_and_reports_a_first_use_pin() {
        let server = scryer_tunnel::test_support::SshServerDouble::start(
            scryer_tunnel::test_support::SshServerOptions::default(),
        )
        .await;
        let config = tunnel_probe_config("probe-tunnel", format!("ssh://{}", server.addr()));

        let handshake = crate::tunnel_proxy::probe_tunnel_handshake(&config)
            .await
            .expect("the probe should complete a handshake");
        assert_eq!(
            handshake.fingerprint,
            scryer_tunnel::test_support::HOST_KEY_FINGERPRINT
        );
        assert!(handshake.newly_pinned, "the first handshake pins");
        assert_eq!(handshake.endpoint, format!("operator@{}", server.addr()));

        // Take back what the handshake queued, as the workflow does after it
        // pins directly.
        assert!(
            crate::tunnel_proxy::TunnelHostKeyLedger::shared()
                .take("probe-tunnel")
                .is_some()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_tunnel_probe_names_both_fingerprints_when_the_host_key_changed() {
        let server = scryer_tunnel::test_support::SshServerDouble::start(
            scryer_tunnel::test_support::SshServerOptions {
                host_key_pem: scryer_tunnel::test_support::OTHER_HOST_ED25519_PEM,
                ..scryer_tunnel::test_support::SshServerOptions::default()
            },
        )
        .await;
        let mut config =
            tunnel_probe_config("probe-tunnel-mitm", format!("ssh://{}", server.addr()));
        config.host_key_fingerprint =
            Some(scryer_tunnel::test_support::HOST_KEY_FINGERPRINT.to_string());

        let error = crate::tunnel_proxy::probe_tunnel_handshake(&config)
            .await
            .expect_err("a changed host key must fail the probe");
        assert!(
            error.contains(scryer_tunnel::test_support::HOST_KEY_FINGERPRINT)
                && error.contains(scryer_tunnel::test_support::OTHER_HOST_KEY_FINGERPRINT),
            "the operator needs both fingerprints: {error}"
        );
        assert!(error.contains("reset the pinned host key"), "{error}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_tunnel_probe_rejects_a_private_key_that_is_not_ed25519() {
        let server = scryer_tunnel::test_support::SshServerDouble::start(
            scryer_tunnel::test_support::SshServerOptions::default(),
        )
        .await;
        let mut config =
            tunnel_probe_config("probe-tunnel-ecdsa", format!("ssh://{}", server.addr()));
        config.password_encrypted = None;
        config.private_key_encrypted =
            Some(scryer_tunnel::test_support::ECDSA_P256_PEM.to_string());

        let error = crate::tunnel_proxy::probe_tunnel_handshake(&config)
            .await
            .expect_err("only Ed25519 keys are supported");
        assert!(
            error.starts_with(crate::tunnel_proxy::ED25519_ONLY_PRIVATE_KEY_MESSAGE),
            "{error}"
        );
    }

    #[tokio::test]
    async fn transport_probe_reports_an_unreachable_proxy_endpoint() {
        // Bind and immediately drop, so the port is almost certainly closed.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener should bind");
        let address = listener.local_addr().expect("listener address");
        drop(listener);

        let config = transport_config(Provider::Socks5, &format!("socks5://{address}"));
        let error = probe_transport_proxy_health(&config, None)
            .await
            .expect_err("a closed port is not a working proxy");

        assert!(
            error
                .to_string()
                .contains(TRANSPORT_PROXY_UNREACHABLE_MESSAGE),
            "unexpected message: {error}"
        );
    }

    #[tokio::test]
    async fn transport_probe_without_an_assigned_indexer_checks_the_endpoint_only() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener should bind");
        let address = listener.local_addr().expect("listener address");
        let accepted = tokio::spawn(async move { listener.accept().await.map(|_| ()).is_ok() });

        let config = transport_config(Provider::Socks5, &format!("socks5://{address}"));
        let message = probe_transport_proxy_health(&config, None)
            .await
            .expect("a listening proxy endpoint passes the reachability check");

        assert!(accepted.await.expect("listener task"));
        assert!(
            message.contains("assign an indexer"),
            "the probe must say what it did not verify: {message}"
        );
    }

    #[tokio::test]
    async fn transport_probe_reports_downstream_failures_separately() {
        // A listener that accepts and hangs up is reachable but cannot carry a
        // request, which is exactly the split the messages have to express.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener should bind");
        let address = listener.local_addr().expect("listener address");
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                drop(stream);
            }
        });

        let config = transport_config(Provider::Http, &format!("http://{address}"));
        let error = probe_transport_proxy_health(&config, Some("http://indexer.test/api"))
            .await
            .expect_err("a proxy that hangs up cannot carry the request");

        let message = error.to_string();
        assert!(
            message.contains(TRANSPORT_PROXY_DOWNSTREAM_MESSAGE),
            "reachable-but-broken must not read as unreachable: {message}"
        );
        assert!(!message.contains(TRANSPORT_PROXY_UNREACHABLE_MESSAGE));
    }

    #[tokio::test]
    async fn transport_probe_carries_a_request_through_an_http_proxy() {
        // wiremock answers absolute-form requests the same way it answers
        // origin-form ones, which is enough to prove the client dialled the
        // proxy rather than the destination.
        let proxy = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(407))
            .mount(&proxy)
            .await;

        let config = transport_config(Provider::Http, &proxy.uri());
        let message = probe_transport_proxy_health(&config, Some("http://indexer.test/api"))
            .await
            .expect("any HTTP answer proves the tunnel carries traffic");

        assert!(
            message.contains("HTTP 407"),
            "the probe reports the status rather than judging it: {message}"
        );
        let requests = proxy.received_requests().await.expect("recorded requests");
        assert_eq!(requests.len(), 1);
    }

    fn test_config(
        server: &MockServer,
        provider_type: scryer_domain::ProxyProviderType,
    ) -> scryer_domain::ProxyConfig {
        let now = Utc::now();
        scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "proxy-1".into(),
            name: "Solver".into(),
            provider_type,
            protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            base_url: server.uri(),
            request_timeout_seconds: 60,
            is_enabled: true,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
        }
    }

    fn assert_browser_user_agent(request: &wiremock::Request) {
        assert_eq!(
            request
                .headers
                .get("user-agent")
                .and_then(|value| value.to_str().ok()),
            Some(scryer_outbound_http::PROXY_USER_AGENT)
        );
    }

    #[tokio::test]
    async fn a_routed_solver_is_probed_and_tested_through_its_route() {
        // wiremock answers absolute-form requests, so it stands in for the
        // route; the solver's own name does not resolve and is reached only
        // through it.
        let route = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&route)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {"status": 200, "response": "<html><pre>2001:db8::42</pre></html>"}
            })))
            .expect(1)
            .mount(&route)
            .await;
        let route_config = transport_config(Provider::Http, &route.uri());
        let mut solver = test_config(&route, Provider::Byparr);
        solver.base_url = "http://solver.invalid:8191".into();
        solver.reach_through_proxy_config_id = Some(route_config.id.clone());
        solver.reach_through = Some(Box::new(route_config));

        let health = probe_solver_health(&solver)
            .await
            .expect("the health probe should reach the solver through the route");
        assert_eq!(health, "Byparr health probe returned HTTP 200");
        let (status, body) = fetch_proxy_test_url(&solver, "https://example.com/ip")
            .await
            .expect("the Test button should solve through the route");
        assert_eq!(status, 200);
        assert_eq!(observed_proxy_ip(&body).as_deref(), Some("2001:db8::42"));
        let requests = route.received_requests().await.expect("recorded requests");
        assert_eq!(requests.len(), 2, "both probes must cross the route");
        assert!(
            requests
                .iter()
                .all(|request| request.url.host_str() == Some("solver.invalid")),
            "each request names the solver as its destination"
        );
    }

    #[tokio::test]
    async fn a_solver_with_an_unresolved_route_is_never_probed_directly() {
        let solver_server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&solver_server)
            .await;
        let mut solver = test_config(&solver_server, Provider::Byparr);
        solver.reach_through_proxy_config_id = Some("route-gone".into());

        assert!(probe_solver_health(&solver).await.is_err());
        assert!(
            fetch_proxy_test_url(&solver, "https://example.com/ip")
                .await
                .is_err()
        );
        assert!(
            solver_server
                .received_requests()
                .await
                .expect("recorded requests")
                .is_empty(),
            "an unresolved route must not fall back to the direct solver"
        );
    }

    #[tokio::test]
    async fn trawl_health_endpoint_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let result = probe_solver_health(&test_config(
            &server,
            scryer_domain::ProxyProviderType::Trawl,
        ))
        .await
        .expect("Trawl health probe should succeed");

        assert_eq!(result, "Trawl health probe returned HTTP 200");
        let requests = server.received_requests().await.expect("recorded requests");
        assert_eq!(requests.len(), 1);
        assert_browser_user_agent(&requests[0]);
    }

    #[tokio::test]
    async fn trawl_health_endpoint_preserves_redirect_behavior() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(302).insert_header("location", "/ready"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/ready"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let result = probe_solver_health(&test_config(
            &server,
            scryer_domain::ProxyProviderType::Trawl,
        ))
        .await
        .expect("redirected Trawl health probe should succeed");

        assert_eq!(result, "Trawl health probe returned HTTP 200");
        let requests = server.received_requests().await.expect("recorded requests");
        let redirected = requests
            .iter()
            .find(|request| request.url.path() == "/ready")
            .expect("redirect target request");
        assert_browser_user_agent(redirected);
    }

    #[tokio::test]
    async fn trawl_health_transport_failure_does_not_fallback_to_v1() {
        use tokio::io::AsyncReadExt;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener should bind");
        let address = listener
            .local_addr()
            .expect("test listener should have an address");
        let (probe_done, probe_returned) = tokio::sync::oneshot::channel::<()>();
        let server_task = tokio::spawn(async move {
            let (mut first, _) = listener
                .accept()
                .await
                .expect("health request should connect");
            let mut request = [0_u8; 1024];
            let _ = first.read(&mut request).await;
            drop(first);

            // A fallback connects before the probe can return, so once the
            // probe has returned a second connection is either already queued
            // or never coming. `biased` checks the queue first.
            tokio::select! {
                biased;
                accepted = listener.accept() => if accepted.is_ok() { 2 } else { 1 },
                _ = probe_returned => 1,
            }
        });
        let now = Utc::now();
        let config = scryer_domain::ProxyConfig {
            reach_through_proxy_config_id: None,
            reach_through: None,
            id: "trawl-transport-failure".into(),
            name: "Trawl".into(),
            provider_type: scryer_domain::ProxyProviderType::Trawl,
            protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
            username_encrypted: None,
            password_encrypted: None,
            remote_dns: false,
            base_url: format!("http://{address}"),
            request_timeout_seconds: 60,
            is_enabled: true,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            created_at: now,
            updated_at: now,
            host_key_fingerprint: None,
            host_key_pinned_at: None,
            private_key_encrypted: None,
            private_key_passphrase_encrypted: None,
            peer_public_key: None,
            preshared_key_encrypted: None,
            tunnel_public_key: None,
            tunnel_addresses: Vec::new(),
            tunnel_dns_servers: Vec::new(),
            tunnel_mtu: None,
            tunnel_keepalive_seconds: None,
        };

        let error = probe_solver_health(&config)
            .await
            .expect_err("closed health connection should fail immediately");
        let _ = probe_done.send(());
        let connection_count = server_task.await.expect("test server should join");

        assert!(
            error
                .to_string()
                .contains(crate::challenge_solver::TRAWL_UNREACHABLE_MESSAGE)
        );
        assert_eq!(
            connection_count, 1,
            "the /v1 fallback must not be attempted"
        );
    }

    #[tokio::test]
    async fn trawl_health_fallback_uses_millisecond_v1_timeout() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .and(body_json(serde_json::json!({
                "cmd": "request.get",
                "url": "https://example.com/",
                "maxTimeout": 60_000
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "ok",
                "solution": {
                    "url": "https://example.com/",
                    "status": 200,
                    "response": "<html></html>",
                    "cookies": [],
                    "userAgent": "Trawl"
                }
            })))
            .mount(&server)
            .await;

        let result = probe_solver_health(&test_config(
            &server,
            scryer_domain::ProxyProviderType::Trawl,
        ))
        .await
        .expect("Trawl v1 fallback should succeed");

        assert_eq!(result, "Trawl v1 probe returned HTTP 200");
        let requests = server.received_requests().await.expect("recorded requests");
        let fallback = requests
            .iter()
            .find(|request| request.url.path() == "/v1")
            .expect("v1 fallback request");
        assert_browser_user_agent(fallback);
    }

    #[tokio::test]
    async fn trawl_health_fallback_rejects_malformed_solver_output() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(405))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
            .mount(&server)
            .await;

        let error = probe_solver_health(&test_config(
            &server,
            scryer_domain::ProxyProviderType::Trawl,
        ))
        .await
        .expect_err("malformed Trawl output should fail");

        assert!(
            error
                .to_string()
                .contains(crate::challenge_solver::TRAWL_MALFORMED_MESSAGE)
        );
    }

    #[tokio::test]
    async fn trawl_health_fallback_rejects_error_envelope_with_solution() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "status": "error",
                "message": "Browser pool initializing, retry in a few seconds",
                "solution": {
                    "url": "https://example.com/",
                    "status": 0,
                    "headers": {},
                    "response": "",
                    "cookies": [],
                    "userAgent": ""
                }
            })))
            .mount(&server)
            .await;

        let error = probe_solver_health(&test_config(
            &server,
            scryer_domain::ProxyProviderType::Trawl,
        ))
        .await
        .expect_err("Trawl error envelopes must fail health checks");

        assert!(
            error
                .to_string()
                .contains(crate::challenge_solver::TRAWL_UNAVAILABLE_MESSAGE)
        );
    }

    #[tokio::test]
    async fn trawl_health_fallback_rejects_oversized_solver_output() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![
                b'x';
                SOLVER_HEALTH_RESPONSE_MAX_BYTES
                    + 1
            ]))
            .mount(&server)
            .await;

        let error = probe_solver_health(&test_config(
            &server,
            scryer_domain::ProxyProviderType::Trawl,
        ))
        .await
        .expect_err("oversized Trawl output must fail health checks");

        assert!(
            error
                .to_string()
                .contains(crate::challenge_solver::TRAWL_UNREADABLE_MESSAGE)
        );
    }

    #[tokio::test]
    async fn trawl_health_rate_limit_is_classified_as_solver_unavailable() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/health"))
            .respond_with(ResponseTemplate::new(429))
            .mount(&server)
            .await;

        let error = probe_solver_health(&test_config(
            &server,
            scryer_domain::ProxyProviderType::Trawl,
        ))
        .await
        .expect_err("rate-limited Trawl health should fail");

        assert!(
            error
                .to_string()
                .contains(crate::challenge_solver::TRAWL_UNAVAILABLE_MESSAGE)
        );
    }
}
