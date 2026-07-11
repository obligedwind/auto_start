import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppSettings } from "../stores/settingsStore";
import type { StartupItem, StartupItemPayload } from "../stores/startupStore";

export function getStartupItems() {
  return invoke<StartupItem[]>("get_startup_items");
}

export function isElevated() {
  return invoke<boolean>("is_elevated");
}

export function restartAsAdmin() {
  return invoke<void>("restart_as_admin");
}

export function revealPath(path: string) {
  return invoke<void>("reveal_path", { path });
}

export function enableStartupItem(id: string) {
  return invoke<StartupItem[]>("enable_startup_item", { id });
}

export function disableStartupItem(id: string) {
  return invoke<StartupItem[]>("disable_startup_item", { id });
}

export function addStartupItem(payload: StartupItemPayload) {
  return invoke<StartupItem[]>("add_startup_item", { payload });
}

export function removeStartupItem(id: string) {
  return invoke<StartupItem[]>("remove_startup_item", { id });
}

export function listenStartupChanges(onChange: () => void) {
  return listen("startup://changed", onChange);
}

export function getSettings() {
  return invoke<AppSettings>("get_settings");
}

export function updateSettings(payload: Partial<AppSettings>) {
  return invoke<AppSettings>("update_settings", { payload });
}

export function exportBackup() {
  return invoke<string>("export_backup");
}

export function restoreBackup(path: string) {
  return invoke<StartupItem[]>("restore_backup", { path });
}

export function cleanupInvalidItems() {
  return invoke<StartupItem[]>("cleanup_invalid_items");
}
