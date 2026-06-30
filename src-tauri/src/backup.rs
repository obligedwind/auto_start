use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::app_paths;
use crate::managed_launch;
use crate::settings;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupSnapshot {
    version: u32,
    created_at: String,
    settings: settings::AppSettings,
    managed_launches: Vec<managed_launch::ManagedLaunchConfig>,
}

pub fn export_backup() -> Result<String, Box<dyn std::error::Error>> {
    let created_at = OffsetDateTime::now_utc().format(&Rfc3339)?;
    let snapshot = BackupSnapshot {
        version: 1,
        created_at: created_at.clone(),
        settings: settings::get_settings(),
        managed_launches: managed_launch::read_configs()?,
    };
    let dir = app_paths::backup_dir()?;
    fs::create_dir_all(&dir)?;
    let file_name = format!(
        "auto-start-backup-{}.json",
        created_at
            .chars()
            .map(|char| if char.is_ascii_alphanumeric() {
                char
            } else {
                '-'
            })
            .collect::<String>()
    );
    let path = dir.join(file_name);
    fs::write(&path, serde_json::to_string_pretty(&snapshot)?)?;
    Ok(path.to_string_lossy().to_string())
}

pub fn restore_backup(path: String) -> Result<(), Box<dyn std::error::Error>> {
    let backup_path = PathBuf::from(path);
    let snapshot: BackupSnapshot = serde_json::from_str(&fs::read_to_string(backup_path)?)?;
    settings::update_settings(settings::AppSettingsPatch {
        auto_cleanup_invalid_items: Some(snapshot.settings.auto_cleanup_invalid_items),
        backup_before_operations: Some(snapshot.settings.backup_before_operations),
        show_system_items: Some(snapshot.settings.show_system_items),
        show_services_and_tasks: Some(snapshot.settings.show_services_and_tasks),
        theme: Some(snapshot.settings.theme),
        language: Some(snapshot.settings.language),
    })?;
    let config_path = managed_launch::config_path()?;
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        config_path,
        serde_json::to_string_pretty(&snapshot.managed_launches)?,
    )?;
    managed_launch::sync_launcher_registration()?;
    Ok(())
}
