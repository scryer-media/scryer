//! An optical import's menu pictures and preview files, served to the page
//! that shows them. The GraphQL menu and previews name these routes; the
//! bytes never travel inside GraphQL.
//!
//! - `GET /api/optical/imports/{id}/menu/{page}/{state}`: a page's composite.
//! - `GET /api/optical/imports/{id}/menu/{page}/buttons/{button}/{state}`: a
//!   button's picture.
//! - `GET /api/optical/imports/{id}/menu/java/{playlist}`: the picture of the
//!   Java menu's item that plays a playlist.
//! - `GET /api/optical/imports/{id}/previews/{number}/{index}`: one file of a
//!   finished preview, with byte ranges so a player can seek a clip.
//!
//! Each needs a full session that may see the import; the application
//! checks that, and its refusals travel as `{error, reason}`. A preview file
//! also opens with `?ticket=`, a ticket `requestOpticalPreviewTicket` gave
//! for that one file, since a `<video>` element sends no session.

use std::net::SocketAddr;

use axum::Json;
use axum::body::Body;
use axum::extract::{ConnectInfo, Path as AxumPath, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use scryer_application::disk::{Disk, Open};
use scryer_application::optical::{OpticalMenuButtonState, OpticalPreviewFile};
use scryer_application::{AppError, JwtSessionScope};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

use crate::error_reasons::{
    HTTP_OPTICAL_PREVIEW_AUTHENTICATION_REQUIRED, HTTP_OPTICAL_PREVIEW_FAILED,
    HTTP_OPTICAL_PREVIEW_NOT_FOUND, HTTP_OPTICAL_PREVIEW_PERMISSION_DENIED,
};
use crate::middleware::{AuthState, ResolvedActor, resolve_actor};
use crate::transcode_comparison_routes::requested_range;

pub(crate) const OPTICAL_MENU_PAGE_PICTURE_PATH: &str =
    "/api/optical/imports/{id}/menu/{page}/{state}";
pub(crate) const OPTICAL_MENU_BUTTON_PICTURE_PATH: &str =
    "/api/optical/imports/{id}/menu/{page}/buttons/{button}/{state}";
pub(crate) const OPTICAL_JAVA_MENU_PICTURE_PATH: &str =
    "/api/optical/imports/{id}/menu/java/{playlist}";
pub(crate) const OPTICAL_PREVIEW_FILE_PATH: &str =
    "/api/optical/imports/{id}/previews/{number}/{index}";

/// The optical routes that carry bytes: menu pictures, preview files and the
/// key file upload. They are metered by the API rate limit like every other
/// `/api/` route, and mounted outside compression, since a preview clip is
/// played with byte ranges that a compressed body would not answer.
pub(crate) fn optical_file_router(auth_state: AuthState) -> axum::Router {
    use axum::routing::{get, post};
    axum::Router::new()
        .route(
            OPTICAL_MENU_PAGE_PICTURE_PATH,
            get(optical_menu_page_picture_handler).with_state(auth_state.clone()),
        )
        .route(
            OPTICAL_MENU_BUTTON_PICTURE_PATH,
            get(optical_menu_button_picture_handler).with_state(auth_state.clone()),
        )
        .route(
            OPTICAL_JAVA_MENU_PICTURE_PATH,
            get(optical_java_menu_picture_handler).with_state(auth_state.clone()),
        )
        .route(
            OPTICAL_PREVIEW_FILE_PATH,
            get(optical_preview_file_handler).with_state(auth_state.clone()),
        )
        .route(
            crate::optical_key_file_routes::OPTICAL_KEY_FILES_PATH,
            post(crate::optical_key_file_routes::upload_optical_key_file_handler)
                .with_state(auth_state.clone()),
        )
        .layer(axum::middleware::from_fn_with_state(
            auth_state,
            crate::middleware::rate_limit_http_api,
        ))
}

fn button_state(value: &str) -> Option<OpticalMenuButtonState> {
    OpticalMenuButtonState::ALL
        .into_iter()
        .find(|state| state.as_str() == value)
}

async fn full_actor(
    state: &AuthState,
    headers: &HeaderMap,
    remote_addr: SocketAddr,
) -> Result<ResolvedActor, Response> {
    match resolve_actor(state, headers, Some(remote_addr)).await {
        Ok(Some(actor)) if actor.token_claims.session_scope == JwtSessionScope::Full => Ok(actor),
        _ => Err(refusal(
            StatusCode::UNAUTHORIZED,
            HTTP_OPTICAL_PREVIEW_AUTHENTICATION_REQUIRED,
            "authentication is required to view an import's previews".into(),
        )),
    }
}

pub(crate) async fn optical_menu_page_picture_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    AxumPath((id, page, picture_state)): AxumPath<(String, String, String)>,
) -> Response {
    menu_picture(state, headers, remote_addr, id, page, None, picture_state).await
}

