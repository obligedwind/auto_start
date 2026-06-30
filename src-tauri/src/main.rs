#![windows_subsystem = "windows"]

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
            enable_startup_item,
            disable_startup_item,
            add_startup_item,
            remove_startup_item,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Auto Start");
}
