use super::*;
use crate::mutation::*;
use crate::parse_required_datetime;
use chrono::Utc;
use graphql_turbo::{Error, Result as GqlResult};
use scryer_application::{
    AppError, MediaServerConnectionDraft, MediaServerConnectionPatch, QualityProfile,
    QualityProfileCriteria,
};
use scryer_interface_core::to_gql_error;
use scryer_interface_media::mappers::from_user_with_auth_factor_status;
use scryer_interface_media::types::*;

pub(crate) fn parse_import_mode_input(
    raw: Option<ImportModeValue>,
) -> Option<scryer_domain::ImportMode> {
    raw.map(Into::into)
}

pub(crate) fn media_server_app_permissions(
    permissions: Option<Vec<AppPermissionValue>>,
) -> scryer_domain::AppPermissionMask {
    scryer_domain::AppPermissionMask::from_permissions(
        permissions
            .unwrap_or_default()
            .into_iter()
            .map(AppPermissionValue::into_domain),
    )
}

pub(crate) fn resolve_mfa_route_requirement(
    generic: Option<bool>,
    legacy: Option<bool>,
    route: &str,
) -> GqlResult<Option<bool>> {
    if let (Some(generic), Some(legacy)) = (generic, legacy)
        && generic != legacy
    {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::LoginMfaConflict,
            format!("conflicting MFA requirements for {route} login"),
        )));
    }
    Ok(generic.or(legacy))
}

pub(crate) fn media_server_library_grants(
    grants: Option<Vec<MediaServerDefaultLibraryGrantInput>>,
) -> Vec<scryer_domain::MediaServerDefaultLibraryGrant> {
    grants
        .unwrap_or_default()
        .into_iter()
        .map(|grant| scryer_domain::MediaServerDefaultLibraryGrant {
            library_id: grant.library_id.to_string(),
            permissions: scryer_domain::LibraryPermissionMask::from_permissions(
                grant
                    .permissions
                    .into_iter()
                    .map(LibraryPermissionValue::into_domain),
            )
            .normalized_for_storage(),
        })
        .collect()
}

pub(crate) fn media_server_path_mappings(
    mappings: Option<Vec<MediaServerPathMappingInput>>,
) -> Vec<scryer_domain::MediaServerPathMapping> {
    mappings
        .unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(index, mapping)| scryer_domain::MediaServerPathMapping {
            source_path: mapping.source_path,
            destination_path: mapping.destination_path,
            sort_order: index as i64,
        })
        .collect()
}

pub(crate) fn ensure_media_server_login_allowed(
    requested_login_enabled: Option<bool>,
    effective_form_login_enabled: bool,
) -> Result<(), AppError> {
    if requested_login_enabled.unwrap_or(false) && !effective_form_login_enabled {
        Err(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::LoginFormRequired,
            MEDIA_SERVER_LOGIN_REQUIRES_FORM_LOGIN,
        ))
    } else {
        Ok(())
    }
}

pub(crate) fn media_server_draft(
    input: CreateMediaServerConnectionInput,
) -> MediaServerConnectionDraft {
    MediaServerConnectionDraft {
        provider: input.provider.into_domain(),
        display_name: input.display_name,
        base_url: input.base_url,
        external_url: input.external_url,
        enabled: input.enabled.unwrap_or(true),
        login_enabled: input.login_enabled.unwrap_or(false),
        linking_enabled: input.linking_enabled.unwrap_or(false),
        auto_add_enabled: input.auto_add_enabled.unwrap_or(false),
        default_app_permissions: media_server_app_permissions(input.default_app_permissions),
        default_library_grants: media_server_library_grants(input.default_library_grants),
        machine_id: input.machine_id,
        plex_auth_token: input.plex_auth_token,
        plex_server_id: input.plex_server_id,
        api_key: input.api_key,
        admin_username: input.admin_username,
        admin_password: input.admin_password,
        emby_connection_mode: input.emby_connection_mode.map(emby_connection_mode),
        emby_local_setup_method: input.emby_local_setup_method.map(emby_local_setup_method),
        emby_connect_enabled: input.emby_connect_enabled,
        emby_connect_username_or_email: input.emby_connect_username_or_email,
        emby_connect_password: input.emby_connect_password,
        emby_connect_server_id: input.emby_connect_server_id,
        silo_api_url: input.silo_api_url,
        path_mappings: media_server_path_mappings(input.path_mappings),
    }
}

