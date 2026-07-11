use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::json;
use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
use winreg::RegKey;

use crate::admin_helper::{self, AdminRegistrySource};
use crate::audit_log;
use crate::backup;
use crate::managed_launch;
use crate::settings;
use crate::startup_approved::{self, StartupApprovedScope, StartupApprovedSource};
use crate::startup_folder;
use crate::system_startup;

const HKCU_RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const HKCU_RUN_ONCE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupItemPayload {
    pub name: String,
    pub source: String,
    #[serde(default = "default_scope")]
    pub scope: String,
    pub target_path: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub working_directory: String,
    #[serde(default)]
    pub environment: BTreeMap<String, String>,
    #[serde(default = "default_launch_mode")]
    pub launch_mode: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub delay_seconds: u32,
}

fn default_launch_mode() -> String {
    "default".to_string()
}

fn default_enabled() -> bool {
    true
}

fn default_scope() -> String {
    "user".to_string()
}

pub fn enable_startup_item(id: &str) -> Result<(), Box<dyn std::error::Error>> {
    maybe_export_backup_before_operation()?;
    set_startup_enabled(id, true)
}

pub fn disable_startup_item(id: &str) -> Result<(), Box<dyn std::error::Error>> {
    maybe_export_backup_before_operation()?;
    set_startup_enabled(id, false)
}

pub fn add_startup_item(payload: StartupItemPayload) -> Result<(), Box<dyn std::error::Error>> {
    validate_payload(&payload)?;
    maybe_export_backup_before_operation()?;
    if payload.delay_seconds > 0 {
        return managed_launch::add_managed_launch(
            payload.name,
            payload.target_path,
            payload.args,
            payload.working_directory,
            payload.environment,
            payload.delay_seconds,
            payload.enabled,
        );
    }
    let command = build_launch_command(&payload)?;
    let after = json!({
        "name": payload.name,
        "source": payload.source,
        "scope": payload.scope,
        "targetPath": payload.target_path,
        "launchMode": payload.launch_mode,
        "enabled": payload.enabled,
    });

    let result = match payload.source.as_str() {
        "registry_run" | "registry_run_once" => {
            if payload.scope == "machine" {
                admin_helper::add_registry_value(
                    admin_registry_source_for_payload(&payload.source)?,
                    &payload.name,
                    &command,
                    payload.enabled,
                )?;
            } else {
                let path = registry_path_for_source(&payload.source)?;
                let (key, _) =
                    RegKey::predef(HKEY_CURRENT_USER).create_subkey_with_flags(path, KEY_WRITE)?;
                key.set_value(&payload.name, &command)?;
                startup_approved::write_enabled(
                    StartupApprovedScope::User,
                    StartupApprovedSource::Run,
                    &payload.name,
                    payload.enabled,
                )?;
            }
            Ok(())
        }
        "startup_folder" => {
            let file_name = safe_startup_file_name(&payload.name);
            let wrapper = build_batch_wrapper(&payload)?;
            if payload.scope == "machine" {
                admin_helper::add_public_startup_file(&file_name, &wrapper, payload.enabled)?;
            } else {
                let folder =
                    startup_folder::user_startup_folder().ok_or("APPDATA is not available")?;
                fs::create_dir_all(&folder)?;
                let file_path = folder.join(file_name);
                fs::write(&file_path, wrapper)?;
                let approved_name = file_path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .ok_or("invalid startup file name")?;
                startup_approved::write_enabled(
                    StartupApprovedScope::User,
                    StartupApprovedSource::StartupFolder,
                    approved_name,
                    payload.enabled,
                )?;
            }
            Ok(())
        }
        _ => Err("startup source is outside the editable allowlist".into()),
    };

    write_audit(
        "add_startup_item",
        &payload.source,
        "",
        &payload.name,
        json!(null),
        after,
        result,
    )
}

pub fn remove_startup_item(id: &str) -> Result<(), Box<dyn std::error::Error>> {
    maybe_export_backup_before_operation()?;
    let target = EditableTarget::parse(id)?;
    let source = target.source();
    let item_name = target.name().to_string();
    let before = json!({ "id": id, "name": item_name, "source": source });
    let result = match target {
        EditableTarget::Registry { hive, path, name } => {
            if hive == EditableRegistryHive::LocalMachine {
                admin_helper::remove_registry_value(path, name)?;
            } else {
                let key =
                    RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(path, KEY_WRITE)?;
                key.delete_value(name)?;
            }
            Ok(())
        }
        EditableTarget::StartupFolder { path, scope, .. } => {
            if scope == StartupScope::Machine {
                admin_helper::remove_public_startup_file(&path)?;
            } else {
                ensure_user_startup_child(&path)?;
                if path.is_file() {
                    fs::remove_file(path)?;
                }
            }
            Ok(())
        }
        EditableTarget::Managed { id, .. } => managed_launch::remove(id),
    };

    write_audit(
        "remove_startup_item",
        source,
        id,
        &item_name,
        before,
        json!(null),
        result,
    )
}

