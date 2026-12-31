use chrono::{DateTime, Duration, Utc};
use scryer_media_auth::OsRandom;
use scryer_media_auth::otp::{Algorithm, OtpError, OtpSecret, Profile, RecoveryCode};

use super::*;

const TOTP_ISSUER: &str = "Scryer";
const DEFAULT_TOTP_PROFILE: Profile = Profile::DEFAULT;
const TOTP_SECRET_BYTES: usize = 20;
const TOTP_ENROLLMENT_TTL_MINUTES: i64 = 10;
pub(super) const MFA_FRESHNESS_TTL_MINUTES: i64 = 60;
const TOTP_ALLOWED_DRIFT_STEPS: u32 = 1;
const TOTP_FAILED_ATTEMPT_LIMIT: i64 = 5;
const TOTP_FAILED_ATTEMPT_WINDOW_MINUTES: i64 = 5;
const TOTP_RECOVERY_CODE_COUNT: usize = 10;
const TOTP_RECOVERY_CODE_BYTES: usize = 16;

/// The application error for a one-time code failure. `algorithm` is the stored
/// name of the algorithm in use, which an unsupported one is reported by.
fn otp_error(error: OtpError, algorithm: &str) -> AppError {
    match error {
        OtpError::UnsupportedAlgorithm => {
            AppError::Repository(format!("unsupported TOTP algorithm {algorithm}"))
        }
        OtpError::UnsupportedDigits(digits) => {
            AppError::Repository(format!("unsupported TOTP digit count {digits}"))
        }
        OtpError::UnsupportedPeriod(period_seconds) => {
            AppError::Repository(format!("unsupported TOTP period {period_seconds}"))
        }
        OtpError::SecretInvalid => AppError::Repository("stored TOTP secret is invalid".into()),
        OtpError::CodeInvalid | OtpError::RecoveryCodeInvalid => {
            AppError::TotpInvalidCode("invalid TOTP code".into())
        }
        OtpError::RandomUnavailable => {
            AppError::Repository("failed to generate TOTP secret: Unspecified".into())
        }
    }
}

fn stored_profile(algorithm: &str, digits: i32, period_seconds: i32) -> AppResult<Profile> {
    Algorithm::from_stored_name(algorithm)
        .and_then(|parsed| Profile::new(parsed, digits, period_seconds))
        .map_err(|error| otp_error(error, algorithm))
}

fn credential_profile(credential: &TotpCredentialRecord) -> AppResult<Profile> {
    stored_profile(
        &credential.algorithm,
        credential.digits,
        credential.period_seconds,
    )
}

fn enrollment_challenge_profile(challenge: &TotpEnrollmentChallengeRecord) -> AppResult<Profile> {
    stored_profile(
        &challenge.algorithm,
        challenge.digits,
        challenge.period_seconds,
    )
}

/// The step `code` was accepted for, after the code is normalised and the
/// stored secret read.
fn matching_totp_step(
    profile: Profile,
    secret_base32: &str,
    code: &str,
    now: DateTime<Utc>,
) -> AppResult<Option<i64>> {
    let refused = |error| otp_error(error, profile.algorithm().stored_name());
    let normalized_code = profile.normalize_code(code).map_err(refused)?;
    let secret = OtpSecret::from_base32(secret_base32).map_err(refused)?;
    Ok(profile
        .matching_step(
            &secret,
            &normalized_code,
            now.timestamp(),
            TOTP_ALLOWED_DRIFT_STEPS,
        )
        .and_then(|step| i64::try_from(step).ok()))
}

impl AppUseCase {
    pub async fn totp_status(&self, actor: &User) -> AppResult<TotpStatus> {
        self.require_actor_capability(actor, scryer_domain::ActorCapability::ManageOwnAccount)
            .await?;
        let credential = self
            .services
            .identity
            .totp
            .get_credential_for_user(&actor.id)
            .await?;
        self.totp_status_from_credential(actor, credential).await
    }

    pub async fn totp_enrollment_start(&self, actor: &User) -> AppResult<TotpEnrollmentStart> {
        self.require_actor_capability(actor, scryer_domain::ActorCapability::ManageOwnAccount)
            .await?;
        self.totp_enrollment_start_inner(actor).await
    }

    pub async fn start_login_mfa_enrollment(&self, actor: &User) -> AppResult<TotpEnrollmentStart> {
        self.require_no_auth_factor(&actor.id).await?;
        self.totp_enrollment_start_inner(actor).await
    }