pub(crate) fn media_server_patch(
    input: UpdateMediaServerConnectionInput,
) -> MediaServerConnectionPatch {
    MediaServerConnectionPatch {
        id: input.id.to_string(),
        provider: input.provider.map(MediaServerProviderValue::into_domain),
        display_name: input.display_name,
        base_url: input.base_url,
        external_url: input.external_url,
        enabled: input.enabled,
        login_enabled: input.login_enabled,
        linking_enabled: input.linking_enabled,
        auto_add_enabled: input.auto_add_enabled,
        default_app_permissions: input
            .default_app_permissions
            .map(|permissions| media_server_app_permissions(Some(permissions))),
        default_library_grants: input
            .default_library_grants
            .map(|grants| media_server_library_grants(Some(grants))),
        machine_id: input.machine_id,
        clear_machine_id: input.clear_machine_id.unwrap_or(false),
        plex_auth_token: input.plex_auth_token,
        plex_server_id: input.plex_server_id,
        api_key: input.api_key,
        clear_api_key: input.clear_api_key.unwrap_or(false),
        admin_username: input.admin_username,
        admin_password: input.admin_password,
        emby_connection_mode: input.emby_connection_mode.map(emby_connection_mode),
        emby_local_setup_method: input.emby_local_setup_method.map(emby_local_setup_method),
        emby_connect_enabled: input.emby_connect_enabled,
        emby_connect_username_or_email: input.emby_connect_username_or_email,
        emby_connect_password: input.emby_connect_password,
        emby_connect_server_id: input.emby_connect_server_id,
        silo_api_url: input.silo_api_url,
        path_mappings: input
            .path_mappings
            .map(|mappings| media_server_path_mappings(Some(mappings))),
    }
}

pub(crate) fn emby_connection_mode(
    value: EmbyConnectionModeValue,
) -> scryer_application::EmbyConnectionMode {
    match value {
        EmbyConnectionModeValue::Local => scryer_application::EmbyConnectionMode::Local,
        EmbyConnectionModeValue::Connect => scryer_application::EmbyConnectionMode::Connect,
    }
}

pub(crate) fn emby_local_setup_method(
    value: EmbyLocalSetupMethodValue,
) -> scryer_application::EmbyLocalSetupMethod {
    match value {
        EmbyLocalSetupMethodValue::ApiKey => scryer_application::EmbyLocalSetupMethod::ApiKey,
        EmbyLocalSetupMethodValue::AdminCredentials => {
            scryer_application::EmbyLocalSetupMethod::AdminCredentials
        }
    }
}

pub(crate) fn emby_connect_user_type(
    value: scryer_application::EmbyConnectUserType,
) -> EmbyConnectUserTypeValue {
    match value {
        scryer_application::EmbyConnectUserType::LinkedUser => EmbyConnectUserTypeValue::LinkedUser,
        scryer_application::EmbyConnectUserType::Guest => EmbyConnectUserTypeValue::Guest,
        scryer_application::EmbyConnectUserType::Unknown => EmbyConnectUserTypeValue::Unknown,
    }
}