fn maybe_export_backup_before_operation() -> Result<(), Box<dyn std::error::Error>> {
    if settings::get_settings().backup_before_operations {
        let _ = backup::export_backup()?;
    }
    Ok(())
}

fn set_startup_enabled(id: &str, enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    if id.starts_with("service:") || id.starts_with("task:") {
        return system_startup::set_enabled(id, enabled);
    }
    let target = EditableTarget::parse(id)?;
    let source = target.source();
    let item_name = target.name().to_string();
    let before = json!({ "enabled": !enabled });
    let after = json!({ "enabled": enabled });
    let result = match target {
        EditableTarget::Registry { hive, path, name } => {
            if hive == EditableRegistryHive::LocalMachine {
                admin_helper::set_registry_enabled(path, name, enabled)
            } else {
                startup_approved::write_enabled(
                    StartupApprovedScope::User,
                    StartupApprovedSource::Run,
                    name,
                    enabled,
                )
            }
        }
        EditableTarget::StartupFolder { path, scope, .. } => {
            if scope == StartupScope::Machine {
                return write_audit(
                    if enabled {
                        "enable_startup_item"
                    } else {
                        "disable_startup_item"
                    },
                    source,
                    id,
                    &item_name,
                    before,
                    after,
                    admin_helper::set_public_startup_enabled(&path, enabled),
                );
            }
            ensure_user_startup_child(&path)?;
            let file_name = path
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or("invalid startup file name")?;
            startup_approved::write_enabled(
                StartupApprovedScope::User,
                StartupApprovedSource::StartupFolder,
                file_name,
                enabled,
            )
        }
        EditableTarget::Managed { id, .. } => managed_launch::set_enabled(id, enabled),
    };

    write_audit(
        if enabled {
            "enable_startup_item"
        } else {
            "disable_startup_item"
        },
        source,
        id,
        &item_name,
        before,
        after,
        result,
    )
}

enum EditableTarget<'a> {
    Registry {
        hive: EditableRegistryHive,
        path: &'a str,
        name: &'a str,
    },
    StartupFolder {
        path: PathBuf,
        scope: StartupScope,
        name: String,
    },
    Managed {
        id: &'a str,
        name: String,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StartupScope {
    User,
    Machine,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EditableRegistryHive {
    CurrentUser,
    LocalMachine,
}

impl<'a> EditableTarget<'a> {
    fn parse(id: &'a str) -> Result<Self, Box<dyn std::error::Error>> {
        if let Some(rest) = id.strip_prefix("HKCU:") {
            let (path, name) = rest
                .rsplit_once(':')
                .ok_or("invalid registry startup item id")?;
            if !matches!(path, HKCU_RUN | HKCU_RUN_ONCE) {
                return Err("HKCU operation is outside the startup registry allowlist".into());
            }
            return Ok(Self::Registry {
                hive: EditableRegistryHive::CurrentUser,
                path,
                name,
            });
        }

        if let Some(rest) = id.strip_prefix("HKLM:") {
            let (path, name) = rest
                .rsplit_once(':')
                .ok_or("invalid registry startup item id")?;
            admin_helper::registry_source_from_path(path)?;
            return Ok(Self::Registry {
                hive: EditableRegistryHive::LocalMachine,
                path,
                name,
            });
        }

        if let Some(rest) = id.strip_prefix("startup-folder:user:") {
            let path = PathBuf::from(rest);
            ensure_user_startup_child(&path)?;
            let name = path
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or("Startup item")
                .to_string();
            return Ok(Self::StartupFolder {
                path,
                scope: StartupScope::User,
                name,
            });
        }

        if let Some(rest) = id.strip_prefix("startup-folder:machine:") {
            let path = PathBuf::from(rest);
            let name = path
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or("Startup item")
                .to_string();
            return Ok(Self::StartupFolder {
                path,
                scope: StartupScope::Machine,
                name,
            });
        }

        if id.starts_with("managed:") {
            let configs = managed_launch::read_configs()?;
            let name = configs
                .iter()
                .find(|config| config.id == id)
                .map(|config| config.name.clone())
                .unwrap_or_else(|| "Managed startup item".to_string());
            return Ok(Self::Managed { id, name });
        }

        Err("this startup item is outside the editable allowlist".into())
    }

    fn source(&self) -> &'static str {
        match self {
            Self::Registry { path, .. } if *path == HKCU_RUN_ONCE => "registry_run_once",
            Self::Registry { .. } => "registry_run",
            Self::StartupFolder { .. } => "startup_folder",
            Self::Managed { .. } => "managed",
        }
    }

    fn name(&self) -> &str {
        match self {
            Self::Registry { name, .. } => name,
            Self::StartupFolder { name, .. } => name,
            Self::Managed { name, .. } => name,
        }
    }
}

fn registry_path_for_source(source: &str) -> Result<&'static str, Box<dyn std::error::Error>> {
    match source {
        "registry_run" => Ok(HKCU_RUN),
        "registry_run_once" => Ok(HKCU_RUN_ONCE),
        _ => Err("unsupported registry source".into()),
    }
}

