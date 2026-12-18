//! Browser routes for single sign-on: start a sign-in at the provider, take
//! its callback, and accept the provider's back-channel logout.

use axum::Form;
use axum::Router;
use axum::extract::{DefaultBodyLimit, Query, RawQuery, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Deserialize;

use scryer_application::AppUseCase;
use scryer_application::identity::oidc::{OidcCallbackOutcome, OidcStartRequest};

use crate::base_path::BasePath;

pub(crate) const OIDC_START_PATH: &str = "/auth/oidc/start";
pub(crate) const OIDC_CALLBACK_PATH: &str = "/auth/oidc/callback";
pub(crate) const OIDC_BACKCHANNEL_LOGOUT_PATH: &str = "/auth/oidc/backchannel-logout";
/// The cookie that ties a callback to the browser that started the sign-in.
const FLOW_COOKIE: &str = "scryer_oidc_flow";
/// How long the flow cookie lives, matching how long a sign-in may wait.
const FLOW_COOKIE_MAX_AGE_SECS: u64 = 600;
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
struct StartQuery {
    return_to: Option<String>,
    claim: Option<String>,
    ticket: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BackChannelLogoutForm {
    logout_token: String,
}

fn encoded(pairs: &[(&'static str, String)]) -> String {
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (name, value) in pairs {
        serializer.append_pair(name, value);
    }
    serializer.finish()
}

fn redirect(location: &str, cookie: Option<String>) -> Response {
    let mut response = StatusCode::SEE_OTHER.into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(location) {
        headers.insert(header::LOCATION, value);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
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
        location.push('?');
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

fn secure_cookies(app: &AppUseCase) -> bool {
    app.oidc_callback_url()
        .is_some_and(|url| url.starts_with("https://"))
}

fn flow_cookie_value(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == FLOW_COOKIE)
        .map(|(_, value)| value.to_string())
}

async fn oidc_start(
    State(state): State<OidcRouteState>,
    Query(query): Query<StartQuery>,
) -> Response {
    let request = if let Some(token) = query.claim {
        OidcStartRequest::Claim { token }
    } else if let Some(ticket) = query.ticket {
        OidcStartRequest::Ticket { ticket }
    } else {
        OidcStartRequest::SignIn {
            return_to: query.return_to,
        }
    };
    match state.app.start_oidc_flow(request).await {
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
            let reason = error
                .reason()
                .unwrap_or(scryer_application::identity::oidc::refusal::SIGN_IN_EXPIRED);
            tracing::info!(reason, "single sign-on could not start");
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
    redirect(
        &in_app(&state.base_path, &outcome),
        Some(flow_cookie(
            &state.base_path,
            "",
            0,
            secure_cookies(&state.app),
        )),
    )
}

/// OpenID Connect Back-Channel Logout 1.0, section 2.8: 200 when the
/// sessions are ended, 400 when the token is refused. The answer is the
/// same whether or not the token names a known user.
async fn oidc_backchannel_logout(
    State(state): State<OidcRouteState>,
    Form(form): Form<BackChannelLogoutForm>,
) -> Response {
    let mut response = match state
        .app
        .oidc_back_channel_logout(&form.logout_token)
        .await
    {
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
                &OidcCallbackOutcome::refused("/login", "OIDC_CLAIM_LINK_INVALID")
            ),
            "/login?oidc_error=OIDC_CLAIM_LINK_INVALID"
        );
    }
}