pub(crate) fn emby_connect_address_status(
    value: scryer_application::EmbyConnectAddressStatus,
) -> EmbyConnectAddressStatusValue {
    match value {
        scryer_application::EmbyConnectAddressStatus::Reachable => {
            EmbyConnectAddressStatusValue::Reachable
        }
        scryer_application::EmbyConnectAddressStatus::Unreachable => {
            EmbyConnectAddressStatusValue::Unreachable
        }
        scryer_application::EmbyConnectAddressStatus::InvalidUrl => {
            EmbyConnectAddressStatusValue::InvalidUrl
        }
        scryer_application::EmbyConnectAddressStatus::ServerIdMismatch => {
            EmbyConnectAddressStatusValue::ServerIdMismatch
        }
    }
}

pub(crate) fn from_webauthn_challenge_start(
    challenge: scryer_application::WebauthnChallengeStart,
) -> WebauthnChallengePayload {
    WebauthnChallengePayload {
        challenge_id: challenge.challenge_id.into(),
        options_json: scryer_interface_media::mappers::json_string_to_value(challenge.options_json),
        expires_at: parse_required_datetime(&challenge.expires_at, "WebAuthn challenge expires_at"),
    }
}

pub(crate) fn from_totp_enrollment_start(
    start: scryer_application::TotpEnrollmentStart,
) -> TotpEnrollmentStartPayload {
    TotpEnrollmentStartPayload {
        challenge_id: start.challenge_id.into(),
        otpauth_url: start.otpauth_url,
        secret_base32: start.secret_base32,
        expires_at: parse_required_datetime(&start.expires_at, "TOTP enrollment expires_at"),
    }
}

pub(crate) fn from_totp_enrollment_complete(
    complete: scryer_application::TotpEnrollmentComplete,
) -> TotpEnrollmentCompletePayload {
    TotpEnrollmentCompletePayload {
        status: from_totp_status(complete.status),
        recovery_codes: complete.recovery_codes,
    }
}

/// The addresses another device can open: every approved origin that is not
/// this device talking to itself.
pub(crate) fn other_device_addresses(approved_origins: &[String]) -> Vec<String> {
    approved_origins
        .iter()
        .filter(|origin| {
            let Some((_, authority)) = origin.split_once("://") else {
                return false;
            };
            match authority.parse::<std::net::SocketAddr>() {
                Ok(address) => !address.ip().is_loopback(),
                // A name: the public address the operator set.
                Err(_) => {
                    let host = authority
                        .rsplit_once(':')
                        .map_or(authority, |(host, _)| host);
                    !host.eq_ignore_ascii_case("localhost")
                }
            }
        })
        .cloned()
        .collect()
}

fn whole_seconds(duration: std::time::Duration) -> i32 {
    i32::try_from(duration.as_secs().max(1)).unwrap_or(i32::MAX)
}

pub(crate) fn device_pairing_payload(
    offer: scryer_application::identity::pairing::PairingOffer,
    addresses: Vec<String>,
) -> DevicePairingPayload {
    use scryer_application::identity::pairing::PairingOffer;
    match offer {
        PairingOffer::Code {
            code,
            expires_in,
            lifetime,
        } => DevicePairingPayload {
            state: DevicePairingStateValue::Code,
            code: Some(code),
            expires_in_seconds: Some(whole_seconds(expires_in)),
            lifetime_seconds: Some(whole_seconds(lifetime)),
            resumes_in_seconds: None,
            addresses,
        },
        PairingOffer::Paused { resumes_in } => DevicePairingPayload {
            state: DevicePairingStateValue::Paused,
            code: None,
            expires_in_seconds: None,
            lifetime_seconds: None,
            resumes_in_seconds: Some(whole_seconds(resumes_in)),
            addresses,
        },
    }
}

