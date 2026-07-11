use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Serialize;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

use crate::command_parser::parse_startup_command;
use crate::elevation;
use crate::managed_launch;
use crate::risk::detect_risk_flags;
use crate::startup_approved::{self, StartupApprovedScope, StartupApprovedSource};
use crate::startup_folder;
use crate::{settings, system_startup};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub source: String,
    pub scope: String,
    pub target_path: String,
    pub raw_command: String,
    pub args: Vec<String>,
    pub working_directory: String,
    pub enabled: bool,
    pub editable: bool,
    pub readonly_reason: Option<String>,
    pub launch_mode: String,
    pub delay_seconds: u32,
    pub order_index: u32,
    pub risk_flags: Vec<String>,
    pub managed_by_auto_start: bool,
    pub last_seen_at: String,
}

struct RegistrySource {
    hive: RegistryHive,
    hive_label: &'static str,
    scope: &'static str,
    approved_scope: StartupApprovedScope,
    path: &'static str,
    source: &'static str,
    editable: bool,
}

#[derive(Debug, Clone, Copy)]
enum RegistryHive {
    CurrentUser,
    LocalMachine,
}

pub fn scan_startup_items() -> Result<Vec<StartupItem>, Box<dyn Error>> {
    let mut items = Vec::new();
    let last_seen_at = OffsetDateTime::now_utc().format(&Rfc3339)?;

    scan_registry_sources(&mut items, &last_seen_at);
    scan_startup_folders(&mut items, &last_seen_at);
    scan_managed_launches(&mut items, &last_seen_at);
    scan_app_config_sources(&mut items, &last_seen_at);
    let app_settings = settings::get_settings();
    system_startup::scan(
        &mut items,
        app_settings.show_services,
        app_settings.show_scheduled_tasks,
    );

    items.sort_by(|left, right| {
        left.source
            .cmp(&right.source)
            .then(left.scope.cmp(&right.scope))
            .then(left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });

    Ok(items)
}

fn scan_managed_launches(items: &mut Vec<StartupItem>, last_seen_at: &str) {
    let Ok(mut configs) = managed_launch::read_configs() else {
        return;
    };
    configs.sort_by_key(|config| (config.delay_seconds, config.order_index));
    for config in configs {
        let parse_failed = config.target_path.trim().is_empty();
        items.push(StartupItem {
            id: config.id,
            name: config.name.clone(),
            source: "managed".to_string(),
            scope: "user".to_string(),
            target_path: config.target_path.clone(),
            raw_command: format!(
                "Auto Start managed launch: {} {}",
                config.target_path,
                config.args.join(" ")
            )
            .trim()
            .to_string(),
            args: config.args,
            working_directory: config.working_directory,
            enabled: config.enabled,
            editable: true,
            readonly_reason: None,
            launch_mode: "template".to_string(),
            delay_seconds: config.delay_seconds,
            order_index: config.order_index,
            risk_flags: detect_risk_flags(&config.name, &config.target_path, parse_failed),
            managed_by_auto_start: true,
            last_seen_at: last_seen_at.to_string(),
        });
    }
}

fn scan_app_config_sources(items: &mut Vec<StartupItem>, last_seen_at: &str) {
    if let Some(item) = scan_clash_for_windows_config(last_seen_at) {
        items.push(item);
    }
}

fn scan_clash_for_windows_config(last_seen_at: &str) -> Option<StartupItem> {
    let appdata = std::env::var_os("APPDATA")?;
    let app_dir = PathBuf::from(appdata).join("clash_win");
    let leveldb_dir = app_dir.join("Local Storage\\leveldb");
    let auto_launch = read_leveldb_bool_evidence(&leveldb_dir, b"autoLaunch")?;
    let shortcut_path = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|path| path.join("Microsoft\\Windows\\Start Menu\\Programs\\Clash for Windows.lnk"));
    let target_path = shortcut_path
        .filter(|path| path.exists())
        .unwrap_or_else(|| app_dir.clone())
        .to_string_lossy()
        .to_string();
    let raw_command = format!(
        "Clash for Windows app config: autoLaunch={} true_seen={} false_seen={} ({})",
        auto_launch.enabled,
        auto_launch.saw_true,
        auto_launch.saw_false,
        leveldb_dir.to_string_lossy()
    );

    Some(StartupItem {
        id: "app-config:clash-for-windows:autoLaunch".to_string(),
        name: "Clash for Windows".to_string(),
        source: "app_config_readonly".to_string(),
        scope: "user".to_string(),
        target_path,
        raw_command,
        args: Vec::new(),
        working_directory: app_dir.to_string_lossy().to_string(),
        enabled: auto_launch.enabled,
        editable: false,
        readonly_reason: Some(
            "Clash for Windows stores auto launch in its own app configuration".to_string(),
        ),
        launch_mode: "default".to_string(),
        delay_seconds: 0,
        order_index: 0,
        risk_flags: Vec::new(),
        managed_by_auto_start: false,
        last_seen_at: last_seen_at.to_string(),
    })
}

