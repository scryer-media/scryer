#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceSettings {
    pub tls_cert_path: String,
    pub tls_key_path: String,
    pub trusted_proxy_ips: Vec<String>,
    pub trusted_proxy_override: Option<Vec<String>>,
    pub trusted_proxy_source: String,
    pub public_url: PublicUrlSettings,
}
/// The effective public URL and the read-only addressing facts beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicUrlSettings {
    /// Effective, valid public URL; absent when unset or invalid.
    pub effective: Option<String>,
    pub source: crate::public_url::ConfigValueSource,
    /// Saved value, shown even when the environment overrides it.
    pub saved: Option<String>,
    /// Validation error for the winning value.
    pub error: Option<crate::public_url::PublicUrlError>,
    /// False while `SCRYER_PUBLIC_URL` is set.
    pub editable: bool,
    pub addressing: crate::public_url::InstanceAddressing,
    /// Passkey enrollment, absent when it could not be read.
    pub passkey_enrollment: Option<crate::PasskeyEnrollmentCounts>,
}
/// What saving a proposed public URL would do, computed with the same rules
/// the save and the next start apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicUrlChangePreview {
    /// The stored form of the proposed value; absent for a reset or a
    /// rejected value.
    pub normalized: Option<String>,
    /// Why the proposed value would be refused.
    pub error: Option<crate::public_url::PublicUrlError>,
    pub passkey_impact: crate::public_url::PasskeyImpact,
    pub current_passkey_rp_id: Option<String>,
    pub next_passkey_rp_id: Option<String>,
    pub passkey_enrollment: Option<crate::PasskeyEnrollmentCounts>,
    /// The save must carry an explicit acknowledgement.
    pub acknowledgement_required: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecuritySettings {
    pub form_login_enabled: bool,
    pub session_duration_days: i32,
    pub password_min_length: i32,
    pub skip_login_for_local_ips: bool,
    pub api_keys_restrict_to_system_settings_users: bool,
    /// The saved MCP switch.
    pub mcp_enabled: bool,
    /// The value `SCRYER_MCP_ENABLED` forces, which wins over the saved one.
    pub mcp_enabled_env_override: Option<bool>,
    pub mfa_require_config_step_up: bool,
    pub mfa_require_password_login: bool,
    pub totp_require_jellyfin_login: bool,
    pub totp_require_emby_login: bool,
    /// Host names a request served without a login must use. Empty turns
    /// the check off.
    pub local_trust_allowed_hosts: Vec<String>,
    /// Forwarding headers count only from a listed trusted proxy.
    pub restrict_local_trust_to_trusted_proxies: bool,
}

/// Reads `SCRYER_MCP_ENABLED`. Unset or blank is `Ok(None)`; a value that is
/// not a boolean is an error, which startup refuses.
pub fn mcp_enabled_env_override() -> Result<Option<bool>, String> {
    parse_mcp_enabled_env(std::env::var(MCP_ENABLED_ENV).ok().as_deref())
}