pub(crate) async fn login_payload_from_user(
    app: &scryer_application::AppUseCase,
    user: scryer_domain::User,
    mfa_verified_until: Option<chrono::DateTime<Utc>>,
    mfa_step_up_verified_until: Option<chrono::DateTime<Utc>>,
    persist_session: bool,
    expected_auth_session_version: Option<&Option<String>>,
    issue: SessionIssue,
) -> Result<LoginPayload, Error> {
    let user = app
        .load_user_for_auth_payload(&user)
        .await
        .map_err(to_gql_error)?;
    let password_change_required = user.password_change_required
        && !scryer_application::identity::signed_in_with_single_sign_on(&user);
    let token = if password_change_required {
        app.issue_password_change_required_token(
            &user,
            mfa_verified_until,
            persist_session,
            expected_auth_session_version,
        )
        .await
    } else {
        match expected_auth_session_version {
            Some(expected_auth_session_version) => {
                app.issue_access_token_with_mfa_and_persistence_at_auth_session_version(
                    &user,
                    mfa_verified_until,
                    mfa_step_up_verified_until,
                    persist_session,
                    expected_auth_session_version,
                )
                .await
            }
            None => {
                app.issue_access_token_with_mfa_and_persistence(
                    &user,
                    mfa_verified_until,
                    mfa_step_up_verified_until,
                    persist_session,
                )
                .await
            }
        }
    }
    .map_err(to_gql_error)?;
    if issue == SessionIssue::SignIn && !password_change_required {
        app.record_interactive_sign_in(&user.id).await;
    }
    let auth_factor_status = app
        .user_auth_factor_status(&user.id)
        .await
        .map_err(to_gql_error)?;
    let expires_at = Utc::now()
        + chrono::Duration::seconds(if password_change_required {
            app.mfa_enrollment_token_lifetime()
        } else {
            app.token_lifetime().await.map_err(to_gql_error)?
        });
    Ok(LoginPayload {
        token,
        user: from_user_with_auth_factor_status(user, auth_factor_status),
        expires_at,
        mfa_verified_until,
        security_action_verified_until: (!password_change_required)
            .then(|| app.security_action_verified_until()),
        mfa_enrollment_required: false,
        password_change_required,
        persist_session,
    })
}

pub(crate) async fn login_mfa_enrollment_payload_from_user(
    app: &scryer_application::AppUseCase,
    user: scryer_domain::User,
    persist_session: bool,
    _password_change_required_after_enrollment: bool,
    expected_auth_session_version: &Option<String>,
) -> Result<LoginPayload, Error> {
    let user = app
        .load_user_for_auth_payload(&user)
        .await
        .map_err(to_gql_error)?;
    let password_change_required_after_enrollment = user.password_change_required;
    let token = app
        .issue_mfa_enrollment_token(
            &user,
            persist_session,
            password_change_required_after_enrollment,
            Some(expected_auth_session_version),
        )
        .await
        .map_err(to_gql_error)?;
    let auth_factor_status = app
        .user_auth_factor_status(&user.id)
        .await
        .map_err(to_gql_error)?;
    let expires_at = Utc::now() + chrono::Duration::seconds(app.mfa_enrollment_token_lifetime());
    Ok(LoginPayload {
        token,
        user: from_user_with_auth_factor_status(user, auth_factor_status),
        expires_at,
        mfa_verified_until: None,
        security_action_verified_until: None,
        mfa_enrollment_required: true,
        password_change_required: false,
        persist_session,
    })
}

