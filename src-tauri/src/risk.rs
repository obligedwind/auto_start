use std::path::Path;

pub fn detect_risk_flags(name: &str, target_path: &str, parse_failed: bool) -> Vec<String> {
    let mut flags = Vec::new();

    if parse_failed {
        flags.push("command_parse_failed".to_string());
    }

    if !target_path.is_empty()
        && target_path.to_ascii_lowercase().ends_with(".exe")
        && !Path::new(target_path).exists()
    {
        flags.push("missing_target".to_string());
    }

    if looks_like_system_name(name) && !is_trusted_windows_path(target_path) {
        flags.push("system_component_impersonation".to_string());
    }

    flags
}

fn looks_like_system_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "windows",
        "microsoft",
        "defender",
        "update",
        "security",
        "system",
    ]
    .iter()
    .any(|keyword| lower.contains(keyword))
}

fn is_trusted_windows_path(target_path: &str) -> bool {
    let lower = target_path.to_ascii_lowercase();
    let windows_dir = std::env::var("WINDIR")
        .unwrap_or_else(|_| "C:\\Windows".to_string())
        .to_ascii_lowercase();

    lower.starts_with(&format!("{windows_dir}\\system32"))
        || lower.starts_with(&format!("{windows_dir}\\syswow64"))
        || lower.starts_with(&format!("{windows_dir}\\servicing"))
}
