//! An optical import's menu pictures and preview files, served to the page
//! that shows them. The GraphQL menu and previews name these routes; the
//! bytes never travel inside GraphQL.
//!
//! - `GET /api/optical/imports/{id}/menu/{page}/{state}`: a page's still.
//! - `GET /api/optical/imports/{id}/menu/{page}/buttons/{button}/{state}`: a
//!   button's picture.
//! - `GET /api/optical/imports/{id}/previews/{number}/{index}`: one file of a
//!   finished preview, with byte ranges so a player can seek a clip.
//! - `GET /api/optical/imports/{id}/early-previews/{title}/{part}/{sample}`:
//!   one still that came ahead of the disc's read; part 0 is the whole title.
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
use scryer_domain::OpticalEarlyStillId;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

use crate::error_reasons::HttpReason;
use crate::middleware::{AuthState, ResolvedActor, resolve_actor};
use crate::transcode_comparison_routes::requested_range;

pub(crate) const OPTICAL_MENU_PAGE_PICTURE_PATH: &str =
    "/api/optical/imports/{id}/menu/{page}/{state}";
pub(crate) const OPTICAL_MENU_BUTTON_PICTURE_PATH: &str =
    "/api/optical/imports/{id}/menu/{page}/buttons/{button}/{state}";
pub(crate) const OPTICAL_PREVIEW_FILE_PATH: &str =
    "/api/optical/imports/{id}/previews/{number}/{index}";
