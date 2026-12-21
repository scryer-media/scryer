//! Provider metadata (OpenID Connect Discovery 1.0).

use std::fmt;

use reqwest::Url;
use scryer_outbound_http::lenient::Text;
use scryer_outbound_http::lenient_object;
use serde::de::{self, Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

use crate::client::{AuthorizationServer, ClientAuthMethod};
use crate::error::OAuthError;
use crate::http::parse_provider_url;
use crate::oidc::keys::SigningAlgorithm;
use crate::pkce;

/// The largest discovery document accepted.
pub const DISCOVERY_LIMIT: usize = 256 * 1024;

lenient_object! {
    /// The discovery members this client reads; every other member is
    /// skipped unread.
    pub(crate) struct DiscoveryDocument (exact) {
        issuer: Member<String> = "issuer",
        authorization_endpoint: Member<String> = "authorization_endpoint",
        token_endpoint: Member<String> = "token_endpoint",
        jwks_uri: Member<String> = "jwks_uri",
        userinfo_endpoint: Member<String> = "userinfo_endpoint",
        end_session_endpoint: Member<String> = "end_session_endpoint",
        response_types_supported: Member<Vec<String>> = "response_types_supported",
        response_modes_supported: Member<Vec<String>> = "response_modes_supported",
        grant_types_supported: Member<Vec<String>> = "grant_types_supported",
        code_challenge_methods_supported: Member<Vec<String>> = "code_challenge_methods_supported",
        id_token_signing_alg_values_supported: Member<Vec<String>> = "id_token_signing_alg_values_supported",
        token_endpoint_auth_methods_supported: Member<Vec<String>> = "token_endpoint_auth_methods_supported",
        scopes_supported: Member<Vec<String>> = "scopes_supported",
        authorization_response_iss_parameter_supported: Member<bool> = "authorization_response_iss_parameter_supported",
        backchannel_logout_supported: Member<bool> = "backchannel_logout_supported",
        backchannel_logout_session_supported: Member<bool> = "backchannel_logout_session_supported",
    }
}

/// One discovery member: not sent or `null`, a value of the type the member
/// takes, or a value of another type, which the member's reader refuses.
#[derive(Debug, Default, PartialEq)]
enum Member<T> {
    #[default]
    Missing,
    Value(T),
    Invalid,
}

/// Answers every JSON scalar the member does not take with `Invalid`.
macro_rules! invalid_scalars {
    ($($method:ident: $ty:ty),*) => {
        $(
            fn $method<E: de::Error>(self, _: $ty) -> Result<Self::Value, E> {
                Ok(Member::Invalid)
            }
        )*
    };
}

/// `null` reads as not sent; nested arrays and objects as `Invalid`.
macro_rules! member_common {
    () => {
        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(Member::Missing)
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(Member::Missing)
        }

        fn visit_some<D: Deserializer<'de>>(
            self,
            deserializer: D,
        ) -> Result<Self::Value, D::Error> {
            deserializer.deserialize_any(self)
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
            Ok(Member::Invalid)
        }
    };
}

impl<'de> Deserialize<'de> for Member<String> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct StringVisitor;
        impl<'de> Visitor<'de> for StringVisitor {
            type Value = Member<String>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Member::Value(value.to_owned()))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Member::Value(value))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Member::Invalid)
            }

            invalid_scalars!(visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64);
            member_common!();
        }
        deserializer.deserialize_any(StringVisitor)
    }
}

impl<'de> Deserialize<'de> for Member<Vec<String>> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListVisitor;
        impl<'de> Visitor<'de> for ListVisitor {
            type Value = Member<Vec<String>>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            /// An array of strings; one item of another type makes the whole
            /// member `Invalid`. The document limit bounds the items.
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut items = Vec::new();
                let mut all_strings = true;
                while let Some(item) = seq.next_element::<Text>()? {
                    match item.into_inner() {
                        Some(item) if all_strings => items.push(item),
                        Some(_) => {}
                        None => all_strings = false,
                    }
                }
                Ok(if all_strings {
                    Member::Value(items)
                } else {
                    Member::Invalid
                })
            }

            invalid_scalars!(visit_bool: bool, visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            member_common!();
        }
        deserializer.deserialize_any(ListVisitor)
    }
}

