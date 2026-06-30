use std::collections::BTreeMap;
use std::fs;
use std::process::Command;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
use winreg::RegKey;

use crate::app_paths;
use crate::audit_log;

const LAUNCHER_VALUE_NAME: &str = "Auto Start Managed Launcher";
const HKCU_RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagedLaunchConfig {
    pub id: String,
    pub name: String,
    pub target_path: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub working_directory: String,
    #[serde(default)]
    pub environment: BTreeMap<String, String>,
    #[serde(default)]
    pub delay_seconds: u32,
    #[serde(default)]
    pub order_index: u32,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    pub created_at: String,
    pub updated_at: String,
}

pub fn add_managed_launch(
    name: String,
    target_path: String,
    args: Vec<String>,
    working_directory: String,
    environment: BTreeMap<String, String>,
    delay_seconds: u32,
    enabled: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut configs = read_configs()?;
    let now = now_string()?;
    let next_order = configs
        .iter()
        .map(|config| config.order_index)
        .max()
        .unwrap_or(0)
        + 1;
    let config = ManagedLaunchConfig {
        id: format!("managed:{}", slugify(&name, &now)),
        name: name.clone(),
        target_path,
        args,
        working_directory,
        environment,
        delay_seconds,
        order_index: next_order,
        enabled,
        created_at: now.clone(),
        updated_at: now,
    };
    let after = serde_json::to_value(&config)?;

    configs.push(config);
    write_configs(&configs)?;
    ensure_launcher_registered()?;
    audit_log::append_entry(
        "add_managed_launch",
        "managed",
        "",
        &name,
        json!(null),
        after,
        "success",
        None,
    )?;
    Ok(())
}

pub fn set_enabled(id: &str, enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    let mut configs = read_configs()?;
    let Some(config) = configs.iter_mut().find(|config| config.id == id) else {
        return Err("managed launch config was not found".into());
    };
    let before = json!({ "enabled": config.enabled });
    config.enabled = enabled;
    config.updated_at = now_string()?;
    let after = json!({ "enabled": config.enabled });
    let name = config.name.clone();
    write_configs(&configs)?;
    ensure_launcher_registered()?;
    audit_log::append_entry(
        if enabled {
            "enable_managed_launch"
        } else {
            "disable_managed_launch"
        },
        "managed",
        id,
        &name,
        before,
        after,
        "success",
        None,
    )?;
    Ok(())
}

pub fn remove(id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut configs = read_configs()?;
    let Some(index) = configs.iter().position(|config| config.id == id) else {
        return Err("managed launch config was not found".into());
    };
    let config = configs.remove(index);
    write_configs(&configs)?;
    audit_log::append_entry(
        "remove_managed_launch",
        "managed",
        id,
        &config.name,
        serde_json::to_value(&config)?,
        json!(null),
        "success",
        None,
    )?;
    if configs.is_empty() {
        remove_launcher_registration()?;
    }
    Ok(())
}

pub fn cleanup_invalid_configs() -> Result<usize, Box<dyn std::error::Error>> {
    let configs = read_configs()?;
    let before_count = configs.len();
    let valid = configs
        .into_iter()
        .filter(|config| std::path::Path::new(&config.target_path).is_file())
        .collect::<Vec<_>>();
    let removed = before_count.saturating_sub(valid.len());
    if removed > 0 {
        write_configs(&valid)?;
        sync_launcher_registration()?;
        audit_log::append_entry(
            "cleanup_managed_invalid_items",
            "managed",
            "",
            "managed configs",
            json!({ "beforeCount": before_count }),
            json!({ "afterCount": valid.len() }),
            "success",
            None,
        )?;
    }
    Ok(removed)
}

pub fn sync_launcher_registration() -> Result<(), Box<dyn std::error::Error>> {
    if read_configs()?.is_empty() {
        remove_launcher_registration()?;
    } else {
        ensure_launcher_registered()?;
    }
    Ok(())
}

pub fn run_enabled_launches() -> Result<(), Box<dyn std::error::Error>> {
    let mut configs = read_configs()?;
    configs.sort_by_key(|config| (config.delay_seconds, config.order_index));

    for config in configs.into_iter().filter(|config| config.enabled) {
        if !std::path::Path::new(&config.target_path).is_file() {
            audit_log::append_entry(
                "run_managed_launch",
                "managed",
                &config.id,
                &config.name,
                json!(null),
                json!({ "targetPath": config.target_path }),
                "error",
                Some("target executable does not exist".to_string()),
            )?;
            continue;
        }

        if config.delay_seconds > 0 {
            thread::sleep(Duration::from_secs(config.delay_seconds.into()));
        }

        let mut command = Command::new(&config.target_path);
        command.args(&config.args);
        if !config.working_directory.trim().is_empty() {
            command.current_dir(&config.working_directory);
        }
        for (key, value) in &config.environment {
            command.env(key, value);
        }
        match command.spawn() {
            Ok(_) => audit_log::append_entry(
                "run_managed_launch",
                "managed",
                &config.id,
                &config.name,
                json!(null),
                json!({ "targetPath": config.target_path }),
                "success",
                None,
            )?,
            Err(error) => audit_log::append_entry(
                "run_managed_launch",
                "managed",
                &config.id,
                &config.name,
                json!(null),
                json!({ "targetPath": config.target_path }),
                "error",
                Some(error.to_string()),
            )?,
        }
    }
    Ok(())
}

pub fn read_configs() -> Result<Vec<ManagedLaunchConfig>, Box<dyn std::error::Error>> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path)?;
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    Ok(serde_json::from_str(&text)?)
}

pub fn config_path() -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    Ok(app_paths::config_dir()?.join("managed_launches.json"))
}

fn write_configs(configs: &[ManagedLaunchConfig]) -> Result<(), Box<dyn std::error::Error>> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(configs)?)?;
    Ok(())
}

fn ensure_launcher_registered() -> Result<(), Box<dyn std::error::Error>> {
    let exe = std::env::current_exe()?;
    let command = format!("\"{}\" --run-managed-launches", exe.to_string_lossy());
    let (key, _) =
        RegKey::predef(HKEY_CURRENT_USER).create_subkey_with_flags(HKCU_RUN, KEY_WRITE)?;
    key.set_value(LAUNCHER_VALUE_NAME, &command)?;
    Ok(())
}

fn remove_launcher_registration() -> Result<(), Box<dyn std::error::Error>> {
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(HKCU_RUN, KEY_WRITE)?;
    let _ = key.delete_value(LAUNCHER_VALUE_NAME);
    Ok(())
}

fn default_enabled() -> bool {
    true
}

fn now_string() -> Result<String, Box<dyn std::error::Error>> {
    Ok(OffsetDateTime::now_utc().format(&Rfc3339)?)
}

fn slugify(name: &str, now: &str) -> String {
    let base = name
        .trim()
        .chars()
        .map(|char| {
            if char.is_ascii_alphanumeric() {
                char.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let suffix = now
        .chars()
        .filter(|char| char.is_ascii_digit())
        .collect::<String>();
    format!(
        "{}-{}",
        if base.is_empty() { "item" } else { &base },
        suffix
    )
}
