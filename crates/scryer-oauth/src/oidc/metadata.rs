//! Provider metadata (OpenID Connect Discovery 1.0).

use reqwest::Url;

use crate::client::{AuthorizationServer, ClientAuthMethod};
use crate::error::OAuthError;
use crate::http::parse_provider_url;
use crate::oidc::keys::SigningAlgorithm;
use crate::pkce;

/// The largest discovery document accepted.
pub const DISCOVERY_LIMIT: usize = 256 * 1024;

type Object = serde_json::Map<String, serde_json::Value>;

/// The validated parts of a provider's discovery document that this client
/// uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderMetadata {
    /// The issuer as the provider reports it. Tokens and the `iss` response
    /// parameter must carry exactly this value.
    pub issuer: String,
    pub authorization_endpoint: Url,
    pub token_endpoint: Url,
    pub jwks_uri: Url,
    pub userinfo_endpoint: Option<Url>,
    pub end_session_endpoint: Option<Url>,
    /// `None` when the provider does not list its scopes.
    pub scopes_supported: Option<Vec<String>>,
    /// The provider's ID token algorithms that are also allowed here, in the
    /// provider's order. Never empty.
    pub signing_algorithms: Vec<SigningAlgorithm>,
    /// The client authentication chosen for the token endpoint.
    pub token_endpoint_auth_method: ClientAuthMethod,
    /// RFC 9207: every authorization response carries `iss`.
    pub authorization_response_iss_parameter_supported: bool,
    pub backchannel_logout_supported: bool,
    pub backchannel_logout_session_supported: bool,
}

impl ProviderMetadata {
    pub fn authorization_server(&self) -> AuthorizationServer {
        AuthorizationServer {
            issuer: Some(self.issuer.clone()),
            iss_parameter_required: self.authorization_response_iss_parameter_supported,
            authorization_endpoint: self.authorization_endpoint.clone(),
            token_endpoint: self.token_endpoint.clone(),
            auth_method: self.token_endpoint_auth_method,
        }
    }

    pub fn supports_scope(&self, scope: &str) -> bool {
        self.scopes_supported
            .as_ref()
            .is_some_and(|scopes| scopes.iter().any(|s| s == scope))
    }
}

/// Validates a configured issuer: `https` (plain `http` for loopback hosts
/// only), no credentials, query or fragment.
pub fn parse_issuer(raw: &str) -> Result<Url, OAuthError> {
    let url = parse_provider_url(raw, OAuthError::IssuerInvalid)?;
    if url.query().is_some() {
        return Err(OAuthError::IssuerInvalid);
    }
    Ok(url)
}

/// Where the discovery document of `issuer` lives (Discovery 1.0 section 4).
pub fn discovery_url(issuer: &str) -> Result<Url, OAuthError> {
    let base = issuer.strip_suffix('/').unwrap_or(issuer);
    Url::parse(&format!("{base}/.well-known/openid-configuration"))
        .map_err(|_| OAuthError::IssuerInvalid)
}

/// The configured and reported issuers are the same: identical, or
/// differing by one trailing slash only.
pub fn issuers_match(configured: &str, reported: &str) -> bool {
    configured == reported
        || configured.strip_suffix('/') == Some(reported)
        || reported.strip_suffix('/') == Some(configured)
}

