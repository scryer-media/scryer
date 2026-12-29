use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use scryer_infrastructure_datastore::migrations::MigrationProgress;
use tokio::sync::watch;
use tower::ServiceExt;
use tower_http::compression::CompressionLayer;

use crate::base_path::{BasePath, mount_router};
use crate::middleware::{CorsConfig, cors_handler};

#[derive(Clone)]
pub(crate) enum BootstrapStatus {
    Migrating,
    Ready(Router),
    Failed(String),
}

#[derive(Clone)]
pub(crate) struct SplashState {
    pub(crate) status_rx: watch::Receiver<BootstrapStatus>,
    pub(crate) migration_progress: MigrationProgress,
    pub(crate) restore: std::sync::Arc<scryer_application::RestoreCoordinator>,
}

/// The `migrations` object the health check adds while bootstrapping:
/// `{stage, completed, total, current, rows}`, or null when no upgrade stage
/// has steps to run. `current` names the step running now and is null between
/// steps; `rows` is `{completed, total}` while that step converts rows.
fn migration_progress_json(progress: &MigrationProgress) -> serde_json::Value {
    let Some(snapshot) = progress.snapshot() else {
        return serde_json::Value::Null;
    };
    serde_json::json!({
        "stage": snapshot.stage.code(),
        "completed": snapshot.completed,
        "total": snapshot.total,
        "current": snapshot.current,
        "rows": snapshot
            .rows
            .map(|rows| serde_json::json!({"completed": rows.completed, "total": rows.total})),
    })
}

/// What the health check reports while the instance bootstraps. The upgrade
/// screen is served with the same document, so its first paint and every poll
/// after it go through one script function.
fn migrating_health_json(progress: &MigrationProgress) -> serde_json::Value {
    serde_json::json!({
        "status": "migrating",
        "ready": false,
        "migrations": migration_progress_json(progress),
    })
}

/// `GET /health` — the health check for every orchestrator probe (liveness,
/// readiness, startup, reverse-proxy upstream checks).
///
/// Reports HTTP 200 for the whole time the process is alive and making
/// progress — including while migrations run — so Docker/Compose healthchecks,
/// Kubernetes probes, autoheal, etc. never recycle the container in the middle
/// of a long migration. User traffic does not need to be held back during that
/// window either: the splash fallback serves the "Upgrading database…" page on
/// every route and it reloads into the app the moment bootstrap finishes, so a
/// readiness probe here is correct too. The JSON body carries the bootstrap
/// phase (`"migrating"` / `"ok"`) plus a `ready` flag — and, while migrating,
/// `migrations` with how far the upgrade has got (see
/// [`migration_progress_json`]) — and every in-tree poller
/// (splash page, web client restart overlay, xtask, seed) keys on
/// `status == "ok"`, not on the HTTP status. Only a failed bootstrap returns a
/// non-2xx code, because a process that will never become ready *should* be
/// recycled.
///
/// Automation that needs the *API* up (not just the process) uses
/// `GET /health/ready` (see [`splash_ready_handler`]).
pub(crate) async fn splash_health_handler(State(state): State<SplashState>) -> Response {
    if state.restore.blocks_application() {
        let job = state.restore.snapshot();
        return Json(serde_json::json!({
            "status": "restoring", "ready": false,
            "importPercent": job.as_ref().and_then(|job| job.import_percent),
            "phase": job.as_ref().map(|job| job.phase),
            "canRetry": matches!(*state.status_rx.borrow(), BootstrapStatus::Ready(_))
                && state.restore.can_retry(),
            "recoveryRequired": job.as_ref().is_some_and(|job| matches!(job.phase,
                scryer_application::RestoreJobPhase::Failed | scryer_application::RestoreJobPhase::Interrupted)),
        })).into_response();
    }
    let status = state.status_rx.borrow().clone();
    match status {
        BootstrapStatus::Migrating => {
            Json(migrating_health_json(&state.migration_progress)).into_response()
        }
        BootstrapStatus::Ready(_) => {
            Json(serde_json::json!({"status": "ok", "ready": true})).into_response()
        }
        BootstrapStatus::Failed(message) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"status": "error", "ready": false, "message": message})),
        )
            .into_response(),
    }
}