struct BoolEvidence {
    enabled: bool,
    saw_true: bool,
    saw_false: bool,
}

fn read_leveldb_bool_evidence(leveldb_dir: &Path, key: &[u8]) -> Option<BoolEvidence> {
    let mut candidates = fs::read_dir(leveldb_dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let extension = path.extension().and_then(|value| value.to_str())?;
            if !matches!(extension.to_ascii_lowercase().as_str(), "log" | "ldb") {
                return None;
            }

            let modified = entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            Some((modified, path))
        })
        .collect::<Vec<_>>();

    candidates.sort_by_key(|(modified, path)| (*modified, path.clone()));

    let mut saw_true = false;
    let mut saw_false = false;
    for (_, path) in candidates {
        let Ok(bytes) = fs::read(path) else {
            continue;
        };

        for offset in find_key_offsets(&bytes, key) {
            if let Some(value) = read_bool_after_key(&bytes[offset + key.len()..]) {
                if value {
                    saw_true = true;
                } else {
                    saw_false = true;
                }
            }
        }
    }

    (saw_true || saw_false).then_some(BoolEvidence {
        enabled: saw_true,
        saw_true,
        saw_false,
    })
}

fn find_key_offsets(bytes: &[u8], key: &[u8]) -> Vec<usize> {
    if key.is_empty() || bytes.len() < key.len() {
        return Vec::new();
    }

    bytes
        .windows(key.len())
        .enumerate()
        .filter_map(|(index, window)| (window == key).then_some(index))
        .collect()
}

fn read_bool_after_key(bytes: &[u8]) -> Option<bool> {
    let end = bytes.len().min(96);
    let nearby = &bytes[..end];

    let true_at = find_key_offsets(nearby, b"true").into_iter().next();
    let false_at = find_key_offsets(nearby, b"false").into_iter().next();

    match (true_at, false_at) {
        (Some(true_index), Some(false_index)) => Some(true_index < false_index),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        (None, None) => None,
    }
}

