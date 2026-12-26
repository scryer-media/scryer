//! Upload one of the operator's disc key files.
//!
//! A key file can pass 100 MiB, more than a GraphQL request may carry, so it
//! comes as the raw request body. The body goes straight to the application,
//! which writes it into the key folder as it arrives and refuses it as soon as
//! it passes 256 MiB; it is never held whole. Authenticated like the
//! diagnostics download, with refusals carrying the application's own codes.

use std::net::SocketAddr;

use axum::Json;
use axum::body::Body;
use axum::extract::{ConnectInfo, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use scryer_application::{AppError, JwtSessionScope};
use serde::Deserialize;
use serde_json::json;

use crate::error_reasons::{
    HTTP_OPTICAL_KEY_FILE_AUTHENTICATION_REQUIRED, HTTP_OPTICAL_KEY_FILE_FAILED,
    HTTP_OPTICAL_KEY_FILE_PERMISSION_DENIED,
};
use crate::middleware::{AuthState, resolve_actor};

pub(crate) const OPTICAL_KEY_FILES_PATH: &str = "/api/optical/key-files";

#[derive(Deserialize)]
pub(crate) struct UploadQuery {
    /// The file's own name, as the operator chose it.
    name: Option<String>,
}

pub(crate) async fn upload_optical_key_file_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    query: Result<Query<UploadQuery>, axum::extract::rejection::QueryRejection>,
    body: Body,
) -> Response {
    let Ok(Some(actor)) = resolve_actor(&state, &headers, Some(remote_addr)).await else {
        return authentication_required();
    };
    // A step-up or enrollment session must not be able to change key files.
    if actor.token_claims.session_scope != JwtSessionScope::Full {
        return authentication_required();
    }
    // A missing or unreadable name is refused by the application's own name
    // check, after its permission check.
    let name = query
        .ok()
        .and_then(|Query(query)| query.name)
        .unwrap_or_default();

    match state
        .app
        .add_optical_key_file_streamed(&actor.user, &name, body.into_data_stream())
        .await
    {
        Ok(file) => no_store(
            (
                StatusCode::CREATED,
                Json(json!({
                    "id": file.id,
                    "name": file.name,
                    "sizeBytes": file.size_bytes,
                    "createdAt": file.created_at.to_rfc3339(),
                })),
            )
                .into_response(),
        ),
        Err(error) => refused(error),
    }
}

fn refused(error: AppError) -> Response {
    // A permission refusal is not an authentication failure: a 401 reads to
    // the web client as an expired session and turns into a logout.
    if matches!(
        error,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
    ) {
        return refusal(
            StatusCode::FORBIDDEN,
            HTTP_OPTICAL_KEY_FILE_PERMISSION_DENIED,
            "uploading a key file requires the system settings permission".into(),
        );
    }
    if let AppError::ValidationRefused {
        message, reason, ..
    } = error
    {
        return refusal(StatusCode::BAD_REQUEST, reason, message);
    }
    // Another upload holds the one upload permit: the client may try again.
    if let AppError::TemporaryUnavailable {
        message,
        reason: Some(reason),
        retry_after,
        ..
    } = error
    {
        let mut response = refusal(StatusCode::SERVICE_UNAVAILABLE, reason, message);
        if let Some(value) =
            retry_after.and_then(|after| HeaderValue::from_str(&after.as_secs().to_string()).ok())
        {
            response.headers_mut().insert(header::RETRY_AFTER, value);
        }
        return response;
    }
    tracing::warn!(%error, "a key file upload could not be kept");
    refusal(
        StatusCode::INTERNAL_SERVER_ERROR,
        HTTP_OPTICAL_KEY_FILE_FAILED,
        "the key file could not be kept".into(),
    )
}

fn authentication_required() -> Response {
    refusal(
        StatusCode::UNAUTHORIZED,
        HTTP_OPTICAL_KEY_FILE_AUTHENTICATION_REQUIRED,
        "authentication is required to upload a key file".into(),
    )
}

