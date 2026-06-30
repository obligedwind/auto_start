use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::OnceLock;
use std::thread;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Wry};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadDirectoryChangesW, FILE_FLAG_BACKUP_SEMANTICS, FILE_LIST_DIRECTORY,
    FILE_NOTIFY_CHANGE_ATTRIBUTES, FILE_NOTIFY_CHANGE_CREATION, FILE_NOTIFY_CHANGE_DIR_NAME,
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::Registry::{
    RegNotifyChangeKeyValue, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_NOTIFY_CHANGE_LAST_SET,
    REG_NOTIFY_CHANGE_NAME,
};
use winreg::enums::KEY_NOTIFY;
use winreg::RegKey;

use crate::startup_folder;

pub const STARTUP_CHANGED_EVENT: &str = "startup://changed";

static WATCHER_STARTED: OnceLock<()> = OnceLock::new();

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct StartupChangeEvent {
    source: &'static str,
    scope: &'static str,
    path: String,
}

pub fn start_startup_change_watcher(app_handle: AppHandle<Wry>) {
    if WATCHER_STARTED.set(()).is_err() {
        return;
    }

    for target in registry_targets() {
        let handle = app_handle.clone();
        thread::spawn(move || watch_registry_target(handle, target));
    }

    for target in folder_targets() {
        let handle = app_handle.clone();
        thread::spawn(move || watch_folder_target(handle, target));
    }
}

struct RegistryTarget {
    hive: RegistryHive,
    scope: &'static str,
    path: &'static str,
}

#[derive(Clone, Copy)]
enum RegistryHive {
    CurrentUser,
    LocalMachine,
}

struct FolderTarget {
    scope: &'static str,
    path: PathBuf,
}

fn registry_targets() -> [RegistryTarget; 8] {
    [
        RegistryTarget {
            hive: RegistryHive::CurrentUser,
            scope: "user",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        },
        RegistryTarget {
            hive: RegistryHive::CurrentUser,
            scope: "user",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce",
        },
        RegistryTarget {
            hive: RegistryHive::CurrentUser,
            scope: "user",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
        },
        RegistryTarget {
            hive: RegistryHive::CurrentUser,
            scope: "user",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder",
        },
        RegistryTarget {
            hive: RegistryHive::LocalMachine,
            scope: "machine",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        },
        RegistryTarget {
            hive: RegistryHive::LocalMachine,
            scope: "machine",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce",
        },
        RegistryTarget {
            hive: RegistryHive::LocalMachine,
            scope: "machine",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
        },
        RegistryTarget {
            hive: RegistryHive::LocalMachine,
            scope: "machine",
            path: "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder",
        },
    ]
}

fn folder_targets() -> Vec<FolderTarget> {
    let mut targets = Vec::new();
    if let Some(path) = startup_folder::user_startup_folder() {
        targets.push(FolderTarget {
            scope: "user",
            path,
        });
    }
    if let Some(path) = startup_folder::machine_startup_folder() {
        targets.push(FolderTarget {
            scope: "machine",
            path,
        });
    }
    targets
}

fn watch_registry_target(app_handle: AppHandle<Wry>, target: RegistryTarget) {
    let hive = RegKey::predef(match target.hive {
        RegistryHive::CurrentUser => HKEY_CURRENT_USER,
        RegistryHive::LocalMachine => HKEY_LOCAL_MACHINE,
    });
    let Ok(key) = hive.open_subkey_with_flags(target.path, KEY_NOTIFY) else {
        return;
    };

    loop {
        let result = unsafe {
            RegNotifyChangeKeyValue(
                key.raw_handle(),
                0,
                REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET,
                null_mut(),
                0,
            )
        };
        if result != ERROR_SUCCESS {
            break;
        }

        emit_change(
            &app_handle,
            StartupChangeEvent {
                source: "registry",
                scope: target.scope,
                path: target.path.to_string(),
            },
        );
    }
}

fn watch_folder_target(app_handle: AppHandle<Wry>, target: FolderTarget) {
    let wide_path = to_wide_path(&target.path);
    let handle = unsafe {
        CreateFileW(
            wide_path.as_ptr(),
            FILE_LIST_DIRECTORY,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            null_mut(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            null_mut(),
        )
    };

    if handle == INVALID_HANDLE_VALUE {
        return;
    }

    let mut buffer = [0_u8; 4096];
    loop {
        let mut bytes_returned = 0;
        let ok = unsafe {
            ReadDirectoryChangesW(
                handle,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                0,
                FILE_NOTIFY_CHANGE_FILE_NAME
                    | FILE_NOTIFY_CHANGE_DIR_NAME
                    | FILE_NOTIFY_CHANGE_ATTRIBUTES
                    | FILE_NOTIFY_CHANGE_SIZE
                    | FILE_NOTIFY_CHANGE_LAST_WRITE
                    | FILE_NOTIFY_CHANGE_CREATION,
                &mut bytes_returned,
                null_mut(),
                None,
            )
        };

        if ok == 0 {
            break;
        }

        emit_change(
            &app_handle,
            StartupChangeEvent {
                source: "startup_folder",
                scope: target.scope,
                path: target.path.to_string_lossy().to_string(),
            },
        );
    }

    unsafe {
        CloseHandle(handle);
    }
}

fn emit_change(app_handle: &AppHandle<Wry>, event: StartupChangeEvent) {
    let _ = app_handle.emit(STARTUP_CHANGED_EVENT, event);
}

fn to_wide_path(path: &PathBuf) -> Vec<u16> {
    OsStr::new(path).encode_wide().chain(Some(0)).collect()
}