    async fn totp_enrollment_start_inner(&self, actor: &User) -> AppResult<TotpEnrollmentStart> {
        self.cleanup_expired_totp_enrollment_challenges().await?;

        if self
            .services
            .identity
            .totp
            .get_credential_for_user(&actor.id)
            .await?
            .is_some()
        {
            return Err(AppError::validation_refused(
                crate::SecurityReason::TotpAlreadyEnabled,
                "TOTP is already enabled",
            ));
        }

        let now = Utc::now();
        let profile = DEFAULT_TOTP_PROFILE;
        let algorithm = profile.algorithm().stored_name();
        let secret = OtpSecret::generate(&OsRandom, TOTP_SECRET_BYTES)
            .map_err(|error| otp_error(error, algorithm))?;
        let secret_base32 = secret.to_base32().expose().to_string();
        let auth_session_version = self
            .services
            .identity
            .users
            .auth_session_version(&actor.id)
            .await?;
        let challenge = TotpEnrollmentChallengeRecord {
            id: Id::new().0,
            user_id: actor.id.clone(),
            auth_session_version,
            secret_base32: secret_base32.clone(),
            algorithm: algorithm.to_string(),
            digits: profile.digits(),
            period_seconds: profile.period_seconds(),
            created_at: now.to_rfc3339(),
            expires_at: (now + Duration::minutes(TOTP_ENROLLMENT_TTL_MINUTES)).to_rfc3339(),
        };
        self.services
            .identity
            .totp
            .create_enrollment_challenge(challenge.clone())
            .await?;

        Ok(TotpEnrollmentStart {
            challenge_id: challenge.id,
            otpauth_url: totp_otpauth_url(&actor.username, &secret),
            secret_base32,
            expires_at: challenge.expires_at,
        })
    }

    pub async fn totp_enrollment_complete(
        &self,
        actor: &User,
        challenge_id: &str,
        code: &str,
    ) -> AppResult<TotpEnrollmentComplete> {
        self.require_actor_capability(actor, scryer_domain::ActorCapability::ManageOwnAccount)
            .await?;
        let complete = self
            .totp_enrollment_complete_inner(actor, challenge_id, code, FactorEnrollment::Additional)
            .await?;
        Ok(complete)
    }

    pub async fn complete_login_mfa_enrollment(
        &self,
        actor: &User,
        challenge_id: &str,
        code: &str,
    ) -> AppResult<TotpEnrollmentComplete> {
        self.require_no_auth_factor(&actor.id).await?;
        let complete = self
            .totp_enrollment_complete_inner(actor, challenge_id, code, FactorEnrollment::FirstOnly)
            .await?;
        // The session that enrolls does not say how it signed in. Only a
        // sign-in at the provider leaves anything waiting for this user.
        self.apply_pending_oidc_group_sync(&actor.id).await?;
        Ok(complete)
    }

