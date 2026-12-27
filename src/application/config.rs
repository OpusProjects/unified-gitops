use std::sync::Arc;

use tracing::{info, warn};

use crate::config::{AppConfig, RestartOnlySettings};
use crate::{AppState, RuntimeConfig};

// The use case "adopt this configuration without restarting".
//
// What a reload can and cannot do is a property of WHERE each setting is
// read. Anything read per request or per tick — sources, views, enrichers,
// endpoints, projects, credentials — can be swapped, because the next reader
// simply reads the new value. Anything consumed once, at construction — the
// bound socket, the router's CORS and metrics-auth layers, the snapshot
// task's path, the refresh semaphore — cannot, because the thing it built is
// already running. The first set is applied here; the second set is diffed
// and reported (see RestartOnlySettings), never silently dropped.

pub use config_rs::SectionDelta;

// What a reload did, in enough detail that a pipeline can log it and an
// operator can tell "nothing changed" from "nothing was applied".
#[derive(Debug, Default)]
pub struct ReloadReport {
    pub generation: u64,
    // Section names that actually changed and are now live
    pub applied: Vec<String>,
    // config.yaml keys that differ from what this process was built with, and
    // therefore need a restart to take effect
    pub restart_required: Vec<String>,
    pub projects: SectionDelta,
    pub credentials: SectionDelta,
    pub webhooks: SectionDelta,
    pub apis: SectionDelta,
    pub scripts: SectionDelta,
}

impl ReloadReport {
    pub fn changed_anything(&self) -> bool {
        !self.applied.is_empty()
    }
}

// What a reload WOULD do, without doing any of it. This is what makes "the
// files were written but nobody reloaded" a visible state rather than a
// surprise three hours later.
pub fn pending(state: &AppState, cfg: &AppConfig) -> ReloadReport {
    diff(
        &state.config(),
        &runtime_config(cfg),
        cfg,
        state.live_settings(),
    )
}

// Swap in everything AppState owns, and tell the scheduler to restart its
// tasks against it.
//
// The order matters in one place: the secrets chain is replaced BEFORE the
// sources are, so a source that arrives in this reload and names a credential
// that arrives with it can resolve on its very first sync rather than on the
// one after.
pub fn apply(state: &AppState, cfg: &AppConfig) -> ReloadReport {
    state
        .secrets_swap
        .replace(crate::adapters::out::secrets::build_chain(cfg));

    let next = Arc::new(runtime_config(cfg));
    let previous = state.swap_config(Arc::clone(&next));

    // A session carries the permissions its rules granted at login. Changed
    // rules (or a different directory) must not leave people working under
    // the old ones until their session expires: those sessions end, and the
    // next login is judged by the new rules. API key sessions are not
    // touched here; the key swap revokes those.
    if previous.ldap != next.ldap {
        let ended = state.sessions.end_directory_sessions();
        if ended > 0 {
            info!(
                ended,
                "LDAP configuration changed; its browser sessions ended"
            );
        }
    }

    let mut report = diff(&previous, &next, cfg, state.live_settings());

    // Remember what this reload could NOT adopt, so the scrape-time gauge
    // (unified_gitops_config_restart_required) answers for the whole fleet what
    // GET /api/v1/config answers for one pod.
    state.set_restart_pending(report.restart_required.clone());

    // Last, so the tasks restart against a state that is already fully
    // swapped — config and secrets both.
    report.generation = state.reload.bump();

    metrics::counter!("unified_gitops_config_reloads_total", "outcome" => "success").increment(1);
    info!(
        generation = report.generation,
        applied = ?report.applied,
        restart_required = ?report.restart_required,
        projects_changed = report.projects.total(),
        "Configuration reloaded"
    );
    // The same notices startup logs: a configuration pushed and reloaded in
    // a deprecated form would otherwise be told only at the next restart.
    for note in cfg.deprecations() {
        warn!("{note}");
    }

    report
}

fn runtime_config(cfg: &AppConfig) -> RuntimeConfig {
    RuntimeConfig {
        credentials: cfg.credentials.clone(),
        webhooks: cfg.webhooks.clone(),
        apis: cfg.apis.clone(),
        scripts: cfg.scripts.clone(),
        projects: cfg.projects.clone(),
        secrets: cfg.secrets_config.clone(),
        metrics_require_auth: cfg.server.metrics_require_auth,
        cors_allowed_origins: cfg.server.cors_allowed_origins.clone(),
        max_body_bytes: cfg.server.max_body_bytes,
        shutdown_grace_seconds: cfg.server.shutdown_grace_seconds,
        url: cfg
            .server
            .url
            .as_deref()
            .map(|url| crate::domain::project::without_userinfo(url.trim_end_matches('/'))),
        ldap: cfg.server.ui.ldap.clone(),
        ui_home: cfg.server.ui.home().to_string(),
    }
}

// The whole comparison, in one place, so "what a reload would change" and
// "what a reload did change" can never answer differently.
fn diff(
    previous: &RuntimeConfig,
    next: &RuntimeConfig,
    cfg: &AppConfig,
    live: Option<RestartOnlySettings>,
) -> ReloadReport {
    let mut report = ReloadReport {
        projects: SectionDelta::between(&previous.projects, &next.projects),
        credentials: SectionDelta::between(&previous.credentials, &next.credentials),
        webhooks: SectionDelta::between(&previous.webhooks, &next.webhooks),
        apis: SectionDelta::between(&previous.apis, &next.apis),
        scripts: SectionDelta::between(&previous.scripts, &next.scripts),
        ..ReloadReport::default()
    };

    let mut applied = config_rs::changed_keys([
        ("projects", !report.projects.is_empty()),
        ("credentials", !report.credentials.is_empty()),
        ("webhooks", !report.webhooks.is_empty()),
        ("apis", !report.apis.is_empty()),
        ("scripts", !report.scripts.is_empty()),
        ("secrets", previous.secrets != next.secrets),
        (
            "server.metrics_require_auth",
            previous.metrics_require_auth != next.metrics_require_auth,
        ),
        (
            "server.cors_allowed_origins",
            previous.cors_allowed_origins != next.cors_allowed_origins,
        ),
        (
            "server.max_body_bytes",
            previous.max_body_bytes != next.max_body_bytes,
        ),
        (
            "server.shutdown_grace_seconds",
            previous.shutdown_grace_seconds != next.shutdown_grace_seconds,
        ),
        ("server.url", previous.url != next.url),
        ("server.ui.ldap", previous.ldap != next.ldap),
        ("server.ui.home", previous.ui_home != next.ui_home),
    ]);
    applied.sort();
    report.applied = applied;

    // The live settings stay as main recorded them at boot, deliberately: a
    // reload does not make a changed port true, so the diff has to keep
    // reporting it until a restart actually adopts it.
    if let Some(live) = live {
        report.restart_required = live.changed_keys(&RestartOnlySettings::from_config(cfg));
    }

    report
}