fn refusal(status: StatusCode, reason: &'static str, message: String) -> Response {
    no_store((status, Json(json!({ "error": message, "reason": reason }))).into_response())
}

fn no_store(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::middleware::integration_test_common as common;
    use crate::middleware::{AuthlessWebClientProofState, WebSocketOriginPolicy};
    use crate::rate_limit::ScryerRateLimiter;

    use axum::Router;
    use axum::routing::post;
    use scryer_domain::AppPermissionMask;
    use std::net::Ipv4Addr;
    use tower::ServiceExt as _;

    #[tokio::test]
    async fn key_file_upload_gates_on_a_full_session_and_the_settings_permission() {
        let context = common::TestContext::new().await;
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
        let ordinary = context
            .app
            .create_user(
                &admin,
                "key-file-ordinary".into(),
                "ordinary-password".into(),
                AppPermissionMask::NONE,
                Vec::new(),
            )
            .await
            .expect("create ordinary actor");
        let ordinary_token = context
            .app
            .issue_access_token(&ordinary)
            .await
            .expect("issue ordinary token");
        let admin_token = context
            .app
            .issue_access_token(&admin)
            .await
            .expect("issue administrator token");

        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            // The shared fixture leaves authless local access on, which would
            // resolve a default administrator for an anonymous request.
            auth_runtime: scryer_interface::context::AuthRuntimeStateHandle::new(
                scryer_interface::context::AuthRuntimeStateSnapshot {
                    form_login_enabled: true,
                    skip_login_for_local_ips: false,
                    effective_form_login_enabled: true,
                    webauthn_configured: false,
                    passkey_enabled: false,
                    env_override_active: false,
                    env_override_description: None,
                    epoch: 1,
                },
            ),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        };
        let router = Router::new()
            .route(
                OPTICAL_KEY_FILES_PATH,
                post(upload_optical_key_file_handler),
            )
            .with_state(state);
        let send = |token: Option<String>, uri: &'static str| {
            let router = router.clone();
            async move {
                let mut request = axum::http::Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header(header::CONTENT_TYPE, "application/octet-stream")
                    .body(Body::from(&b"synthetic key bytes"[..]))
                    .expect("key file request");
                if let Some(token) = token {
                    request.headers_mut().insert(
                        header::AUTHORIZATION,
                        HeaderValue::from_str(&format!("Bearer {token}")).expect("authorization"),
                    );
                }
                request
                    .extensions_mut()
                    .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
                let response = router.oneshot(request).await.expect("key file response");
                let status = response.status();
                let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("key file response body");
                let body = serde_json::from_slice::<serde_json::Value>(&bytes)
                    .expect("key file refusal json");
                (
                    status,
                    body["reason"].as_str().unwrap_or_default().to_owned(),
                )
            }
        };

        let named = "/api/optical/key-files?name=KEYDB.cfg";
        assert_eq!(
            send(None, named).await,
            (
                StatusCode::UNAUTHORIZED,
                HTTP_OPTICAL_KEY_FILE_AUTHENTICATION_REQUIRED.to_owned()
            )
        );
        assert_eq!(
            send(Some(ordinary_token), named).await,
            (
                StatusCode::FORBIDDEN,
                HTTP_OPTICAL_KEY_FILE_PERMISSION_DENIED.to_owned()
            )
        );
        // Past the gates, a missing name is the application's own refusal.
        assert_eq!(
            send(Some(admin_token.clone()), OPTICAL_KEY_FILES_PATH).await,
            (
                StatusCode::BAD_REQUEST,
                scryer_application::optical::refusal::OpticalReason::KeyFileNameInvalid
                    .code()
                    .to_owned()
            )
        );
        assert_eq!(
            send(Some(admin_token), "/api/optical/key-files?name=a%2Fb").await,
            (
                StatusCode::BAD_REQUEST,
                scryer_application::optical::refusal::OpticalReason::KeyFileNameInvalid
                    .code()
                    .to_owned()
            )
        );
    }
}
