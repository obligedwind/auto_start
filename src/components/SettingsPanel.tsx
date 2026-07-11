import { useEffect } from "react";
import { useI18n } from "../lib/i18n";
import { useSettingsStore } from "../stores/settingsStore";
import { useStartupStore } from "../stores/startupStore";
import { isElevated, restartAsAdmin } from "../lib/tauriApi";

export function SettingsPanel() {
  const text = useI18n();
  const { error, isLoading, load, settings, update } = useSettingsStore();
  const refreshStartupItems = useStartupStore((state) => state.refresh);

  async function updateDiscoverySetting(patch: Parameters<typeof update>[0]) {
    await update(patch);
    await refreshStartupItems();
  }

  async function updateTaskDiscovery(enabled: boolean) {
    await updateDiscoverySetting({ showScheduledTasks: enabled });
    if (enabled && !(await isElevated())) {
      await restartAsAdmin();
    }
  }

  useEffect(() => {
    void load();
  }, [load]);

  return (
    <section className="settings-grid">
      {error && <div className="scan-banner error">{error}</div>}
      <label className="setting-row">
        <span>
          <strong>{text.settings.autoCleanupTitle}</strong>
          <small>{text.settings.autoCleanupDesc}</small>
        </span>
        <input
          checked={settings.autoCleanupInvalidItems}
          onChange={(event) => void update({ autoCleanupInvalidItems: event.target.checked })}
          type="checkbox"
        />
      </label>
      <label className="setting-row">
        <span>
          <strong>{text.settings.backupTitle}</strong>
          <small>{text.settings.backupDesc}</small>
        </span>
        <input
          checked={settings.backupBeforeOperations}
          onChange={(event) => void update({ backupBeforeOperations: event.target.checked })}
          type="checkbox"
        />
      </label>
      <label className="setting-row">
        <span>
          <strong>{text.settings.servicesTitle}</strong>
          <small>{text.settings.servicesDesc}</small>
        </span>
        <input
          checked={settings.showServices}
          disabled={isLoading}
          onChange={(event) =>
            void updateDiscoverySetting({ showServices: event.target.checked })
          }
          type="checkbox"
        />
      </label>
      <label className="setting-row">
        <span>
          <strong>{text.settings.tasksTitle}</strong>
          <small>{text.settings.tasksDesc}</small>
        </span>
        <input
          checked={settings.showScheduledTasks}
          disabled={isLoading}
          onChange={(event) => void updateTaskDiscovery(event.target.checked)}
          type="checkbox"
        />
      </label>
      <label className="setting-row">
        <span>
          <strong>{text.settings.themeTitle}</strong>
          <small>{text.settings.themeDesc}</small>
        </span>
        <select
          value={settings.theme}
          onChange={(event) => void update({ theme: event.target.value })}
        >
          <option value="system">{text.settings.system}</option>
          <option value="light">{text.settings.light}</option>
          <option value="dark">{text.settings.dark}</option>
        </select>
      </label>
      <label className="setting-row">
        <span>
          <strong>{text.settings.languageTitle}</strong>
          <small>{text.settings.languageDesc}</small>
        </span>
        <select
          value={settings.language}
          onChange={(event) => void update({ language: event.target.value })}
        >
          <option value="zh-CN">{text.settings.chinese}</option>
          <option value="en-US">{text.settings.english}</option>
        </select>
      </label>
    </section>
  );
}