/// `GET /health/ready` — "is the application (GraphQL/UI) serving yet?"
///
/// Returns 503 until the full application router is serving, 200 afterwards,
/// and 500 if bootstrap failed. This is for automation that must not call the
/// API before bootstrap completes (CI, seed/provisioning scripts, e2e, boot-time
/// sidecars) and wants the HTTP status code rather than the JSON body to say
/// so. It is *not* the orchestrator health check — a restart-on-unhealthy or
/// `startupProbe` pointed here would kill a long migration; those belong on
/// `/health`.
pub(crate) async fn splash_ready_handler(State(state): State<SplashState>) -> Response {
    if state.restore.blocks_application() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"status": "restoring", "ready": false})),
        )
            .into_response();
    }
    let status = state.status_rx.borrow().clone();
    match status {
        BootstrapStatus::Migrating => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"status": "migrating", "ready": false})),
        )
            .into_response(),
        BootstrapStatus::Ready(_) => {
            Json(serde_json::json!({"status": "ok", "ready": true})).into_response()
        }
        BootstrapStatus::Failed(message) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"status": "error", "ready": false, "message": message})),
        )
            .into_response(),
    }
}

/// Where the splash page loads the turning Scryer mark from. The splash router
/// answers every other path with the splash page itself, so the artwork needs a
/// route of its own, and the web UI's assets are not being served yet.
const SPLASH_LOADING_MARK_PATH: &str = "/splash/scryer-loading.webp";
const SPLASH_LOADING_MARK_STILL_PATH: &str = "/splash/scryer-loading-still.webp";
const SPLASH_WORDMARK_PATH: &str = "/splash/scryer-wordmark.svg";

/// The full-size animated mark and its first frame, for reduced motion.
static SPLASH_LOADING_MARK: &[u8] = include_bytes!("../resources/splash/scryer-loading.webp");
static SPLASH_LOADING_MARK_STILL: &[u8] =
    include_bytes!("../resources/splash/scryer-loading-still.webp");

/// The official Scryer wordmark, the same artwork the login page shows.
static SPLASH_WORDMARK: &[u8] = include_bytes!("../resources/splash/scryer-wordmark.svg");

fn image_response(content_type: &'static str, bytes: &'static [u8]) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        bytes,
    )
        .into_response()
}

async fn splash_loading_mark_handler() -> Response {
    image_response("image/webp", SPLASH_LOADING_MARK)
}

async fn splash_loading_mark_still_handler() -> Response {
    image_response("image/webp", SPLASH_LOADING_MARK_STILL)
}

async fn splash_wordmark_handler() -> Response {
    image_response("image/svg+xml", SPLASH_WORDMARK)
}

pub(crate) async fn splash_fallback_handler(
    State(state): State<SplashState>,
    request: axum::extract::Request,
) -> Response {
    let status = state.status_rx.borrow().clone();
    let control_route = (request.uri().path() == "/graphql"
        && request.method() == axum::http::Method::POST)
        || request.uri().path() == "/authless-client";
    let _admission = if !control_route && matches!(status, BootstrapStatus::Ready(_)) {
        match state.restore.admit_request().await {
            Ok(guard) => Some(guard),
            Err(_) => {
                if request.method() == axum::http::Method::GET
                    && request
                        .headers()
                        .get(header::ACCEPT)
                        .and_then(|value| value.to_str().ok())
                        .is_some_and(|value| value.contains("text/html"))
                {
                    return Html(restoring_html()).into_response();
                }
                return (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
                    "reason": scryer_application::restore_refusal::RestoreRefusal::MaintenanceActive.code(),
                    "ready": false
                }))).into_response();
            }
        }
    } else {
        None
    };
    if state.restore.blocks_application() && !matches!(status, BootstrapStatus::Ready(_)) {
        if request.method() == axum::http::Method::GET
            && request
                .headers()
                .get(header::ACCEPT)
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value.contains("text/html"))
        {
            return Html(restoring_html()).into_response();
        }
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "reason": scryer_application::restore_refusal::RestoreRefusal::MaintenanceActive.code(),
                "ready": false
            })),
        )
            .into_response();
    }
    match status {
        BootstrapStatus::Ready(router) => router
            .oneshot(request)
            .await
            .unwrap_or_else(|err| match err {}),
        BootstrapStatus::Migrating => Html(splash_html(&state.migration_progress)).into_response(),
        BootstrapStatus::Failed(message) => Html(error_html(&message)).into_response(),
    }
}

pub(crate) fn build_splash_router(
    state: SplashState,
    cors: CorsConfig,
    base_path: BasePath,
) -> Router {
    let cors_for_layer = cors.clone();

    let router = Router::new()
        .route(
            "/health",
            get(splash_health_handler).with_state(state.clone()),
        )
        .route(
            "/health/ready",
            get(splash_ready_handler).with_state(state.clone()),
        )
        .route(SPLASH_LOADING_MARK_PATH, get(splash_loading_mark_handler))
        .route(
            SPLASH_LOADING_MARK_STILL_PATH,
            get(splash_loading_mark_still_handler),
        )
        .route(SPLASH_WORDMARK_PATH, get(splash_wordmark_handler))
        .fallback(splash_fallback_handler)
        .with_state(state)
        .layer(CompressionLayer::new().zstd(true).br(true).gzip(true))
        .layer(axum::middleware::from_fn(move |request, next| {
            cors_handler(request, next, cors_for_layer.clone())
        }));

    mount_router(router, &base_path)
}

