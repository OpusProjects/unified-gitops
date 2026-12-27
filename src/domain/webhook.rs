use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use webhooks_rs::{Message, Topic};

use crate::domain::trigger::PathFilter;

pub use webhooks_rs::ContentType;
pub type Webhook = webhooks_rs::Webhook<Checkout>;

// Which project's events a webhook tells, and for a commit which files.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkout {
    // The watched project whose events it tells.
    pub project: String,
    // For commit_pulled: only commits touching these files are told.
    #[serde(default)]
    pub trigger: PathFilter,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct About {
    // The project it was about.
    pub project: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct Shown {
    /// The watched project whose events it tells
    pub project: String,
    /// For commit_pulled: the files a commit must touch to be told; empty
    /// for every commit
    pub paths: Vec<String>,
    pub ignore_paths: Vec<String>,
}

impl Topic for Checkout {
    type Event = Event;
    type About = About;
    type Shown = Shown;
    const FIELDS: &'static [&'static str] = &["project", "trigger"];
    const EVENT_FIELDS: &'static [&'static str] = &EVENT_FIELDS;

    fn errors(&self, events: &[Event]) -> Vec<String> {
        let mut errors = Vec::new();
        if !self.trigger.is_everything() && !events.contains(&Event::CommitPulled) {
            errors.push(
                "trigger filters the files of a commit: it needs the commit_pulled event"
                    .to_string(),
            );
        }
        errors.extend(self.trigger.errors("trigger"));
        errors
    }

    fn about(message: &Message) -> About {
        let project = message.get("project").and_then(Value::as_str);
        About {
            project: project.map(str::to_string),
        }
    }

    fn shown(&self) -> Shown {
        Shown {
            project: self.project.clone(),
            paths: self.trigger.paths.clone(),
            ignore_paths: self.trigger.ignore_paths.clone(),
        }
    }
}

// Whether a webhook tells `event` of `project`. A commit is told only when it
// touched a file the trigger selects; `files` None (git could not list them)
// is told, rather than silently dropped.
pub fn wants(webhook: &Webhook, event: Event, project: &str, files: Option<&[String]>) -> bool {
    let Checkout {
        project: watched,
        trigger,
    } = &webhook.topic;
    webhook.tells(event)
        && watched == project
        && (event != Event::CommitPulled
            || trigger.is_everything()
            || files.is_none_or(|f| !trigger.select(f).is_empty()))
}

// What happened to a project's checkout (one pull produces at most one), or
// to a run of one of its items (application::actions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    // A pull brought new commits into a project's checkout.
    CommitPulled,
    // A project's repository could not be pulled: the checkout stays on the
    // commit it has.
    PullFailed,
    // Pulls work again after failing.
    PullRecovered,
    // A run of an API item of the project: every one that worked, every one
    // that failed, and the first that worked after failures.
    ApiSucceeded,
    ApiFailed,
    ApiRecovered,
    // The same for its script items.
    ScriptSucceeded,
    ScriptFailed,
    ScriptRecovered,
}

impl Event {
    pub fn as_str(self) -> &'static str {
        match self {
            Event::CommitPulled => "commit_pulled",
            Event::PullFailed => "pull_failed",
            Event::PullRecovered => "pull_recovered",
            Event::ApiSucceeded => "api_succeeded",
            Event::ApiFailed => "api_failed",
            Event::ApiRecovered => "api_recovered",
            Event::ScriptSucceeded => "script_succeeded",
            Event::ScriptFailed => "script_failed",
            Event::ScriptRecovered => "script_recovered",
        }
    }
}