fn parse_mcp_enabled_env(raw: Option<&str>) -> Result<Option<bool>, String> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "y" | "on" => Ok(Some(true)),
        "0" | "false" | "no" | "n" | "off" => Ok(Some(false)),
        _ => Err(format!("{MCP_ENABLED_ENV} must be a valid boolean")),
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateSecuritySettings {
    pub form_login_enabled: bool,
    /// Omission preserves the instance-wide session duration.
    pub session_duration_days: Option<i32>,
    pub password_min_length: i32,
    pub skip_login_for_local_ips: bool,
    /// When absent, preserve the current value without writing this protected setting.
    pub api_keys_restrict_to_system_settings_users: Option<bool>,
    /// When absent, preserve the current value without writing this protected setting.
    pub mcp_enabled: Option<bool>,
    pub mfa_require_config_step_up: bool,
    pub mfa_require_password_login: bool,
    pub totp_require_jellyfin_login: bool,
    pub totp_require_emby_login: Option<bool>,
    /// When absent, preserve the current list without writing this protected setting.
    pub local_trust_allowed_hosts: Option<Vec<String>>,
    /// When absent, preserve the current value without writing this protected setting.
    pub restrict_local_trust_to_trusted_proxies: Option<bool>,
    /// The host the saving request used, checked so a new allowed-host list
    /// cannot refuse it.
    pub request_host: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateServiceSettings {
    pub tls_cert_path: Option<String>,
    pub tls_key_path: Option<String>,
    pub trusted_proxy_ips: Option<Vec<String>>,
    pub reset_trusted_proxy_ips: bool,
    /// Save a public URL. Omission preserves the saved value.
    pub public_url: Option<String>,
    /// Clear the saved public URL.
    pub reset_public_url: bool,
    /// The administrator confirmed that existing passkeys stop working.
    pub acknowledge_passkey_impact: bool,
    /// Save the listening host, applied on the next start. Omission preserves it.
    pub bind_host: Option<String>,
    /// Clear the saved listening host so the next start listens on loopback.
    pub reset_bind_host: bool,
}
impl AppUseCase {
    pub fn trusted_proxy_runtime(&self) -> crate::rate_limit_proxy_policy::TrustedProxyRuntime {
        self.runtime.security.trusted_proxies.clone()
    }

    /// The shared public URL that transport adapters read per request.
    pub fn public_url_runtime(&self) -> crate::public_url::PublicUrlRuntime {
        self.runtime.security.public_url.clone()
    }

    /// The shared local-trust policy that transport adapters read per request.
    pub fn local_trust_runtime(&self) -> crate::local_trust::LocalTrustRuntime {
        self.runtime.security.local_trust.clone()
    }

    /// Install the startup public URL policy and addressing facts. The saved
    /// value is read by the composition root before passkeys are built.
    pub fn install_public_url(
        &self,
        policy: crate::public_url::PublicUrlPolicy,
        addressing: crate::public_url::InstanceAddressing,
    ) {
        self.runtime.security.public_url.install(policy, addressing);
    }

    /// Passkey enrollment counts in one query. A failed read is logged and
    /// reported as unknown so it never fails the settings page.
    async fn passkey_enrollment(&self) -> Option<crate::PasskeyEnrollmentCounts> {
        match self
            .services
            .identity
            .webauthn
            .passkey_enrollment_counts()
            .await
        {
            Ok(counts) => Some(counts),
            Err(error) => {
                tracing::warn!(error = %error, "could not count registered passkeys");
                None
            }
        }
    }

    async fn public_url_settings(&self) -> AppResult<PublicUrlSettings> {
        let policy = self.runtime.security.public_url.snapshot();
        Ok(PublicUrlSettings {
            effective: policy.url().map(|_| {
                policy
                    .configured_value()
                    .unwrap_or_default()
                    .trim_end_matches('/')
                    .to_string()
            }),
            source: policy.source(),
            saved: policy.saved_value().map(str::to_string),
            error: policy.error(),
            editable: policy.environment_value().is_none(),
            addressing: (*self.runtime.security.public_url.addressing()).clone(),
            passkey_enrollment: self.passkey_enrollment().await,
        })
    }

    /// Preview what saving `value` (or clearing it) would do, without saving.
    pub async fn preview_public_url_change(
        &self,
        actor: &User,
        value: Option<&str>,
        reset: bool,
    ) -> AppResult<PublicUrlChangePreview> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let addressing = self.runtime.security.public_url.addressing();
        let mut preview = PublicUrlChangePreview {
            normalized: None,
            error: None,
            passkey_impact: crate::public_url::PasskeyImpact::Unchanged,
            current_passkey_rp_id: addressing.passkey_rp_id.clone(),
            next_passkey_rp_id: addressing.passkey_rp_id.clone(),
            passkey_enrollment: None,
            acknowledgement_required: false,
        };
        let change = match self.validated_public_url_change(value, reset) {
            Ok(change) => change,
            Err(AppError::PublicUrlRejected { message, code }) => {
                preview.error = Some(crate::public_url::PublicUrlError::new(code, message));
                return Ok(preview);
            }
            Err(error) => return Err(error),
        };
        let Some(next) = change else {
            return Ok(preview);
        };
        let (impact, next_rp_id) =
            crate::public_url::passkey_impact_of_saved_value(&addressing, next.as_deref());
        preview.normalized = next;
        preview.passkey_impact = impact;
        if impact != crate::public_url::PasskeyImpact::Unaffected {
            preview.next_passkey_rp_id = next_rp_id;
        }
        preview.passkey_enrollment = self.passkey_enrollment().await;
        preview.acknowledgement_required =
            crate::public_url::passkey_acknowledgement_required(impact, preview.passkey_enrollment);
        Ok(preview)
    }

    /// `Some(Some(url))` saves, `Some(None)` clears, `None` leaves it alone.
    fn validated_public_url_change(
        &self,
        value: Option<&str>,
        reset: bool,
    ) -> AppResult<Option<Option<String>>> {
        if value.is_none() && !reset {
            return Ok(None);
        }
        use crate::public_url::PublicUrlErrorCode;
        let rejected = |code: PublicUrlErrorCode, message: String| AppError::PublicUrlRejected {
            message,
            code,
        };
        if value.is_some() && reset {
            return Err(rejected(
                PublicUrlErrorCode::SaveAndReset,
                "cannot save and reset the public URL together".into(),
            ));
        }
        if self
            .runtime
            .security
            .public_url
            .snapshot()
            .environment_value()
            .is_some()
        {
            return Err(rejected(
                PublicUrlErrorCode::EnvironmentLocked,
                format!(
                    "the public URL is set by {} and cannot be changed here",
                    crate::public_url::PUBLIC_URL_ENV
                ),
            ));
        }
        let Some(value) = value else {
            return Ok(Some(None));
        };
        let base_path = self.runtime.security.public_url.addressing().base_path.clone();
        crate::public_url::normalize_saved_public_url(value, &base_path)
            .map(|saved| Some(Some(saved)))
            .map_err(|error| rejected(error.code, error.message))
    }

    /// `Some(Some(host))` saves, `Some(None)` clears, `None` leaves it alone.
    fn validated_bind_host_change(
        &self,
        value: Option<&str>,
        reset: bool,
    ) -> AppResult<Option<Option<std::net::IpAddr>>> {
        if value.is_none() && !reset {
            return Ok(None);
        }
        if value.is_some() && reset {
            return Err(AppError::validation_refused(
                crate::NetworkReason::BindSaveAndReset,
                "cannot save and reset the listening address together",
            ));
        }
        if !self.runtime.security.public_url.addressing().bind.editable() {
            return Err(AppError::validation_refused(
                crate::NetworkReason::BindEnvPinned,
                format!(
                    "the listening address is set by {} and cannot be changed here",
                    crate::network_bind::BIND_ENV
                ),
            ));
        }
        match value {
            Some(value) => Ok(Some(Some(crate::network_bind::parse_bind_host(value)?))),
            None => Ok(Some(None)),
        }
    }

    /// Save the listening host and report whether the next start changes the
    /// address. The caller holds the service settings lock.
    async fn save_bind_host(
        &self,
        host: Option<std::net::IpAddr>,
        actor_id: Option<String>,
    ) -> AppResult<bool> {
        self.upsert_system_setting_json(
            crate::network_bind::BIND_HOST_KEY,
            &host.map(|host| host.to_string()),
            actor_id,
        )
        .await?;
        let runtime = &self.runtime.security.public_url;
        runtime.set_saved_bind_host(host);
        Ok(runtime.addressing().bind.restart_required())
    }

    /// Store the first-run network choice unless the environment pins the address.
    pub(crate) async fn apply_initial_network_access(
        &self,
        access: crate::network_bind::InitialNetworkAccess,
    ) -> AppResult<crate::network_bind::InitialBindOutcome> {
        let _guard = self.runtime.security.service_settings_lock.lock().await;
        if !self.runtime.security.public_url.addressing().bind.editable() {
            return Ok(crate::network_bind::InitialBindOutcome {
                ignored_because_pinned: true,
                restart_required: false,
            });
        }
        let restart_required = self.save_bind_host(Some(access.host()), None).await?;
        Ok(crate::network_bind::InitialBindOutcome {
            ignored_because_pinned: false,
            restart_required,
        })
    }

    /// Restart the process so a saved listening address takes effect.
    pub async fn restart_for_bind_change(&self, actor: &User) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        if !self
            .runtime
            .security
            .public_url
            .addressing()
            .bind
            .restart_required()
        {
            return Err(AppError::validation_refused(
                crate::NetworkReason::RestartNotRequired,
                "the listening address does not need a restart",
            ));
        }
        let restart = self.application_upgrade_restart_handle().map_err(|_| {
            AppError::validation_refused(
                crate::NetworkReason::RestartUnavailable,
                "this Scryer process cannot restart itself; restart it the way it was started",
            )
        })?;
        tracing::info!("restarting to apply the saved listening address");
        restart.schedule_restart();
        Ok(())
    }

    pub async fn initialize_trusted_proxy_policy(&self, environment: &str) -> AppResult<()> {
        use crate::rate_limit_proxy_policy::{IpMatcher, TRUSTED_PROXIES_KEY, TrustedProxyPolicy};
        let _guard = self.runtime.security.service_settings_lock.lock().await;
        let environment = environment
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .filter_map(|value| {
                if IpMatcher::parse(value).is_some() {
                    Some(value.to_string())
                } else {
                    tracing::warn!("ignoring invalid SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS entry");
                    None
                }
            })
            .collect();
        let saved = self
            .read_setting_json_value::<Option<Vec<String>>>(TRUSTED_PROXIES_KEY, None)
            .await?
            .flatten();
        let policy = TrustedProxyPolicy::new(environment, saved).map_err(|message| AppError::validation_refused(crate::SettingsReason::TrustedProxyPolicyInvalid, message))?;
        self.runtime.security.trusted_proxies.replace(policy);
        Ok(())
    }

    /// Install the saved local-trust policy. Both settings default to off.
    pub async fn initialize_local_trust_policy(&self) -> AppResult<()> {
        let _guard = self.runtime.security.service_settings_lock.lock().await;
        let policy = self.saved_local_trust_policy().await?;
        self.runtime.security.local_trust.replace(policy);
        Ok(())
    }

    async fn saved_local_trust_policy(&self) -> AppResult<crate::local_trust::LocalTrustPolicy> {
        use crate::local_trust::{
            ALLOWED_HOSTS_KEY, LocalTrustPolicy, RESTRICT_TO_TRUSTED_PROXIES_KEY,
            normalize_allowed_host,
        };
        let saved_hosts = self
            .read_setting_json_value::<Option<Vec<String>>>(ALLOWED_HOSTS_KEY, None)
            .await?
            .flatten()
            .unwrap_or_default();
        let mut allowed_hosts: Vec<String> = Vec::new();
        // An entry that is not a host name stays in the list, where it never
        // matches, so a damaged list keeps the check on instead of turning it off.
        for value in saved_hosts.iter().filter(|value| !value.trim().is_empty()) {
            let host = normalize_allowed_host(value).unwrap_or_else(|| {
                tracing::warn!("a saved local-trust allowed host is not a host name");
                value.trim().to_ascii_lowercase()
            });
            if !allowed_hosts.contains(&host) {
                allowed_hosts.push(host);
            }
        }
        let restrict_to_trusted_proxies = self
            .read_setting_bool_value(RESTRICT_TO_TRUSTED_PROXIES_KEY, None)
            .await?
            .unwrap_or(false);
        Ok(LocalTrustPolicy {
            allowed_hosts,
            restrict_to_trusted_proxies,
        })
    }
}
impl AppUseCase {
    pub(crate) async fn load_security_settings(&self) -> AppResult<SecuritySettings> {
        let form_login_enabled = self
            .read_setting_bool_value(FORM_LOGIN_ENABLED_KEY, None)
            .await?
            .unwrap_or(false);
        let password_min_length = self.password_min_length().await?;
        let skip_login_for_local_ips = self
            .read_setting_bool_value(SKIP_LOGIN_FOR_LOCAL_IPS_KEY, None)
            .await?
            .unwrap_or(false);
        let api_keys_restrict_to_system_settings_users = self
            .read_setting_bool_value(API_KEYS_RESTRICT_TO_SYSTEM_SETTINGS_USERS_KEY, None)
            .await?
            .unwrap_or(false);
        let mcp_enabled = self.saved_mcp_enabled().await?;
        let mfa_require_config_step_up = self
            .load_mfa_setting_with_legacy_migration(
                MFA_REQUIRE_CONFIG_STEP_UP_KEY,
                LEGACY_TOTP_REQUIRE_CONFIG_STEP_UP_KEY,
            )
            .await?;
        let totp_require_jellyfin_login = self
            .read_setting_bool_value(TOTP_REQUIRE_JELLYFIN_LOGIN_KEY, None)
            .await?
            .unwrap_or(false);
        let totp_require_emby_login = self
            .read_setting_bool_value(TOTP_REQUIRE_EMBY_LOGIN_KEY, None)
            .await?
            .unwrap_or(false);
        let mfa_require_password_login = self
            .load_mfa_setting_with_legacy_migration(
                MFA_REQUIRE_PASSWORD_LOGIN_KEY,
                LEGACY_TOTP_REQUIRE_PASSWORD_LOGIN_KEY,
            )
            .await?;
        let local_trust = self.saved_local_trust_policy().await?;

        Ok(SecuritySettings {
            form_login_enabled,
            session_duration_days: self.session_duration_days().await?,
            password_min_length,
            skip_login_for_local_ips,
            api_keys_restrict_to_system_settings_users,
            mcp_enabled,
            mcp_enabled_env_override: mcp_enabled_env_override().ok().flatten(),
            mfa_require_config_step_up,
            mfa_require_password_login,
            totp_require_jellyfin_login,
            totp_require_emby_login,
            local_trust_allowed_hosts: local_trust.allowed_hosts,
            restrict_local_trust_to_trusted_proxies: local_trust.restrict_to_trusted_proxies,
        })
    }

