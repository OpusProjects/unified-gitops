use serde_json::Value;

// config-rs's strict reader, under this service's name (see its `yaml` module).
pub fn to_json(doc: &str) -> Result<Value, String> {
    config_rs::yaml::to_json(doc, env!("CARGO_PKG_NAME"))
}
