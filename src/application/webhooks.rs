use std::collections::HashMap;
use std::ops::Deref;

use dashmap::DashMap;
use serde_json::{Map, Value, json};
use webhooks_rs::Service;

use crate::domain::unix_now as now;
use crate::domain::webhook::{About, Checkout, Event, Webhook, wants};
use crate::ports::git::CommitRange;

pub use webhooks_rs::rfc3339;
pub type Delivery = webhooks_rs::Delivery<About>;
pub type Job = webhooks_rs::Job<Checkout>;

// How much of a failure a message carries.
const MESSAGE_ERROR_CHARS: usize = 500;

fn service() -> Service {
    Service {
        user_agent: concat!("unified-gitops/", env!("CARGO_PKG_VERSION")).to_string(),
        event_header: "X-Unified-Gitops-Event".to_string(),
        metrics_prefix: "unified_gitops".to_string(),
    }
}

// The queue of messages, and which projects' pulls are failing, as told so far.
pub struct Dispatcher {
    queue: webhooks_rs::Dispatcher<Checkout>,
    pub pulls: PullStates,
}

impl Default for Dispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl Dispatcher {
    pub fn new() -> Self {
        Self {
            queue: webhooks_rs::Dispatcher::new(service()),
            pulls: PullStates::default(),
        }
    }
}

impl Deref for Dispatcher {
    type Target = webhooks_rs::Dispatcher<Checkout>;

    fn deref(&self) -> &Self::Target {
        &self.queue
    }
}

// What a "Send test" has of a real message: the project, and no commit.
pub fn test_job(id: &str, webhook: &Webhook, base_url: Option<&str>) -> Job {
    let own = Map::from_iter([
        ("project".to_string(), json!(webhook.topic.project)),
        ("revision".to_string(), Value::Null),
        ("revision_short".to_string(), Value::Null),
    ]);
    Job::test(id, webhook, base_url, own)
}

// Projects whose pulls are failing, and since when (unix seconds). A failure
// is told when a project starts failing and a success when it stops. Kept apart
// from the project's sync_health on purpose: health counts every attempt,
// this remembers what was TOLD, so a failure before the webhooks could send
// (or before a webhook asked for it) still ends in a recovery that matches.
#[derive(Default)]
pub struct PullStates {
    failing: DashMap<String, u64>,
}

impl PullStates {
    // A pull failed. True when the project was not failing before.
    pub fn failed(&self, project: &str) -> bool {
        match self.failing.entry(project.to_string()) {
            dashmap::Entry::Vacant(entry) => {
                entry.insert(now());
                true
            }
            dashmap::Entry::Occupied(_) => false,
        }
    }

    // A pull worked. Since when it had been failing, if it had.
    pub fn succeeded(&self, project: &str) -> Option<u64> {
        self.failing.remove(project).map(|(_, since)| since)
    }
}

// What one pull of a project has to tell.
pub enum PullEvent<'a> {
    CommitPulled {
        // HEAD before the pull.
        from: &'a str,
        // None when git could not list what came in.
        range: Option<&'a CommitRange>,
    },
    PullFailed {
        error: &'a str,
        consecutive_failures: u32,
    },
    PullRecovered {
        failing_seconds: u64,
    },
}

impl PullEvent<'_> {
    fn event(&self) -> Event {
        match self {
            PullEvent::CommitPulled { .. } => Event::CommitPulled,
            PullEvent::PullFailed { .. } => Event::PullFailed,
            PullEvent::PullRecovered { .. } => Event::PullRecovered,
        }
    }
}

pub struct PullOutcome<'a> {
    pub project: &'a str,
    pub description: Option<&'a str>,
    // server.url, for a link to the project in the UI.
    pub base_url: Option<&'a str>,
    // The commit the checkout is at now.
    pub revision: Option<&'a str>,
    pub event: PullEvent<'a>,
}

// Commits listed in one message, and how much of each subject: enough to
// say what changed, not a changelog.
pub const MESSAGE_COMMITS: usize = 20;
const MESSAGE_SUBJECT_CHARS: usize = 200;
// Changed paths listed in one message: a reformat of the whole repository
// would otherwise make it as large as the tree.
const MESSAGE_FILES: usize = 200;