pub(crate) fn normalize_quality_profile(profile: QualityProfile) -> QualityProfile {
    let normalize_list = |values: Vec<String>| {
        let mut seen = std::collections::HashSet::new();
        values
            .into_iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .filter(|value| seen.insert(value.to_ascii_lowercase()))
            .collect::<Vec<_>>()
    };

    let normalize_quality_tiers = |values: Vec<String>| {
        let mut seen = std::collections::HashSet::new();
        values
            .into_iter()
            .map(|value| value.trim().to_ascii_uppercase())
            .filter(|value| !value.is_empty())
            .filter(|value| seen.insert(value.clone()))
            .collect::<Vec<_>>()
    };

    let normalize_video_codec_list = |values: Vec<scryer_application::VideoCodec>| {
        let mut seen = std::collections::HashSet::new();
        values
            .into_iter()
            .filter(|codec| seen.insert(codec.to_string()))
            .collect::<Vec<_>>()
    };
    let normalize_source_list = |values: Vec<scryer_application::ReleaseSource>| {
        let mut seen = std::collections::HashSet::new();
        values
            .into_iter()
            .filter(|source| seen.insert(source.to_string()))
            .collect::<Vec<_>>()
    };
    let normalize_audio_codec_list = |values: Vec<scryer_application::AudioCodec>| {
        let mut seen = std::collections::HashSet::new();
        values
            .into_iter()
            .filter(|codec| seen.insert(codec.to_string()))
            .collect::<Vec<_>>()
    };

    let criteria = profile.criteria;
    let mut facet_persona_overrides = std::collections::HashMap::new();
    for (scope, persona) in criteria.facet_persona_overrides {
        if let Some(scope) = ContentScopeValue::parse(&scope) {
            facet_persona_overrides.insert(scope.as_scope_id().to_string(), persona);
        }
    }

    QualityProfile {
        id: profile.id.trim().to_string(),
        name: profile.name.trim().to_string(),
        criteria: QualityProfileCriteria {
            quality_tiers: normalize_quality_tiers(criteria.quality_tiers),
            archival_quality: criteria
                .archival_quality
                .map(|value| value.trim().to_ascii_uppercase())
                .filter(|value| !value.is_empty()),
            allow_unknown_quality: criteria.allow_unknown_quality,
            source_allowlist: normalize_source_list(criteria.source_allowlist),
            source_blocklist: normalize_source_list(criteria.source_blocklist),
            video_codec_allowlist: normalize_video_codec_list(criteria.video_codec_allowlist),
            video_codec_blocklist: normalize_video_codec_list(criteria.video_codec_blocklist),
            audio_codec_allowlist: normalize_audio_codec_list(criteria.audio_codec_allowlist),
            audio_codec_blocklist: normalize_audio_codec_list(criteria.audio_codec_blocklist),
            atmos_preferred: criteria.atmos_preferred,
            dolby_vision_allowed: criteria.dolby_vision_allowed,
            detected_hdr_allowed: criteria.detected_hdr_allowed,
            prefer_remux: criteria.prefer_remux,
            allow_bd_disk: criteria.allow_bd_disk,
            allow_upgrades: criteria.allow_upgrades,
            ignore_proper_repack: criteria.ignore_proper_repack,
            prefer_dual_audio: criteria.prefer_dual_audio,
            required_audio_languages: normalize_list(criteria.required_audio_languages),
            scoring_persona: criteria.scoring_persona,
            scoring_overrides: criteria.scoring_overrides,
            cutoff_tier: criteria
                .cutoff_tier
                .map(|value| value.trim().to_ascii_uppercase())
                .filter(|value| !value.is_empty()),
            min_score_to_grab: criteria.min_score_to_grab,
            cutoff_score: criteria.cutoff_score,
            // The default is stored as absent so that saving a profile at the
            // default leaves its convergence fingerprint where it was.
            min_upgrade_score_delta: criteria
                .min_upgrade_score_delta
                .filter(|delta| *delta != scryer_application::DEFAULT_MIN_UPGRADE_SCORE_DELTA),
            // Stored as absent at the default, like the upgrade delta. These
            // two never reach the convergence fingerprint either way.
            min_missing_episodes_for_pack: criteria.min_missing_episodes_for_pack.filter(|count| {
                *count != scryer_application::DEFAULT_MIN_MISSING_EPISODES_FOR_PACK
            }),
            min_missing_percent_for_series_pack: criteria
                .min_missing_percent_for_series_pack
                .filter(|percent| {
                    *percent != scryer_application::DEFAULT_MIN_MISSING_PERCENT_FOR_SERIES_PACK
                }),
            decision_pipeline: criteria.decision_pipeline,
            facet_persona_overrides,
        },
    }
}

