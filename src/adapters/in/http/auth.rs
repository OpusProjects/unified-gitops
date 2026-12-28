use std::collections::HashSet;

// API keys, the middleware that checks them and the browser sessions behind
// it come from auth-rs, shared with unified-api; what stays here is what
// only this service has: what a key may touch (Permissions), and how
// api_keys.yaml says it.
//
// The shared types are generic over the permissions type. These aliases fix
// it to ours, so the rest of the service names them as before.
pub use auth_rs::http::{AuthMethod, BrowserIdentity};

// A configured key with its secret already resolved from the environment
// (main.rs does the resolution at the boundary; nothing here touches env vars).
// Its `id` and its `name` are both the key's `name` in the api_keys item: an
// api key here has no separate label.
pub type ResolvedApiKey = auth_rs::http::ResolvedApiKey<Permissions>;
pub type ApiKeyRegistry = auth_rs::http::ApiKeyRegistry<Permissions>;
pub type ApiKeys = auth_rs::http::ApiKeys<Permissions>;
pub type AuthContext = auth_rs::http::AuthContext<Permissions>;

// What a caller is allowed to touch. Admin sees everything; Scoped only the
// listed ids. HashSet instead of Vec: `contains` is O(1) and the lists are
// checked on every request.
#[derive(Clone, Debug)]
pub enum Permissions {
    Admin,
    Scoped { projects: HashSet<String> },
}

// What an instance with no API keys grants every caller.
impl auth_rs::http::Permission for Permissions {
    fn admin() -> Self {
        Permissions::Admin
    }
}

impl Permissions {
    // Operational routes (project sync, listing projects) are admin-only:
    // they are deploy tooling, not consumer data access.
    pub fn is_admin(&self) -> bool {
        matches!(self, Permissions::Admin)
    }

    pub fn allows_project(&self, id: &str) -> bool {
        match self {
            Permissions::Admin => true,
            Permissions::Scoped { projects } => projects.contains(id),
        }
    }
}

// The keys of api_keys.yaml, with the secret each one's variable holds: what a
// role lets a key touch is said here, and the reading and its refusals are
// auth-rs's. UNIFIED_GITOPS_KEY, if set, joins as one extra admin key: the
// quickest way to secure a single-user setup without writing api_keys.yaml.
pub fn resolve_api_keys(cfg: &crate::config::AppConfig) -> Result<Vec<ResolvedApiKey>, String> {
    use crate::domain::api_key::ApiKeyRole;
    let declared = cfg
        .api_keys
        .iter()
        .map(|(id, def)| auth_rs::http::DeclaredApiKey {
            id,
            name: id,
            env_var: def.env_var(),
            permissions: match def.role {
                ApiKeyRole::Admin => Permissions::Admin,
                ApiKeyRole::Restricted => Permissions::Scoped {
                    projects: def.projects.iter().cloned().collect(),
                },
            },
        });
    auth_rs::http::resolve_api_keys(declared, "UNIFIED_GITOPS_KEY")
}

// LDAP login without a single API key is refused: with none the API is open,
// and the sign-in would protect nothing (see auth-rs). Checked where keys are
// resolved: at start-up (the process will not run) and before a reload is
// committed (it is refused).
pub fn ldap_requires_keys(
    cfg: &crate::config::AppConfig,
    keys: &[ResolvedApiKey],
) -> Result<(), String> {
    auth_rs::http::ldap_requires_keys(cfg.server.ui.ldap.as_ref(), keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    // An LDAP-only instance would run open (no key = no authentication), so
    // the combination is refused; one key is enough to close it.
    #[test]
    fn ldap_without_any_api_key_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.yaml"),
            "server:\n  host: \"127.0.0.1\"\n  port: 9090\n  ui:\n    enabled: true\n    ldap:\n      \
             url: \"ldaps://ldap.example.com\"\n      bind_credential: cred-ldap\n      search_base: \"DC=x\"\n      \
             access:\n        - name: ops\n          groups: [DL-ops]\n          role: admin\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("credentials.yaml"),
            "credentials:\n  - name: cred-ldap\n    type: username_password\n    env_vars:\n      username: LDAP_USER\n",
        )
        .unwrap();
        let cfg = crate::config::load_config(dir.path().to_str().unwrap()).unwrap();

        let err = ldap_requires_keys(&cfg, &[]).expect_err("no key with LDAP is refused");
        assert!(err.contains("no authentication"), "{err}");

        let key = ResolvedApiKey {
            id: "admin".to_string(),
            name: "admin".to_string(),
            secret: "s".to_string(),
            permissions: Permissions::Admin,
        };
        assert!(ldap_requires_keys(&cfg, &[key]).is_ok());
    }

    #[test]
    fn scoped_permissions_only_allow_listed_ids() {
        let perms = Permissions::Scoped {
            projects: ["prj-a".to_string()].into_iter().collect(),
        };
        assert!(perms.allows_project("prj-a"));
        assert!(!perms.allows_project("prj-b"));
    }

    #[test]
    fn admin_permissions_allow_everything() {
        assert!(Permissions::Admin.allows_project("anything"));
    }
}