/// The page shown on every route while bootstrapping. A bar shows how far the
/// upgrade has got, with the running step's place, name and rows below it;
/// while there is nothing to measure the bar runs without a value. The page
/// follows the health check until the instance is ready, then loads the app.
fn splash_html(migration_progress: &MigrationProgress) -> String {
    maintenance_html("Starting up", &migrating_health_json(migration_progress))
}

fn restoring_html() -> String {
    maintenance_html(
        "Restoring backup",
        &serde_json::json!({"status": "restoring", "ready": false}),
    )
}

/// `status_text` stands until the script renders `health`, the health check
/// document the page is served with.
fn maintenance_html(status_text: &str, health: &serde_json::Value) -> String {
    let base_path = BasePath::from_env();
    let health_url = base_path.join("/health");
    let loading_mark_url = base_path.join(SPLASH_LOADING_MARK_PATH);
    let loading_mark_still_url = base_path.join(SPLASH_LOADING_MARK_STILL_PATH);
    let wordmark_url = base_path.join(SPLASH_WORDMARK_PATH);
    let graphql_url = base_path.join("/graphql");
    let proof_url = base_path.join("/authless-client");
    // Inside a script element, `<` could end the element.
    let initial_health = health.to_string().replace('<', "\\u003c");
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>scryer — starting</title>
<style>{SPLASH_STYLE}</style>
</head>
<body>
<main>
  <picture class="loading-mark">
    <source media="(prefers-reduced-motion: reduce)" srcset="{loading_mark_still_url}"/>
    <img src="{loading_mark_url}" width="160" height="160" alt=""/>
  </picture>
  <h1><img class="wordmark" src="{wordmark_url}" width="1200" height="400" alt="Scryer"/></h1>
  <div class="status" role="status">{status_text}&hellip;</div>
  <div class="progress">
    <div class="progress-track indeterminate" role="progressbar" aria-label="{status_text}" aria-valuemin="0" aria-valuemax="100">
      <div class="progress-fill"></div>
    </div>
    <div class="progress-count" hidden></div>
    <div class="progress-step" hidden></div>
    <div class="progress-rows" hidden></div>
  </div>
  <form id="restore-retry" hidden>
    <p class="detail">Restore stopped safely. Enter the backup password to try again.</p>
    <div class="field">
      <label for="restore-password">Backup password</label>
      <input id="restore-password" type="password" autocomplete="off"/>
    </div>
    <div class="field">
      <label for="restore-setup-code">Setup code (if your first-run restore requires one)</label>
      <input id="restore-setup-code" autocomplete="one-time-code" maxlength="32"/>
    </div>
    <button type="submit">Retry restore</button>
    <p id="retry-message" class="detail" role="status"></p>
  </form>
</main>
<script>
(function() {{
  var status = document.querySelector(".status");
  var progress = document.querySelector(".progress");
  var track = document.querySelector(".progress-track");
  var fill = document.querySelector(".progress-fill");
  var count = document.querySelector(".progress-count");
  var step = document.querySelector(".progress-step");
  var rows = document.querySelector(".progress-rows");
  var retry = document.getElementById("restore-retry");
  var retrying = false;
  retry.addEventListener("submit", async function(event) {{
    event.preventDefault();
    if (retrying) return;
    retrying = true;
    var button = retry.querySelector("button");
    var message = document.getElementById("retry-message");
    button.disabled = true;
    message.textContent = "Starting restore…";
    try {{
      var headers = {{"Content-Type": "application/json"}};
      var setupCode = document.getElementById("restore-setup-code").value.trim() || null;
      var token = sessionStorage.getItem("scryer_auth_token") || localStorage.getItem("scryer_auth_token_persistent");
      if (token) headers.Authorization = "Bearer " + token;
      else if (!setupCode) {{
        var proofResponse = await fetch("{proof_url}", {{credentials: "include", signal: AbortSignal.timeout(10000)}});
        // First-run setup has no web-client proof; the server decides from here.
        if (proofResponse.ok) {{
          var proof = await proofResponse.json();
          headers["x-scryer-web-client"] = proof.proof;
        }}
      }}
      async function request(query, variables) {{
        var response = await fetch("{graphql_url}", {{method: "POST", credentials: "include", headers: headers, signal: AbortSignal.timeout(10000),
          body: JSON.stringify({{query: query, variables: variables}})}});
        var result = await response.json();
        if (!response.ok || result.errors) throw new Error("The restore could not be started. Check authentication and retry.");
        return result.data;
      }}
      var current = await request("query($setupCode: String) {{ restoreStatus(setupCode: $setupCode) {{ uploadId }} }}", {{setupCode: setupCode}});
      if (!current.restoreStatus) throw new Error("The restore attempt is no longer available.");
      var password = document.getElementById("restore-password");
      var value = password.value;
      password.value = "";
      await request("mutation($id: ID!, $password: String, $setupCode: String) {{ startApplyRestoreBundle(uploadId: $id, password: $password, setupCode: $setupCode) {{ id }} }}",
        {{id: current.restoreStatus.uploadId, password: value || null, setupCode: setupCode}});
      retry.hidden = true;
      message.textContent = "";
    }} catch (error) {{
      message.textContent = error.message;
    }} finally {{
      retrying = false;
      button.disabled = false;
    }}
  }});
  // Unchanged text is left alone, so a screen reader hears each status once.
  function setText(element, text) {{
    if (element.textContent !== text) element.textContent = text;
    element.hidden = !text;
  }}
  // A null percent means there is nothing to measure: the bar runs, and has
  // no value for a screen reader to repeat.
  function setBar(label, percent, valueText) {{
    progress.hidden = false;
    track.setAttribute("aria-label", label);
    track.classList.toggle("indeterminate", percent === null);
    if (percent === null) {{
      fill.style.width = "0%";
      track.removeAttribute("aria-valuenow");
      track.removeAttribute("aria-valuetext");
    }} else {{
      fill.style.width = percent.toFixed(1) + "%";
      track.setAttribute("aria-valuenow", Math.floor(percent));
      track.setAttribute("aria-valuetext", valueText);
    }}
  }}
  function setDetails(countText, stepText, rowsText) {{
    setText(count, countText);
    setText(step, stepText);
    setText(rows, rowsText);
  }}
  function showUnmeasured(statusText) {{
    setText(status, statusText + "…");
    setBar(statusText, null);
    setDetails("", "", "");
  }}
  function showMigrations(migrations) {{
    if (!migrations || migrations.completed >= migrations.total) {{
      showUnmeasured("Starting up");
      return;
    }}
    var rowCounts = migrations.rows;
    var done = migrations.completed + (rowCounts ? rowCounts.completed / rowCounts.total : 0);
    var countText = migrations.current ?
      "Step " + (migrations.completed + 1) + " of " + migrations.total :
      migrations.completed + " of " + migrations.total + " steps done";
    var rowsText = rowCounts ?
      rowCounts.completed.toLocaleString("en") + " of " + rowCounts.total.toLocaleString("en") + " rows" : "";
    var stepText = migrations.current || "";
    var label = migrations.stage === "application" ? "Finishing the upgrade" : "Upgrading database";
    setText(status, label + "…");
    setBar(label, done * 100 / migrations.total, [countText, stepText, rowsText].filter(Boolean).join(", "));
    setDetails(countText, stepText, rowsText);
  }}
  function showRestore(health) {{
    retry.hidden = !health.canRetry;
    var percent = health.importPercent;
    var importing = typeof percent === "number" && percent < 100;
    if (health.recoveryRequired) {{
      setText(status, "Restore needs recovery");
      progress.hidden = true;
    }} else if (health.phase === "cancelling") {{
      showUnmeasured("Cancelling safely");
      setText(status, "Cancelling safely… Keep Scryer running.");
    }} else if (importing) {{
      setText(status, "Importing database… " + percent + "%");
      setBar("Database import", percent, percent + "%");
      setDetails("", "", "");
    }} else if (percent === 100) {{
      showUnmeasured("Finalizing");
    }} else {{
      showUnmeasured("Restoring backup");
      setText(status, "Restoring backup… Keep Scryer running.");
    }}
  }}
  function showFailure(message) {{
    document.querySelector(".loading-mark").style.display = "none";
    progress.hidden = true;
    setText(status, "Startup failed");
    status.classList.add("error");
    var detail = document.createElement("p");
    detail.className = "detail";
    detail.textContent = message || "Unknown error";
    document.querySelector("main").appendChild(detail);
  }}
  // Shows one health check document. Returns the wait before the next check,
  // or null when there is nothing left to wait for.
  function show(health) {{
    if (health.status === "ok") {{ location.reload(); return null; }}
    if (health.status === "error") {{ showFailure(health.message); return null; }}
    if (health.status === "restoring") {{ showRestore(health); return 1000; }}
    showMigrations(health.migrations);
    return 500;
  }}
  function poll() {{
    fetch("{health_url}", {{signal: AbortSignal.timeout(10000)}})
      .then(function(response) {{ return response.json(); }})
      .then(show)
      .catch(function() {{ showUnmeasured("Waiting for Scryer to answer"); return 1000; }})
      .then(function(wait) {{ if (wait !== null) setTimeout(poll, wait); }});
  }}
  show({initial_health});
  setTimeout(poll, 200);
}})();
</script>
</body>
</html>"#
    )
}

