import { useEffect } from "react";
import { useI18n } from "../lib/i18n";
import { useSettingsStore } from "../stores/settingsStore";

export function SettingsPanel() {
  const text = useI18n();
  const { error, load, settings, update } = useSettingsStore();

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
          <strong>{text.settings.systemTitle}</strong>
          <small>{text.settings.systemDesc}</small>
        </span>
        <input
          checked={settings.showSystemItems}
          onChange={(event) => void update({ showSystemItems: event.target.checked })}
          type="checkbox"
        />
      </label>
      <label className="setting-row">
        <span>
          <strong>{text.settings.advancedTitle}</strong>
          <small>{text.settings.advancedDesc}</small>
        </span>
        <input
          checked={settings.showServicesAndTasks}
          onChange={(event) => void update({ showServicesAndTasks: event.target.checked })}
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
