// How the pulls of each project go: the last attempt, the last success, the
// streak of failures, and a history of the last ones. They live in projects-rs,
// shared with unified-api; re-exported here so the rest of the service names
// them as before.
pub use projects_rs::{HISTORY, RunTrigger, SyncHealth};

// Aliases and not re-exports: both are generic over what else a service keeps
// about a run, which here is nothing. An alias fixes that, so a plain
// `SyncHealthRegistry::new()` needs no type written beside it.
pub type RunRecord = projects_rs::RunRecord;
pub type SyncHealthRegistry = projects_rs::SyncHealthRegistry;