fn error_html(message: &str) -> String {
    let escaped = message
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    let wordmark_url = BasePath::from_env().join(SPLASH_WORDMARK_PATH);
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>scryer — error</title>
<style>{SPLASH_STYLE}</style>
</head>
<body>
<main>
  <h1><img class="wordmark" src="{wordmark_url}" width="1200" height="400" alt="Scryer"/></h1>
  <div class="status error">Startup failed</div>
  <p class="detail">{escaped}</p>
</main>
</body>
</html>"#
    )
}

const SPLASH_STYLE: &str = r#"
:root { color-scheme: dark; }
* { margin: 0; padding: 0; box-sizing: border-box; }
body {
  min-height: 100vh;
  font-family: Inter, ui-sans-serif, system-ui, -apple-system, sans-serif;
  /* The web UI's dark shell background. */
  background: linear-gradient(180deg, #070d1d 0%, #040814 42%, #02050c 100%);
  background-attachment: fixed;
  color: #dbe5ff;
  display: grid;
  place-items: center;
}
main {
  text-align: center;
  padding: 2rem;
}
.wordmark {
  display: block;
  width: 224px;
  max-width: 70vw;
  height: auto;
  margin: 0 auto 1.5rem;
  filter: drop-shadow(0 6px 14px rgba(2, 6, 23, 0.7));
}
.status {
  font-size: 0.95rem;
  color: #8b96b9;
  margin-bottom: 0.5rem;
}
.progress {
  width: 224px;
  max-width: 70vw;
  margin: 1rem auto 0;
}
.progress[hidden] {
  display: none;
}
.progress-track {
  position: relative;
  height: 6px;
  border-radius: 999px;
  overflow: hidden;
  background: rgba(255, 255, 255, 0.08);
  box-shadow: inset 0 1px 2px rgba(2, 6, 23, 0.6);
}
.progress-fill {
  width: 0;
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, #5b64ff, #38bdf8);
  box-shadow: 0 0 12px rgba(91, 100, 255, 0.55);
  transition: width 0.4s ease;
}
/* A light runs along the bar for as long as the page is waiting, so a step
   that reports nothing for a while never looks stuck. */
.progress-track::after {
  content: "";
  position: absolute;
  inset: 0;
  width: 35%;
  background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.3), transparent);
  animation: progress-sweep 1.8s linear infinite;
}
.progress-track.indeterminate::after {
  background: linear-gradient(90deg, transparent, #5b64ff, #38bdf8, transparent);
}
@keyframes progress-sweep {
  from { transform: translateX(-100%); }
  to { transform: translateX(300%); }
}
@keyframes progress-pulse {
  50% { opacity: 0.25; }
}
@media (prefers-reduced-motion: reduce) {
  .progress-fill { transition: none; }
  .progress-track::after {
    width: 100%;
    animation: progress-pulse 2.4s ease-in-out infinite;
  }
}
.progress-count[hidden], .progress-step[hidden], .progress-rows[hidden] {
  display: none;
}
.progress-count, .progress-step, .progress-rows {
  font-size: 0.8rem;
  color: #8b96b9;
  margin-top: 0.6rem;
  font-variant-numeric: tabular-nums;
}
.status.error {
  color: #ef4444;
  font-weight: 600;
}
.detail {
  font-size: 0.85rem;
  color: #8b96b9;
  max-width: 36rem;
  margin: 1rem auto 0;
  word-break: break-word;
}
/* The web UI's field, label and primary button, in its dark palette. */
#restore-retry {
  display: grid;
  gap: 1rem;
  width: 24rem;
  max-width: 100%;
  margin: 1.5rem auto 0;
  text-align: left;
}
#restore-retry[hidden] {
  display: none;
}
#restore-retry .detail {
  margin: 0;
}
#restore-retry .field {
  display: grid;
  gap: 0.5rem;
}
#restore-retry label {
  font-size: 0.875rem;
  font-weight: 500;
  line-height: 1.25;
}
#restore-retry input {
  width: 100%;
  height: 2.5rem;
  padding: 0.25rem 0.75rem;
  border: 1px solid #2a3656;
  border-radius: 0.375rem;
  background: #070f1e;
  color: inherit;
  font: inherit;
  font-size: 1rem;
  outline: none;
}
#restore-retry input:focus-visible {
  border-color: #7b8cff;
  box-shadow: 0 0 0 3px rgba(123, 140, 255, 0.5);
}
#restore-retry button {
  height: 2.25rem;
  padding: 0 1rem;
  border: 0;
  border-radius: 0.375rem;
  background: #5b64ff;
  color: #f9fbff;
  font: inherit;
  font-size: 0.875rem;
  font-weight: 500;
  cursor: pointer;
}
#restore-retry button:hover {
  background: rgba(91, 100, 255, 0.9);
}
#restore-retry button:focus-visible {
  outline: none;
  box-shadow: 0 0 0 2px #7b8cff;
}
#restore-retry button:disabled {
  opacity: 0.5;
  pointer-events: none;
}
#retry-message:empty {
  display: none;
}
.loading-mark img {
  display: block;
  width: 160px;
  max-width: 50vw;
  height: auto;
  margin: 0 auto 0.75rem;
  filter: drop-shadow(0 18px 30px rgba(2, 6, 23, 0.75)) drop-shadow(0 0 36px rgba(91, 100, 255, 0.28));
}
"#;

