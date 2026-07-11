use std::error::Error;
use std::process::Command;

use serde::Deserialize;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

use crate::elevation;
use crate::startup_scanner::StartupItem;

const SERVICES_KEY: &str = "SYSTEM\\CurrentControlSet\\Services";

pub fn scan(items: &mut Vec<StartupItem>, show_services: bool, show_tasks: bool) {
    let timestamp = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default();
    if show_services {
        scan_services(items, &timestamp);
    }
    if show_tasks {
        scan_tasks(items, &timestamp);
    }
}

fn scan_services(items: &mut Vec<StartupItem>, timestamp: &str) {
    let Ok(root) =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(SERVICES_KEY, KEY_READ)
    else {
        return;
    };

    for service_name in root.enum_keys().flatten() {
        let Ok(key) = root.open_subkey_with_flags(&service_name, KEY_READ) else {
            continue;
        };
        let service_type = key.get_value::<u32, _>("Type").unwrap_or_default();
        if service_type & 0x30 == 0 {
            continue; // drivers are not user-manageable startup applications
        }
        let start = key.get_value::<u32, _>("Start").unwrap_or(3);
        if !matches!(start, 2 | 3 | 4) {
            continue;
        }
        let image_path = key.get_value::<String, _>("ImagePath").unwrap_or_default();
        let display_name = key
            .get_value::<String, _>("DisplayName")
            .unwrap_or_else(|_| service_name.clone());
        let source = classify_service(&image_path, &display_name);

        items.push(StartupItem {
            id: format!("service:{service_name}"),
            name: display_name,
            source: source.to_string(),
            scope: "machine".to_string(),
            target_path: image_path.clone(),
            raw_command: format!(
                "Windows service: {service_name} (start={})",
                start_label(start)
            ),
            args: Vec::new(),
            working_directory: String::new(),
            enabled: start == 2,
            editable: elevation::is_elevated(),
            readonly_reason: (!elevation::is_elevated())
                .then(|| "service startup type requires administrator mode".to_string()),
            launch_mode: "default".to_string(),
            delay_seconds: 0,
            order_index: 0,
            risk_flags: Vec::new(),
            managed_by_auto_start: false,
            last_seen_at: timestamp.to_string(),
        });
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct TaskRecord {
    task_name: String,
    task_path: String,
    state: String,
    execute: String,
    arguments: String,
}

fn scan_tasks(items: &mut Vec<StartupItem>, timestamp: &str) {
    let script = r#"[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)
$ErrorActionPreference='Stop'
try { @(
Get-ScheduledTask -ErrorAction Stop | ForEach-Object {
  $a=$_.Actions | Select-Object -First 1
  [pscustomobject]@{TaskName=$_.TaskName;TaskPath=$_.TaskPath;State=[string]$_.State;Execute=[string]$a.Execute;Arguments=[string]$a.Arguments}
}) | ConvertTo-Json -Compress -Depth 3
} catch { [Console]::Error.WriteLine($_.Exception.Message); exit 1 }"#;
    let Ok(output) = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
    else {
        push_task_error(items, "failed to start Windows PowerShell", timestamp);
        return;
    };
    if !output.status.success() {
        let error = decode_powershell_output(&output.stderr);
        push_task_error(
            items,
            if error.trim().is_empty() {
                "Windows denied scheduled-task enumeration"
            } else {
                error.trim()
            },
            timestamp,
        );
        return;
    }
    let json = decode_powershell_output(&output.stdout);
    let Ok(records) = serde_json::from_str::<Vec<TaskRecord>>(&json) else {
        push_task_error(
            items,
            "PowerShell returned invalid scheduled-task data",
            timestamp,
        );
        return;
    };
    for task in records {
        let source = if task.task_path.starts_with("\\Microsoft\\") {
            "task_system"
        } else {
            "task_third_party"
        };
        let full_path = format!("{}{}", task.task_path, task.task_name);
        let command = format!("{} {}", task.execute, task.arguments)
            .trim()
            .to_string();
        let enabled = !task.state.eq_ignore_ascii_case("Disabled");
        items.push(StartupItem {
            id: format!("task:{full_path}"),
            name: task.task_name,
            source: source.to_string(),
            scope: "machine".to_string(),
            target_path: task.execute,
            raw_command: command,
            args: Vec::new(),
            working_directory: String::new(),
            enabled,
            editable: elevation::is_elevated(),
            readonly_reason: (!elevation::is_elevated())
                .then(|| "scheduled task state requires administrator mode".to_string()),
            launch_mode: "default".to_string(),
            delay_seconds: 0,
            order_index: 0,
            risk_flags: Vec::new(),
            managed_by_auto_start: false,
            last_seen_at: timestamp.to_string(),
        });
    }
}

fn decode_powershell_output(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xff, 0xfe]) || (bytes.len() >= 4 && bytes[1] == 0 && bytes[3] == 0) {
        let start = usize::from(bytes.starts_with(&[0xff, 0xfe])) * 2;
        let utf16 = bytes[start..]
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect::<Vec<_>>();
        String::from_utf16_lossy(&utf16)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn push_task_error(items: &mut Vec<StartupItem>, message: &str, timestamp: &str) {
    items.push(StartupItem {
        id: "task-scan:error".to_string(),
        name: "Scheduled task scan failed".to_string(),
        source: "task_scan_error".to_string(),
        scope: "machine".to_string(),
        target_path: String::new(),
        raw_command: message.to_string(),
        args: Vec::new(),
        working_directory: String::new(),
        enabled: false,
        editable: false,
        readonly_reason: Some(message.to_string()),
        launch_mode: "default".to_string(),
        delay_seconds: 0,
        order_index: 0,
        risk_flags: Vec::new(),
        managed_by_auto_start: false,
        last_seen_at: timestamp.to_string(),
    });
}

pub fn set_enabled(id: &str, enabled: bool) -> Result<(), Box<dyn Error>> {
    require_admin()?;
    if let Some(name) = id.strip_prefix("service:") {
        validate_service_name(name)?;
        let start = if enabled { "auto" } else { "demand" };
        let status = Command::new("sc.exe")
            .args(["config", name, "start=", start])
            .status()?;
        return status
            .success()
            .then_some(())
            .ok_or_else(|| "sc.exe failed to update the service".into());
    }
    if let Some(path) = id.strip_prefix("task:") {
        validate_task_path(path)?;
        let action = if enabled { "/ENABLE" } else { "/DISABLE" };
        let status = Command::new("schtasks.exe")
            .args(["/Change", "/TN", path, action])
            .status()?;
        return status
            .success()
            .then_some(())
            .ok_or_else(|| "schtasks.exe failed to update the task".into());
    }
    Err("item is not a Windows service or scheduled task".into())
}

fn require_admin() -> Result<(), Box<dyn Error>> {
    elevation::is_elevated()
        .then_some(())
        .ok_or_else(|| "administrator mode is required for services and scheduled tasks".into())
}

fn validate_service_name(name: &str) -> Result<(), Box<dyn Error>> {
    (!name.is_empty()
        && name.len() <= 256
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '$')))
    .then_some(())
    .ok_or_else(|| "invalid service name".into())
}

