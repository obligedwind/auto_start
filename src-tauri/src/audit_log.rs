use std::fs::{self, OpenOptions};
use std::io::Write;

use serde::Serialize;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::{app_paths, elevation};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub timestamp: String,
    pub action: String,
    pub actor_mode: String,
    pub source: String,
    pub item_id: String,
    pub item_name: String,
    pub before: Value,
    pub after: Value,
    pub result: String,
    pub error: Option<String>,
}

pub fn append_entry(
    action: &str,
    source: &str,
    item_id: &str,
    item_name: &str,
    before: Value,
    after: Value,
    result: &str,
    error: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let entry = AuditEntry {
        timestamp: OffsetDateTime::now_utc().format(&Rfc3339)?,
        action: action.to_string(),
        actor_mode: if elevation::is_elevated() {
            "admin".to_string()
        } else {
            "standard".to_string()
        },
        source: source.to_string(),
        item_id: item_id.to_string(),
        item_name: item_name.to_string(),
        before,
        after,
        result: result.to_string(),
        error,
    };

    let log_dir = app_paths::log_dir()?;
    fs::create_dir_all(&log_dir)?;
    let log_path = log_dir.join("audit.jsonl");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;
    writeln!(file, "{}", serde_json::to_string(&entry)?)?;
    Ok(())
}
