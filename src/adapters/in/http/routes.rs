use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    Router, middleware,
    routing::{get, post},
};
use web_rs::router::{App, BrowserUi, LiveSettings};

use crate::AppState;
use crate::adapters::r#in::http;
use crate::adapters::r#in::http::auth::ApiKeyRegistry;

// The settings the layers around the routes ask for on every request, from the
// current snapshot, which is what lets a reload change them.
impl LiveSettings for AppState {
    fn max_body_bytes(&self) -> usize {
        self.config().max_body_bytes
    }
    fn cors_allowed_origins(&self) -> Vec<String> {
        self.config().cors_allowed_origins.clone()
    }
}

// Build the complete router: API routes (protected by API keys if
// configured), public health probes, and Swagger UI.
//
// The routes are ours. What goes around them (the sign-in, the web UI, the
// documentation, the body limit, CORS, compression, the access log) and its
// order is web-rs's, shared with unified-api.
pub fn create_router(state: Arc<AppState>, api_keys: Arc<ApiKeyRegistry>) -> Router<()> {
    let api = Router::new()
        // The root of the API: where someone who knows no routes starts.
        // Both spellings, because axum matches paths literally and a person
        // typing the address in a browser has no reason to guess our trailing
        // slash — getting a 404 from the one route whose job is discovery
        // would be a poor joke.
        .route("/api/v1", get(http::index::api_index))
        .route("/api/v1/", get(http::index::api_index))
        .route("/api/v1/apis", get(http::apis::list_apis))
        .route("/api/v1/apis/{id}", get(http::apis::get_api))
        .route("/api/v1/apis/{id}/run", post(http::apis::run_api))
        .route("/api/v1/scripts", get(http::scripts::list_scripts))
        .route("/api/v1/scripts/{id}", get(http::scripts::get_script))
        .route("/api/v1/scripts/{id}/run", post(http::scripts::run_script))
        .route("/api/v1/webhooks", get(http::webhooks::list_webhooks))
        .route("/api/v1/webhooks/{id}", get(http::webhooks::get_webhook))
        .route(
            "/api/v1/webhooks/{id}/test",
            post(http::webhooks::test_webhook),
        )
        .route("/api/v1/projects", get(http::projects::list_projects))
        .route(
            "/api/v1/projects/{id}/sync",
            post(http::projects::sync_project_now),
        )
        .route("/api/v1/settings", get(http::settings::get_settings))
        .route(
            "/api/v1/credentials",
            get(http::credentials::list_credentials),
        )
        .route("/api/v1/auth", get(http::users::get_auth))
        // The configuration directory itself. The two static segments and the
        // {*file} capture coexist because a static segment wins the match —
        // there is no configuration file called "reload" or "validate", and
        // even if someone made one, the route would still be the route.
        .route(
            "/api/v1/config",
            get(http::config::get_config).put(http::config::put_config),
        )
        .route(
            "/api/v1/config/validate",
            post(http::config::validate_config),
        )
        .route("/api/v1/config/reload", post(http::config::reload_config))
        .route(
            "/api/v1/config/{*file}",
            get(http::config::get_config_file)
                .put(http::config::put_config_file)
                .delete(http::config::delete_config_file),
        );

    App {
        site: http::html::site(),
        api_keys,
        sessions: Arc::clone(&state.sessions),
        // Everything the browsable API adds is behind one flag, and it is OFF
        // unless asked for: no login form, no cookie credential, no HTML
        // renderer, no method override.
        browser: state.ui.enabled.then(|| BrowserUi {
            assets_dir: state.ui.assets_dir.as_ref().map(PathBuf::from),
            session_ttl: Duration::from_secs(state.ui.session_ttl_seconds),
        }),
        api,
        public: Router::new()
            .route("/healthz", get(http::health::healthz))
            .route("/readyz", get(http::health::readyz)),
        metrics: get(http::metrics::metrics),
        login: get(http::login::login_form).post(http::login::login_submit),
    }
    .into_router(
        state,
        middleware::from_fn(|request, next| {
            metrics_rs::track_requests("unified_gitops", request, next)
        }),
    )
}
