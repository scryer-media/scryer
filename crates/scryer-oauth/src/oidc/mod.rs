//! OpenID Connect relying party on top of [`crate::client`]: discovery,
//! keys, ID token, UserInfo, claims and logout.
//!
//! [`OidcProvider`] speaks to one provider. It caches the discovery document
//! and the key set, holds no sign-in state, and decides nothing about
//! accounts: it returns verified facts.

pub mod claims;
pub mod keys;
pub mod metadata;
pub mod token;

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::DecodingKey;
use reqwest::Url;
use tokio::sync::Mutex;

use crate::client::{self, ClientConfig};
use crate::error::{Endpoint, OAuthError};
use crate::http::{HttpClient, parse_client_url};
use crate::secret::Secret;
use claims::{GroupsClaimName, VerifiedIdentity};
use keys::{JWKS_LIMIT, KeySet, SigningAlgorithm};
use metadata::{DISCOVERY_LIMIT, ProviderMetadata};
use token::{BackChannelLogout, IdTokenClaims, IdTokenExpectations};

/// How long a fetched discovery document is used, in seconds.
pub const METADATA_TTL_SECS: i64 = 60 * 60;
/// How long a fetched key set is used, in seconds.
pub const JWKS_TTL_SECS: i64 = 60 * 60;
/// The shortest time between two key set fetches made because a token named
/// an unknown key, in seconds.
pub const JWKS_MIN_REFRESH_SECS: i64 = 60;
/// The largest UserInfo answer accepted; sized so a groups claim at the
/// count limit fits.
pub const USERINFO_LIMIT: usize = 2 * 1024 * 1024;
/// Random bytes behind a `nonce`.
const NONCE_RANDOM_BYTES: usize = 32;

/// Scopes always requested.
const BASE_SCOPES: [&str; 3] = ["openid", "profile", "email"];
/// Requested when the provider lists it.
const GROUPS_SCOPE: &str = "groups";

/// The settings of one provider, as the operator entered them.
#[derive(Debug, Clone)]
pub struct ProviderSettings {
    pub issuer: String,
    pub client_id: String,
    pub client_secret: Secret,
    /// The exact callback address registered at the provider.
    pub redirect_uri: String,
    pub extra_scopes: Vec<String>,
    pub groups_claim: GroupsClaimName,
}

/// The `prompt` values a sign-in can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prompt {
    Login,
    Consent,
    SelectAccount,
}

impl Prompt {
    fn as_str(self) -> &'static str {
        match self {
            Self::Login => "login",
            Self::Consent => "consent",
            Self::SelectAccount => "select_account",
        }
    }
}

/// Options for one sign-in. Confirming a protected change uses
/// `prompt: Some(Prompt::Login)` and `max_age: Some(0)`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SignInOptions {
    pub prompt: Option<Prompt>,
    pub max_age: Option<u64>,
}

/// A started sign-in.
#[derive(Debug)]
pub struct SignInStart {
    /// Where to send the browser.
    pub url: Url,
    /// What the caller keeps, on the server and single use, until the
    /// callback.
    pub pending: PendingSignIn,
}

/// The values of a started sign-in that the callback is checked against.
#[derive(Debug, Clone)]
pub struct PendingSignIn {
    pub state: Secret,
    pub nonce: Secret,
    pub code_verifier: Secret,
    pub max_age: Option<u64>,
}

/// A completed sign-in.
#[derive(Debug)]
pub struct SignIn {
    pub identity: VerifiedIdentity,
    /// The raw ID token, for `id_token_hint` at logout. Never log it.
    pub id_token: Secret,
}

/// The parts of an RP-initiated logout request (RP-Initiated Logout 1.0).
#[derive(Debug, Clone, Copy, Default)]
pub struct LogoutRequest<'a> {
    pub id_token_hint: Option<&'a Secret>,
    pub post_logout_redirect_uri: Option<&'a str>,
    pub state: Option<&'a str>,
}

struct Cached<T> {
    fetched_at: i64,
    value: T,
}

impl<T> Cached<T> {
    fn fresh(&self, now: i64, ttl: i64) -> bool {
        now >= self.fetched_at && now - self.fetched_at < ttl
    }
}