    /// Whether the built-in MCP endpoint answers: `SCRYER_MCP_ENABLED` when
    /// set, otherwise the saved switch, which is on unless an operator
    /// turned it off.
    pub async fn mcp_enabled(&self) -> AppResult<bool> {
        if let Some(forced) = mcp_enabled_env_override().ok().flatten() {
            return Ok(forced);
        }
        self.saved_mcp_enabled().await
    }

    async fn saved_mcp_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(MCP_ENABLED_KEY, None)
            .await?
            .unwrap_or(true))
    }
}

impl AppUseCase {
    async fn load_mfa_setting_with_legacy_migration(
        &self,
        key_name: &'static str,
        legacy_key_name: &'static str,
    ) -> AppResult<bool> {
        if let Some(value) = self.read_setting_bool_value(key_name, None).await? {
            return Ok(value);
        }

        let Some(legacy_value) = self.read_setting_bool_value(legacy_key_name, None).await? else {
            return Ok(false);
        };

        self.upsert_system_setting_json(key_name, &legacy_value, None)
            .await?;
        Ok(legacy_value)
    }
}
impl AppUseCase {
    pub async fn security_settings(&self) -> AppResult<SecuritySettings> {
        self.load_security_settings().await
    }
}
impl AppUseCase {
    pub async fn get_security_settings(&self, actor: &User) -> AppResult<SecuritySettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageUsers)
            .await?;
        self.load_security_settings().await
    }
}
impl AppUseCase {
    pub async fn setup_complete(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(SETUP_COMPLETE_KEY, None)
            .await?
            .unwrap_or(false))
    }
}
impl AppUseCase {
    pub async fn complete_setup(&self, actor: &User) -> AppResult<bool> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        self.services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                SETUP_COMPLETE_KEY,
                None,
                encode_setting_json(&true)?,
                "setup-wizard",
                Some(actor.id.clone()),
            )
            .await?;

        Ok(true)
    }

    pub async fn complete_setup_for_source_import(&self, actor: &User, source_import_run_id: Option<&str>) -> AppResult<bool> {
        if let Some(id) = source_import_run_id { self.require_source_import_resolved(actor, id).await?; }
        let completed = self.complete_setup(actor).await?;
        if let Some(id) = source_import_run_id { self.purge_resolved_source_import(id).await?; }
        Ok(completed)
    }
}
impl AppUseCase {
    pub async fn get_service_settings(&self, actor: &User) -> AppResult<ServiceSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let policy = self.runtime.security.trusted_proxies.snapshot();
        Ok(ServiceSettings {
            trusted_proxy_ips: policy.addresses.clone(),
            trusted_proxy_override: policy.override_addresses.clone(),
            trusted_proxy_source: if policy.override_addresses.is_some() {
                "settings"
            } else {
                "environment"
            }
            .to_string(),
            tls_cert_path: self
                .read_setting_string_value(TLS_CERT_PATH_KEY, None)
                .await?
                .unwrap_or_default(),
            tls_key_path: self
                .read_setting_string_value(TLS_KEY_PATH_KEY, None)
                .await?
                .unwrap_or_default(),
            public_url: self.public_url_settings().await?,
        })
    }
}
impl AppUseCase {
    pub async fn update_security_settings(
        &self,
        actor: &User,
        input: UpdateSecuritySettings,
    ) -> AppResult<SecuritySettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageUsers)
            .await?;
        let changes_local_trust = input.local_trust_allowed_hosts.is_some()
            || input.restrict_local_trust_to_trusted_proxies.is_some();
        if input.api_keys_restrict_to_system_settings_users.is_some()
            || input.mcp_enabled.is_some()
            || changes_local_trust
        {
            self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
                .await?;
        }
        let _service_settings_guard = if changes_local_trust {
            Some(self.runtime.security.service_settings_lock.lock().await)
        } else {
            None
        };

        let current = self.load_security_settings().await?;
        // Either change starts admitting callers as the default administrator.
        // Only the change is judged: the form sends every value each time.
        if (current.form_login_enabled && !input.form_login_enabled)
            || (!current.skip_login_for_local_ips && input.skip_login_for_local_ips)
        {
            self.require_may_grant_administrator(actor).await?;
        }
        let local_trust = self.validated_local_trust_change(&current, &input)?;
        let session_duration_days = input
            .session_duration_days
            .unwrap_or(current.session_duration_days);
        if !(1..=365).contains(&session_duration_days) {
            return Err(AppError::validation_refused(crate::SettingsReason::SessionDurationOutOfRange, "session duration must be between 1 and 365 days"));
        }
        let api_keys_restrict_to_system_settings_users = input
            .api_keys_restrict_to_system_settings_users
            .unwrap_or(current.api_keys_restrict_to_system_settings_users);
        let mcp_enabled = input.mcp_enabled.unwrap_or(current.mcp_enabled);
        let totp_require_emby_login = input
            .totp_require_emby_login
            .unwrap_or(current.totp_require_emby_login);

        if input.password_min_length < PASSWORD_MIN_LENGTH_MIN as i32 {
            return Err(AppError::validation_refused(crate::SettingsReason::PasswordMinimumLengthOutOfRange, format!(
                "password minimum length must be at least {PASSWORD_MIN_LENGTH_MIN}"
            )));
        }

        if input.mfa_require_config_step_up
            && self
                .services
                .identity
                .totp
                .get_credential_for_user(&actor.id)
                .await?
                .is_none()
            && !self.can_step_up_with_provider(&actor.id).await?
        {
            return Err(AppError::TotpEnrollmentRequired(
                "enable TOTP for your account before requiring TOTP for system configuration"
                    .into(),
            ));
        }

        if !current.form_login_enabled && input.form_login_enabled {
            if self
                .existing_default_admin_uses_bootstrap_password()
                .await?
            {
                return Err(AppError::validation_refused(crate::SettingsReason::ChangeDefaultAdminPasswordBeforeEnablingFormLogin, "change the default admin password before enabling form login"));
            }
            if !self.usable_admin_login_exists().await? {
                return Err(AppError::validation_refused(crate::SettingsReason::ConfigureEnabledFullAdministratorLoginBeforeEnablingFormLogin, "configure an enabled full administrator login before enabling form login"
                        ));
            }
        }

        if current.form_login_enabled && !input.form_login_enabled {
            if self
                .runtime
                .security
                .default_admin_disabled
                .load(std::sync::atomic::Ordering::SeqCst)
            {
                return Err(AppError::validation_refused(crate::SettingsReason::FormLoginRequiredDefaultAdminDisabled, "form login cannot be turned off while SCRYER_DISABLE_DEFAULT_ADMIN is true, because running without login uses the default admin account; remove that setting and restart first"));
            }
            self.find_or_create_default_user().await?;
        }

        self.upsert_system_setting_json(
            FORM_LOGIN_ENABLED_KEY,
            &input.form_login_enabled,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            PASSWORD_MIN_LENGTH_KEY,
            &input.password_min_length,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SKIP_LOGIN_FOR_LOCAL_IPS_KEY,
            &input.skip_login_for_local_ips,
            Some(actor.id.clone()),
        )
        .await?;
        if input.session_duration_days.is_some() {
            self.upsert_system_setting_json(
                settings::keys::SESSION_DURATION_DAYS_KEY,
                &session_duration_days,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(value) = input.api_keys_restrict_to_system_settings_users {
            self.upsert_system_setting_json(
                API_KEYS_RESTRICT_TO_SYSTEM_SETTINGS_USERS_KEY,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(value) = input.mcp_enabled {
            self.upsert_system_setting_json(MCP_ENABLED_KEY, &value, Some(actor.id.clone()))
                .await?;
        }
        self.upsert_system_setting_json(
            MFA_REQUIRE_CONFIG_STEP_UP_KEY,
            &input.mfa_require_config_step_up,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            TOTP_REQUIRE_JELLYFIN_LOGIN_KEY,
            &input.totp_require_jellyfin_login,
            Some(actor.id.clone()),
        )
        .await?;
        if let Some(value) = input.totp_require_emby_login {
            self.upsert_system_setting_json(
                TOTP_REQUIRE_EMBY_LOGIN_KEY,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        }
        self.upsert_system_setting_json(
            MFA_REQUIRE_PASSWORD_LOGIN_KEY,
            &input.mfa_require_password_login,
            Some(actor.id.clone()),
        )
        .await?;
        if input.local_trust_allowed_hosts.is_some() {
            self.upsert_system_setting_json(
                crate::local_trust::ALLOWED_HOSTS_KEY,
                &local_trust.allowed_hosts,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(value) = input.restrict_local_trust_to_trusted_proxies {
            self.upsert_system_setting_json(
                crate::local_trust::RESTRICT_TO_TRUSTED_PROXIES_KEY,
                &value,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if changes_local_trust {
            self.runtime.security.local_trust.replace(local_trust.clone());
        }

        if !current.form_login_enabled && input.form_login_enabled {
            self.revoke_authless_oauth_refresh_grants("form_login_enabled")
                .await?;
        }

        let mut saved_keys = vec![
            FORM_LOGIN_ENABLED_KEY.to_string(),
            PASSWORD_MIN_LENGTH_KEY.to_string(),
            SKIP_LOGIN_FOR_LOCAL_IPS_KEY.to_string(),
            MFA_REQUIRE_CONFIG_STEP_UP_KEY.to_string(),
            MFA_REQUIRE_PASSWORD_LOGIN_KEY.to_string(),
            TOTP_REQUIRE_JELLYFIN_LOGIN_KEY.to_string(),
        ];
        if input.api_keys_restrict_to_system_settings_users.is_some() {
            saved_keys.push(API_KEYS_RESTRICT_TO_SYSTEM_SETTINGS_USERS_KEY.to_string());
        }
        if input.mcp_enabled.is_some() {
            saved_keys.push(MCP_ENABLED_KEY.to_string());
        }
        if input.totp_require_emby_login.is_some() {
            saved_keys.push(TOTP_REQUIRE_EMBY_LOGIN_KEY.to_string());
        }
        if input.session_duration_days.is_some() {
            saved_keys.push(settings::keys::SESSION_DURATION_DAYS_KEY.to_string());
        }
        if input.local_trust_allowed_hosts.is_some() {
            saved_keys.push(crate::local_trust::ALLOWED_HOSTS_KEY.to_string());
        }
        if input.restrict_local_trust_to_trusted_proxies.is_some() {
            saved_keys.push(crate::local_trust::RESTRICT_TO_TRUSTED_PROXIES_KEY.to_string());
        }
        self.emit_settings_saved(actor, "security_settings", None, saved_keys)
            .await;

        Ok(SecuritySettings {
            form_login_enabled: input.form_login_enabled,
            session_duration_days,
            password_min_length: input.password_min_length,
            skip_login_for_local_ips: input.skip_login_for_local_ips,
            api_keys_restrict_to_system_settings_users,
            mcp_enabled,
            mcp_enabled_env_override: current.mcp_enabled_env_override,
            mfa_require_config_step_up: input.mfa_require_config_step_up,
            mfa_require_password_login: input.mfa_require_password_login,
            totp_require_jellyfin_login: input.totp_require_jellyfin_login,
            totp_require_emby_login,
            local_trust_allowed_hosts: local_trust.allowed_hosts,
            restrict_local_trust_to_trusted_proxies: local_trust.restrict_to_trusted_proxies,
        })
    }

    /// The local-trust policy a security save would install, refused when a
    /// host is invalid, when the list would refuse the saving request's own
    /// host, or when the proxy restriction would have no proxy to trust.
    fn validated_local_trust_change(
        &self,
        current: &SecuritySettings,
        input: &UpdateSecuritySettings,
    ) -> AppResult<crate::local_trust::LocalTrustPolicy> {
        use crate::local_trust::{
            AllowedHostsError, LocalTrustPolicy, MAX_ALLOWED_HOSTS, normalize_allowed_hosts,
        };
        let allowed_hosts = match &input.local_trust_allowed_hosts {
            Some(values) => normalize_allowed_hosts(values).map_err(|error| match error {
                AllowedHostsError::Invalid(value) => AppError::validation_refused(
                    crate::SettingsReason::LocalTrustHostInvalid,
                    format!("\"{value}\" is not a host name or IP address"),
                ),
                AllowedHostsError::TooMany => AppError::validation_refused(
                    crate::SettingsReason::LocalTrustHostInvalid,
                    format!("the allowed host list holds at most {MAX_ALLOWED_HOSTS} names"),
                ),
            })?,
            None => current.local_trust_allowed_hosts.clone(),
        };
        let policy = LocalTrustPolicy {
            allowed_hosts,
            restrict_to_trusted_proxies: input
                .restrict_local_trust_to_trusted_proxies
                .unwrap_or(current.restrict_local_trust_to_trusted_proxies),
        };
        if input.local_trust_allowed_hosts.is_some() {
            let public_url_host = self
                .runtime
                .security
                .public_url
                .snapshot()
                .url()
                .and_then(|url| url.host_str().map(str::to_string));
            if !policy.allows_host(input.request_host.as_deref(), public_url_host.as_deref()) {
                return Err(AppError::validation_refused(
                    crate::SettingsReason::LocalTrustHostsWouldLockOut,
                    "the allowed host list must include the host you are using to reach Scryer",
                ));
            }
        }
        if input.restrict_local_trust_to_trusted_proxies == Some(true)
            && self
                .runtime
                .security
                .trusted_proxies
                .snapshot()
                .addresses
                .is_empty()
        {
            return Err(AppError::validation_refused(
                crate::SettingsReason::LocalTrustProxyListEmpty,
                "add a trusted proxy before restricting local trust to listed proxies",
            ));
        }
        Ok(policy)
    }
}
impl AppUseCase {
    pub async fn update_service_settings(
        &self,
        actor: &User,
        input: UpdateServiceSettings,
    ) -> AppResult<ServiceSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        use crate::rate_limit_proxy_policy::{TRUSTED_PROXIES_KEY, TrustedProxyPolicy};
        let _guard = self.runtime.security.service_settings_lock.lock().await;
        if input.reset_trusted_proxy_ips && input.trusted_proxy_ips.is_some() {
            return Err(AppError::validation_refused(crate::SettingsReason::CannotSaveResetTrustedProxiesTogether, "cannot save and reset trusted proxies together"));
        }
        let policy = if input.reset_trusted_proxy_ips || input.trusted_proxy_ips.is_some() {
            let saved = input.trusted_proxy_ips.map(|values| {
                values
                    .into_iter()
                    .map(|value| value.trim().to_string())
                    .collect()
            });
            Some(
                TrustedProxyPolicy::new(
                    self.runtime
                        .security
                        .trusted_proxies
                        .snapshot()
                        .environment_addresses
                        .clone(),
                    saved,
                )
                .map_err(|message| AppError::validation_refused(crate::SettingsReason::TrustedProxyPolicyInvalid, message))?,
            )
        } else {
            None
        };
        if policy
            .as_ref()
            .is_some_and(|policy| policy.addresses.is_empty())
            && self
                .runtime
                .security
                .local_trust
                .snapshot()
                .restrict_to_trusted_proxies
        {
            return Err(AppError::validation_refused(
                crate::SettingsReason::LocalTrustProxyListEmpty,
                "turn off restricting local trust to listed proxies before emptying the trusted proxy list",
            ));
        }
        let public_url = self.validated_public_url_change(
            input.public_url.as_deref(),
            input.reset_public_url,
        )?;
        let bind_host =
            self.validated_bind_host_change(input.bind_host.as_deref(), input.reset_bind_host)?;
        if let Some(next) = &public_url {
            let addressing = self.runtime.security.public_url.addressing();
            let (impact, _) =
                crate::public_url::passkey_impact_of_saved_value(&addressing, next.as_deref());
            if impact.breaks_existing_passkeys()
                && !input.acknowledge_passkey_impact
                && crate::public_url::passkey_acknowledgement_required(
                    impact,
                    self.passkey_enrollment().await,
                )
            {
                return Err(AppError::PublicUrlRejected {
                    message: "this change stops registered passkeys from working after the next \
                              restart; confirm it explicitly to save"
                        .into(),
                    code: crate::public_url::PublicUrlErrorCode::PasskeyAcknowledgementRequired,
                });
            }
        }
        let mut saved_keys = Vec::new();
        for (key, value) in [
            (TLS_CERT_PATH_KEY, input.tls_cert_path),
            (TLS_KEY_PATH_KEY, input.tls_key_path),
        ] {
            if let Some(value) = value {
                self.upsert_system_setting_json(key, &value.trim(), Some(actor.id.clone()))
                    .await?;
                saved_keys.push(key.to_string());
            }
        }
        if let Some(policy) = policy {
            self.upsert_system_setting_json(
                TRUSTED_PROXIES_KEY,
                &policy.override_addresses,
                Some(actor.id.clone()),
            )
            .await?;
            self.runtime.security.trusted_proxies.replace(policy);
            saved_keys.push(TRUSTED_PROXIES_KEY.to_string());
        }
        if let Some(saved) = public_url {
            use crate::public_url::{PUBLIC_URL_KEY, PublicUrlPolicy};
            self.upsert_system_setting_json(PUBLIC_URL_KEY, &saved, Some(actor.id.clone()))
                .await?;
            let current = self.runtime.security.public_url.snapshot();
            self.runtime.security.public_url.replace(PublicUrlPolicy::new(
                current.environment_value(),
                saved.as_deref(),
            ));
            saved_keys.push(PUBLIC_URL_KEY.to_string());
        }
        if let Some(host) = bind_host {
            self.save_bind_host(host, Some(actor.id.clone())).await?;
            saved_keys.push(crate::network_bind::BIND_HOST_KEY.to_string());
        }
        self.emit_settings_saved(actor, "service_settings", None, saved_keys)
            .await;

        self.get_service_settings(actor).await
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod mcp_enabled_env_tests {
    use super::parse_mcp_enabled_env;

    #[test]
    fn unset_or_blank_leaves_the_saved_switch_in_charge() {
        assert_eq!(parse_mcp_enabled_env(None), Ok(None));
        assert_eq!(parse_mcp_enabled_env(Some("  ")), Ok(None));
    }

    #[test]
    fn boolean_spellings_force_the_switch() {
        for on in ["1", "true", "TRUE", " yes ", "y", "on"] {
            assert_eq!(parse_mcp_enabled_env(Some(on)), Ok(Some(true)), "{on}");
        }
        for off in ["0", "false", "False", "no", "n", "off"] {
            assert_eq!(parse_mcp_enabled_env(Some(off)), Ok(Some(false)), "{off}");
        }
    }

    #[test]
    fn anything_else_is_refused() {
        assert!(parse_mcp_enabled_env(Some("disabled")).is_err());
    }
}