fn validate_task_path(path: &str) -> Result<(), Box<dyn Error>> {
    (path.starts_with('\\') && path.len() <= 1024 && !path.contains(['\r', '\n', '"']))
        .then_some(())
        .ok_or_else(|| "invalid scheduled task path".into())
}

fn classify_service(path: &str, display_name: &str) -> &'static str {
    let path = path.to_ascii_lowercase();
    let display_name = display_name.to_ascii_lowercase();
    if path.contains("\\windows\\system32\\")
        || path.contains("\\windows\\syswow64\\")
        || path.contains("%systemroot%")
        || display_name.starts_with("@%systemroot%")
    {
        "service_system"
    } else if display_name.starts_with('@') {
        "service_resource"
    } else {
        "service_third_party"
    }
}

fn start_label(start: u32) -> &'static str {
    match start {
        2 => "automatic",
        4 => "disabled",
        _ => "manual",
    }
}

#[cfg(test)]
mod tests {
    use super::{classify_service, scan_services};

    #[test]
    fn scans_installed_windows_services() {
        let mut items = Vec::new();
        scan_services(&mut items, "test");
        assert!(items.iter().any(|item| item.id.starts_with("service:")));
        assert!(items.iter().all(|item| item.source.starts_with("service_")));
    }

    #[test]
    fn classifies_service_ownership() {
        assert_eq!(
            classify_service(r"%SystemRoot%\\System32\\svchost.exe", "Service"),
            "service_system"
        );
        assert_eq!(
            classify_service(r"C:\\Vendor\\agent.exe", "@C:\\Vendor\\agent.exe,-1"),
            "service_resource"
        );
        assert_eq!(
            classify_service(r"C:\\Program Files\\MySQL\\mysqld.exe", "MySQL"),
            "service_third_party"
        );
    }
}