impl<'de> Deserialize<'de> for Member<bool> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FlagVisitor;
        impl<'de> Visitor<'de> for FlagVisitor {
            type Value = Member<bool>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
                Ok(Member::Value(value))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Member::Invalid)
            }

            invalid_scalars!(visit_i64: i64, visit_u64: u64, visit_f64: f64, visit_str: &str);
            member_common!();
        }
        deserializer.deserialize_any(FlagVisitor)
    }
}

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
    body: DiscoveryDocument,
) -> Result<ProviderMetadata, OAuthError> {
    let issuer = required_string(body.issuer, "issuer")?;
    if !issuers_match(configured_issuer, &issuer) {
        return Err(OAuthError::DiscoveryIssuerMismatch);
    }

    let authorization_endpoint =
        required_url(body.authorization_endpoint, "authorization_endpoint")?;
    let token_endpoint = required_url(body.token_endpoint, "token_endpoint")?;
    let jwks_uri = required_url(body.jwks_uri, "jwks_uri")?;
    let userinfo_endpoint = optional_url(body.userinfo_endpoint, "userinfo_endpoint")?;
    let end_session_endpoint = optional_url(body.end_session_endpoint, "end_session_endpoint")?;

    let response_types = string_list(body.response_types_supported, "response_types_supported")?
        .ok_or(OAuthError::DiscoveryInvalid {
            field: "response_types_supported",
        })?;
    if !response_types.iter().any(|value| value == "code") {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "the code response type",
        });
    }
    if let Some(modes) = string_list(body.response_modes_supported, "response_modes_supported")?
        && !modes.iter().any(|mode| mode == "query")
    {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "the query response mode",
        });
    }
    if let Some(grants) = string_list(body.grant_types_supported, "grant_types_supported")?
        && !grants.iter().any(|grant| grant == "authorization_code")
    {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "the authorization code grant",
        });
    }
    // PKCE is always sent. A provider that lists its methods must list S256.
    if let Some(methods) = string_list(
        body.code_challenge_methods_supported,
        "code_challenge_methods_supported",
    )? && !methods.iter().any(|method| method == pkce::S256)
    {
        return Err(OAuthError::DiscoveryUnsupported {
            feature: "PKCE with S256",
        });
    }

    let algorithms = string_list(
        body.id_token_signing_alg_values_supported,
        "id_token_signing_alg_values_supported",
    )?
    .ok_or(OAuthError::DiscoveryInvalid {
        field: "id_token_signing_alg_values_supported",
    })?;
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
    let token_endpoint_auth_method = match string_list(
        body.token_endpoint_auth_methods_supported,
        "token_endpoint_auth_methods_supported",
    )? {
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
        issuer,
        authorization_endpoint,
        token_endpoint,
        jwks_uri,
        userinfo_endpoint,
        end_session_endpoint,
        scopes_supported: string_list(body.scopes_supported, "scopes_supported")?,
        signing_algorithms,
        token_endpoint_auth_method,
        authorization_response_iss_parameter_supported: flag(
            body.authorization_response_iss_parameter_supported,
            "authorization_response_iss_parameter_supported",
        )?,
        backchannel_logout_supported: flag(
            body.backchannel_logout_supported,
            "backchannel_logout_supported",
        )?,
        backchannel_logout_session_supported: flag(
            body.backchannel_logout_session_supported,
            "backchannel_logout_session_supported",
        )?,
    })
}

/// A non-empty string.
fn required_string(member: Member<String>, field: &'static str) -> Result<String, OAuthError> {
    match member {
        Member::Value(value) if !value.is_empty() => Ok(value),
        Member::Value(_) | Member::Missing | Member::Invalid => {
            Err(OAuthError::DiscoveryInvalid { field })
        }
    }
}