pub(crate) async fn optical_menu_button_picture_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    AxumPath((id, page, button, picture_state)): AxumPath<(String, String, String, String)>,
) -> Response {
    menu_picture(
        state,
        headers,
        remote_addr,
        id,
        page,
        Some(button),
        picture_state,
    )
    .await
}

pub(crate) async fn optical_java_menu_picture_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    AxumPath((id, playlist)): AxumPath<(String, String)>,
) -> Response {
    let actor = match full_actor(&state, &headers, remote_addr).await {
        Ok(actor) => actor,
        Err(response) => return response,
    };
    let Ok(playlist) = playlist.parse::<u32>() else {
        return not_found();
    };
    picture_response(
        state
            .app
            .optical_java_menu_picture(&actor.user, &id, playlist)
            .await,
    )
}

async fn menu_picture(
    state: AuthState,
    headers: HeaderMap,
    remote_addr: SocketAddr,
    id: String,
    page: String,
    button: Option<String>,
    picture_state: String,
) -> Response {
    let actor = match full_actor(&state, &headers, remote_addr).await {
        Ok(actor) => actor,
        Err(response) => return response,
    };
    let page = page.parse::<u32>().ok();
    let button = match button.map(|button| button.parse::<u32>().ok()) {
        Some(None) => return not_found(),
        Some(Some(button)) => Some(button),
        None => None,
    };
    let (Some(page), Some(picture_state)) = (page, button_state(&picture_state)) else {
        return not_found();
    };
    picture_response(
        state
            .app
            .optical_menu_picture(&actor.user, &id, page, button, picture_state)
            .await,
    )
}

/// One PNG of a menu, or why it is not given.
fn picture_response(picture: Result<Vec<u8>, AppError>) -> Response {
    match picture {
        Ok(bytes) => {
            let mut response = bytes.into_response();
            let headers = response.headers_mut();
            headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
            headers.insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store"),
            );
            headers.insert(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            );
            response
        }
        Err(error) => refused(error),
    }
}

/// A preview file's query: the ticket a player that sends no session opens
/// it with.
#[derive(serde::Deserialize)]
pub(crate) struct PreviewFileQuery {
    ticket: Option<String>,
}

pub(crate) async fn optical_preview_file_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    AxumPath((id, number, index)): AxumPath<(String, String, String)>,
    Query(query): Query<PreviewFileQuery>,
) -> Response {
    let file = match query.ticket {
        Some(ticket) => {
            let (Ok(number), Ok(index)) = (number.parse::<u32>(), index.parse::<u32>()) else {
                return not_found();
            };
            match state
                .app
                .optical_preview_file_by_ticket(&ticket, &id, number, index)
                .await
            {
                Ok(file) => file,
                Err(error) => return ticket_refused(error),
            }
        }
        None => {
            let actor = match full_actor(&state, &headers, remote_addr).await {
                Ok(actor) => actor,
                Err(response) => return response,
            };
            let (Ok(number), Ok(index)) = (number.parse::<u32>(), index.parse::<u32>()) else {
                return not_found();
            };
            match state
                .app
                .optical_preview_file(&actor.user, &id, number, index)
                .await
            {
                Ok(file) => file,
                Err(error) => return refused(error),
            }
        }
    };
    serve_preview_file(&id, file, &headers).await
}

