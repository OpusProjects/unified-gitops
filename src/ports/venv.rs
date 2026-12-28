// VenvPort — keep a project's Python virtualenv in step with the
// `requirements.txt` in its checkout. The port, its types and where a virtualenv
// lives (`<projects.dir>/.venvs/<project>`, outside the checkout, which a pull
// resets) come from connectors-rs, shared with unified-api; re-exported here so
// the ports layer still lists every interface the application depends on.
pub use connectors_rs::venv::{MockVenv, VenvError, VenvFuture, VenvOutcome, VenvPort, bin_dir};
