use std::fs;
use std::path::{Path, PathBuf};

use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_WRITE};
use winreg::RegKey;

use crate::elevation;
use crate::startup_approved::{self, StartupApprovedScope, StartupApprovedSource};
use crate::startup_folder;

pub const HKLM_RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub const HKLM_RUN_ONCE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce";

#[derive(Debug, Clone, Copy)]
pub enum AdminRegistrySource {
    Run,
    RunOnce,
}

impl AdminRegistrySource {
    pub fn path(self) -> &'static str {
        match self {
            Self::Run => HKLM_RUN,
            Self::RunOnce => HKLM_RUN_ONCE,
        }
    }
}

pub fn registry_source_from_path(
    path: &str,
) -> Result<AdminRegistrySource, Box<dyn std::error::Error>> {
    match path {
        HKLM_RUN => Ok(AdminRegistrySource::Run),
        HKLM_RUN_ONCE => Ok(AdminRegistrySource::RunOnce),
        _ => Err("HKLM operation is outside the startup registry allowlist".into()),
    }
}

pub fn add_registry_value(
    source: AdminRegistrySource,
    name: &str,
    command: &str,
    enabled: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    require_admin()?;
    let (key, _) =
        RegKey::predef(HKEY_LOCAL_MACHINE).create_subkey_with_flags(source.path(), KEY_WRITE)?;
    key.set_value(name, &command)?;
    startup_approved::write_enabled(
        StartupApprovedScope::Machine,
        StartupApprovedSource::Run,
        name,
        enabled,
    )?;
    Ok(())
}

pub fn remove_registry_value(path: &str, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    require_admin()?;
    let source = registry_source_from_path(path)?;
    let key =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(source.path(), KEY_WRITE)?;
    key.delete_value(name)?;
    Ok(())
}

pub fn set_registry_enabled(
    path: &str,
    name: &str,
    enabled: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    require_admin()?;
    registry_source_from_path(path)?;
    startup_approved::write_enabled(
        StartupApprovedScope::Machine,
        StartupApprovedSource::Run,
        name,
        enabled,
    )
}

pub fn add_public_startup_file(
    file_name: &str,
    contents: &str,
    enabled: bool,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    require_admin()?;
    let folder = startup_folder::machine_startup_folder().ok_or("ProgramData is not available")?;
    fs::create_dir_all(&folder)?;
    let path = folder.join(file_name);
    ensure_public_startup_child(&path)?;
    fs::write(&path, contents)?;
    startup_approved::write_enabled(
        StartupApprovedScope::Machine,
        StartupApprovedSource::StartupFolder,
        file_name,
        enabled,
    )?;
    Ok(path)
}

pub fn remove_public_startup_file(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    require_admin()?;
    ensure_public_startup_child(path)?;
    if path.is_file() {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn set_public_startup_enabled(
    path: &Path,
    enabled: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    require_admin()?;
    ensure_public_startup_child(path)?;
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or("invalid public Startup folder file name")?;
    startup_approved::write_enabled(
        StartupApprovedScope::Machine,
        StartupApprovedSource::StartupFolder,
        file_name,
        enabled,
    )
}

fn require_admin() -> Result<(), Box<dyn std::error::Error>> {
    if elevation::is_elevated() {
        Ok(())
    } else {
        Err("administrator mode is required for HKLM and public Startup folder operations".into())
    }
}

fn ensure_public_startup_child(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let startup_folder =
        startup_folder::machine_startup_folder().ok_or("ProgramData is not available")?;
    let canonical_folder = startup_folder.canonicalize()?;
    let canonical_path = if path.exists() {
        path.canonicalize()?
    } else {
        path.parent()
            .ok_or("invalid public Startup folder file path")?
            .canonicalize()?
            .join(
                path.file_name()
                    .ok_or("invalid public Startup folder file path")?,
            )
    };
    if !canonical_path.starts_with(canonical_folder) {
        return Err("file operation escaped the public Startup folder allowlist".into());
    }
    Ok(())
}
