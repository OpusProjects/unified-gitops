// Credential and CredentialType live in secrets-rs (the crate every
// secrets adapter reads them from, shared with unified-api); this module
// re-exports them so the rest of the service keeps naming
// `crate::domain::credential::Credential`.
pub use secrets_rs::credential::{Credential, CredentialType};

// What this service checks about a credential when it loads its
// configuration, in its own words. A trait because Credential is a type from
// another crate: Rust only lets a crate add inherent methods to its own types,
// so the service's rules arrive as an extension trait instead — bring
// `CredentialRules` into scope and `credential.errors(id)` works as before.
pub trait CredentialRules {
    fn errors(&self, id: &str) -> Vec<String>;
    fn deprecation(&self, id: &str) -> Option<String>;
}

impl CredentialRules for Credential {
    // What the strict load refuses about this credential. A Vault needs an
    // address and exactly one way to log in, and nothing a login has; a
    // login has none of a Vault's settings. A credential reads from one
    // place: two ways of naming env vars at once, or env_vars beside a
    // Vault path, a file or secret_keys, would leave one side silently
    // ignored.
    fn errors(&self, id: &str) -> Vec<String> {
        let mut errors = self.connection_errors(id);
        if self.credential_type == CredentialType::Vault {
            return errors;
        }
        if !self.env_vars.is_empty() && self.env_prefix.is_some() {
            errors.push(format!(
                "Credential '{id}' sets both env_vars and env_prefix — keep env_vars"
            ));
        }
        errors.extend(self.one_place_errors(id));
        errors
    }

    // The notice for a credential still written in the deprecated env_prefix
    // form, naming the exact env_vars to write in its place. Not an error:
    // configuration repositories move to env_vars after the release that
    // introduced it, so both forms load until a later one refuses the old.
    fn deprecation(&self, id: &str) -> Option<String> {
        if self.vault_path.is_some() && self.vault.is_none() {
            return Some(format!(
                "credential '{id}': a vault_path without `vault:` reads from config.yaml's \
                 secrets.vault, which is deprecated and will be refused in a later release; \
                 declare the Vault as a `type: vault` credential and write vault: <its name>"
            ));
        }
        let prefix = self.env_prefix.as_ref()?;
        if self.vault_path.is_some() || self.secret_keys.is_empty() {
            return Some(format!(
                "credential '{id}': env_prefix is deprecated and reads nothing here; remove it"
            ));
        }
        // Sorted, so the suggestion is the same on every start.
        let mut fields: Vec<(&String, &String)> = self.secret_keys.iter().collect();
        fields.sort();
        let pairs: Vec<String> = fields
            .into_iter()
            .map(|(field, suffix)| format!("{field}: {prefix}_{suffix}"))
            .collect();
        Some(format!(
            "credential '{id}': env_prefix + secret_keys is deprecated and will be refused \
             in a later release; write env_vars: {{{}}}",
            pairs.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn credential(yaml: &str) -> Credential {
        serde_saphyr::from_str(yaml).unwrap()
    }

    #[test]
    fn deprecated_prefix_vars_are_spelled_as_the_resolver_reads_them() {
        let c = credential(
            "type: username_password\nenv_prefix: D42\nsecret_keys:\n  username: USER\n  password: PASS\n",
        );
        assert_eq!(c.backend(), "env");
        assert_eq!(c.env_var_names(), vec!["D42_PASS", "D42_USER"]);
    }

    #[test]
    fn env_vars_name_the_full_variables() {
        let c = credential(
            "type: username_password\nenv_vars:\n  username: LDAP_USER\n  password: LDAP_PASSWORD\n",
        );
        assert_eq!(c.backend(), "env");
        assert_eq!(c.env_var_names(), vec!["LDAP_PASSWORD", "LDAP_USER"]);
        assert!(c.errors("cred-ldap").is_empty());
        assert_eq!(c.deprecation("cred-ldap"), None);
    }

    #[test]
    fn a_vault_path_wins_and_reads_no_env_vars() {
        let c = credential("type: token\nvault_path: pcd/github\nenv_vars:\n  token: GH_TOKEN\n");
        assert_eq!(c.backend(), "vault");
        assert!(c.env_var_names().is_empty());
    }

    #[test]
    fn env_vars_and_env_prefix_together_are_refused_naming_both() {
        let c = credential("type: token\nenv_vars:\n  token: GH_TOKEN\nenv_prefix: GH\n");
        let errors = c.errors("cred-gh");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("env_vars") && errors[0].contains("env_prefix"));
    }

    // One credential reads from one place: secret_keys beside env_vars is
    // refused, with or without a file or a Vault path for them to name
    // fields of, and so are those beside env_vars on their own (they used
    // to load with one side silently never read).
    #[test]
    fn secret_keys_next_to_env_vars_are_refused_with_or_without_a_file() {
        let yaml = "type: token\nenv_vars:\n  token: GH_TOKEN\nsecret_keys:\n  token: TOKEN\n";
        let errors = credential(yaml).errors("cred-gh");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("sets secret_keys beside env_vars")),
            "{errors:?}"
        );
        let with_file = format!("{yaml}secret_file: /run/secrets/gh.json\n");
        let errors = credential(&with_file).errors("cred-gh");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("sets secret_keys beside env_vars")),
            "{errors:?}"
        );
        assert!(
            errors
                .iter()
                .any(|e| e.contains("sets secret_file beside env_vars")),
            "{errors:?}"
        );
    }

    #[test]
    fn env_vars_beside_a_file_or_a_vault_path_are_refused() {
        let c = credential(
            "type: token\nenv_vars:\n  token: T\nsecret_file: /run/x.json\nvault_path: a/b\n",
        );
        let errors = c.errors("cred-x");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("sets vault_path beside env_vars")),
            "{errors:?}"
        );
        assert!(
            errors
                .iter()
                .any(|e| e.contains("sets secret_file beside env_vars")),
            "{errors:?}"
        );
    }

    #[test]
    fn the_older_forms_read_from_one_place_too() {
        let c = credential(
            "type: token\nvault_path: a/b\nenv_prefix: GH\nsecret_file: /f.json\nsecret_keys:\n  token: TOKEN\n",
        );
        let errors = c.errors("cred-x");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("reads from vault_path and env_prefix and secret_file")),
            "{errors:?}"
        );
    }

    #[test]
    fn a_vault_with_a_zero_timeout_is_refused() {
        let c = credential(
            "type: vault\naddress: https://v\nenv_vars:\n  token: T\ntimeout_seconds: 0\n",
        );
        assert!(
            c.errors("cred-v")
                .iter()
                .any(|e| e.contains("timeout_seconds 0"))
        );
    }

    #[test]
    fn the_prefix_form_loads_with_a_notice_naming_the_env_vars_to_write() {
        let c = credential(
            "type: username_password\nenv_prefix: X\nsecret_keys:\n  username: USERNAME\n  password: PASSWORD\n",
        );
        assert!(c.errors("cred-x").is_empty());
        assert_eq!(
            c.deprecation("cred-x").as_deref(),
            Some(
                "credential 'cred-x': env_prefix + secret_keys is deprecated and will be refused in a later release; write env_vars: \
                 {password: X_PASSWORD, username: X_USERNAME}"
            )
        );
    }
}