pub(crate) fn quality_profile_from_input(
    input: QualityProfileInput,
    existing: Option<&QualityProfile>,
) -> GqlResult<QualityProfile> {
    let criteria = input.criteria;
    let source_allowlist =
        parse_source_values(criteria.source_allowlist, "criteria.source_allowlist")?;
    let source_blocklist =
        parse_source_values(criteria.source_blocklist, "criteria.source_blocklist")?;
    let video_codec_allowlist = parse_video_codec_values(
        criteria.video_codec_allowlist,
        "criteria.video_codec_allowlist",
    )?;
    let video_codec_blocklist = parse_video_codec_values(
        criteria.video_codec_blocklist,
        "criteria.video_codec_blocklist",
    )?;
    let audio_codec_allowlist = parse_audio_codec_values(
        criteria.audio_codec_allowlist,
        "criteria.audio_codec_allowlist",
    )?;
    let audio_codec_blocklist = parse_audio_codec_values(
        criteria.audio_codec_blocklist,
        "criteria.audio_codec_blocklist",
    )?;

    let requested_pipeline = criteria
        .decision_pipeline
        .map(|gates| {
            scryer_application::DecisionPipeline::try_from_gates(
                gates.into_iter().map(IntoApplication::into_application),
            )
        })
        .transpose()
        .map_err(|scryer_application::DuplicateDecisionGate(gate)| {
            to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::QualityProfileDecisionPipelineDuplicateGate,
                format!("the decision order lists {gate} more than once"),
            ))
        })?;
    let requested_ignore_proper_repack = criteria.ignore_proper_repack;
    let requested_min_missing_episodes_for_pack = criteria
        .min_missing_episodes_for_pack
        .map(|count| {
            u32::try_from(count)
                .ok()
                .filter(|count| *count >= 1)
                .ok_or_else(|| {
                    to_gql_error(AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::QualityProfilePackMinMissingEpisodesInvalid,
                        "criteria.minMissingEpisodesForPack must be at least 1",
                    ))
                })
        })
        .transpose()?;
    let requested_min_missing_percent_for_series_pack = criteria
        .min_missing_percent_for_series_pack
        .map(|percent| {
            u32::try_from(percent)
                .ok()
                .filter(|percent| *percent <= 100)
                .ok_or_else(|| {
                    to_gql_error(AppError::validation_refused(
                        scryer_interface_core::refusal::InterfaceReason::QualityProfileSeriesPackMinMissingPercentInvalid,
                        "criteria.minMissingPercentForSeriesPack must be from 0 to 100",
                    ))
                })
        })
        .transpose()?;

    let mut profile = normalize_quality_profile(QualityProfile {
        id: input.id.to_string(),
        name: input.name,
        criteria: QualityProfileCriteria {
            quality_tiers: criteria.quality_tiers,
            archival_quality: criteria.archival_quality,
            allow_unknown_quality: criteria.allow_unknown_quality,
            source_allowlist,
            source_blocklist,
            video_codec_allowlist,
            video_codec_blocklist,
            audio_codec_allowlist,
            audio_codec_blocklist,
            atmos_preferred: existing.map_or_default(|profile| profile.criteria.atmos_preferred),
            dolby_vision_allowed: criteria.dolby_vision_allowed,
            detected_hdr_allowed: criteria.detected_hdr_allowed,
            prefer_remux: criteria.prefer_remux,
            allow_bd_disk: criteria.allow_bd_disk,
            allow_upgrades: criteria.allow_upgrades,
            ignore_proper_repack: existing
                .is_some_and(|profile| profile.criteria.ignore_proper_repack),
            prefer_dual_audio: false,
            required_audio_languages: Vec::new(),
            scoring_persona: scryer_application::ScoringPersona::Balanced,
            scoring_overrides: criteria.scoring_overrides.into_application(),
            cutoff_tier: criteria.cutoff_tier,
            min_score_to_grab: criteria.min_score_to_grab,
            // Read as sent, like `cutoff_tier`: null clears it.
            cutoff_score: criteria.cutoff_score,
            // Omitting it keeps the stored value; sending
            // the default clears it back to unset in `normalize_quality_profile`.
            min_upgrade_score_delta: criteria
                .min_upgrade_score_delta
                .or_else(|| existing.and_then(|profile| profile.criteria.min_upgrade_score_delta)),
            // Omitting either keeps the stored value; sending the default
            // clears it back to unset in `normalize_quality_profile`.
            min_missing_episodes_for_pack: requested_min_missing_episodes_for_pack.or_else(|| {
                existing.and_then(|profile| profile.criteria.min_missing_episodes_for_pack)
            }),
            min_missing_percent_for_series_pack: requested_min_missing_percent_for_series_pack
                .or_else(|| {
                    existing
                        .and_then(|profile| profile.criteria.min_missing_percent_for_series_pack)
                }),
            // Settled below from the input, else kept from the stored profile.
            decision_pipeline: existing
                .map_or_default(|profile| profile.criteria.decision_pipeline),
            facet_persona_overrides: std::collections::HashMap::new(),
        },
    });
    // A sent order decides whether PROPER/REPACK counts; without one, the
    // revision switch alone adds or removes the order's revision step.
    match (requested_pipeline, requested_ignore_proper_repack) {
        (Some(pipeline), _) => profile.criteria.set_decision_pipeline(pipeline),
        (None, Some(ignore)) => profile.criteria.set_ignore_proper_repack(ignore),
        (None, None) => profile.criteria.reconcile_revision_gate(),
    }

    if profile.id.is_empty() {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::QualityProfileIdRequired,
            "quality profile id is required",
        )));
    }
    if profile.name.is_empty() {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::QualityProfileNameRequired,
            "quality profile name is required",
        )));
    }
    if profile
        .criteria
        .min_upgrade_score_delta
        .is_some_and(|delta| delta < 0)
    {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::QualityProfileValueInvalid,
            "criteria.minUpgradeScoreDelta cannot be negative",
        )));
    }
    if profile.criteria.quality_tiers.is_empty() {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::QualityProfileTiersRequired,
            "quality profile must include at least one quality tier",
        )));
    }

    Ok(profile)
}