// A project event's message: the envelope every event has (event, project,
// description, revision, at, url, webhook), with what the event adds. Commit
// authors and subjects leave this process, as in any git host's push
// webhook; file contents never do.
pub fn pull_message(o: &PullOutcome<'_>) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("event".into(), json!(o.event.event().as_str()));
    m.insert("project".into(), json!(o.project));
    m.insert("description".into(), json!(o.description));
    m.insert("revision".into(), json!(o.revision));
    m.insert(
        "revision_short".into(),
        json!(o.revision.map(|r| r.chars().take(7).collect::<String>())),
    );
    match &o.event {
        PullEvent::CommitPulled { from, range } => {
            m.insert("previous_revision".into(), json!(from));
            let commits: Vec<Value> = range
                .map(|r| {
                    r.commits
                        .iter()
                        .take(MESSAGE_COMMITS)
                        .map(|c| {
                            json!({
                                "revision": c.revision,
                                "author": c.author,
                                "message": c.message.chars().take(MESSAGE_SUBJECT_CHARS).collect::<String>(),
                                "at": rfc3339(c.at),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            m.insert("commits".into(), Value::Array(commits));
            m.insert(
                "more_commits".into(),
                json!(range.is_none_or(|r| r.more || r.commits.len() > MESSAGE_COMMITS)),
            );
            m.insert("forced".into(), json!(range.is_some_and(|r| r.forced)));
            // The paths the commits touched; null when git could not list
            // them.
            m.insert(
                "files".into(),
                json!(
                    range
                        .and_then(|r| r.paths.as_deref())
                        .map(|paths| { paths.iter().take(MESSAGE_FILES).collect::<Vec<_>>() })
                ),
            );
        }
        PullEvent::PullFailed {
            error,
            consecutive_failures,
        } => {
            let error: String = error.chars().take(MESSAGE_ERROR_CHARS).collect();
            m.insert("errors".into(), json!([error]));
            m.insert("consecutive_failures".into(), json!(consecutive_failures));
        }
        PullEvent::PullRecovered { failing_seconds } => {
            m.insert("failing_seconds".into(), json!(failing_seconds));
        }
    }
    m.insert("at".into(), json!(rfc3339(now())));
    m.insert(
        "url".into(),
        json!(
            o.base_url
                .map(|base| format!("{base}/projects/{}", o.project))
        ),
    );
    m
}

// After a pull: queues its event for every webhook that wants it from this
// project (for a commit, one whose trigger selects a file it touched).
pub fn after_pull(
    dispatcher: &Dispatcher,
    webhooks: &HashMap<String, Webhook>,
    outcome: &PullOutcome<'_>,
) {
    let event = outcome.event.event();
    let files = match &outcome.event {
        PullEvent::CommitPulled { range, .. } => range.and_then(|r| r.paths.as_deref()),
        _ => None,
    };
    dispatcher.tell(
        webhooks,
        |webhook| wants(webhook, event, outcome.project, files),
        || pull_message(outcome),
    );
}

#[cfg(test)]
mod tests {

    // The shape chrono gave before the move to jiff: whole seconds, UTC, Z.
    #[test]
    fn times_are_whole_seconds_in_utc() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_763_373_600), "2025-11-17T10:00:00Z");
    }
    use super::*;
    fn payload(w: &Webhook, m: &Map<String, Value>) -> Result<http_rs::Payload, String> {
        Ok(webhooks_rs::message::payload(w, m, &service().event_header))
    }

    fn outcome_message() -> Map<String, Value> {
        let range = CommitRange {
            commits: vec![crate::ports::git::Commit {
                revision: "0123456789abcdef".into(),
                author: "Jane".into(),
                message: "feat: add jane".into(),
                at: 1_700_000_000,
            }],
            more: false,
            forced: false,
            paths: Some(vec!["users/jane.json".into()]),
            fetched: false,
        };
        pull_message(&PullOutcome {
            project: "prj",
            description: Some("Infra"),
            base_url: Some("https://gitops.example.com"),
            revision: Some("0123456789abcdef"),
            event: PullEvent::CommitPulled {
                from: "fedcba9876543210",
                range: Some(&range),
            },
        })
    }

    fn webhook(yaml: &str) -> Webhook {
        serde_saphyr::from_str(&format!("project: prj\nevents: [commit_pulled]\n{yaml}")).unwrap()
    }

    #[test]
    fn a_commit_message_names_commits_and_files_never_contents() {
        let m = outcome_message();
        assert_eq!(m["event"], json!("commit_pulled"));
        assert_eq!(m["revision_short"], json!("0123456"));
        assert_eq!(m["commits"][0]["author"], json!("Jane"));
        assert_eq!(m["files"], json!(["users/jane.json"]));
        assert_eq!(m["more_commits"], json!(false));
        assert_eq!(m["url"], json!("https://gitops.example.com/projects/prj"));
        // Every field a message has is one a template may name.
        for key in m.keys() {
            assert!(
                crate::domain::webhook::EVENT_FIELDS.contains(&key.as_str()),
                "{key}"
            );
        }
    }

    #[test]
    fn the_body_is_shaped_by_its_template_and_content_type() {
        let m = outcome_message();
        let plain = payload(&webhook("webhook:\n  url: https://x\n"), &m).unwrap();
        let (bytes, mime) = plain.body.unwrap();
        assert_eq!(mime, "application/json");
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap(),
            Value::Object(m.clone())
        );
        assert_eq!(plain.headers[0].1, "commit_pulled");

        let shaped = payload(
            &webhook("webhook:\n  url: https://x\n  body:\n    limit: vcenter\n    extra_vars: {gitops: $event, files: $event.files}\n    text: \"$event.project at $event.revision_short\"\n"),
            &m,
        )
        .unwrap();
        let body: Value = serde_json::from_slice(&shaped.body.unwrap().0).unwrap();
        assert_eq!(body["limit"], "vcenter");
        assert_eq!(body["extra_vars"]["gitops"]["project"], "prj");
        assert_eq!(body["extra_vars"]["files"], json!(["users/jane.json"]));
        assert_eq!(body["text"], "prj at 0123456");

        let form = payload(
            &webhook("webhook:\n  url: https://x\n  content_type: form\n  body: {project: $event.project, files: $event.files}\n"),
            &m,
        )
        .unwrap();
        let (bytes, mime) = form.body.unwrap();
        assert_eq!(mime, "application/x-www-form-urlencoded");
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            "files=%5B%22users%2Fjane.json%22%5D&project=prj"
        );

        let text = payload(
            &webhook("webhook:\n  url: https://x\n  content_type: text\n  body: \"$event.project changed\"\n"),
            &m,
        )
        .unwrap();
        assert_eq!(text.body.unwrap().0, b"prj changed");

        let get = payload(&webhook("webhook:\n  url: https://x\n  method: GET\n"), &m).unwrap();
        assert!(get.body.is_none());
    }

    #[test]
    fn a_failing_project_is_told_once_and_its_recovery_once() {
        let pulls = PullStates::default();
        assert!(pulls.failed("p"));
        assert!(!pulls.failed("p"));
        assert!(pulls.succeeded("p").is_some());
        assert!(pulls.succeeded("p").is_none());
    }
}