fn required_url(member: Member<String>, field: &'static str) -> Result<Url, OAuthError> {
    parse_provider_url(
        &required_string(member, field)?,
        OAuthError::DiscoveryInvalid { field },
    )
}

/// Not sent or `null` is `None`; anything else must be a valid URL.
fn optional_url(member: Member<String>, field: &'static str) -> Result<Option<Url>, OAuthError> {
    match member {
        Member::Missing => Ok(None),
        member @ (Member::Value(_) | Member::Invalid) => required_url(member, field).map(Some),
    }
}

/// Not sent or `null` is `None`; anything else must be an array of strings.
fn string_list(
    member: Member<Vec<String>>,
    field: &'static str,
) -> Result<Option<Vec<String>>, OAuthError> {
    match member {
        Member::Missing => Ok(None),
        Member::Value(items) => Ok(Some(items)),
        Member::Invalid => Err(OAuthError::DiscoveryInvalid { field }),
    }
}

/// Not sent or `null` is `false`; anything else must be a boolean.
fn flag(member: Member<bool>, field: &'static str) -> Result<bool, OAuthError> {
    match member {
        Member::Missing => Ok(false),
        Member::Value(value) => Ok(value),
        Member::Invalid => Err(OAuthError::DiscoveryInvalid { field }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Object = serde_json::Map<String, serde_json::Value>;

    /// Decodes `document` the way a fetched body is decoded.
    fn parse(issuer: &str, document: &Object) -> Result<ProviderMetadata, OAuthError> {
        let body = scryer_codec::json::to_vec(document).unwrap();
        parse_metadata(issuer, scryer_codec::json::from_slice(&body).unwrap())
    }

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
        let metadata = parse("https://idp.example.com/app", &document()).unwrap();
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
            parse("https://idp.example.com/other", &document()).unwrap_err(),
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
                parse("https://idp.example.com/app/", &doc).unwrap_err(),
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
        check(
            &|d| {
                d.insert("scopes_supported".into(), serde_json::json!(["openid", 1]));
            },
            OAuthError::DiscoveryInvalid {
                field: "scopes_supported",
            },
        );
        check(
            &|d| {
                d.insert("grant_types_supported".into(), "authorization_code".into());
            },
            OAuthError::DiscoveryInvalid {
                field: "grant_types_supported",
            },
        );
        check(
            &|d| {
                d.insert("userinfo_endpoint".into(), 1.into());
            },
            OAuthError::DiscoveryInvalid {
                field: "userinfo_endpoint",
            },
        );
        check(
            &|d| {
                d.insert("issuer".into(), "".into());
            },
            OAuthError::DiscoveryInvalid { field: "issuer" },
        );
    }

    #[test]
    fn null_members_read_as_not_sent() {
        let mut doc = document();
        for field in [
            "userinfo_endpoint",
            "scopes_supported",
            "grant_types_supported",
            "backchannel_logout_supported",
        ] {
            doc.insert(field.into(), serde_json::Value::Null);
        }
        let metadata = parse("https://idp.example.com/app/", &doc).unwrap();
        assert_eq!(metadata.userinfo_endpoint, None);
        assert_eq!(metadata.scopes_supported, None);
        assert!(!metadata.backchannel_logout_supported);
    }

    #[test]
    fn a_document_that_is_not_an_object_is_malformed() {
        for body in ["[]", "\"issuer\"", "null"] {
            assert!(
                scryer_codec::json::from_slice::<DiscoveryDocument>(body.as_bytes()).is_err(),
                "{body}"
            );
        }
    }

    #[test]
    fn client_secret_post_is_chosen_when_basic_is_not_offered() {
        let mut doc = document();
        doc.insert(
            "token_endpoint_auth_methods_supported".into(),
            serde_json::json!(["private_key_jwt", "client_secret_post"]),
        );
        assert_eq!(
            parse("https://idp.example.com/app/", &doc)
                .unwrap()
                .token_endpoint_auth_method,
            ClientAuthMethod::ClientSecretPost
        );
    }
}
