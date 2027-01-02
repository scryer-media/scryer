//! Browser routes for single sign-on: start a sign-in at the provider, take
//! its callback, and accept the provider's back-channel logout.

use std::net::SocketAddr;

use axum::Form;
use axum::Router;
use axum::extract::{ConnectInfo, DefaultBodyLimit, RawQuery, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Deserialize;

use scryer_application::AppUseCase;
use scryer_application::identity::oidc::{
    CODE_BINDING_COOKIE, OidcCallbackOutcome, OidcStartRequest, refusal,
};
use scryer_application::reason_codes::CarriedReason;

use crate::base_path::BasePath;

pub(crate) const OIDC_START_PATH: &str = "/auth/oidc/start";
pub(crate) const OIDC_CALLBACK_PATH: &str = "/auth/oidc/callback";
pub(crate) const OIDC_BACKCHANNEL_LOGOUT_PATH: &str = "/auth/oidc/backchannel-logout";
/// The cookie that ties a callback to the browser that started the sign-in.
const FLOW_COOKIE: &str = "scryer_oidc_flow";
/// How long the flow cookie lives, matching how long a sign-in may wait.
const FLOW_COOKIE_MAX_AGE_SECS: u64 = 600;
/// How long the code binding cookie lives, matching how long a code may
/// wait to be traded.
const CODE_COOKIE_MAX_AGE_SECS: u64 = 120;
/// Marks a start already sent to the public URL, so a proxy that rewrites
/// `Host` cannot cause a redirect loop.
const RELAYED_PARAM: &str = "relayed";
/// A logout token is a signed JWT of a few kilobytes at most.
const BACKCHANNEL_LOGOUT_MAX_BODY_BYTES: usize = 16 * 1024;

/// Whether a path is one of these routes; they share the OAuth rate limit.
pub(crate) fn is_endpoint(path: &str) -> bool {
    matches!(
        path,
        OIDC_START_PATH | OIDC_CALLBACK_PATH | OIDC_BACKCHANNEL_LOGOUT_PATH
    )
}

#[derive(Clone)]
pub(crate) struct OidcRouteState {
    pub(crate) app: AppUseCase,
    pub(crate) base_path: BasePath,
}

pub(crate) fn oidc_router(state: OidcRouteState) -> Router {
    Router::new()
        .route(OIDC_START_PATH, get(oidc_start))
        .route(OIDC_CALLBACK_PATH, get(oidc_callback))
        .route(
            OIDC_BACKCHANNEL_LOGOUT_PATH,
            post(oidc_backchannel_logout)
                .layer(DefaultBodyLimit::max(BACKCHANNEL_LOGOUT_MAX_BODY_BYTES)),
        )
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct BackChannelLogoutForm {
    logout_token: String,
}

pub(crate) fn encoded(pairs: &[(&'static str, String)]) -> String {
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (name, value) in pairs {
        serializer.append_pair(name, value);
    }
    serializer.finish()
}

pub(crate) fn redirect(location: &str, cookie: Option<String>) -> Response {
    let mut response = StatusCode::SEE_OTHER.into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(location) {
        headers.insert(header::LOCATION, value);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    if let Some(cookie) = cookie
        && let Ok(value) = HeaderValue::from_str(&cookie)
    {
        headers.append(header::SET_COOKIE, value);
    }
    response
}

fn in_app(base_path: &BasePath, outcome: &OidcCallbackOutcome) -> String {
    let mut location = base_path.join(&outcome.path);
    if !outcome.query.is_empty() {
        // A return path may carry its own query already.
        location.push(if location.contains('?') { '&' } else { '?' });
        location.push_str(&encoded(&outcome.query));
    }
    if !outcome.fragment.is_empty() {
        location.push('#');
        location.push_str(&encoded(&outcome.fragment));
    }
    location
}

fn flow_cookie(base_path: &BasePath, value: &str, max_age: u64, secure: bool) -> String {
    format!(
        "{FLOW_COOKIE}={value}; Path={}; Max-Age={max_age}; HttpOnly; SameSite=Lax{}",
        base_path.join("/auth/oidc"),
        if secure { "; Secure" } else { "" }
    )
}

/// The cookie a sign-in code must come back with. Scoped to the whole app
/// so the GraphQL request that trades the code carries it.
fn code_cookie(base_path: &BasePath, value: &str, max_age: u64, secure: bool) -> String {
    format!(
        "{CODE_BINDING_COOKIE}={value}; Path={}; Max-Age={max_age}; HttpOnly; SameSite=Lax{}",
        base_path.ui_root(),
        if secure { "; Secure" } else { "" }
    )
}

fn secure_cookies(app: &AppUseCase) -> bool {
    app.oidc_callback_url()
        .is_some_and(|url| url.starts_with("https://"))
}

pub(crate) fn cookie_value(headers: &HeaderMap, cookie: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == cookie)
        .map(|(_, value)| value.to_string())
        .filter(|value| !value.is_empty())
}

fn flow_cookie_value(headers: &HeaderMap) -> Option<String> {
    cookie_value(headers, FLOW_COOKIE)
}

/// The code binding cookie a GraphQL request brought.
pub(crate) fn code_binding_cookie(headers: &HeaderMap) -> Option<String> {
    cookie_value(headers, CODE_BINDING_COOKIE)
}

/// `host[:port]` of an absolute URL, with the scheme's default port left
/// out, in lower case.
fn authority_of(url: &url::Url) -> Option<String> {
    let host = url.host_str()?.to_ascii_lowercase();
    Some(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

/// Whether the browser made this request at the host and port of `url`.
/// `None` when `url` has no host.
pub(crate) fn request_names(url: &url::Url, headers: &HeaderMap) -> Option<bool> {
    let public = authority_of(url)?;
    let default_port = url.port_or_known_default();
    let named = |value: &str| {
        let value = value.trim().to_ascii_lowercase();
        value == public || default_port.is_some_and(|port| value == format!("{public}:{port}"))
    };
    Some(
        crate::middleware::request_host_header(headers).is_some_and(named)
            || headers
                .get("x-forwarded-host")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.split(',').next())
                .is_some_and(named),
    )
}

/// Where to send a start that arrived at another address than the public
/// URL, so the flow cookie is set for the address the callback returns to.
/// `None` when the request already names the public URL's host.
fn public_start_url(
    callback_url: Option<String>,
    headers: &HeaderMap,
    pairs: &[(String, String)],
) -> Option<String> {
    if pairs.iter().any(|(name, _)| name == RELAYED_PARAM) {
        return None;
    }
    let callback = url::Url::parse(&callback_url?).ok()?;
    if request_names(&callback, headers)? {
        return None;
    }
    let mut start = callback.clone();
    let path = callback
        .path()
        .strip_suffix(OIDC_CALLBACK_PATH)
        .unwrap_or("")
        .to_string();
    start.set_path(&format!("{path}{OIDC_START_PATH}"));
    let mut query: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    query.push((RELAYED_PARAM, "1"));
    start.set_query(Some(
        &url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(query)
            .finish(),
    ));
    Some(start.to_string())
}

async fn oidc_start(
    State(state): State<OidcRouteState>,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    RawQuery(raw): RawQuery,
) -> Response {
    let pairs: Vec<(String, String)> =
        url::form_urlencoded::parse(raw.unwrap_or_default().as_bytes())
            .into_owned()
            .collect();
    if let Some(location) = public_start_url(state.app.oidc_callback_url(), &headers, &pairs) {
        return redirect(&location, None);
    }
    let value = |name: &str| {
        pairs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    };
    let request = if let Some(ticket) = value("ticket") {
        OidcStartRequest::Ticket { ticket }
    } else {
        OidcStartRequest::SignIn {
            return_to: value("return_to"),
        }
    };
    let client = crate::middleware::request_client_ip(&headers, Some(remote_addr))
        .unwrap_or(remote_addr.ip());
    match state.app.start_oidc_flow(request, client).await {
        Ok(start) => redirect(
            &start.provider_url,
            Some(flow_cookie(
                &state.base_path,
                &start.browser_binding,
                FLOW_COOKIE_MAX_AGE_SECS,
                secure_cookies(&state.app),
            )),
        ),
        Err(error) => {
            let reason =
                CarriedReason::of(&error).unwrap_or(refusal::OidcRefusal::SignInExpired.into());
            tracing::info!(reason = reason.code(), "single sign-on could not start");
            redirect(
                &in_app(
                    &state.base_path,
                    &OidcCallbackOutcome::refused("/login", reason),
                ),
                None,
            )
        }
    }
}

async fn oidc_callback(
    State(state): State<OidcRouteState>,
    headers: HeaderMap,
    RawQuery(raw): RawQuery,
) -> Response {
    let query: Vec<(String, String)> =
        url::form_urlencoded::parse(raw.unwrap_or_default().as_bytes())
            .into_owned()
            .collect();
    let binding = flow_cookie_value(&headers);
    let outcome = state.app.finish_oidc_flow(&query, binding.as_deref()).await;
    let secure = secure_cookies(&state.app);
    let mut response = redirect(
        &in_app(&state.base_path, &outcome),
        Some(flow_cookie(&state.base_path, "", 0, secure)),
    );
    if let Some(code_binding) = outcome.code_binding.as_deref()
        && let Ok(value) = HeaderValue::from_str(&code_cookie(
            &state.base_path,
            code_binding,
            CODE_COOKIE_MAX_AGE_SECS,
            secure,
        ))
    {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    response
}

/// OpenID Connect Back-Channel Logout 1.0, section 2.8: 200 when the
/// sessions are ended, 400 when the token is refused. The answer is the
/// same whether or not the token names a known user.
async fn oidc_backchannel_logout(
    State(state): State<OidcRouteState>,
    Form(form): Form<BackChannelLogoutForm>,
) -> Response {
    let mut response = match state.app.oidc_back_channel_logout(&form.logout_token).await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(error) => {
            tracing::info!(
                reason = error.reason().unwrap_or("unknown"),
                "back-channel logout refused"
            );
            (
                StatusCode::BAD_REQUEST,
                axum::Json(serde_json::json!({ "error": "invalid_request" })),
            )
                .into_response()
        }
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flow_cookie_is_http_only_lax_and_scoped_to_the_routes() {
        let cookie = flow_cookie(&BasePath::from_raw(None), "abc", 600, true);
        assert_eq!(
            cookie,
            "scryer_oidc_flow=abc; Path=/auth/oidc; Max-Age=600; HttpOnly; SameSite=Lax; Secure"
        );
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("other=1; scryer_oidc_flow=abc"),
        );
        assert_eq!(flow_cookie_value(&headers).as_deref(), Some("abc"));
    }

    #[test]
    fn the_code_cookie_reaches_the_whole_app_and_is_http_only_lax() {
        assert_eq!(
            code_cookie(&BasePath::from_raw(Some("/scryer")), "xyz", 120, true),
            "scryer_oidc_code=xyz; Path=/scryer/; Max-Age=120; HttpOnly; SameSite=Lax; Secure"
        );
        assert_eq!(
            code_cookie(&BasePath::from_raw(None), "xyz", 120, false),
            "scryer_oidc_code=xyz; Path=/; Max-Age=120; HttpOnly; SameSite=Lax"
        );
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("scryer_oidc_code=; scryer_oidc_flow=abc"),
        );
        assert_eq!(code_binding_cookie(&headers), None);
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("scryer_oidc_code=xyz"),
        );
        assert_eq!(code_binding_cookie(&headers).as_deref(), Some("xyz"));
    }

    #[test]
    fn a_start_at_another_address_is_sent_to_the_public_url_once() {
        let callback = || Some("https://scryer.example.test/base/auth/oidc/callback".to_string());
        let pairs = vec![("return_to".to_string(), "/movies?x=1".to_string())];
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("192.0.2.10:8080"));
        assert_eq!(
            public_start_url(callback(), &headers, &pairs).as_deref(),
            Some(
                "https://scryer.example.test/base/auth/oidc/start?return_to=%2Fmovies%3Fx%3D1&relayed=1"
            )
        );
        // Already relayed: no second redirect, whatever the proxy sends.
        let relayed = vec![("relayed".to_string(), "1".to_string())];
        assert_eq!(public_start_url(callback(), &headers, &relayed), None);
        for host in ["scryer.example.test", "SCRYER.example.test:443"] {
            headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
            assert_eq!(
                public_start_url(callback(), &headers, &pairs),
                None,
                "{host}"
            );
        }
        headers.insert(header::HOST, HeaderValue::from_static("internal:8080"));
        headers.insert(
            "x-forwarded-host",
            HeaderValue::from_static("scryer.example.test"),
        );
        assert_eq!(public_start_url(callback(), &headers, &pairs), None);
        assert_eq!(public_start_url(None, &HeaderMap::new(), &pairs), None);
    }

    #[test]
    fn a_refusal_joins_a_return_path_that_has_a_query() {
        assert_eq!(
            in_app(
                &BasePath::from_raw(None),
                &OidcCallbackOutcome::refused(
                    "/settings?tab=security",
                    refusal::OidcRefusal::CodeInvalid
                )
            ),
            "/settings?tab=security&oidc_error=OIDC_CODE_INVALID"
        );
    }

    #[test]
    fn codes_travel_in_the_fragment_and_refusals_in_the_query() {
        let outcome = OidcCallbackOutcome::reached(
            "/login",
            vec![
                ("oidc_code", "a-b_c".into()),
                ("return_to", "/movies?x=1".into()),
            ],
        );
        assert_eq!(
            in_app(&BasePath::from_raw(None), &outcome),
            "/login#oidc_code=a-b_c&return_to=%2Fmovies%3Fx%3D1"
        );
        assert_eq!(
            in_app(
                &BasePath::from_raw(None),
                &OidcCallbackOutcome::refused("/login", refusal::OidcRefusal::ClaimLinkInvalid)
            ),
            "/login?oidc_error=OIDC_CLAIM_LINK_INVALID"
        );
    }
}
