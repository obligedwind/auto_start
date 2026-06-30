use winreg::enums::{RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::{RegKey, RegValue};

use crate::elevation;

#[derive(Debug, Clone, Copy)]
pub enum StartupApprovedScope {
    User,
    Machine,
}

#[derive(Debug, Clone, Copy)]
pub enum StartupApprovedSource {
    Run,
    StartupFolder,
}

pub fn read_enabled(
    scope: StartupApprovedScope,
    source: StartupApprovedSource,
    value_name: &str,
) -> Option<bool> {
    let hive = match scope {
        StartupApprovedScope::User => RegKey::predef(HKEY_CURRENT_USER),
        StartupApprovedScope::Machine => RegKey::predef(HKEY_LOCAL_MACHINE),
    };
    let path = match source {
        StartupApprovedSource::Run => {
            "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run"
        }
        StartupApprovedSource::StartupFolder => {
            "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder"
        }
    };

    let key = hive.open_subkey_with_flags(path, KEY_READ).ok()?;
    let bytes: Vec<u8> = key.get_raw_value(value_name).ok()?.bytes;
    match bytes.first().copied() {
        Some(0x02) => Some(true),
        Some(0x03) => Some(false),
        Some(0x06) => Some(true),
        Some(0x07) => Some(false),
        _ => None,
    }
}

pub fn write_enabled(
    scope: StartupApprovedScope,
    source: StartupApprovedSource,
    value_name: &str,
    enabled: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let hive = match scope {
        StartupApprovedScope::User => RegKey::predef(HKEY_CURRENT_USER),
        StartupApprovedScope::Machine => {
            if !elevation::is_elevated() {
                return Err("machine StartupApproved requires administrator mode".into());
            }
            RegKey::predef(HKEY_LOCAL_MACHINE)
        }
    };
    let path = match source {
        StartupApprovedSource::Run => {
            "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run"
        }
        StartupApprovedSource::StartupFolder => {
            "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder"
        }
    };

    let (key, _) = hive.create_subkey_with_flags(path, KEY_WRITE)?;
    key.set_raw_value(
        value_name,
        &RegValue {
            vtype: RegType::REG_BINARY,
            bytes: startup_approved_bytes(enabled),
        },
    )?;
    Ok(())
}

fn startup_approved_bytes(enabled: bool) -> Vec<u8> {
    let mut bytes = vec![if enabled { 0x02 } else { 0x03 }, 0, 0, 0];
    bytes.extend_from_slice(&[0; 8]);
    bytes
}