    async fn totp_enrollment_complete_inner(
        &self,
        actor: &User,
        challenge_id: &str,
        code: &str,
        enrollment: FactorEnrollment,
    ) -> AppResult<TotpEnrollmentComplete> {
        self.cleanup_expired_totp_enrollment_challenges().await?;

        let challenge = self
            .services
            .identity
            .totp
            .get_enrollment_challenge(challenge_id, &actor.id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SecurityReason::TotpChallengeNotFound,
                    format!("TOTP challenge {challenge_id}"),
                )
            })?;

        if timestamp_expired(&challenge.expires_at) {
            self.services
                .identity
                .totp
                .delete_enrollment_challenge(challenge_id, &actor.id)
                .await?;
            return Err(AppError::validation_refused(
                crate::SecurityReason::TotpEnrollmentChallengeExpired,
                "TOTP enrollment challenge has expired",
            ));
        }
        let profile = enrollment_challenge_profile(&challenge)?;
        let now = Utc::now();
        let Some(step) = matching_totp_step(profile, &challenge.secret_base32, code, now)? else {
            return Err(AppError::TotpInvalidCode(
                "TOTP code did not match the enrollment secret".into(),
            ));
        };

        let credential = TotpCredentialRecord {
            id: Id::new().0,
            user_id: actor.id.clone(),
            secret_base32: challenge.secret_base32.clone(),
            algorithm: profile.algorithm().stored_name().to_string(),
            digits: profile.digits(),
            period_seconds: profile.period_seconds(),
            last_accepted_step: Some(step),
            created_at: now.to_rfc3339(),
            updated_at: now.to_rfc3339(),
            last_used_at: None,
        };
        let (recovery_codes, recovery_code_records) = self.generate_totp_recovery_codes(actor)?;
        self.services
            .identity
            .totp
            .complete_enrollment_for_current_session(
                credential.clone(),
                challenge_id,
                recovery_code_records,
                challenge.auth_session_version.as_deref(),
                enrollment,
            )
            .await?;
        let status = self
            .totp_status_from_credential(actor, Some(credential))
            .await?;
        Ok(TotpEnrollmentComplete {
            status,
            recovery_codes,
        })
    }

    pub async fn mfa_verify_step_up(&self, actor: &User, code: &str) -> AppResult<DateTime<Utc>> {
        self.require_actor_capability(actor, scryer_domain::ActorCapability::ManageOwnAccount)
            .await?;
        self.verify_totp_for_user(actor, code).await
    }

    pub async fn totp_disable(
        &self,
        actor: &User,
        code: &str,
        expected_auth_session_version: Option<&str>,
    ) -> AppResult<TotpStatus> {
        self.require_actor_capability(actor, scryer_domain::ActorCapability::ManageOwnAccount)
            .await?;
        self.verify_totp_for_user(actor, code).await?;
        self.services
            .identity
            .totp
            .disable_for_current_session(&actor.id, expected_auth_session_version)
            .await?;
        let status = self.totp_status(actor).await?;
        Ok(status)
    }

    pub async fn totp_regenerate_recovery_codes(
        &self,
        actor: &User,
        code: &str,
        expected_auth_session_version: Option<&str>,
    ) -> AppResult<TotpEnrollmentComplete> {
        self.require_actor_capability(actor, scryer_domain::ActorCapability::ManageOwnAccount)
            .await?;
        self.verify_totp_for_user(actor, code).await?;
        let (recovery_codes, recovery_code_records) = self.generate_totp_recovery_codes(actor)?;
        self.services
            .identity
            .totp
            .replace_recovery_codes_for_current_session(
                &actor.id,
                recovery_code_records,
                expected_auth_session_version,
            )
            .await?;
        let status = self.totp_status(actor).await?;
        Ok(TotpEnrollmentComplete {
            status,
            recovery_codes,
        })
    }

    pub async fn require_mfa_step_up(
        &self,
        actor: &User,
        mfa_step_up_verified_until: Option<i64>,
    ) -> AppResult<()> {
        let settings = self.security_settings().await?;
        if !settings.mfa_require_config_step_up {
            return Ok(());
        }

        if mfa_step_up_verified_until.is_some_and(|expires_at| expires_at > Utc::now().timestamp())
        {
            return Ok(());
        }

        let credential = self
            .services
            .identity
            .totp
            .get_credential_for_user(&actor.id)
            .await?;
        if credential.is_none() && !self.can_step_up_with_provider(&actor.id).await? {
            return Err(AppError::TotpEnrollmentRequired(
                "MFA enrollment is required before changing system configuration".into(),
            ));
        }

        Err(AppError::MfaStepUpRequired(
            "MFA verification is required before changing system configuration".into(),
        ))
    }

    pub async fn require_api_key_mfa_step_up(
        &self,
        actor: &User,
        mfa_step_up_verified_until: Option<i64>,
    ) -> AppResult<()> {
        if mfa_step_up_verified_until.is_some_and(|expires_at| expires_at > Utc::now().timestamp())
        {
            return Ok(());
        }

        if self
            .services
            .identity
            .totp
            .get_credential_for_user(&actor.id)
            .await?
            .is_none()
        {
            return Ok(());
        }

        Err(AppError::MfaStepUpRequired(
            "MFA verification is required before creating an API key".into(),
        ))
    }

    pub async fn verify_totp_for_user(&self, actor: &User, code: &str) -> AppResult<DateTime<Utc>> {
        let Some(credential) = self
            .services
            .identity
            .totp
            .get_credential_for_user(&actor.id)
            .await?
        else {
            return Err(AppError::TotpEnrollmentRequired(
                "TOTP enrollment is required".into(),
            ));
        };

        let attempted_at = Utc::now();
        let attempt_reserved = self
            .services
            .identity
            .totp
            .reserve_totp_attempt(
                &actor.id,
                &attempted_at.to_rfc3339(),
                &(attempted_at - Duration::minutes(TOTP_FAILED_ATTEMPT_WINDOW_MINUTES))
                    .to_rfc3339(),
                TOTP_FAILED_ATTEMPT_LIMIT as i32,
            )
            .await?;
        if !attempt_reserved {
            return Err(AppError::TotpInvalidCode(
                "too many TOTP attempts; try again shortly".into(),
            ));
        }

        self.verify_totp_or_recovery_code(&credential, code).await?;
        self.services
            .identity
            .totp
            .clear_totp_attempt_reservations(&actor.id)
            .await?;
        Ok(Utc::now() + Duration::minutes(MFA_FRESHNESS_TTL_MINUTES))
    }

    async fn verify_totp_or_recovery_code(
        &self,
        credential: &TotpCredentialRecord,
        code: &str,
    ) -> AppResult<()> {
        let compact = code
            .chars()
            .filter(|ch| !ch.is_ascii_whitespace())
            .collect::<String>();
        if compact.chars().all(|ch| ch.is_ascii_digit()) {
            let profile = credential_profile(credential)?;
            let now = Utc::now();
            if let Some(step) =
                matching_totp_step(profile, &credential.secret_base32, &compact, now)?
                && self
                    .services
                    .identity
                    .totp
                    .claim_totp_step(&credential.user_id, step, &now.to_rfc3339())
                    .await?
            {
                return Ok(());
            }
            return Err(AppError::TotpInvalidCode("invalid TOTP code".into()));
        }

        self.verify_totp_recovery_code(&credential.user_id, code)
            .await
    }

    async fn verify_totp_recovery_code(&self, user_id: &str, code: &str) -> AppResult<()> {
        let normalized = RecoveryCode::normalize(code, TOTP_RECOVERY_CODE_BYTES)
            .map_err(|error| otp_error(error, DEFAULT_TOTP_PROFILE.algorithm().stored_name()))?;

        let recovery_codes = self
            .services
            .identity
            .totp
            .list_recovery_codes_for_user(user_id)
            .await?;
        for recovery_code in recovery_codes {
            let normalized = normalized.clone();
            let code_hash = recovery_code.code_hash.clone();
            let app = self.clone();
            let valid = tokio::task::spawn_blocking(move || {
                app.validate_password(normalized.expose(), &code_hash)
            })
            .await
            .map_err(|error| {
                AppError::Repository(format!("recovery-code verification task failed: {error}"))
            })??;
            if valid {
                if recovery_code.used_at.is_some() {
                    return Err(AppError::TotpRecoveryCodeUsed(
                        "TOTP recovery code was already used".into(),
                    ));
                }
                self.services
                    .identity
                    .totp
                    .mark_recovery_code_used(&recovery_code.id, user_id, &Utc::now().to_rfc3339())
                    .await?;
                return Ok(());
            }
        }

        Err(AppError::TotpInvalidCode("invalid TOTP code".into()))
    }

    fn generate_totp_recovery_codes(
        &self,
        actor: &User,
    ) -> AppResult<(Vec<String>, Vec<TotpRecoveryCodeRecord>)> {
        let now = Utc::now().to_rfc3339();
        let codes = RecoveryCode::generate(
            &OsRandom,
            TOTP_RECOVERY_CODE_COUNT,
            TOTP_RECOVERY_CODE_BYTES,
        )
        .map_err(|error| otp_error(error, DEFAULT_TOTP_PROFILE.algorithm().stored_name()))?;
        let mut display_codes = Vec::with_capacity(codes.len());
        let mut records = Vec::with_capacity(codes.len());
        for code in codes {
            records.push(TotpRecoveryCodeRecord {
                id: Id::new().0,
                user_id: actor.id.clone(),
                code_hash: self.hash_password(code.expose())?,
                created_at: now.clone(),
                used_at: None,
            });
            display_codes.push(code.grouped().expose().to_string());
        }
        Ok((display_codes, records))
    }

    async fn totp_status_from_credential(
        &self,
        actor: &User,
        credential: Option<TotpCredentialRecord>,
    ) -> AppResult<TotpStatus> {
        let recovery_codes_remaining = self
            .services
            .identity
            .totp
            .list_recovery_codes_for_user(&actor.id)
            .await?
            .into_iter()
            .filter(|code| code.used_at.is_none())
            .count() as i32;
        Ok(TotpStatus {
            enabled: credential.is_some(),
            created_at: credential.as_ref().map(|record| record.created_at.clone()),
            last_used_at: credential.and_then(|record| record.last_used_at),
            recovery_codes_remaining,
        })
    }

    async fn cleanup_expired_totp_enrollment_challenges(&self) -> AppResult<()> {
        self.services
            .identity
            .totp
            .delete_expired_enrollment_challenges(&Utc::now().to_rfc3339())
            .await?;
        Ok(())
    }
}