#[derive(Default)]
struct KeyCache {
    set: Option<Cached<(Url, Arc<KeySet>)>>,
    last_fetch: Option<i64>,
}

/// One OpenID Connect provider.
pub struct OidcProvider {
    issuer: String,
    client: ClientConfig,
    extra_scopes: Vec<String>,
    groups_claim: GroupsClaimName,
    http: HttpClient,
    metadata: Mutex<Option<Cached<Arc<ProviderMetadata>>>>,
    keys: Mutex<KeyCache>,
}

impl std::fmt::Debug for OidcProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OidcProvider")
            .field("issuer", &self.issuer)
            .field("client_id", &self.client.client_id())
            .finish_non_exhaustive()
    }
}

impl OidcProvider {
    pub fn new(settings: ProviderSettings, http: HttpClient) -> Result<Self, OAuthError> {
        metadata::parse_issuer(&settings.issuer)?;
        for scope in &settings.extra_scopes {
            client::validate_scope(scope)?;
        }
        let client = ClientConfig::new(
            &settings.client_id,
            settings.client_secret,
            &settings.redirect_uri,
        )?;
        Ok(Self {
            issuer: settings.issuer.trim().to_string(),
            client,
            extra_scopes: settings.extra_scopes,
            groups_claim: settings.groups_claim,
            http,
            metadata: Mutex::new(None),
            keys: Mutex::new(KeyCache::default()),
        })
    }

    /// The provider's metadata, from the cache while it is fresh. Concurrent
    /// callers share one fetch; a failed fetch leaves nothing behind.
    pub async fn metadata(&self, now: SystemTime) -> Result<Arc<ProviderMetadata>, OAuthError> {
        let now = unix(now);
        let mut cached = self.metadata.lock().await;
        if let Some(entry) = cached.as_ref()
            && entry.fresh(now, METADATA_TTL_SECS)
        {
            return Ok(Arc::clone(&entry.value));
        }
        let fetched = Arc::new(self.fetch_metadata().await?);
        *cached = Some(Cached {
            fetched_at: now,
            value: Arc::clone(&fetched),
        });
        Ok(fetched)
    }

    /// Fetches discovery and the key set afresh, for a settings check. The
    /// error names the failing step through [`OAuthError::endpoint`].
    pub async fn check(&self, now: SystemTime) -> Result<Arc<ProviderMetadata>, OAuthError> {
        let at = unix(now);
        let fetched = Arc::new(self.fetch_metadata().await?);
        *self.metadata.lock().await = Some(Cached {
            fetched_at: at,
            value: Arc::clone(&fetched),
        });
        let mut keys = self.keys.lock().await;
        self.fetch_keys(&fetched.jwks_uri, at, &mut keys).await?;
        Ok(fetched)
    }

    /// The scopes a sign-in asks for: `openid profile email`, `groups` when
    /// the provider lists it, then the extra scopes.
    pub fn scopes(&self, metadata: &ProviderMetadata) -> Vec<String> {
        let mut scopes: Vec<String> = BASE_SCOPES.iter().map(|s| (*s).to_string()).collect();
        if metadata.supports_scope(GROUPS_SCOPE) {
            scopes.push(GROUPS_SCOPE.to_string());
        }
        scopes.extend(self.extra_scopes.iter().cloned());
        scopes
    }

    /// Starts a sign-in: the authorization code request with PKCE S256,
    /// `state` and `nonce`.
    pub async fn start_sign_in(
        &self,
        options: SignInOptions,
        now: SystemTime,
    ) -> Result<SignInStart, OAuthError> {
        let metadata = self.metadata(now).await?;
        let nonce = Secret::new(crate::pkce::random_urlsafe(NONCE_RANDOM_BYTES)?);
        let max_age = options.max_age.map(|age| age.to_string());
        let mut extra: Vec<(&str, &str)> = vec![("nonce", nonce.expose())];
        if let Some(prompt) = options.prompt {
            extra.push(("prompt", prompt.as_str()));
        }
        if let Some(max_age) = max_age.as_deref() {
            extra.push(("max_age", max_age));
        }
        let start = client::authorization_url(
            &metadata.authorization_server(),
            &self.client,
            &self.scopes(&metadata),
            &extra,
        )?;
        Ok(SignInStart {
            url: start.url,
            pending: PendingSignIn {
                state: start.state,
                nonce,
                code_verifier: start.code_verifier,
                max_age: options.max_age,
            },
        })
    }

