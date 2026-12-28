use std::sync::Arc;

use axum::extract::State;
use axum::http::HeaderMap;

use crate::AppState;
use crate::adapters::r#in::http::auth::ApiKeys;
use crate::adapters::r#in::http::error::ApiError;
use crate::adapters::r#in::http::session::COOKIE_NAME;

// GET /metrics — Prometheus text exposition format. Public by default like
// the health probes (scrapers don't carry the API key); with
// `server.metrics_require_auth: true` the handler requires one itself.
//
// Enforced HERE rather than by router placement, which is what lets the flag
// reload: the route is always registered public and consults the current
// snapshot on every scrape, so a flip takes effect on the next one. With no
// keys configured, authentication is off API-wide and the flag keeps having
// no effect — the same rule the middleware applies.
#[utoipa::path(
    get,
    path = "/metrics",
    tag = "Health",
    responses(
        (status = 200, description = "Prometheus text exposition — counters, histograms and \
         scrape-time gauges (see docs/observability.md). Public by default; \
         `server.metrics_require_auth: true` requires the API key, since the \
         exposition labels every source id and host count", content_type = "text/plain"),
        (status = 401, description = "server.metrics_require_auth is on and neither a valid API \
         key nor a signed-in session was presented", body = crate::adapters::r#in::http::error::ErrorBody)
    )
)]
pub async fn metrics(
    State(state): State<Arc<AppState>>,
    axum::Extension(registry): axum::Extension<ApiKeys>,
    sessions: Option<axum::Extension<crate::adapters::r#in::http::session::Sessions>>,
    headers: HeaderMap,
) -> Result<String, ApiError> {
    if state.config().metrics_require_auth {
        metrics_rs::authorize(COOKIE_NAME, &headers, &registry, sessions.as_deref())?;
    }

    record_project_gauges(&state);
    record_config_gauges(&state);
    Ok(metrics_rs::render())
}

// Which build and which configuration this process is running — the first
// questions a fleet dashboard asks now that a pod's configuration can change
// without a restart. Scrape-time like everything here.
fn record_config_gauges(state: &AppState) {
    // The classic build-info idiom: a constant 1 whose label carries the
    // value, so any other series can be joined onto the version.
    metrics_rs::record_build_info("unified_gitops", env!("CARGO_PKG_VERSION"));

    // 0 at boot, bumped by every applied reload — one query shows the pod
    // whose generation lags a fleet-wide configuration push.
    metrics::gauge!("unified_gitops_config_generation").set(state.reload.generation() as f64);

    // How many restart-only keys the last applied reload changed. Non-zero =
    // this pod runs on a configuration it could only partially adopt, and
    // only a restart clears it. A count, not per-key labels: the count is
    // what an alert needs, and GET /api/v1/config already answers "which".
    metrics::gauge!("unified_gitops_config_restart_required")
        .set(state.restart_pending().len() as f64);
}

// Where every project's pulls stand, refreshed on every scrape.
//
// Scrape-time rather than pushed after each pull, like unified-api's freshness
// gauges and for the same reason: ages grow with the clock, and a task that
// stops running pushes nothing — only a clock-driven gauge shows its silence.
// Keyed by the CONFIGURED ids, so a removed project stops being re-set.
// (`last_error` stays API-only: an error string as a label value is unbounded
// cardinality.)
fn record_project_gauges(state: &AppState) {
    let config = state.config();
    for project_id in config.projects.keys() {
        if let Some(health) = state.project_health.get(project_id) {
            metrics::gauge!("unified_gitops_project_sync_consecutive_failures", "project" => project_id.clone())
                .set(health.consecutive_failures as f64);
            if let Some(age) = health.last_success_age_seconds {
                metrics::gauge!("unified_gitops_project_sync_last_success_age_seconds", "project" => project_id.clone())
                    .set(age as f64);
            }
        }
    }
}
