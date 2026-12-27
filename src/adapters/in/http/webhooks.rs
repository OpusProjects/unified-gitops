use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use std::sync::Arc;

use crate::AppState;
use crate::adapters::r#in::http::auth::AuthContext;
use crate::adapters::r#in::http::error::{ApiError, ErrorBody};
use crate::application::webhooks::{self, Delivery};
use crate::domain::webhook::{About, Event, Shown, Webhook};

// Webhooks: which events go where, and how the last send went.
// Admin-only, like credentials: a webhook can name any project, and its
// destination says where this instance reaches out to.

pub use webhooks_rs::RequestInfo;
pub type WebhookSummary = webhooks_rs::WebhookSummary<Event, Shown, About>;
pub type WebhookDetail = webhooks_rs::WebhookDetail<Event, Shown, About>;

#[utoipa::path(
    get,
    path = "/api/v1/webhooks",
    tag = "Webhooks",
    responses(
        (status = 200, description = "Every webhook: its events, projects and destination, and its last send", body = Vec<WebhookSummary>),
        (status = 403, description = "API key is not admin", body = ErrorBody)
    )
)]
pub async fn list_webhooks(
    State(state): State<Arc<AppState>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
) -> Result<Json<Vec<WebhookSummary>>, ApiError> {
    if !auth.permissions.is_admin() {
        return Err(ApiError::admin_only());
    }
    let config = state.config();
    let mut out: Vec<WebhookSummary> = config
        .webhooks
        .iter()
        .map(|(id, n)| info(&state, id, n))
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Json(out))
}

// One webhook as the list shows it.
fn info(state: &AppState, id: &str, n: &Webhook) -> WebhookSummary {
    // Left out, `auth` is a bearer token when there is a credential.
    let has_token = n.credential.is_some();
    n.summary(id, has_token, state.dispatcher.log().last(id))
}

#[utoipa::path(
    get,
    path = "/api/v1/webhooks/{id}",
    tag = "Webhooks",
    params(("id" = String, Path, description = "Webhook name")),
    responses(
        (status = 200, description = "One webhook, with its recent sends", body = WebhookDetail),
        (status = 403, description = "API key is not admin", body = ErrorBody),
        (status = 404, description = "No such webhook", body = ErrorBody)
    )
)]
pub async fn get_webhook(
    State(state): State<Arc<AppState>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    Path(id): Path<String>,
) -> Result<Json<WebhookDetail>, ApiError> {
    if !auth.permissions.is_admin() {
        return Err(ApiError::admin_only());
    }
    let config = state.config();
    let Some(n) = config.webhooks.get(&id) else {
        return Err(ApiError::not_found(format!(
            "webhook '{id}' is not configured"
        )));
    };
    Ok(Json(WebhookDetail {
        summary: info(&state, &id, n),
        history: state.dispatcher.log().history(&id),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/webhooks/{id}/test",
    tag = "Webhooks",
    params(("id" = String, Path, description = "Webhook name")),
    responses(
        (status = 200, description = "Sent once, now, without retrying: the outcome, also kept as the webhook's last send", body = Delivery),
        (status = 403, description = "API key is not admin", body = ErrorBody),
        (status = 404, description = "No such webhook", body = ErrorBody)
    )
)]
pub async fn test_webhook(
    State(state): State<Arc<AppState>>,
    axum::Extension(auth): axum::Extension<AuthContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Delivery>, ApiError> {
    if !auth.permissions.is_admin() {
        return Err(ApiError::admin_only());
    }
    let config = state.config();
    let Some(webhook) = config.webhooks.get(&id) else {
        return Err(ApiError::not_found(format!(
            "webhook '{id}' is not configured"
        )));
    };
    let job = webhooks::test_job(&id, webhook, config.url.as_deref());
    let delivery = state
        .dispatcher
        .send_once(&*state.secrets, &*state.http, job)
        .await;
    crate::adapters::r#in::http::audit::record(
        &auth,
        &headers,
        "webhook_test",
        &id,
        if delivery.ok { "success" } else { "error" },
    );
    Ok(Json(delivery))
}