    /// Completes a sign-in from the callback's query parameters: checks the
    /// response, exchanges the code, verifies the ID token and, when the ID
    /// token lacks claims, asks UserInfo.
    pub async fn finish_sign_in(
        &self,
        callback: &[(String, String)],
        pending: &PendingSignIn,
        now: SystemTime,
    ) -> Result<SignIn, OAuthError> {
        let metadata = self.metadata(now).await?;
        let server = metadata.authorization_server();
        let code = client::read_callback(&server, callback, &pending.state)?;
        let mut tokens = client::exchange_code(
            &self.http,
            &server,
            &self.client,
            &code,
            &pending.code_verifier,
        )
        .await?;
        let id_token = tokens
            .take_extra_string("id_token")
            .ok_or(OAuthError::TokenResponseInvalid)?;
        let claims = self
            .verify_id_token(
                id_token.expose(),
                &IdTokenExpectations {
                    nonce: &pending.nonce,
                    access_token: Some(&tokens.access_token),
                    max_age: pending.max_age,
                },
                now,
            )
            .await?;

        let mut identity = VerifiedIdentity::from_claims(
            claims.issuer.clone(),
            claims.subject.clone(),
            &claims.claims,
            &self.groups_claim,
        );
        identity.auth_time = claims.auth_time;
        identity.session_id = claims.session_id.clone();
        if identity.is_incomplete()
            && let Some(endpoint) = metadata.userinfo_endpoint.as_ref()
        {
            let userinfo = self
                .userinfo(endpoint, &tokens.access_token, &claims.subject)
                .await?;
            identity.fill_from(&userinfo, &self.groups_claim);
        }
        Ok(SignIn { identity, id_token })
    }

    /// Verifies an ID token: allowed algorithm, signature against the
    /// provider's keys, issuer, audience, `azp`, expiry, `iat`, `nbf`,
    /// nonce, `at_hash` when present, and `auth_time` when `max_age` was
    /// requested.
    pub async fn verify_id_token(
        &self,
        id_token: &str,
        expected: &IdTokenExpectations<'_>,
        now: SystemTime,
    ) -> Result<IdTokenClaims, OAuthError> {
        let metadata = self.metadata(now).await?;
        let header = token::read_header(id_token, &metadata.signing_algorithms)?;
        let key = self
            .key_for(&metadata, header.kid.as_deref(), header.alg, now)
            .await?;
        let claims = token::verify_signature(id_token, &key, header.alg)?;
        token::check_id_token(
            &header,
            claims,
            &metadata.issuer,
            self.client.client_id(),
            expected,
            unix(now),
        )
    }

    /// Verifies a back-channel logout token (Back-Channel Logout 1.0
    /// section 2.6). Refusing a repeated `jti` is the caller's: it is
    /// returned with how long to remember it.
    pub async fn verify_logout_token(
        &self,
        logout_token: &str,
        now: SystemTime,
    ) -> Result<BackChannelLogout, OAuthError> {
        let metadata = self.metadata(now).await?;
        let header = token::read_header(logout_token, &metadata.signing_algorithms)?;
        let key = self
            .key_for(&metadata, header.kid.as_deref(), header.alg, now)
            .await?;
        let claims = token::verify_signature(logout_token, &key, header.alg)?;
        token::check_logout_token(
            &header,
            &claims,
            &metadata.issuer,
            self.client.client_id(),
            unix(now),
        )
    }

    /// The provider's logout address for RP-initiated logout.
    pub async fn logout_url(
        &self,
        request: &LogoutRequest<'_>,
        now: SystemTime,
    ) -> Result<Url, OAuthError> {
        let metadata = self.metadata(now).await?;
        let mut url = metadata
            .end_session_endpoint
            .clone()
            .ok_or(OAuthError::LogoutNotSupported)?;
        let post_logout = request
            .post_logout_redirect_uri
            .map(|raw| parse_client_url(raw, OAuthError::PostLogoutRedirectInvalid))
            .transpose()?;
        {
            let mut query = url.query_pairs_mut();
            if let Some(hint) = request.id_token_hint {
                query.append_pair("id_token_hint", hint.expose());
            }
            query.append_pair("client_id", self.client.client_id());
            if let Some(post_logout) = post_logout.as_ref() {
                query.append_pair("post_logout_redirect_uri", post_logout.as_str());
            }
            if let Some(state) = request.state {
                query.append_pair("state", state);
            }
        }
        Ok(url)
    }