fn admin_registry_source_for_payload(
    source: &str,
) -> Result<AdminRegistrySource, Box<dyn std::error::Error>> {
    match source {
        "registry_run" => Ok(AdminRegistrySource::Run),
        "registry_run_once" => Ok(AdminRegistrySource::RunOnce),
        _ => Err("unsupported machine registry source".into()),
    }
}

fn validate_payload(payload: &StartupItemPayload) -> Result<(), Box<dyn std::error::Error>> {
    validate_item_name(&payload.name)?;
    if !matches!(payload.scope.as_str(), "user" | "machine") {
        return Err("scope must be user or machine".into());
    }
    let target = Path::new(&payload.target_path);
    if !target.is_absolute() || !target.is_file() {
        return Err("targetPath must be an existing absolute file path".into());
    }
    let extension = target
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if extension != "exe" {
        return Err("Phase 2 additions are restricted to .exe targets".into());
    }

    if !matches!(payload.launch_mode.as_str(), "default" | "template") {
        return Err("launchMode must be default or template".into());
    }
    validate_no_control_chars(&payload.target_path, "targetPath")?;
    validate_no_control_chars(&payload.working_directory, "workingDirectory")?;
    for arg in &payload.args {
        validate_no_control_chars(arg, "args")?;
    }
    for (key, value) in &payload.environment {
        if key.is_empty()
            || !key
                .chars()
                .all(|char| char.is_ascii_alphanumeric() || char == '_')
        {
            return Err("environment keys may only contain ASCII letters, numbers, and _".into());
        }
        validate_no_control_chars(value, "environment")?;
    }
    Ok(())
}

