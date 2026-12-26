//! Where Weaver sends the browser back to after someone decided about a link.

use axum::Router;
use axum::extract::{RawQuery, State};
use axum::http::{HeaderMap, header};
use axum::response::Response;
use axum::routing::get;

use scryer_application::AppUseCase;
use scryer_application::weaver_link::{LINK_CALLBACK_PATH, LINK_COOKIE};
use scryer_interface::context::weaver_link_cookie;

use crate::oidc_routes::{OidcRouteState, cookie_value, encoded, redirect, request_names};

/// The callback takes the same state as the sign-in callbacks.
pub(crate) fn weaver_link_router(state: OidcRouteState) -> Router {
    Router::new()
        .route(LINK_CALLBACK_PATH, get(weaver_link_callback))
        .with_state(state)
}

/// Scryer's public origin when this request was made there, by the policy
/// Scryer's own authorization server takes its issuer from.
pub(crate) fn public_origin_of(app: &AppUseCase, headers: &HeaderMap) -> Option<String> {
    headers.get(header::HOST)?;
    let origin =
        crate::oauth_routes::oauth_issuer_origin(&app.public_url_runtime().snapshot(), headers)
            .ok()?;
    let url = url::Url::parse(&origin).ok()?;
    request_names(&url, headers)?.then_some(origin)
}

/// Open to anyone, because Weaver's redirect carries no Scryer session. It
/// finishes only the connection the browser's cookie belongs to, for the
/// person who started it.
async fn weaver_link_callback(
    State(state): State<OidcRouteState>,
    headers: HeaderMap,
    RawQuery(raw): RawQuery,
) -> Response {
    let params: Vec<(String, String)> =
        url::form_urlencoded::parse(raw.unwrap_or_default().as_bytes())
            .into_owned()
            .collect();
    let binding = cookie_value(&headers, LINK_COOKIE);
    let outcome = state
        .app
        .finish_weaver_link(&params, binding.as_deref())
        .await;
    redirect(
        &format!(
            "{}?{}",
            state.base_path.join(outcome.path()),
            encoded(&outcome.query())
        ),
        Some(weaver_link_cookie(state.base_path.prefix(), "", 0, false)),
    )
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{HeaderValue, Request, StatusCode};
    use scryer_application::public_url::PublicUrlPolicy;
    use tower::ServiceExt;

    use super::*;
    use crate::middleware::integration_test_common::TestContext;

    #[tokio::test]
    async fn an_answer_without_the_starters_cookie_returns_to_settings_with_its_reason() {
        let ctx = TestContext::new().await;
        let router = weaver_link_router(OidcRouteState {
            app: ctx.app.clone(),
            base_path: crate::base_path::BasePath::from_raw(Some("/scryer")),
        });
        let response = router
            .oneshot(
                Request::get(format!(
                    "{LINK_CALLBACK_PATH}?code=secret-code&state=unknown"
                ))
                .body(Body::empty())
                .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            response.headers()[header::LOCATION],
            "/scryer/integrations/download-clients?weaver_link_error=WEAVER_LINK_FLOW_EXPIRED"
        );
        assert_eq!(
            response.headers()[header::SET_COOKIE],
            "scryer_weaver_link=; Path=/scryer/auth/weaver; Max-Age=0; HttpOnly; SameSite=Lax"
        );
    }

    #[tokio::test]
    async fn only_a_request_made_at_the_public_url_has_a_public_origin() {
        let ctx = TestContext::new().await;
        ctx.app.install_public_url(
            PublicUrlPolicy::new(None, Some("https://scryer.example.test")),
            ctx.app.public_url_runtime().addressing().as_ref().clone(),
        );
        let origin_at = |host: &'static str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::HOST, HeaderValue::from_static(host));
            public_origin_of(&ctx.app, &headers)
        };
        assert_eq!(
            origin_at("scryer.example.test").as_deref(),
            Some("https://scryer.example.test")
        );
        assert_eq!(origin_at("192.0.2.10:8080"), None);
        assert_eq!(public_origin_of(&ctx.app, &HeaderMap::new()), None);
    }
}