fn scan_registry_sources(items: &mut Vec<StartupItem>, last_seen_at: &str) {
    let elevated = elevation::is_elevated();
    let sources = [
        RegistrySource {
            hive: RegistryHive::CurrentUser,
            hive_label: "HKCU",
            scope: "user",
            approved_scope: StartupApprovedScope::User,
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
            source: "registry_run",
            editable: true,
        },
        RegistrySource {
            hive: RegistryHive::CurrentUser,
            hive_label: "HKCU",
            scope: "user",
            approved_scope: StartupApprovedScope::User,
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce",
            source: "registry_run_once",
            editable: true,
        },
        RegistrySource {
            hive: RegistryHive::LocalMachine,
            hive_label: "HKLM",
            scope: "machine",
            approved_scope: StartupApprovedScope::Machine,
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
            source: "registry_run",
            editable: elevated,
        },
        RegistrySource {
            hive: RegistryHive::LocalMachine,
            hive_label: "HKLM",
            scope: "machine",
            approved_scope: StartupApprovedScope::Machine,
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce",
            source: "registry_run_once",
            editable: elevated,
        },
    ];

    for source in sources {
        let hive = match source.hive {
            RegistryHive::CurrentUser => RegKey::predef(HKEY_CURRENT_USER),
            RegistryHive::LocalMachine => RegKey::predef(HKEY_LOCAL_MACHINE),
        };
        let Ok(key) = hive.open_subkey_with_flags(source.path, KEY_READ) else {
            continue;
        };

        for value in key.enum_values().flatten() {
            let name = value.0;
            let raw_command = registry_value_to_string(&value.1);
            if raw_command.trim().is_empty() {
                continue;
            }

            let parsed = parse_startup_command(&raw_command);
            let parse_failed = parsed.target_path.is_empty();
            let enabled = startup_approved::read_enabled(
                source.approved_scope,
                StartupApprovedSource::Run,
                &name,
            )
            .unwrap_or(true);

            items.push(StartupItem {
                id: format!("{}:{}:{}", source.hive_label, source.path, name),
                name: name.clone(),
                source: source.source.to_string(),
                scope: source.scope.to_string(),
                target_path: parsed.target_path.clone(),
                raw_command,
                args: parsed.args,
                working_directory: parsed.working_directory,
                enabled,
                editable: source.editable,
                readonly_reason: if source.editable {
                    None
                } else {
                    Some("machine scope requires administrator mode".to_string())
                },
                launch_mode: "default".to_string(),
                delay_seconds: 0,
                order_index: 0,
                risk_flags: detect_risk_flags(&name, &parsed.target_path, parse_failed),
                managed_by_auto_start: false,
                last_seen_at: last_seen_at.to_string(),
            });
        }
    }
}

fn scan_startup_folders(items: &mut Vec<StartupItem>, last_seen_at: &str) {
    if let Some(path) = startup_folder::user_startup_folder() {
        scan_startup_folder(
            items,
            &path,
            "user",
            StartupApprovedScope::User,
            true,
            last_seen_at,
        );
    }

    if let Some(path) = startup_folder::machine_startup_folder() {
        scan_startup_folder(
            items,
            &path,
            "machine",
            StartupApprovedScope::Machine,
            elevation::is_elevated(),
            last_seen_at,
        );
    }
}

fn scan_startup_folder(
    items: &mut Vec<StartupItem>,
    folder: &Path,
    scope: &str,
    approved_scope: StartupApprovedScope,
    editable: bool,
    last_seen_at: &str,
) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || !is_supported_startup_file(&path) {
            continue;
        }

        let name = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("Startup item")
            .to_string();
        let file_name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_string();
        let raw_command = path.to_string_lossy().to_string();
        let enabled = startup_approved::read_enabled(
            approved_scope,
            StartupApprovedSource::StartupFolder,
            &file_name,
        )
        .unwrap_or(true);

        items.push(StartupItem {
            id: format!("startup-folder:{}:{}", scope, raw_command),
            name: name.clone(),
            source: "startup_folder".to_string(),
            scope: scope.to_string(),
            target_path: raw_command.clone(),
            raw_command,
            args: Vec::new(),
            working_directory: folder.to_string_lossy().to_string(),
            enabled,
            editable,
            readonly_reason: if editable {
                None
            } else {
                Some("public startup folder requires administrator mode".to_string())
            },
            launch_mode: "default".to_string(),
            delay_seconds: 0,
            order_index: 0,
            risk_flags: detect_risk_flags(&name, path.to_string_lossy().as_ref(), false),
            managed_by_auto_start: false,
            last_seen_at: last_seen_at.to_string(),
        });
    }
}

fn registry_value_to_string(value: &winreg::RegValue) -> String {
    String::from_utf16_lossy(
        &value
            .bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .take_while(|value| *value != 0)
            .collect::<Vec<_>>(),
    )
}

fn is_supported_startup_file(path: &PathBuf) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "lnk" | "url" | "exe" | "bat" | "cmd"
            )
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::scan_startup_items;

    #[test]
    fn scans_current_windows_startup_sources() {
        let items = scan_startup_items().expect("startup scan should complete");
        eprintln!("scanned {} startup items", items.len());
    }
}