fn validate_item_name(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("name is required".into());
    }
    if trimmed
        .chars()
        .any(|char| matches!(char, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
    {
        return Err("name contains characters that are not valid for startup entries".into());
    }
    Ok(())
}

fn validate_no_control_chars(value: &str, field: &str) -> Result<(), Box<dyn std::error::Error>> {
    if value.chars().any(|char| matches!(char, '\r' | '\n' | '\0')) {
        return Err(format!("{field} cannot contain control characters").into());
    }
    Ok(())
}

fn build_launch_command(
    payload: &StartupItemPayload,
) -> Result<String, Box<dyn std::error::Error>> {
    if payload.launch_mode == "template"
        || !payload.working_directory.trim().is_empty()
        || !payload.environment.is_empty()
    {
        let wrapper = write_managed_wrapper(payload)?;
        return Ok(format!(
            "\"{}\"",
            wrapper.to_string_lossy().replace('"', "")
        ));
    }

    let mut command = format!("\"{}\"", payload.target_path);
    for arg in &payload.args {
        command.push(' ');
        command.push_str(&quote_argument(arg));
    }
    Ok(command)
}

fn write_managed_wrapper(
    payload: &StartupItemPayload,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = managed_template_directory()?;
    fs::create_dir_all(&dir)?;
    let path = dir.join(safe_startup_file_name(&payload.name));
    fs::write(&path, build_batch_wrapper(payload)?)?;
    Ok(path)
}

fn build_batch_wrapper(payload: &StartupItemPayload) -> Result<String, Box<dyn std::error::Error>> {
    let mut script = String::from("@echo off\r\n");
    script.push_str("setlocal\r\n");
    for (key, value) in &payload.environment {
        script.push_str(&format!(
            "set \"{}={}\"\r\n",
            key,
            escape_batch_value(value)?
        ));
    }
    if !payload.working_directory.trim().is_empty() {
        script.push_str(&format!(
            "pushd \"{}\"\r\n",
            escape_batch_value(&payload.working_directory)?
        ));
    }
    script.push_str("start \"\" ");
    script.push_str(&quote_batch_argument(&payload.target_path)?);
    for arg in &payload.args {
        script.push(' ');
        script.push_str(&quote_batch_argument(arg)?);
    }
    script.push_str("\r\n");
    if !payload.working_directory.trim().is_empty() {
        script.push_str("popd\r\n");
    }
    script.push_str("endlocal\r\n");
    Ok(script)
}

fn quote_argument(value: &str) -> String {
    if value.is_empty() || value.chars().any(char::is_whitespace) {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

fn quote_batch_argument(value: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(format!("\"{}\"", escape_batch_value(value)?))
}

fn escape_batch_value(value: &str) -> Result<String, Box<dyn std::error::Error>> {
    if value.contains('"') {
        return Err("template fields cannot contain quotes in Phase 2".into());
    }
    Ok(value.replace('%', "%%"))
}

fn safe_startup_file_name(name: &str) -> String {
    let safe = name
        .trim()
        .chars()
        .map(|char| {
            if char.is_ascii_alphanumeric() || matches!(char, ' ' | '-' | '_') {
                char
            } else {
                '_'
            }
        })
        .collect::<String>();
    format!("{safe}.cmd")
}

fn managed_template_directory() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let appdata = std::env::var_os("APPDATA").ok_or("APPDATA is not available")?;
    Ok(PathBuf::from(appdata)
        .join("AutoStart")
        .join("config")
        .join("templates"))
}

fn ensure_user_startup_child(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let startup_folder = startup_folder::user_startup_folder().ok_or("APPDATA is not available")?;
    let canonical_folder = startup_folder.canonicalize()?;
    let canonical_path = if path.exists() {
        path.canonicalize()?
    } else {
        path.parent()
            .ok_or("invalid startup file path")?
            .canonicalize()?
            .join(path.file_name().ok_or("invalid startup file path")?)
    };
    if !canonical_path.starts_with(canonical_folder) {
        return Err("startup folder operation escaped the current-user Startup folder".into());
    }
    Ok(())
}

fn write_audit(
    action: &str,
    source: &str,
    item_id: &str,
    item_name: &str,
    before: serde_json::Value,
    after: serde_json::Value,
    result: Result<(), Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    match result {
        Ok(()) => {
            audit_log::append_entry(
                action, source, item_id, item_name, before, after, "success", None,
            )?;
            Ok(())
        }
        Err(error) => {
            let message = error.to_string();
            let _ = audit_log::append_entry(
                action,
                source,
                item_id,
                item_name,
                before,
                after,
                "error",
                Some(message.clone()),
            );
            Err(message.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{quote_argument, safe_startup_file_name, EditableRegistryHive, EditableTarget};

    #[test]
    fn quotes_arguments_with_spaces() {
        assert_eq!(quote_argument("hello world"), "\"hello world\"");
        assert_eq!(quote_argument("--flag"), "--flag");
    }

    #[test]
    fn creates_safe_startup_file_names() {
        assert_eq!(safe_startup_file_name("My App"), "My App.cmd");
        assert_eq!(safe_startup_file_name("Bad:Name"), "Bad_Name.cmd");
    }

    #[test]
    fn preserves_registry_hive_when_paths_match() {
        let user_target =
            EditableTarget::parse("HKCU:Software\\Microsoft\\Windows\\CurrentVersion\\Run:Demo")
                .expect("HKCU target should parse");
        let machine_target =
            EditableTarget::parse("HKLM:Software\\Microsoft\\Windows\\CurrentVersion\\Run:Demo")
                .expect("HKLM target should parse");

        match user_target {
            EditableTarget::Registry { hive, .. } => {
                assert!(hive == EditableRegistryHive::CurrentUser);
            }
            _ => panic!("expected registry target"),
        }
        match machine_target {
            EditableTarget::Registry { hive, .. } => {
                assert!(hive == EditableRegistryHive::LocalMachine);
            }
            _ => panic!("expected registry target"),
        }
    }
}
