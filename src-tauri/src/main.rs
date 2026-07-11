#![windows_subsystem = "windows"]

use std::path::{Path, PathBuf};
use std::process::Command;

mod admin_helper;
mod app_paths;
mod audit_log;
mod backup;
mod command_parser;
mod elevation;
mod managed_launch;
mod registry;
mod risk;
mod settings;
mod startup_approved;
mod startup_editor;
mod startup_folder;
mod startup_scanner;
mod system_startup;
mod watcher;

#[tauri::command]
fn is_elevated() -> bool {
    elevation::is_elevated()
}

#[tauri::command]
fn restart_as_admin() -> Result<(), String> {
    elevation::restart_as_admin().map_err(|error| error.to_string())
}

#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    let path = resolve_local_path(&path)?;
    let mut command = Command::new("explorer.exe");
    if path.is_file() {
        command.arg(format!("/select,{}", path.display()));
    } else {
        command.arg(&path);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("failed to open File Explorer: {error}"))
}

fn resolve_local_path(value: &str) -> Result<PathBuf, String> {
    let trimmed = value.trim().trim_matches('"');
    if trimmed.is_empty() || trimmed.contains(['\r', '\n']) {
        return Err("target path is empty or invalid".to_string());
    }
    let expanded = expand_windows_environment(trimmed);
    let direct = PathBuf::from(&expanded);
    if direct.exists() {
        return direct
            .canonicalize()
            .map_err(|error| format!("failed to resolve target path: {error}"));
    }

    // Service ImagePath values can contain an unquoted executable followed by arguments.
    let lower = expanded.to_ascii_lowercase();
    for extension in [".exe", ".com", ".bat", ".cmd"] {
        if let Some(end) = lower.find(extension).map(|index| index + extension.len()) {
            let candidate = Path::new(expanded[..end].trim().trim_matches('"'));
            if candidate.exists() {
                return candidate
                    .canonicalize()
                    .map_err(|error| format!("failed to resolve target path: {error}"));
            }
        }
    }
    Err("target file or directory does not exist".to_string())
}

fn expand_windows_environment(value: &str) -> String {
    let mut result = value.to_string();
    let mut offset = 0;
    while let Some(start_rel) = result[offset..].find('%') {
        let start = offset + start_rel;
        let Some(end_rel) = result[start + 1..].find('%') else {
            break;
        };
        let end = start + 1 + end_rel;
        let name = &result[start + 1..end];
        let Ok(replacement) = std::env::var(name) else {
            offset = end + 1;
            continue;
        };
        result.replace_range(start..=end, &replacement);
        offset = start + replacement.len();
    }
    result
}

#[tauri::command]
fn get_startup_items() -> Result<Vec<startup_scanner::StartupItem>, String> {
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

#[tauri::command]
fn refresh_startup_items() -> Result<Vec<startup_scanner::StartupItem>, String> {
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

#[tauri::command]
fn get_settings() -> settings::AppSettings {
    settings::get_settings()
}

#[tauri::command]
fn update_settings(payload: settings::AppSettingsPatch) -> Result<settings::AppSettings, String> {
    settings::update_settings(payload).map_err(|error| error.to_string())
}

#[tauri::command]
fn export_backup() -> Result<String, String> {
    backup::export_backup().map_err(|error| error.to_string())
}

#[tauri::command]
fn restore_backup(path: String) -> Result<Vec<startup_scanner::StartupItem>, String> {
    backup::restore_backup(path).map_err(|error| error.to_string())?;
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

#[tauri::command]
fn cleanup_invalid_items() -> Result<Vec<startup_scanner::StartupItem>, String> {
    managed_launch::cleanup_invalid_configs().map_err(|error| error.to_string())?;
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

#[tauri::command]
fn enable_startup_item(id: String) -> Result<Vec<startup_scanner::StartupItem>, String> {
    startup_editor::enable_startup_item(&id).map_err(|error| error.to_string())?;
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

#[tauri::command]
fn disable_startup_item(id: String) -> Result<Vec<startup_scanner::StartupItem>, String> {
    startup_editor::disable_startup_item(&id).map_err(|error| error.to_string())?;
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

#[tauri::command]
fn add_startup_item(
    payload: startup_editor::StartupItemPayload,
) -> Result<Vec<startup_scanner::StartupItem>, String> {
    startup_editor::add_startup_item(payload).map_err(|error| error.to_string())?;
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

#[tauri::command]
fn remove_startup_item(id: String) -> Result<Vec<startup_scanner::StartupItem>, String> {
    startup_editor::remove_startup_item(&id).map_err(|error| error.to_string())?;
    startup_scanner::scan_startup_items().map_err(|error| error.to_string())
}

fn main() {
    if std::env::args().any(|arg| arg == "--run-managed-launches") {
        let _ = managed_launch::run_enabled_launches();
        return;
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            watcher::start_startup_change_watcher(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_startup_items,
            refresh_startup_items,
            get_settings,
            update_settings,
            export_backup,
            restore_backup,
            cleanup_invalid_items,
            is_elevated,
            restart_as_admin,
            reveal_path,
            enable_startup_item,
            disable_startup_item,
            add_startup_item,
            remove_startup_item,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Auto Start");
}