pub(crate) fn parse_video_codec_values(
    values: Vec<String>,
    field: &str,
) -> GqlResult<Vec<scryer_application::VideoCodec>> {
    values
        .into_iter()
        .map(|value| {
            let trimmed = value.trim().to_string();
            scryer_application::VideoCodec::parse(trimmed.as_str()).ok_or_else(|| {
                to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::QualityProfileValueInvalid,
                    format!("invalid value {trimmed:?} for {field}"),
                ))
            })
        })
        .collect()
}

pub(crate) fn parse_source_values(
    values: Vec<String>,
    field: &str,
) -> GqlResult<Vec<scryer_application::ReleaseSource>> {
    values
        .into_iter()
        .map(|value| {
            let trimmed = value.trim().to_string();
            scryer_application::ReleaseSource::parse(trimmed.as_str()).ok_or_else(|| {
                to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::QualityProfileValueInvalid,
                    format!("invalid value {trimmed:?} for {field}"),
                ))
            })
        })
        .collect()
}

pub(crate) fn parse_audio_codec_values(
    values: Vec<String>,
    field: &str,
) -> GqlResult<Vec<scryer_application::AudioCodec>> {
    values
        .into_iter()
        .map(|value| {
            let trimmed = value.trim().to_string();
            scryer_application::AudioCodec::parse(trimmed.as_str()).ok_or_else(|| {
                to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::QualityProfileValueInvalid,
                    format!("invalid value {trimmed:?} for {field}"),
                ))
            })
        })
        .collect()
}