/// A ticket that opens nothing here is refused as forbidden with its code;
/// other refusals travel as a session's do.
fn ticket_refused(error: AppError) -> Response {
    use scryer_application::optical::refusal::OpticalReason;
    match error {
        AppError::ValidationRefused {
            message, reason, ..
        } if matches!(
            OpticalReason::parse(reason),
            Some(OpticalReason::PreviewTicketInvalid | OpticalReason::PreviewTicketExpired)
        ) =>
        {
            refusal(StatusCode::FORBIDDEN, reason, message)
        }
        error => refused(error),
    }
}

/// Streams a preview file the application named, whole or by the range asked.
async fn serve_preview_file(id: &str, file: OpticalPreviewFile, headers: &HeaderMap) -> Response {
    let mut opened = match Disk::process().open(&file.path, Open::read()).await {
        Ok(opened) => opened,
        Err(error) => {
            tracing::warn!(import = %id, reason = error.reason(), error = %error, "could not open an optical preview file");
            return not_found();
        }
    };
    // The length served is the open file's own, so the body always ends where
    // its Content-Length says. A file that no longer has the size the
    // application recorded is not the preview it made.
    let size = match opened.metadata().await {
        Ok(metadata) if metadata.len() == file.size => file.size,
        Ok(_) => return preview_changed(),
        Err(_) => return failed(),
    };
    let range = match requested_range(headers, size) {
        Some(Err(())) => {
            let mut response = Response::new(Body::empty());
            *response.status_mut() = StatusCode::RANGE_NOT_SATISFIABLE;
            if let Ok(value) = HeaderValue::from_str(&format!("bytes */{size}")) {
                response.headers_mut().insert(header::CONTENT_RANGE, value);
            }
            return response;
        }
        Some(Ok(range)) => Some(range),
        None => None,
    };
    let (first, last) = range.unwrap_or((0, size.saturating_sub(1)));
    let length = if size == 0 { 0 } else { last - first + 1 };
    if first > 0 && opened.seek(std::io::SeekFrom::Start(first)).await.is_err() {
        return failed();
    }
    let mut response = Response::new(Body::from_stream(ReaderStream::new(opened.take(length))));
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(file.media_type),
    );
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if let Ok(value) = HeaderValue::from_str(&length.to_string()) {
        headers.insert(header::CONTENT_LENGTH, value);
    }
    if range.is_some() {
        *response.status_mut() = StatusCode::PARTIAL_CONTENT;
        if let Ok(value) = HeaderValue::from_str(&format!("bytes {first}-{last}/{size}")) {
            response.headers_mut().insert(header::CONTENT_RANGE, value);
        }
    }
    response
}

fn refused(error: AppError) -> Response {
    match error {
        // A permission refusal is not an authentication failure: a 401 reads
        // to the web client as an expired session and turns into a logout.
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. } => refusal(
            StatusCode::FORBIDDEN,
            HTTP_OPTICAL_PREVIEW_PERMISSION_DENIED,
            "viewing an import's previews requires access to the import".into(),
        ),
        AppError::NotFoundReason { message, reason } => {
            refusal(StatusCode::NOT_FOUND, reason, message)
        }
        AppError::ValidationRefused {
            message, reason, ..
        } => refusal(StatusCode::BAD_REQUEST, reason, message),
        error => {
            tracing::warn!(%error, "an optical preview could not be served");
            failed()
        }
    }
}

fn not_found() -> Response {
    refusal(
        StatusCode::NOT_FOUND,
        HTTP_OPTICAL_PREVIEW_NOT_FOUND,
        "no such picture or preview file".into(),
    )
}

fn preview_changed() -> Response {
    refusal(
        StatusCode::NOT_FOUND,
        scryer_application::optical::refusal::OpticalReason::PreviewNotFound.code(),
        "the preview file is not the one Scryer made".into(),
    )
}