pub(crate) const OPTICAL_EARLY_PREVIEW_PATH: &str =
    "/api/optical/imports/{id}/early-previews/{title}/{part}/{sample}";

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
            OPTICAL_PREVIEW_FILE_PATH,
            get(optical_preview_file_handler).with_state(auth_state.clone()),
        )
        .route(
            OPTICAL_EARLY_PREVIEW_PATH,
            get(optical_early_preview_handler).with_state(auth_state.clone()),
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
            HttpReason::OpticalPreviewAuthenticationRequired.code(),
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
    match state
        .app
        .optical_menu_picture(&actor.user, &id, page, button, picture_state)
        .await
    {
        Ok((file, bytes)) => {
            let mut response = bytes.into_response();
            let headers = response.headers_mut();
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static(file.content_type()),
            );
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

pub(crate) async fn optical_early_preview_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    AxumPath((id, title, part, sample)): AxumPath<(String, String, String, String)>,
) -> Response {
    let actor = match full_actor(&state, &headers, remote_addr).await {
        Ok(actor) => actor,
        Err(response) => return response,
    };
    let (Ok(title), Ok(part), Ok(sample)) = (
        title.parse::<u32>(),
        part.parse::<u32>(),
        sample.parse::<u32>(),
    ) else {
        return not_found();
    };
    let still = OpticalEarlyStillId {
        title,
        part: (part > 0).then_some(part),
        sample,
    };
    match state
        .app
        .optical_early_preview_file(&actor.user, &id, still)
        .await
    {
        Ok(file) => serve_preview_file(&id, file, &headers).await,
        Err(error) => refused(error),
    }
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
    let size = match opened.len().await {
        Ok(len) if len == file.size => file.size,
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
            HttpReason::OpticalPreviewPermissionDenied.code(),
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
        HttpReason::OpticalPreviewNotFound.code(),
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
        HttpReason::OpticalPreviewFailed.code(),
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

    /// The routes' state of `context`, with nobody let in without signing in.
    fn signed_in_state(
        context: &common::TestContext,
        rate_limiter: ScryerRateLimiter,
    ) -> AuthState {
        AuthState {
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
            rate_limiter,
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        }
    }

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
        let state = signed_in_state(&context, ScryerRateLimiter::for_api_test(5));
        let router = optical_file_router(state);
        let routes = [
            ("GET", "/api/optical/imports/missing/menu/0/normal"),
            (
                "GET",
                "/api/optical/imports/missing/menu/0/buttons/2/normal",
            ),
            ("GET", "/api/optical/imports/missing/previews/1/0"),
            ("GET", "/api/optical/imports/missing/early-previews/1/0/0"),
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
        assert_eq!(button_state("activated"), None);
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
        let state = signed_in_state(&context, ScryerRateLimiter::from_env(Default::default()));
        let router = Router::new()
            .route(
                OPTICAL_MENU_PAGE_PICTURE_PATH,
                get(optical_menu_page_picture_handler),
            )
            .route(
                OPTICAL_MENU_BUTTON_PICTURE_PATH,
                get(optical_menu_button_picture_handler),
            )
            .route(OPTICAL_PREVIEW_FILE_PATH, get(optical_preview_file_handler))
            .route(
                OPTICAL_EARLY_PREVIEW_PATH,
                get(optical_early_preview_handler),
            )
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

        let picture = "/api/optical/imports/missing/menu/0/normal";
        let button = "/api/optical/imports/missing/menu/0/buttons/2/normal";
        let file = "/api/optical/imports/missing/previews/1/0";
        let early = "/api/optical/imports/missing/early-previews/800/2/0";
        for uri in [picture, button, file, early] {
            assert_eq!(
                send(None, uri).await,
                (
                    StatusCode::UNAUTHORIZED,
                    HttpReason::OpticalPreviewAuthenticationRequired
                        .code()
                        .to_owned()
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
            "/api/optical/imports/missing/menu/0/normal?ticket=made-up",
            "/api/optical/imports/missing/menu/0/buttons/2/normal?ticket=made-up",
        ] {
            assert_eq!(
                send(None, uri).await,
                (
                    StatusCode::UNAUTHORIZED,
                    HttpReason::OpticalPreviewAuthenticationRequired
                        .code()
                        .to_owned()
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
                HttpReason::OpticalPreviewNotFound.code().to_owned()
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
                HttpReason::OpticalPreviewNotFound.code().to_owned()
            )
        );
        // Past the gates, an import that does not exist is the application's
        // own refusal, or optical imports being off.
        for uri in [picture, button, file, early] {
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

    /// A stored still and a button's picture leave as the WebP they came as.
    #[tokio::test]
    async fn menu_pictures_are_served_as_webp() {
        use scryer_application::ImportRepository as _;
        use scryer_application::optical::menu::{MENU_INDEX_FILE, menu_folder, picture_file_name};
        use scryer_application::optical::{
            OpticalDiscMenu, OpticalMenuBackground, OpticalMenuButton, OpticalMenuPage,
            OpticalMenuPicture, OpticalMenuPictureFile, OpticalMenuRect, OpticalMenuStatus,
        };
        const IMPORT_ID: &str = "4d1c2b3a-5e6f-4a7b-8c9d-0e1f2a3b4c5d";

        let context = common::TestContext::new().await;
        let admin = context
            .app
            .find_or_create_default_user()
            .await
            .expect("default administrator");
        let token = context
            .app
            .issue_access_token(&admin)
            .await
            .expect("issue administrator token");
        let row = scryer_domain::OpticalImport::navigating(
            IMPORT_ID.into(),
            admin.id.clone(),
            "worker-synthetic".into(),
            "drive-synthetic".into(),
            chrono::Utc::now() + chrono::Duration::days(1),
        );
        let created = scryer_infrastructure_workflow::workflow::stores::ImportStore::new(
            context.db.datastore(),
        )
        .create_optical_import(&row)
        .await
        .expect("create the import");
        assert!(created);

        let folder = menu_folder(
            &context.app_data_dir.path().join("transcode-scratch"),
            IMPORT_ID,
        )
        .expect("menu folder");
        std::fs::create_dir_all(&folder).expect("menu folder");
        let kept = |name: u8, bytes: &[u8], button, state| {
            let picture = OpticalMenuPicture {
                page: 0,
                button,
                state,
                at: OpticalMenuRect {
                    x: 0,
                    y: 0,
                    width: 20,
                    height: 10,
                },
                file: OpticalMenuPictureFile::Webp { blake3: [name; 32] },
            };
            std::fs::write(folder.join(picture_file_name(&picture)), bytes).expect("picture");
            picture
        };
        let (still, chosen) = (b"RIFF a still".as_slice(), b"RIFF a button".as_slice());
        let menu = OpticalDiscMenu {
            status: OpticalMenuStatus::Available,
            pages: vec![OpticalMenuPage {
                number: 0,
                id: 0,
                playlist: None,
                menu_titles: Vec::new(),
                passes_on: false,
                width: 20,
                height: 10,
                aspect: None,
                wide_fit: None,
                background: OpticalMenuBackground::Included,
                still: Some(kept(1, still, None, OpticalMenuButtonState::Normal)),
                buttons: vec![OpticalMenuButton {
                    number: 0,
                    id: 1,
                    auto_action: false,
                    rect: OpticalMenuRect {
                        x: 0,
                        y: 0,
                        width: 20,
                        height: 10,
                    },
                    pictures: vec![kept(2, chosen, Some(0), OpticalMenuButtonState::Selected)],
                    targets: Vec::new(),
                    text: None,
                    written: None,
                    edge: None,
                    depends_on: None,
                    painted: Vec::new(),
                }],
                language: None,
            }],
            titles: Vec::new(),
            language: None,
            asked_language: None,
            text: None,
            origin: None,
            menu_hash: None,
            pages_state: None,
            pages_cause: None,
        };
        std::fs::write(
            folder.join(MENU_INDEX_FILE),
            serde_json::to_vec(&menu).expect("menu index"),
        )
        .expect("menu index");

        let router = optical_file_router(signed_in_state(
            &context,
            ScryerRateLimiter::from_env(Default::default()),
        ));
        for (picture, bytes) in [("normal", still), ("buttons/0/selected", chosen)] {
            let mut request = axum::http::Request::builder()
                .uri(format!("/api/optical/imports/{IMPORT_ID}/menu/0/{picture}"))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .expect("picture request");
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::from((Ipv4Addr::LOCALHOST, 3000))));
            let response = router.clone().oneshot(request).await.expect("response");
            assert_eq!(response.status(), StatusCode::OK, "{picture}");
            assert_eq!(response.headers()[header::CONTENT_TYPE], "image/webp");
            assert_eq!(
                response.headers()[header::X_CONTENT_TYPE_OPTIONS],
                "nosniff"
            );
            let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("picture body");
            assert_eq!(body, bytes, "{picture}");
        }
    }
}