// The fields of an event message, which `$event.<field>` may name: every
// event has the envelope, and each adds its own (null where it has none).
// Checked at load, so a typo fails the push, not a send.
pub const EVENT_FIELDS: [&str; 22] = [
    "event",
    "project",
    "description",
    "revision",
    "revision_short",
    "errors",
    "at",
    "url",
    "webhook",
    "previous_revision",
    "commits",
    "more_commits",
    "forced",
    "files",
    "consecutive_failures",
    "failing_seconds",
    "item",
    "kind",
    "trigger",
    "ok",
    "steps",
    "duration_ms",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(yaml: &str) -> Webhook {
        serde_saphyr::from_str(yaml).unwrap()
    }

    const BASE: &str = "project: p\nevents: [commit_pulled, pull_failed]\n";

    #[test]
    fn a_webhook_needs_only_a_project_events_and_a_url() {
        let n = parse(&format!("{BASE}webhook:\n  url: https://x.example.com/h\n"));
        assert!(n.errors("n").is_empty(), "{:?}", n.errors("n"));
        assert!(n.enabled);
        assert_eq!(n.webhook.http.method_or("POST"), "POST");
        assert_eq!(n.webhook.content_type, ContentType::Json);
        assert_eq!(n.retry.attempts, 4);
        assert_eq!(n.destination(), "https://x.example.com");
    }

    #[test]
    fn every_option_parses() {
        let n = parse(&format!(
            "{BASE}description: All of it\nenabled: false\nlabels: {{team: ops}}\ntrigger:\n  paths: [vcenter/**]\n  ignore_paths: ['**/*.md']\ncredential: cred-hook\ntimeout_seconds: 10\nretry: {{attempts: 2, backoff: fixed, initial_delay_seconds: 5, max_delay_seconds: 5}}\nwebhook:\n  url: https://jobs.example.com/api/v2/job_templates/42/launch/\n  method: POST\n  headers: {{X-Team: ops}}\n  query: {{dry: 'false'}}\n  auth: bearer\n  signature: {{header: X-Signature, algorithm: sha512, encoding: base64, timestamp_header: X-Timestamp}}\n  success_status: [201]\n  retry_on_status: [503]\n  follow_redirects: true\n  tls: {{ca_file: /etc/ca.pem, client_credential: cred-mtls}}\n  proxy: http://proxy:3128\n  rate_limit: {{requests: 5, per_seconds: 1}}\n  content_type: json\n  body:\n    limit: vcenter\n    extra_vars: {{gitops: $event, site: madrid}}\n  wait:\n    url: https://jobs.example.com$response.url\n    until: $poll.status == successful\n    fail_if: $poll.status in [failed, error, canceled]\n    interval_seconds: 5\n    timeout_seconds: 600\n"
        ));
        assert!(n.errors("n").is_empty(), "{:?}", n.errors("n"));
        assert!(!n.enabled);
        assert_eq!(n.credentials(), ["cred-hook", "cred-mtls"]);
    }

    #[test]
    fn templates_and_shapes_are_checked() {
        let n = parse(&format!(
            "{BASE}webhook:\n  url: https://x.example.com\n  body: {{a: $event.projcet, b: $file}}\n"
        ));
        let errors = n.errors("n").join("\n");
        assert!(errors.contains("$event.projcet"), "{errors}");
        assert!(errors.contains("$file"), "{errors}");
        let n = parse(&format!(
            "{BASE}webhook:\n  url: https://x.example.com\n  content_type: form\n  body: [a]\n"
        ));
        assert!(n.errors("n").join("").contains("must be a mapping"));
        let n = parse(&format!(
            "{BASE}webhook:\n  url: https://x.example.com\n  content_type: text\n  body: {{a: 1}}\n"
        ));
        assert!(n.errors("n").join("").contains("must be text"));
        let n = parse(&format!(
            "{BASE}webhook:\n  url: https://x.example.com\n  method: GET\n  body: x\n"
        ));
        assert!(n.errors("n").join("").contains("GET sends none"));
    }

    #[test]
    fn unknown_keys_fail_in_either_half_of_the_block() {
        for yaml in [
            format!("{BASE}webhook:\n  url: https://x\n  bdoy: x\n"),
            format!("{BASE}webhook:\n  url: https://x\n  tls: {{cafile: x}}\n"),
            format!("{BASE}type: webhook\nwebhook:\n  url: https://x\n"),
            "project: p\nevents: [drift_detected]\nwebhook:\n  url: https://x\n".to_string(),
        ] {
            assert!(serde_saphyr::from_str::<Webhook>(&yaml).is_err(), "{yaml}");
        }
    }

    #[test]
    fn wants_filters_on_project_event_and_files() {
        let n = parse(&format!(
            "{BASE}trigger: {{paths: [users/**]}}\nwebhook:\n  url: https://x\n"
        ));
        let touched =
            |files: &[&str]| -> Vec<String> { files.iter().map(|f| f.to_string()).collect() };
        assert!(wants(
            &n,
            Event::CommitPulled,
            "p",
            Some(&touched(&["users/a.json"]))
        ));
        assert!(!wants(
            &n,
            Event::CommitPulled,
            "p",
            Some(&touched(&["roles/r.json"]))
        ));
        assert!(wants(&n, Event::CommitPulled, "p", None));
        assert!(!wants(&n, Event::CommitPulled, "q", None));
        assert!(wants(&n, Event::PullFailed, "p", None));
        assert!(!wants(&n, Event::PullRecovered, "p", None));
        let off = parse(&format!(
            "{BASE}enabled: false\nwebhook:\n  url: https://x\n"
        ));
        assert!(!wants(&off, Event::PullFailed, "p", None));
        let no_commits = parse(
            "project: p\nevents: [pull_failed]\ntrigger: {paths: [a]}\nwebhook:\n  url: https://x\n",
        );
        assert!(
            no_commits
                .errors("n")
                .join("")
                .contains("needs the commit_pulled event")
        );
    }
}