pub(crate) fn parse_metadata(
    configured_issuer: &str,
    body: &Object,
) -> Result<ProviderMetadata, OAuthError> {
    let issuer = required_string(body, "issuer")?;
    if !issuers_match(configured_issuer, issuer) {
        return Err(OAuthError::DiscoveryIssuerMismatch);
    }

    let authorization_endpoint = required_url(body, "authorization_endpoint")?;
    let token_endpoint = required_url(body, "token_endpoint")?;
    let jwks_uri = required_url(body, "jwks_uri")?;
    let userinfo_endpoint = optional_url(body, "userinfo_endpoint")?;
    let end_session_endpoint = optional_url(body, "end_session_endpoint")?;

    let response_types =
        string_list(body, "response_types_supported")?.ok_or(OAuthError::DiscoveryInvalid {
            field: "response_types_supported",
        })?;
    if !response_types.iter().any(|value| value == "code") {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "the code response type",
        });
    }
    if let Some(modes) = string_list(body, "response_modes_supported")?
        && !modes.iter().any(|mode| mode == "query")
    {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "the query response mode",
        });
    }
    if let Some(grants) = string_list(body, "grant_types_supported")?
        && !grants.iter().any(|grant| grant == "authorization_code")
    {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "the authorization code grant",
        });
    }
    // PKCE is always sent. A provider that lists its methods must list S256.
    if let Some(methods) = string_list(body, "code_challenge_methods_supported")?
        && !methods.iter().any(|method| method == pkce::S256)
    {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "PKCE with S256",
        });
    }

    let algorithms = string_list(body, "id_token_signing_alg_values_supported")?.ok_or(
        OAuthError::DiscoveryInvalid {
            field: "id_token_signing_alg_values_supported",
        },
    )?;
    let mut signing_algorithms = Vec::new();
    for alg in algorithms
        .iter()
        .filter_map(|alg| SigningAlgorithm::from_protocol(alg))
    {
        if !signing_algorithms.contains(&alg) {
            signing_algorithms.push(alg);
        }
    }
    if signing_algorithms.is_empty() {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "an allowed ID token signing algorithm",
        });
    }

    // Discovery 1.0: the default when the list is absent is
    // client_secret_basic.
    let token_endpoint_auth_method =
        match string_list(body, "token_endpoint_auth_methods_supported")? {
            None => ClientAuthMethod::ClientSecretBasic,
            Some(methods) => {
                if methods.iter().any(|m| m == "client_secret_basic") {
                    ClientAuthMethod::ClientSecretBasic
                } else if methods.iter().any(|m| m == "client_secret_post") {
                    ClientAuthMethod::ClientSecretPost
                } else {
                    return Err(OAuthError::DiscoveryUnsupported {
                        feature: "client_secret_basic or client_secret_post",
                    });
                }
            }
        };

    Ok(ProviderMetadata {
        issuer: issuer.to_string(),
        authorization_endpoint,
        token_endpoint,
        jwks_uri,
        userinfo_endpoint,
        end_session_endpoint,
        scopes_supported: string_list(body, "scopes_supported")?,
        signing_algorithms,
        token_endpoint_auth_method,
        authorization_response_iss_parameter_supported: flag(
            body,
            "authorization_response_iss_parameter_supported",
        )?,
        backchannel_logout_supported: flag(body, "backchannel_logout_supported")?,
        backchannel_logout_session_supported: flag(body, "backchannel_logout_session_supported")?,
    })
}

fn required_string<'a>(body: &'a Object, field: &'static str) -> Result<&'a str, OAuthError> {
    body.get(field)
        .and_then(serde_json::Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or(OAuthError::DiscoveryInvalid { field })
}

fn required_url(body: &Object, field: &'static str) -> Result<Url, OAuthError> {
    parse_provider_url(
        required_string(body, field)?,
        OAuthError::DiscoveryInvalid { field },
    )
}

fn optional_url(body: &Object, field: &'static str) -> Result<Option<Url>, OAuthError> {
    match body.get(field) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(_) => required_url(body, field).map(Some),
    }
}

fn string_list(body: &Object, field: &'static str) -> Result<Option<Vec<String>>, OAuthError> {
    match body.get(field) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_string))
            .collect::<Option<Vec<_>>>()
            .map(Some)
            .ok_or(OAuthError::DiscoveryInvalid { field }),
        Some(_) => Err(OAuthError::DiscoveryInvalid { field }),
    }
}