fn failed() -> Response {
    refusal(
        StatusCode::INTERNAL_SERVER_ERROR,
        HTTP_OPTICAL_PREVIEW_FAILED,
        "the preview could not be served".into(),
    )
}

fn refusal(status: StatusCode, reason: &'static str, message: String) -> Response {
    let mut response =
        (status, Json(json!({ "error": message, "reason": reason }))).into_response();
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
    use axum::routing::get;
    use std::net::Ipv4Addr;
    use tower::ServiceExt as _;

    async fn served(file: OpticalPreviewFile, range: Option<&str>) -> (Response, Vec<u8>) {
        let mut headers = HeaderMap::new();
        if let Some(range) = range {
            headers.insert(header::RANGE, HeaderValue::from_str(range).unwrap());
        }
        let response = serve_preview_file("synthetic", file, &headers).await;
        let (parts, body) = response.into_parts();
        let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
        (Response::from_parts(parts, Body::empty()), bytes.to_vec())
    }

    #[tokio::test]
    async fn a_preview_file_is_served_at_its_own_length_and_refused_once_it_changed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("synthetic-preview.mp4");
        std::fs::write(&path, b"0123456789").unwrap();
        let file = |size| OpticalPreviewFile {
            path: path.clone(),
            size,
            media_type: "video/mp4",
        };

        let (response, body) = served(file(10), None).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_LENGTH], "10");
        assert_eq!(
            response.headers()[header::X_CONTENT_TYPE_OPTIONS],
            "nosniff"
        );
        assert_eq!(body, b"0123456789");

        let (response, body) = served(file(10), Some("bytes=2-4")).await;
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(response.headers()[header::CONTENT_RANGE], "bytes 2-4/10");
        assert_eq!(response.headers()[header::CONTENT_LENGTH], "3");
        assert_eq!(body, b"234");

        // A file shorter or longer than the size the application recorded is
        // refused, not served truncated.
        for recorded in [12, 8] {
            let (response, body) = served(file(recorded), None).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{recorded}");
            assert_eq!(
                response.headers()[header::X_CONTENT_TYPE_OPTIONS],
                "nosniff"
            );
            let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(
                body["reason"],
                scryer_application::optical::refusal::OpticalReason::PreviewNotFound.code()
            );
        }
    }

    #[tokio::test]
    async fn optical_file_routes_are_metered_by_the_api_rate_limit() {
        let context = common::TestContext::new().await;
        let state = AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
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
            rate_limiter: ScryerRateLimiter::for_api_test(5),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        };
        let router = optical_file_router(state);
        let routes = [
            ("GET", "/api/optical/imports/missing/menu/0/selected"),
            (
                "GET",
                "/api/optical/imports/missing/menu/0/buttons/2/normal",
            ),
            ("GET", "/api/optical/imports/missing/menu/java/800"),
            ("GET", "/api/optical/imports/missing/previews/1/0"),
            ("POST", "/api/optical/key-files?name=KEYDB.cfg"),
        ];
        let mut statuses = Vec::new();
        for (method, uri) in routes.into_iter().chain(routes) {
            let mut request = axum::http::Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .expect("optical request");
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
            let response = router.clone().oneshot(request).await.expect("response");
            statuses.push(response.status());
        }
        // The bucket admits five requests; every later one, on any of the
        // routes, is turned away before its handler runs.
        assert_eq!(&statuses[..5], &[StatusCode::UNAUTHORIZED; 5]);
        assert_eq!(&statuses[5..], &[StatusCode::TOO_MANY_REQUESTS; 5]);
    }

    #[test]
    fn button_states_are_read_by_their_route_names_only() {
        assert_eq!(button_state("normal"), Some(OpticalMenuButtonState::Normal));
        assert_eq!(
            button_state("selected"),
            Some(OpticalMenuButtonState::Selected)
        );
        assert_eq!(
            button_state("activated"),
            Some(OpticalMenuButtonState::Activated)
        );
        assert_eq!(button_state("Normal"), None);
        assert_eq!(button_state("hover"), None);
    }

    #[tokio::test]
    async fn preview_routes_gate_on_a_full_session_and_refuse_unknown_imports() {
        let context = common::TestContext::new().await;
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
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
                OPTICAL_MENU_PAGE_PICTURE_PATH,
                get(optical_menu_page_picture_handler),
            )
            .route(
                OPTICAL_MENU_BUTTON_PICTURE_PATH,
                get(optical_menu_button_picture_handler),
            )
            .route(
                OPTICAL_JAVA_MENU_PICTURE_PATH,
                get(optical_java_menu_picture_handler),
            )
            .route(OPTICAL_PREVIEW_FILE_PATH, get(optical_preview_file_handler))
            .with_state(state);
        let send = |token: Option<String>, uri: &'static str| {
            let router = router.clone();
            async move {
                let mut request = axum::http::Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .expect("preview request");
                if let Some(token) = token {
                    request.headers_mut().insert(
                        header::AUTHORIZATION,
                        HeaderValue::from_str(&format!("Bearer {token}")).expect("authorization"),
                    );
                }
                request
                    .extensions_mut()
                    .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
                let response = router.oneshot(request).await.expect("preview response");
                let status = response.status();
                let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("preview response body");
                let body = serde_json::from_slice::<serde_json::Value>(&bytes)
                    .expect("preview refusal json");
                (
                    status,
                    body["reason"].as_str().unwrap_or_default().to_owned(),
                )
            }
        };

        let picture = "/api/optical/imports/missing/menu/0/selected";
        let button = "/api/optical/imports/missing/menu/0/buttons/2/normal";
        let java = "/api/optical/imports/missing/menu/java/800";
        let file = "/api/optical/imports/missing/previews/1/0";
        for uri in [picture, button, java, file] {
            assert_eq!(
                send(None, uri).await,
                (
                    StatusCode::UNAUTHORIZED,
                    HTTP_OPTICAL_PREVIEW_AUTHENTICATION_REQUIRED.to_owned()
                ),
                "{uri}"
            );
        }
        // A ticket stands in for the session on a preview file only: one
        // Scryer does not hold is refused with its code, with no session.
        assert_eq!(
            send(
                None,
                "/api/optical/imports/missing/previews/1/0?ticket=made-up"
            )
            .await,
            (
                StatusCode::FORBIDDEN,
                scryer_application::optical::refusal::OpticalReason::PreviewTicketInvalid
                    .code()
                    .to_owned()
            )
        );
        for uri in [
            "/api/optical/imports/missing/menu/0/selected?ticket=made-up",
            "/api/optical/imports/missing/menu/0/buttons/2/normal?ticket=made-up",
            "/api/optical/imports/missing/menu/java/800?ticket=made-up",
        ] {
            assert_eq!(
                send(None, uri).await,
                (
                    StatusCode::UNAUTHORIZED,
                    HTTP_OPTICAL_PREVIEW_AUTHENTICATION_REQUIRED.to_owned()
                ),
                "{uri}"
            );
        }
        // Numbers and states the routes do not have are refused before the
        // application is asked.
        assert_eq!(
            send(
                Some(admin_token.clone()),
                "/api/optical/imports/missing/menu/0/hover"
            )
            .await,
            (
                StatusCode::NOT_FOUND,
                HTTP_OPTICAL_PREVIEW_NOT_FOUND.to_owned()
            )
        );
        assert_eq!(
            send(
                Some(admin_token.clone()),
                "/api/optical/imports/missing/previews/x/0"
            )
            .await,
            (
                StatusCode::NOT_FOUND,
                HTTP_OPTICAL_PREVIEW_NOT_FOUND.to_owned()
            )
        );
        // Past the gates, an import that does not exist is the application's
        // own refusal, or optical imports being off.
        for uri in [picture, button, file] {
            let (status, reason) = send(Some(admin_token.clone()), uri).await;
            assert!(
                reason
                    == scryer_application::optical::refusal::OpticalReason::ImportNotFound.code()
                    || reason
                        == scryer_application::optical::refusal::OpticalReason::Disabled.code(),
                "{uri}: {status} {reason}"
            );
        }
    }
}
