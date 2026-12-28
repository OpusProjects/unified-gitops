use std::collections::HashMap;

use secrets_rs::credential::ids_where;

use crate::domain::credential::Credential;
use crate::domain::ldap::LdapConfig;
use crate::domain::project::GitProject;
use crate::domain::webhook::Webhook;

// What names a credential in its configuration: the projects that clone with
// it, the webhooks that send
// with it, the directory login's service account, and, for a Vault, the
// credentials reading from it. Sorted, so a page and a diff of it are stable.
pub struct CredentialUsers {
    pub credentials: Vec<String>,
    pub projects: Vec<String>,
    pub webhooks: Vec<String>,
    pub ldap: bool,
}

pub fn users_of(
    credential_id: &str,
    credentials: &HashMap<String, Credential>,
    projects: &HashMap<String, GitProject>,
    webhooks: &HashMap<String, Webhook>,
    ldap: Option<&LdapConfig>,
) -> CredentialUsers {
    CredentialUsers {
        // A Vault's users are the credentials reading from it (their `vault:`).
        credentials: ids_where(credentials, |c| c.vault.as_deref() == Some(credential_id)),
        projects: ids_where(projects, |p| p.credential_id() == Some(credential_id)),
        // Without these, a credential only a webhook sends with looked unused,
        // and safe to remove.
        webhooks: ids_where(webhooks, |w| {
            w.credentials().iter().any(|c| *c == credential_id)
        }),
        ldap: ldap.is_some_and(|l| l.bind_credential == credential_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A credential only a webhook sends with is used, not unused.
    #[test]
    fn a_webhook_s_credential_is_used_by_it() {
        let webhook = |yaml: &str| -> Webhook { serde_saphyr::from_str(yaml).unwrap() };
        let webhooks = HashMap::from([
            (
                "ntf-b".to_string(),
                webhook(
                    "project: p\nevents: [pull_failed]\ncredential: cred-hook\nwebhook:\n  url: https://x.example.com\n",
                ),
            ),
            (
                "ntf-a".to_string(),
                webhook(
                    "project: p
events: [pull_failed]
webhook:
  url: https://x.example.com
  signature: {credential: cred-hook}
",
                ),
            ),
            (
                "ntf-c".to_string(),
                webhook(
                    "project: p\nevents: [pull_failed]\nwebhook:\n  url: https://x.example.com\n",
                ),
            ),
        ]);
        let users = users_of(
            "cred-hook",
            &HashMap::new(),
            &HashMap::new(),
            &webhooks,
            None,
        );
        assert_eq!(users.webhooks, ["ntf-a", "ntf-b"]);
    }

    // A Vault is used by the credentials reading from it, not unused.
    #[test]
    fn a_vaults_users_are_the_credentials_naming_it() {
        let credential = |yaml: &str| -> Credential { serde_saphyr::from_str(yaml).unwrap() };
        let credentials = HashMap::from([
            (
                "cred-vault".to_string(),
                credential("type: vault\naddress: https://vault.example\nenv_vars:\n  token: T\n"),
            ),
            (
                "cred-b".to_string(),
                credential("type: token\nvault: cred-vault\nvault_path: b\n"),
            ),
            (
                "cred-a".to_string(),
                credential("type: token\nvault: cred-vault\nvault_path: a\n"),
            ),
            (
                "cred-env".to_string(),
                credential("type: token\nenv_vars:\n  token: X\n"),
            ),
        ]);
        let users = users_of(
            "cred-vault",
            &credentials,
            &HashMap::new(),
            &HashMap::new(),
            None,
        );
        assert_eq!(users.credentials, ["cred-a", "cred-b"]);
        let users = users_of(
            "cred-a",
            &credentials,
            &HashMap::new(),
            &HashMap::new(),
            None,
        );
        assert!(users.credentials.is_empty());
    }
}