fn flag(body: &Object, field: &'static str) -> Result<bool, OAuthError> {
    match body.get(field) {
        None | Some(serde_json::Value::Null) => Ok(false),
        Some(serde_json::Value::Bool(value)) => Ok(*value),
        Some(_) => Err(OAuthError::DiscoveryInvalid { field }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> Object {
        serde_json::json!({
            "issuer": "https://idp.example.com/app/",
            "authorization_endpoint": "https://idp.example.com/authorize",
            "token_endpoint": "https://tokens.example.net/token",
            "jwks_uri": "https://keys.example.org/jwks",
            "userinfo_endpoint": "https://idp.example.com/userinfo",
            "response_types_supported": ["code", "id_token"],
            "id_token_signing_alg_values_supported": ["HS256", "RS256", "ES256"],
            "scopes_supported": ["openid", "groups"],
        })
        .as_object()
        .cloned()
        .unwrap()
    }

    #[test]
    fn a_complete_document_parses_with_defaults() {
        let metadata = parse_metadata("https://idp.example.com/app", &document()).unwrap();
        assert_eq!(metadata.issuer, "https://idp.example.com/app/");
        assert_eq!(
            metadata.token_endpoint.host_str(),
            Some("tokens.example.net")
        );
        assert_eq!(
            metadata.signing_algorithms,
            vec![SigningAlgorithm::RS256, SigningAlgorithm::ES256]
        );
        assert_eq!(
            metadata.token_endpoint_auth_method,
            ClientAuthMethod::ClientSecretBasic
        );
        assert!(metadata.supports_scope("groups"));
        assert!(!metadata.authorization_response_iss_parameter_supported);
    }

    #[test]
    fn issuer_comparison_allows_one_trailing_slash_only() {
        assert!(issuers_match("https://a.example/x", "https://a.example/x"));
        assert!(issuers_match("https://a.example/x/", "https://a.example/x"));
        assert!(issuers_match("https://a.example/x", "https://a.example/x/"));
        assert!(!issuers_match(
            "https://a.example/x",
            "https://a.example/x//"
        ));
        assert!(!issuers_match("https://a.example/x", "https://A.example/x"));
        assert!(!issuers_match("https://a.example/x", "https://a.example/y"));
        assert_eq!(
            parse_metadata("https://idp.example.com/other", &document()).unwrap_err(),
            OAuthError::DiscoveryIssuerMismatch
        );
    }

    #[test]
    fn discovery_url_and_issuer_rules() {
        assert_eq!(
            discovery_url("https://a.example/app/").unwrap().as_str(),
            "https://a.example/app/.well-known/openid-configuration"
        );
        assert_eq!(
            discovery_url("https://a.example").unwrap().as_str(),
            "https://a.example/.well-known/openid-configuration"
        );
        parse_issuer("https://a.example/app/").unwrap();
        parse_issuer("http://127.0.0.1:9000").unwrap();
        for bad in [
            "http://a.example",
            "https://a.example/?x=1",
            "https://a.example/#f",
            "a.example",
        ] {
            assert_eq!(
                parse_issuer(bad).unwrap_err(),
                OAuthError::IssuerInvalid,
                "{bad}"
            );
        }
    }

    #[test]
    fn refusals_name_the_failing_field_or_feature() {
        let check = |edit: &dyn Fn(&mut Object), expected: OAuthError| {
            let mut doc = document();
            edit(&mut doc);
            assert_eq!(
                parse_metadata("https://idp.example.com/app/", &doc).unwrap_err(),
                expected
            );
        };
        check(
            &|d| {
                d.remove("token_endpoint");
            },
            OAuthError::DiscoveryInvalid {
                field: "token_endpoint",
            },
        );
        check(
            &|d| {
                d.insert("jwks_uri".into(), "http://keys.example.org/jwks".into());
            },
            OAuthError::DiscoveryInvalid { field: "jwks_uri" },
        );
        check(
            &|d| {
                d.insert(
                    "response_types_supported".into(),
                    serde_json::json!(["id_token"]),
                );
            },
            OAuthError::DiscoveryUnsupported {
                feature: "the code response type",
            },
        );
        check(
            &|d| {
                d.insert(
                    "code_challenge_methods_supported".into(),
                    serde_json::json!(["plain"]),
                );
            },
            OAuthError::DiscoveryUnsupported {
                feature: "PKCE with S256",
            },
        );
        check(
            &|d| {
                d.insert(
                    "id_token_signing_alg_values_supported".into(),
                    serde_json::json!(["none", "HS256"]),
                );
            },
            OAuthError::DiscoveryUnsupported {
                feature: "an allowed ID token signing algorithm",
            },
        );
        check(
            &|d| {
                d.insert(
                    "token_endpoint_auth_methods_supported".into(),
                    serde_json::json!(["private_key_jwt"]),
                );
            },
            OAuthError::DiscoveryUnsupported {
                feature: "client_secret_basic or client_secret_post",
            },
        );
        check(
            &|d| {
                d.insert(
                    "authorization_response_iss_parameter_supported".into(),
                    "yes".into(),
                );
            },
            OAuthError::DiscoveryInvalid {
                field: "authorization_response_iss_parameter_supported",
            },
        );
    }

    #[test]
    fn client_secret_post_is_chosen_when_basic_is_not_offered() {
        let mut doc = document();
        doc.insert(
            "token_endpoint_auth_methods_supported".into(),
            serde_json::json!(["private_key_jwt", "client_secret_post"]),
        );
        assert_eq!(
            parse_metadata("https://idp.example.com/app/", &doc)
                .unwrap()
                .token_endpoint_auth_method,
            ClientAuthMethod::ClientSecretPost
        );
    }
}