#[cfg(test)]
mod tests {
    use super::{BootstrapStatus, SplashState, build_splash_router, splash_html};
    use crate::base_path::BasePath;
    use crate::middleware::CorsConfig;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Method, Request, StatusCode};
    use axum::routing::get;
    use scryer_infrastructure_datastore::migrations::{MigrationProgress, MigrationStage};
    use tokio::sync::watch;
    use tower::ServiceExt;

    fn ready_splash_router(inner: Router) -> Router {
        splash_router_for(BootstrapStatus::Ready(inner))
    }

    fn splash_router_for(status: BootstrapStatus) -> Router {
        splash_router_with_progress(status, MigrationProgress::default())
    }

    fn splash_router_with_progress(
        status: BootstrapStatus,
        migration_progress: MigrationProgress,
    ) -> Router {
        // Dropping the sender is fine: `borrow()` keeps returning the last value.
        let (_status_tx, status_rx) = watch::channel(status);
        build_splash_router(
            SplashState {
                status_rx,
                migration_progress,
                restore: Default::default(),
            },
            CorsConfig {
                allow_all: false,
                allowed_origins: vec![],
            },
            BasePath::from_raw(Some("/scryer/")),
        )
    }

    async fn get_json(app: Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
            .await
            .expect("body");
        let payload = serde_json::from_slice(&bytes).expect("json body");
        (status, payload)
    }

    #[tokio::test]
    async fn background_restore_keeps_liveness_but_blocks_readiness_and_normal_routes() {
        let directory = tempfile::tempdir().unwrap();
        let restore = std::sync::Arc::new(scryer_application::RestoreCoordinator::default());
        restore
            .start(
                directory.path(),
                "fixture",
                scryer_application::RestoreJobKind::Apply,
            )
            .unwrap();
        let deadline = scryer_application::RestoreDeadline::new();
        deadline.begin_import(4);
        deadline.imported_row();
        restore.track_deadline(&deadline);
        let (status_tx, status_rx) = watch::channel(BootstrapStatus::Ready(
            Router::new().route("/api/control", get(|| async { StatusCode::OK })),
        ));
        let app = build_splash_router(
            SplashState {
                status_rx,
                migration_progress: Default::default(),
                restore,
            },
            CorsConfig {
                allow_all: false,
                allowed_origins: vec![],
            },
            BasePath::from_raw(Some("/scryer/")),
        );
        let (status, body) = get_json(app.clone(), "/scryer/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "restoring");
        assert_eq!(body["ready"], false);
        assert_eq!(body["importPercent"], 25);
        // Import completion is not readiness: validation and startup still own
        // maintenance access after the percentage reaches 100.
        deadline.finish_import();
        let (status, body) = get_json(app.clone(), "/scryer/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["importPercent"], 100);
        assert_eq!(body["ready"], false);
        assert_eq!(
            get_json(app.clone(), "/scryer/health/ready").await.0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        let (status, body) = get_json(app.clone(), "/scryer/api/control").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason"], "RESTORE_MAINTENANCE_ACTIVE");
        // Credentials and different callers cannot skip the outer maintenance
        // boundary, even when the normal router has already been initialized.
        for method in ["GET", "POST", "DELETE"] {
            for (header, credential) in [
                ("authorization", "Bearer fixture-session"),
                ("x-api-key", "fixture-key"),
                ("cookie", "session=fixture-session"),
            ] {
                let response = app
                    .clone()
                    .oneshot(
                        Request::builder()
                            .method(method)
                            .uri("/scryer/api/control")
                            .header(header, credential)
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
            }
        }
        for path in ["/scryer/", "/scryer/settings", "/scryer/library"] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(path)
                        .header("accept", "text/html")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert!(
                response.headers()[axum::http::header::CONTENT_TYPE]
                    .to_str()
                    .unwrap()
                    .starts_with("text/html")
            );
        }
        status_tx.send(BootstrapStatus::Migrating).unwrap();
        let (status, body) = get_json(app.clone(), "/scryer/api/control").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason"], "RESTORE_MAINTENANCE_ACTIVE");
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/scryer/graphql")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn liveness_reports_ok_while_migrating_but_flags_not_ready() {
        // Orchestrator liveness probes must not recycle the process during a
        // long migration: HTTP 200, with the phase carried in the body.
        let (status, payload) = get_json(
            splash_router_for(BootstrapStatus::Migrating),
            "/scryer/health",
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(payload["status"], "migrating");
        assert_eq!(payload["ready"], false);
    }

    async fn health_while_migrating(progress: &MigrationProgress) -> serde_json::Value {
        let (status, payload) = get_json(
            splash_router_with_progress(BootstrapStatus::Migrating, progress.clone()),
            "/scryer/health",
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        payload
    }

    #[tokio::test]
    async fn liveness_follows_an_upgrade_from_start_to_end() {
        let progress = MigrationProgress::default();
        let migrations = |value: serde_json::Value| serde_json::json!({"status": "migrating", "ready": false, "migrations": value});
        assert_eq!(
            health_while_migrating(&progress).await,
            migrations(serde_json::Value::Null),
            "nothing is counted yet"
        );

        progress.begin(MigrationStage::Schema, 2);
        assert_eq!(
            health_while_migrating(&progress).await,
            migrations(serde_json::json!({
                "stage": "schema", "completed": 0, "total": 2, "current": null, "rows": null
            }))
        );

        progress.begin_step("title labels");
        progress.begin_rows(100_000);
        progress.advance_rows(2_500);
        progress.advance_rows(2_500);
        assert_eq!(
            health_while_migrating(&progress).await,
            migrations(serde_json::json!({
                "stage": "schema", "completed": 0, "total": 2, "current": "title labels",
                "rows": {"completed": 5_000, "total": 100_000}
            }))
        );

        progress.complete_step();
        assert_eq!(
            health_while_migrating(&progress).await,
            migrations(serde_json::json!({
                "stage": "schema", "completed": 1, "total": 2, "current": null, "rows": null
            })),
            "a finished step leaves neither its name nor its rows behind"
        );

        progress.begin_step("title anime facts");
        progress.complete_step();
        assert_eq!(
            health_while_migrating(&progress).await,
            migrations(serde_json::json!({
                "stage": "schema", "completed": 2, "total": 2, "current": null, "rows": null
            }))
        );

        progress.begin(MigrationStage::Application, 1);
        progress.begin_step("validate proxy configurations");
        assert_eq!(
            health_while_migrating(&progress).await,
            migrations(serde_json::json!({
                "stage": "application", "completed": 0, "total": 1,
                "current": "validate proxy configurations", "rows": null
            }))
        );
    }

    /// The fields the page's script reads from `object`, as `object.field`.
    fn fields_read<'a>(page: &'a str, object: &str) -> std::collections::BTreeSet<&'a str> {
        let access = format!("{object}.");
        page.match_indices(&access)
            .filter(|(start, _)| {
                !page[..*start].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            })
            .map(|(start, _)| {
                let field = &page[start + access.len()..];
                let end = field
                    .find(|c: char| !c.is_ascii_alphanumeric())
                    .unwrap_or(field.len());
                &field[..end]
            })
            .collect()
    }

    #[tokio::test]
    async fn splash_script_reads_exactly_the_progress_fields_the_health_check_sends() {
        let progress = MigrationProgress::default();
        progress.begin(MigrationStage::Schema, 6);
        progress.begin_step("title labels");
        progress.begin_rows(100);
        let health = health_while_migrating(&progress).await;
        let keys = |value: &serde_json::Value| {
            value
                .as_object()
                .expect("object")
                .keys()
                .cloned()
                .collect::<std::collections::BTreeSet<_>>()
        };
        let read = |object: &str| {
            fields_read(&splash_html(&progress), object)
                .into_iter()
                .map(str::to_owned)
                .collect::<std::collections::BTreeSet<_>>()
        };
        assert_eq!(read("migrations"), keys(&health["migrations"]));
        assert_eq!(read("rowCounts"), keys(&health["migrations"]["rows"]));
        assert!(read("health").contains("status"));
        assert!(read("health").contains("migrations"));
    }

    #[test]
    fn splash_page_has_a_labelled_progress_bar_and_starts_from_the_current_state() {
        let progress = MigrationProgress::default();
        let page = splash_html(&progress);
        assert!(page.contains(
            r#"<div class="progress-track indeterminate" role="progressbar" aria-label="Starting up" aria-valuemin="0" aria-valuemax="100">"#
        ));
        let shown = page
            .rsplit_once("show(")
            .and_then(|(_, call)| call.split_once(");"))
            .expect("the page shows the state it was served with")
            .0;
        assert_eq!(
            scryer_codec::json::from_str::<serde_json::Value>(shown).expect("valid JSON"),
            serde_json::json!({"status": "migrating", "ready": false, "migrations": null})
        );

        progress.begin(MigrationStage::Schema, 30);
        progress.begin_step("ends </script> early");
        let page = splash_html(&progress);
        assert!(
            page.contains(r#""current":"ends \u003c/script> early""#),
            "{page}"
        );
        assert_eq!(page.matches("</script>").count(), 1);
    }

    #[tokio::test]
    async fn readiness_is_unavailable_while_migrating() {
        let (status, payload) = get_json(
            splash_router_for(BootstrapStatus::Migrating),
            "/scryer/health/ready",
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(payload["status"], "migrating");
        assert_eq!(payload["ready"], false);
    }

    #[tokio::test]
    async fn liveness_and_readiness_report_ok_once_ready() {
        let inner = || Router::new().route("/", get(|| async { StatusCode::OK }));
        let (status, payload) = get_json(ready_splash_router(inner()), "/scryer/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(payload["status"], "ok");
        assert_eq!(payload["ready"], true);

        let (status, payload) =
            get_json(ready_splash_router(inner()), "/scryer/health/ready").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(payload["status"], "ok");
        assert_eq!(payload["ready"], true);
    }

    #[tokio::test]
    async fn failed_bootstrap_reports_error_on_both_probes() {
        // A process that will never become ready should be recycled, so both
        // probes go non-2xx and carry the failure message.
        for path in ["/scryer/health", "/scryer/health/ready"] {
            let (status, payload) = get_json(
                splash_router_for(BootstrapStatus::Failed("boom".to_string())),
                path,
            )
            .await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
            assert_eq!(payload["status"], "error", "{path}");
            assert_eq!(payload["ready"], false, "{path}");
            assert_eq!(payload["message"], "boom", "{path}");
        }
    }

    #[tokio::test]
    async fn splash_serves_its_artwork_while_migrating() {
        // Every other path answers with the splash page, so the page's artwork
        // needs its own route, under the base path like the page's health poll.
        for (path, content_type, expected) in [
            (
                "/scryer/splash/scryer-loading.webp",
                "image/webp",
                super::SPLASH_LOADING_MARK,
            ),
            (
                "/scryer/splash/scryer-loading-still.webp",
                "image/webp",
                super::SPLASH_LOADING_MARK_STILL,
            ),
            (
                "/scryer/splash/scryer-wordmark.svg",
                "image/svg+xml",
                super::SPLASH_WORDMARK,
            ),
        ] {
            let response = splash_router_for(BootstrapStatus::Migrating)
                .oneshot(
                    Request::builder()
                        .uri(path)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert_eq!(response.headers()["content-type"], content_type, "{path}");
            let bytes = axum::body::to_bytes(response.into_body(), 4 * 1024 * 1024)
                .await
                .expect("body");
            assert_eq!(&bytes[..], expected, "{path}");
        }
    }

    #[tokio::test]
    async fn health_probes_answer_head_requests_like_get() {
        // `wget --spider` and `curl -I` style orchestrator probes send HEAD;
        // they must see the same status codes as GET on both endpoints.
        let cases = [
            (BootstrapStatus::Migrating, "/scryer/health", StatusCode::OK),
            (
                BootstrapStatus::Migrating,
                "/scryer/health/ready",
                StatusCode::SERVICE_UNAVAILABLE,
            ),
            (
                BootstrapStatus::Ready(Router::new()),
                "/scryer/health",
                StatusCode::OK,
            ),
            (
                BootstrapStatus::Ready(Router::new()),
                "/scryer/health/ready",
                StatusCode::OK,
            ),
        ];
        for (state, path, expected) in cases {
            let response = splash_router_for(state)
                .oneshot(
                    Request::builder()
                        .method(Method::HEAD)
                        .uri(path)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), expected, "HEAD {path}");
            let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
                .await
                .expect("body");
            assert!(bytes.is_empty(), "HEAD {path} must not carry a body");
        }
    }

    #[tokio::test]
    async fn prefixed_ready_router_serves_ui_root_without_redirect_loop() {
        let app = ready_splash_router(Router::new().route("/", get(|| async { StatusCode::OK })));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/scryer/")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn prefixed_ready_router_serves_subpaths() {
        let app =
            ready_splash_router(Router::new().route("/login", get(|| async { StatusCode::OK })));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/scryer/login")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn prefixed_splash_router_does_not_handle_root() {
        let app = ready_splash_router(Router::new().route("/", get(|| async { StatusCode::OK })));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        // Root `/` should not be handled when a base path is configured — another
        // service may live at `/` behind the same reverse proxy.
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn prefixed_splash_health_uses_base_path() {
        let app = ready_splash_router(Router::new().route("/", get(|| async { StatusCode::OK })));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/scryer/health")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }
}
