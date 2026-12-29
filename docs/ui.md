# Web UI

The image serves a web UI on the same address as the API: open the instance in a browser, sign in,
and see every project's pulls, every API's and script's runs with their steps and output (and run
them, or dry-run them, by hand), every webhook's sends, and the credentials, metrics and
configuration behind them.

The UI lives in this repository, in `ui/`, and is released with the service: the image holds the UI
of the same commit. What it shares with unified-api's UI comes from the packages of
[ui](https://github.com/OpusProjects/ui).

## Turning it on

```yaml
# config.yaml
server:
  ui:
    enabled: true
    assets_dir: "/usr/share/unified-gitops/ui"   # where the image puts the build
```

`assets_dir` needs `enabled: true` (the UI signs in through the login page) and is restart-only.

| Path                                      | With a UI                                         | Without              |
| ----------------------------------------- | ------------------------------------------------- | -------------------- |
| `/` and any page of the UI                | the UI                                            | `/` redirects to Swagger |
| `/assets/*`                               | the UI's files, cached for good                   | 404                  |
| `/metrics`                                | the Metrics page for a browser, text for Prometheus | text               |
| `/api/...`, `/swagger-ui/`, `/api-docs/`  | unchanged; an unknown API path is a JSON 404       | unchanged            |

## Signing in

The login page is `/api/v1/login`: an API key, or LDAP when configured (see ldap-login.md). A call
without a session sends the browser there with `?next=` set to the page it was on. A restricted key
or LDAP rule sees only its projects and their APIs and scripts; webhooks, credentials and the
configuration are admin-only and leave the menu.

A session lasts one hour (`server.ui.session_ttl_seconds`). A minute before the end, the page counts
down, and **Stay signed in** starts the hour again, up to 12 hours after the sign-in.

The session cookie is `ugitops_session`, so signing in to unified-gitops and unified-api on the same
host (different ports) keeps two separate sessions.

## Ordering and filtering a table

Click a column's name to order the table by it, either way, or to filter it: by a text, or by ticking
the values you want. Filters of several columns add up, and **Clear filters** under the table takes
them all off.

## Working on the UI

Its code is in `ui/`, beside the API it shows. [CONTRIBUTING.md](../CONTRIBUTING.md#working-on-the-web-ui)
says how to run it against a local service, its checks, and how to regenerate the API types.