fn timestamp_expired(value: &str) -> bool {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc) <= Utc::now())
        .unwrap_or(true)
}

fn totp_otpauth_url(username: &str, secret: &OtpSecret) -> String {
    DEFAULT_TOTP_PROFILE
        .authenticator_url(TOTP_ISSUER, username, secret)
        .expose()
        .to_string()
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;

    #[test]
    fn otpauth_url_uses_explicit_1password_parameters() {
        let secret = OtpSecret::from_base32("JBSWY3DPEHPK3PXP").unwrap();
        let url = totp_otpauth_url("jen@example.test", &secret);
        assert_eq!(
            url,
            "otpauth://totp/Scryer:jen%40example.test?secret=JBSWY3DPEHPK3PXP&issuer=Scryer&algorithm=SHA1&digits=6&period=30"
        );
    }

    #[test]
    fn a_code_is_accepted_one_step_either_side_and_no_further() {
        let secret = OtpSecret::from_bytes(b"12345678901234567890".to_vec());
        let stored = secret.to_base32();
        let now = DateTime::from_timestamp(300, 0).unwrap();
        for (step, accepted) in [
            (8, None),
            (9, Some(9)),
            (10, Some(10)),
            (11, Some(11)),
            (12, None),
        ] {
            let code = DEFAULT_TOTP_PROFILE.code(&secret, step);
            assert_eq!(
                matching_totp_step(DEFAULT_TOTP_PROFILE, stored.expose(), &code, now).unwrap(),
                accepted
            );
        }
    }

    #[test]
    fn enrollment_challenge_uses_stored_profile() {
        let challenge = TotpEnrollmentChallengeRecord {
            id: "challenge_1".into(),
            user_id: "user_1".into(),
            auth_session_version: None,
            secret_base32: "JBSWY3DPEHPK3PXP".into(),
            algorithm: "SHA512".into(),
            digits: 8,
            period_seconds: 45,
            created_at: Utc::now().to_rfc3339(),
            expires_at: Utc::now().to_rfc3339(),
        };

        let profile = enrollment_challenge_profile(&challenge).unwrap();
        assert_eq!(profile.algorithm(), Algorithm::Sha512);
        assert_eq!(profile.digits(), 8);
        assert_eq!(profile.period_seconds(), 45);
    }

    #[test]
    fn unsupported_stored_profile_fails_cleanly() {
        let credential = TotpCredentialRecord {
            id: "totp_1".into(),
            user_id: "user_1".into(),
            secret_base32: "JBSWY3DPEHPK3PXP".into(),
            algorithm: "MD5".into(),
            digits: 6,
            period_seconds: 30,
            last_accepted_step: None,
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
            last_used_at: None,
        };

        assert!(credential_profile(&credential).is_err());
    }

    #[test]
    fn each_one_time_code_failure_keeps_its_kind_and_sentence() {
        for (error, sentence) in [
            (
                OtpError::UnsupportedAlgorithm,
                "unsupported TOTP algorithm md-5",
            ),
            (
                OtpError::UnsupportedDigits(7),
                "unsupported TOTP digit count 7",
            ),
            (OtpError::UnsupportedPeriod(0), "unsupported TOTP period 0"),
            (OtpError::SecretInvalid, "stored TOTP secret is invalid"),
            (
                OtpError::RandomUnavailable,
                "failed to generate TOTP secret: Unspecified",
            ),
        ] {
            assert!(
                matches!(otp_error(error, "md-5"), AppError::Repository(text) if text == sentence),
                "{error:?}"
            );
        }
        for error in [OtpError::CodeInvalid, OtpError::RecoveryCodeInvalid] {
            assert!(
                matches!(
                    otp_error(error, "SHA1"),
                    AppError::TotpInvalidCode(text) if text == "invalid TOTP code"
                ),
                "{error:?}"
            );
        }
    }
}
