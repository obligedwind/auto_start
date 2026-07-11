use std::fs;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::app_paths;

static SETTINGS_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn settings_lock() -> &'static Mutex<()> {
    SETTINGS_LOCK.get_or_init(|| Mutex::new(()))
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub auto_cleanup_invalid_items: bool,
    pub backup_before_operations: bool,
    #[serde(default)]
    pub show_services: bool,
    #[serde(default)]
    pub show_scheduled_tasks: bool,
    pub theme: String,
    pub language: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_cleanup_invalid_items: true,
            backup_before_operations: false,
            show_services: false,
            show_scheduled_tasks: false,
            theme: "system".to_string(),
            language: "zh-CN".to_string(),
        }
    }
}

pub fn get_settings() -> AppSettings {
    let _guard = settings_lock()
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    read_settings().unwrap_or_default()
}

pub fn update_settings(patch: AppSettingsPatch) -> Result<AppSettings, Box<dyn std::error::Error>> {
    let _guard = settings_lock()
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let mut settings = read_settings().unwrap_or_default();
    if let Some(value) = patch.auto_cleanup_invalid_items {
        settings.auto_cleanup_invalid_items = value;
    }
    if let Some(value) = patch.backup_before_operations {
        settings.backup_before_operations = value;
    }
    if let Some(value) = patch.show_services {
        settings.show_services = value;
    }
    if let Some(value) = patch.show_scheduled_tasks {
        settings.show_scheduled_tasks = value;
    }
    if let Some(value) = patch.theme {
        if !matches!(value.as_str(), "system" | "light" | "dark") {
            return Err("theme must be system, light, or dark".into());
        }
        settings.theme = value;
    }
    if let Some(value) = patch.language {
        if !matches!(value.as_str(), "zh-CN" | "en-US") {
            return Err("language must be zh-CN or en-US".into());
        }
        settings.language = value;
    }
    write_settings(&settings)?;
    Ok(settings)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsPatch {
    pub auto_cleanup_invalid_items: Option<bool>,
    pub backup_before_operations: Option<bool>,
    pub show_services: Option<bool>,
    pub show_scheduled_tasks: Option<bool>,
    pub theme: Option<String>,
    pub language: Option<String>,
}

fn read_settings() -> Result<AppSettings, Box<dyn std::error::Error>> {
    let path = settings_path()?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }
    let text = fs::read_to_string(path)?;
    if text.trim().is_empty() {
        return Ok(AppSettings::default());
    }
    let mut value: serde_json::Value = serde_json::from_str(&text)?;
    if let Some(object) = value.as_object_mut() {
        if let Some(legacy) = object.get("showServicesAndTasks").cloned() {
            object
                .entry("showServices")
                .or_insert_with(|| legacy.clone());
            object
                .entry("showScheduledTasks")
                .or_insert(serde_json::Value::Bool(false));
        }
    }
    Ok(serde_json::from_value(value)?)
}

fn write_settings(settings: &AppSettings) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(settings)?)?;
    Ok(())
}

pub fn settings_path() -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    Ok(app_paths::config_dir()?.join("settings.json"))
}
