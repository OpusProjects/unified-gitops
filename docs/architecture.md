# Architecture

A hexagonal monolith, the same shape as unified-api: one binary, ports and adapters inside.
Dependency direction: `adapters → application → ports → domain`, never the reverse.

```
src/
├── domain/        pure types and rules: the items (Api, Script, Webhook), triggers and globs,
│                  run records (run.rs)
├── application/   use cases: projects (pull and tell), actions (which items a commit runs,
│                  and running them), webhooks (which events a pull has), login, config reload
├── ports/         traits: GitPort, ProcessPort, SecretsPort, DirectoryPort…
└── adapters/
    ├── in/        HTTP (axum handlers, auth, sessions, metrics, UI assets) and the scheduler
    └── out/       git, script processes, secrets (env, Vault), LDAP, config store
```

A pull lives in `application/projects.rs` and nowhere else: the HTTP handler (sync), the scheduler
and the boot clones all call it, and it hands the commits it brought to `application/actions.rs`,
which decides which items run. Every outbound request, a webhook's or an API's, is built and sent by
`http-rs`, a shared crate. A pull and a run each take one configuration snapshot, so a reload in the
middle cannot mix an old item with a new credential.

## Shared with unified-api

unified-gitops started as a copy of unified-api 0.34.0 with the inventory removed. Credential resolution,
LDAP sign-in, API keys, browser sessions, git checkouts and their pulls, the web layer, metrics, the
environment of scripts, the configuration folder, HTTP requests and webhooks come from
[libs](https://github.com/OpusProjects/libs), pinned by tag in `Cargo.toml` and re-exported under their old
module paths:

| Crate             | What it provides                                             | Re-exported here as |
| ----------------- | ------------------------------------------------------------ | ------------------- |
| `secrets-rs` | `Credential`, `SecretsPort`, env and Vault adapters, cache, `build_chain` | `domain::credential`, `ports::secrets`, `adapters::out::secrets` |
| `auth-rs`    | `DirectoryPort`, `LdapDirectory`, `LdapConfig<R>`, the login use case | `ports::directory`, `adapters::out::directory`, `application::login` |
| `auth-rs` (`http`) | API keys: their secrets, roles, registry and middleware; session store, CSRF, form layer | `adapters::in::http::auth`, `adapters::in::http::session`, `domain::api_key` |
| `git-rs`     | `GitPort`, `CliGit`: clone, pull, commits, export, address redaction | `ports::git`, `adapters::out::git::cli`, `domain::project` |
| `projects-rs` | The steps of a pull (credential, lock, time limit), its metrics, sync health and history | `application::projects`, `domain::sync_health` |
| `web-rs`     | `ApiError`, `ErrorBody`, audit events, the router around the routes (sign-in, the web UI, CORS, body limit, access log), route help from the OpenAPI document, the browsable pages, the sign-in form, what a credential shows | `http::error`, `http::audit`, `http::routes`, `http::spec`, `http::html`, `http::login`, `http::credentials` |
| `metrics-rs` | The metrics recorder, the request metrics, the process's own, who may read `/metrics` | `http::metrics`, `http::routes` |
| `cron-rs`    | Cron expressions, checked when the configuration loads, and their next times | the scheduler and the checks of `config` call it |
| `connectors-rs` | The environment a script starts with, starting it, Python virtualenvs | `adapters::out::process`, `adapters::out::python`, `ports::venv` |
| `config-rs`  | The configuration folder: strict YAML, its store, what a reload changed, the configuration API | `domain::yaml`, `http::config`, `ports::config_store`, `adapters::out::config` |
| `http-rs`    | An HTTP request in YAML: its checks, templates, authentication, signature, retries and transport | `domain::webhook`, `domain::api` |
| `webhooks-rs` | The webhook in YAML, its messages, the queue and the history of sends | `domain::webhook`, `application::webhooks` |
| `logs-rs`    | The start of the log: its level, and text or JSON | `main.rs` calls it |

What stays here is this service's own: the load-time checks on a credential (`CredentialRules`) and
the access rule type (`projects`) with what it grants, `Permissions`, the fields of api_keys.yaml
and the session cookie's name. These other parts are still the same code
as unified-api's, copied, and should stay the same:

| Part               | Where                                                       |
| ------------------ | ----------------------------------------------------------- |
| Project pulls      | `application/projects.rs` (what happens around a pull)       |
| Scheduler basics   | jitter, backoff, panic supervisor, reload generations       |
| HTTP conventions   | health shapes                                                |
| Users page         | `http/users.rs` (fields are each service's own scopes)      |
| Configuration      | strict loading, live reload                                   |

What is gitops' own: the items and their runs, the script runner, and the HTTP
routes over them.
