# Changelog

All notable changes to this project are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the
project adheres to [Semantic Versioning](https://semver.org/).

## [0.8.0](https://github.com/OpusProjects/unified-gitops/compare/v0.7.0...v0.8.0) (2026-12-30)


### Added

* say which field of a cron schedule is wrong ([#106](https://github.com/OpusProjects/unified-gitops/issues/106)) ([39d16b3](https://github.com/OpusProjects/unified-gitops/commit/39d16b362f74bd4e432c998d7260530193fec387))

## [0.7.0](https://github.com/OpusProjects/unified-gitops/compare/v0.6.1...v0.7.0) (2026-12-29)


### Added

* order and filter every history from its headers ([#105](https://github.com/OpusProjects/unified-gitops/issues/105)) ([d80a681](https://github.com/OpusProjects/unified-gitops/commit/d80a6815a575f9ca1569979c75b1d914816aa174))
* order and filter the tables from their headers ([#104](https://github.com/OpusProjects/unified-gitops/issues/104)) ([93d2f83](https://github.com/OpusProjects/unified-gitops/commit/93d2f83ec8347bf8f805c08e9426d9606b56ae0a))


### Fixed

* keep the deploy examples on the current release ([#97](https://github.com/OpusProjects/unified-gitops/issues/97)) ([cba6a97](https://github.com/OpusProjects/unified-gitops/commit/cba6a975a5011d58d083ce16d01695fd78a0390e))
* make the Kubernetes example start and harden the deploy examples ([#99](https://github.com/OpusProjects/unified-gitops/issues/99)) ([bb1aaba](https://github.com/OpusProjects/unified-gitops/commit/bb1aaba0d95d3ef080879c49e8d9b244b354ff75))

## [0.6.1](https://github.com/OpusProjects/unified-gitops/compare/v0.6.0...v0.6.1) (2026-12-28)


### Fixed

* complete a Python environment whose build was cut off ([340ff0d](https://github.com/OpusProjects/unified-gitops/commit/340ff0d27255005e526dba3ce0c4ac92cfcc5e7f))

## [0.6.0](https://github.com/OpusProjects/unified-gitops/compare/v0.5.5...v0.6.0) (2026-12-27)


### Added

* warn before the session ends, with a button to stay signed in ([#87](https://github.com/OpusProjects/unified-gitops/issues/87)) ([ae19f86](https://github.com/OpusProjects/unified-gitops/commit/ae19f86de34b8dbc41cc875f11665fd4c40d1541))
* write the log as JSON when LOG_FORMAT asks for it ([#90](https://github.com/OpusProjects/unified-gitops/issues/90)) ([2b93cbe](https://github.com/OpusProjects/unified-gitops/commit/2b93cbec4cb3534e14ac6753a521e79d00e97ae9))


### Fixed

* remove the items panel from the configuration page ([#85](https://github.com/OpusProjects/unified-gitops/issues/85)) ([408ac32](https://github.com/OpusProjects/unified-gitops/commit/408ac323958d5a0cde6e69bf61df55da7939510d))

## [0.5.5](https://github.com/OpusProjects/unified-gitops/compare/v0.5.4...v0.5.5) (2026-12-24)


### Fixed

* show the product's name, Unified GitOps, in the menu, the browser tab and the sign-in page ([#83](https://github.com/OpusProjects/unified-gitops/issues/83)) ([5e50d2b](https://github.com/OpusProjects/unified-gitops/commit/5e50d2b22a08adee6ed6679029b9111d90b23c8f))

## [0.5.4](https://github.com/OpusProjects/unified-gitops/compare/v0.5.3...v0.5.4) (2026-12-17)


### Fixed

* update serde_json 1.0.154 → 1.0.157 in lockfile ([#68](https://github.com/OpusProjects/unified-gitops/issues/68)) ([ff7bd59](https://github.com/OpusProjects/unified-gitops/commit/ff7bd59fb14d4b0ac256ce3ef8c4b68fa04c122a))

## [0.5.3](https://github.com/OpusProjects/unified-gitops/compare/v0.5.2...v0.5.3) (2026-11-25)


### Fixed

* **deps:** bump url to 2.5.9 for RUSTSEC-2026-0592 ([#60](https://github.com/OpusProjects/unified-gitops/issues/60)) ([81f1198](https://github.com/OpusProjects/unified-gitops/commit/81f1198d95d508ee5b4d0ca92621f3db890c3c4d))

## [0.5.2](https://github.com/OpusProjects/unified-gitops/compare/v0.5.1...v0.5.2) (2026-11-17)


### Fixed

* run the service under tini so orphaned processes are reaped ([#56](https://github.com/OpusProjects/unified-gitops/issues/56)) ([f7f4d09](https://github.com/OpusProjects/unified-gitops/commit/f7f4d091a9e3f10a0da14981727e706dbeec6765))
* stop leaving a zombie git process behind every project pull ([#55](https://github.com/OpusProjects/unified-gitops/issues/55)) ([d5e1348](https://github.com/OpusProjects/unified-gitops/commit/d5e134803fa24d779eb5652d07764445aae07ee2))

## [0.5.1](https://github.com/OpusProjects/unified-gitops/compare/v0.5.0...v0.5.1) (2026-11-15)


### Fixed

* update crates flagged by RustSec advisories ([#51](https://github.com/OpusProjects/unified-gitops/issues/51)) ([97eca4a](https://github.com/OpusProjects/unified-gitops/commit/97eca4a70e8fa079193745b672585dc6df2e9651))

## [0.5.0](https://github.com/OpusProjects/unified-gitops/compare/v0.4.0...v0.5.0) (2026-10-30)


### ⚠ BREAKING CHANGES

* webhooks lose `type`, `ascender:`, `awx:` and `projects:` and name one `project`. `webhook.credentials` becomes the item's `credential`, `webhook.sign` becomes `webhook.signature`, `webhook.retries` becomes `retry.attempts`, and `{{field}}` placeholders become `$event.field`.
* the `applications` and `connectors` sections, config.yaml's `state` block, the `/api/v1/applications`, `/api/v1/connectors` and `/api/v1/search` routes, the application webhook events and the `applications` field of api_keys, LDAP access rules and webhooks are removed; restricted keys and access rules name `projects`.

### Added

* call APIs with what a commit changed ([#39](https://github.com/OpusProjects/unified-gitops/issues/39)) ([65fb098](https://github.com/OpusProjects/unified-gitops/commit/65fb0982bc2e9f4258fe57fb31ff6e13fabe3d42))
* make webhooks generic HTTP requests with every common option ([#38](https://github.com/OpusProjects/unified-gitops/issues/38)) ([aa0f450](https://github.com/OpusProjects/unified-gitops/commit/aa0f450b2354760cc342a7154159894f0c06cbcc))
* remove applications and connectors ([10d55ab](https://github.com/OpusProjects/unified-gitops/commit/10d55ab5b684ffd74b7204df4a3130fff220401a))
* run scripts when a commit changes what they watch ([#40](https://github.com/OpusProjects/unified-gitops/issues/40)) ([0248098](https://github.com/OpusProjects/unified-gitops/commit/0248098b7a2e5f0e49008d811927ed7874bf6a0d))


### Fixed

* count APIs and scripts in what --check-config and startup report ([#42](https://github.com/OpusProjects/unified-gitops/issues/42)) ([cbdb7c4](https://github.com/OpusProjects/unified-gitops/commit/cbdb7c44b5ab1e722fb19124e22661424d4e32d3))
* list APIs and scripts in the API index, and keep dry runs out of an item's last run ([#43](https://github.com/OpusProjects/unified-gitops/issues/43)) ([d77665e](https://github.com/OpusProjects/unified-gitops/commit/d77665eb5716bfdd787541493eb451b6ddade4c2))

## [0.4.0] - 2026-10-29

### Added

- A project's last pulls: `history` on each project in `GET /api/v1/projects`, newest first, up to 50, in memory since the process started, as an application's runs are. Each says when it started, how long it took, why (`scheduled`, `manual`, `check` before an application's check or sync, kept only when it moved the commit or failed, `startup`), who asked a manual one (the API key's name or the signed-in user), how it ended, and the commit it found the checkout at and left it at (see `docs/projects.md`).
- Credentials name their environment variables in full with `env_vars: {<field>: <VAR>}` (`env_vars: {password: LDAP_PASSWORD}` reads `LDAP_PASSWORD` as `password`), and API keys with `env_vars: {key: <VAR>}`; `env_vars` and `env_prefix` on one credential, `env_vars` beside a `vault_path`, `secret_file` or `secret_keys` (a credential reads from one place), an API key `env_vars` field other than `key`, and an API key with both or neither of `env_vars.key` and `env` are refused at load (see `docs/secrets.md`).
- Every credential field also reaches the connector under its credential's id, `CREDENTIAL_<ID>_<FIELD>` (the name without a leading `cred-`/`cred_`, anything outside `a-z0-9` made `_`: `cred-portainer-ldap`'s `password` is `CREDENTIAL_PORTAINER_LDAP_PASSWORD`), so an application can use two credentials with the same fields; a field no other credential has and already named after its own (`portainer_url` on `cred-portainer`) is not prefixed again, and two values that would still reach one variable fail the run naming both.
- A Vault is a credential of `type: vault` (`address`, `mount`, `env_vars: {token: <VAR>}` or `kubernetes_role`, `timeout_seconds`, `cache_ttl_seconds`), as AWX models a Vault lookup; a credential reads from it with `vault: <its name>` and `vault_path`, so several Vaults can coexist, each with its own login and cache. Naming a Vault credential as an application's, project's, webhook's or LDAP bind's credential, a Vault field on another type, and a `vault:` that is not a Vault are refused at load; `GET /api/v1/credentials` adds `vault`, `used_by.credentials` on a Vault lists the credentials reading from it, and `vault_connection` (address, mount, auth, kubernetes_role, token_env, timeout_seconds, cache_ttl_seconds) describes each Vault, null for any other type (see `docs/secrets.md`).
- A project names its credential with `credentials:`, a list as on every other item (at most one: a clone authenticates once); a project listing more than one, or setting both forms, is refused.
- The web UI from unified-ui 0.6.0 (was 0.4.0): a History panel on a project's page, an Order menu on every list, cron schedules in words, counts with thousands separators, linked items as tables on each page, Overview cards that hold their place while they load, a Secrets card on Configuration with one row per Vault, and project cards that always show their Credentials (None for a public repository).

### Changed

- **Breaking (scripts reading a field two credentials share, and webhooks with several credentials):** `CREDENTIAL_<FIELD>` is delivered only when exactly one of the application's credentials has that field, instead of one credential silently overwriting the other; read `CREDENTIAL_<ID>_<FIELD>`. Two credentials one application or webhook would deliver under one id (`cred-vc-aa1` and `cred_vc_aa1`) are refused, a webhook whose credentials share a field it reads by its bare name is refused (`token`, or `username` and `password`, and the signing secret, as its auth and signature say; a shared field loses its bare name), and `env_vars` beside a `vault_path`, `secret_file` or `secret_keys` is refused instead of one side being silently ignored.
- Env and file credentials are read on every resolution instead of being reused for 60 seconds: a rotated mounted file is seen on the next check. Only a Vault caches, for its own `cache_ttl_seconds`; `GET /api/v1/settings` answers `secrets.cache_ttl_seconds` as null unless `config.yaml` still sets it.

### Deprecated

- A credential's `env_prefix` + `secret_keys` and an API key's `env: VAR` still load, with a notice at startup and from `--check-config` naming the `env_vars` to write in their place; a later release refuses them.
- The `secrets:` block in `config.yaml` (`cache_ttl_seconds`, and `vault:` with `token_env`) still loads, with a notice saying to declare the Vault as a `type: vault` credential; while set, its cache still covers every credential and a `vault_path` with no `vault:` reads from it. A later release refuses it.
- A project's singular `credential: <id>` still loads, with a notice naming the `credentials: [<id>]` to write; a later release refuses it.

### Fixed

- A field shared by two credentials is never delivered under its bare name, even when it starts with its credential's id (`ssh_key_path` on `cred-ssh` beside `cred-ssh-dc4`); fields are compared as the variable they become (`TOKEN` and `token`), and two values that would reach one variable fail the run naming both instead of one winning.
- A credential reading from two places in the older forms too (`vault_path`, `env_prefix`, `secret_file`) is refused instead of one being silently ignored; a project listing one credential twice is not refused; the deprecated `secrets.vault` with `timeout_seconds: 0` is refused.
- An explicit `secrets.cache_ttl_seconds: 0` means no cache for every credential, Vaults included, as in 0.3.0; `vault_connection.cache_ttl_seconds` reports the cache in effect, and `GET /api/v1/settings` adds `secrets.deprecated`. A project's `history` rows add `age_seconds`, measured on the server.
- A webhook's shared-field check covers only the fields it reads by bare name (its auth's and its signature's), compared as the variable they become, so a shared field it never reads no longer fails the configuration and `Token` beside `token` does; `used_by` on `GET /api/v1/credentials` adds `webhooks`, so a credential only a webhook sends with no longer looks unused.
- `--check-config <dir>` checks `<dir>` instead of ignoring it and reading `CONFIG_DIR` or `./config`, which could report OK about a directory it never read.
- A configuration still on the deprecated `secrets.vault` keeps its 60-second cache when `secrets.cache_ttl_seconds` is absent, as 0.3.0 did by default, instead of reading Vault on every resolution; set, that outer cache replaces each Vault's own instead of stacking on it.
- A field already named after its credential is recognised in any case (`AVAMAR_AA1_URL` on `cred-avamar-aa1`) and not prefixed again.
- A webhook send whose `token`, `username`, `password` or signing field two of its credentials share says the field is shared instead of "the credential has no 'token' field", and a default auth fails the same way instead of silently sending no `Authorization`.
- A reload logs the same deprecation notices startup does; a Vault credential with `timeout_seconds: 0` is refused.
- Starting connector scripts retries briefly on "text file busy" (ETXTBSY) instead of failing the run: a script still open for writing elsewhere, such as one a project pull is rewriting, or a file another thread's child briefly held, now runs once the writer lets go.

## [0.3.0] - 2026-10-27

### Added

- Project webhooks: a webhook's `projects:` (`all`, or names) hears the projects' own events and those of every application reading from them, including applications added later, combined with `applications:`; three project events, `commit_pulled` (the commits a pull brought, newest first with author and subject, whether history was rewritten, and the applications whose folders changed), `pull_failed` and `pull_recovered`, each sent once per change of state; application messages and the send history now name the project, and `GET /api/v1/webhooks` adds `all_projects`, `projects` and `project_applications` (see `docs/webhooks.md`).
- The web UI from unified-ui 0.4.0: project webhooks on the Webhooks pages, and the Webhooks card always on the Overview.

## [0.2.0] - 2026-10-26

### Added

- Webhooks: a `webhooks` item sends, for `all` applications or the ones it names, `drift_detected`, `out_of_sync`, `sync_succeeded`, `sync_failed` and `back_in_sync` to a webhook (any receiver, with bearer, basic or header auth, a body template and optional HMAC signing) or to an Ascender or AWX job template (through the template's own webhook receiver, so no user is needed), one message per run, drift told apart from a commit by the application's own folder in git, queued and retried without one receiver holding up the others, its changes listed by name and never with a field's value; `GET /api/v1/webhooks` shows each one's last send, `GET /api/v1/webhooks/{id}` its last 50, and `POST /api/v1/webhooks/{id}/test` sends a test (see `docs/webhooks.md`).
- Metrics `unified_gitops_git_requests_total{project,operation,outcome}` and `unified_gitops_git_request_duration_seconds`: every clone, pull and rollback fetch this instance makes to a git server, as `unified_gitops_connector_calls_total` counts those to the systems.
- The web UI from unified-ui 0.3.0: Webhooks pages, live ages, and requests to repositories on the Overview.

### Changed

- **Breaking (who runs the image):** the image no longer bundles a demo configuration or connectors (`/app/config`, `/app/connectors`); mount your configuration at `/app/config` or set `CONFIG_DIR`, and take connectors from a project such as [unified-connectors](https://github.com/OpusProjects/unified-connectors), which now holds the SDK and the `kv` example.

## [0.1.0] - 2026-10-26

First version: GitOps for anything with an API.

### Added

- Applications: one live system each (a connector, its config and credentials) and a folder of desired state as YAML in a git project, checked on an interval and applied on demand or with `auto_sync`.
- A diff that belongs to the core: objects matched on each kind's key, only the fields git declares compared, kinds applied in `depends_on` order, and deletes only with `prune`.
- Connectors as plain scripts with a small contract (`describe`, `list`, `apply`) and a Python SDK; writes allowed only on `apply`.
- Drift detection, a local copy of each system's settings, a plan before every apply, run history with diffs, and rollback to an older commit.
- Configuration as code, one item per file, validated strictly, reloadable live and pushable over the configuration API.
- API keys and LDAP sign-in, secrets from env or Vault, Prometheus metrics, and the web UI from unified-ui 0.2.0.

[0.4.0]: https://github.com/OpusProjects/unified-gitops/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/OpusProjects/unified-gitops/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/OpusProjects/unified-gitops/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/OpusProjects/unified-gitops/releases/tag/v0.1.0