    async fn fetch_metadata(&self) -> Result<ProviderMetadata, OAuthError> {
        let url = metadata::discovery_url(&self.issuer)?;
        let response = self
            .http
            .get(&url, Endpoint::Discovery, DISCOVERY_LIMIT, None)
            .await?;
        if response.status != 200 {
            return Err(OAuthError::ProviderHttpStatus {
                endpoint: Endpoint::Discovery,
                status: response.status,
            });
        }
        metadata::parse_metadata(&self.issuer, &response.json_object(Endpoint::Discovery)?)
    }

    async fn fetch_keys(
        &self,
        jwks_uri: &Url,
        now: i64,
        cache: &mut KeyCache,
    ) -> Result<Arc<KeySet>, OAuthError> {
        cache.last_fetch = Some(now);
        let response = self
            .http
            .get(jwks_uri, Endpoint::Jwks, JWKS_LIMIT, None)
            .await?;
        if response.status != 200 {
            return Err(OAuthError::ProviderHttpStatus {
                endpoint: Endpoint::Jwks,
                status: response.status,
            });
        }
        let set = Arc::new(KeySet::parse(&response.body)?);
        cache.set = Some(Cached {
            fetched_at: now,
            value: (jwks_uri.clone(), Arc::clone(&set)),
        });
        Ok(set)
    }

    /// The key for a token. A stale or missing set is fetched; an unknown
    /// key fetches the set again at most once per
    /// [`JWKS_MIN_REFRESH_SECS`], so a stream of bad tokens cannot hammer
    /// the provider. Concurrent callers share one fetch.
    async fn key_for(
        &self,
        metadata: &ProviderMetadata,
        kid: Option<&str>,
        alg: SigningAlgorithm,
        now: SystemTime,
    ) -> Result<DecodingKey, OAuthError> {
        let now = unix(now);
        let mut cache = self.keys.lock().await;
        let current = match cache.set.as_ref() {
            Some(entry)
                if entry.fresh(now, JWKS_TTL_SECS) && entry.value.0 == metadata.jwks_uri =>
            {
                Arc::clone(&entry.value.1)
            }
            _ => self.fetch_keys(&metadata.jwks_uri, now, &mut cache).await?,
        };
        if let Some(key) = current.select(kid, alg) {
            return Ok(key.clone());
        }
        let may_refresh = cache
            .last_fetch
            .is_none_or(|last| now < last || now - last >= JWKS_MIN_REFRESH_SECS);
        if !may_refresh {
            return Err(OAuthError::KeyUnknown);
        }
        let refreshed = self.fetch_keys(&metadata.jwks_uri, now, &mut cache).await?;
        refreshed
            .select(kid, alg)
            .cloned()
            .ok_or(OAuthError::KeyUnknown)
    }

    async fn userinfo(
        &self,
        endpoint: &Url,
        access_token: &Secret,
        subject: &str,
    ) -> Result<token::Object, OAuthError> {
        let response = self
            .http
            .get(
                endpoint,
                Endpoint::UserInfo,
                USERINFO_LIMIT,
                Some(access_token),
            )
            .await?;
        if response.status != 200 {
            return Err(OAuthError::ProviderHttpStatus {
                endpoint: Endpoint::UserInfo,
                status: response.status,
            });
        }
        if response.content_type_is("application/jwt") {
            return Err(OAuthError::UserInfoFormatUnsupported);
        }
        let claims = response.json_object(Endpoint::UserInfo)?;
        // OpenID Connect Core 5.3.2: the sub must match exactly, or the
        // answer must not be used.
        match claims.get("sub") {
            Some(serde_json::Value::String(sub)) if sub == subject => Ok(claims),
            _ => Err(OAuthError::UserInfoSubjectMismatch),
        }
    }
}

fn unix(now: SystemTime) -> i64 {
    now.duration_since(UNIX_EPOCH).map_or(0, |elapsed| {
        i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
    })
}
