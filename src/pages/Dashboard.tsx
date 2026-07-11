import { useEffect, useState } from "react";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { StartupTable } from "../components/StartupTable";
import { useI18n } from "../lib/i18n";
import { StartupItem, useStartupStore } from "../stores/startupStore";
import { isElevated, restartAsAdmin } from "../lib/tauriApi";
import { useSettingsStore } from "../stores/settingsStore";

export function Dashboard() {
  const text = useI18n();
  const {
    error,
    items,
    filteredItems,
    isLoading,
    refresh,
    removeItem,
    setItemEnabled,
    startWatching,
    stats,
  } = useStartupStore();
  const [pendingRemove, setPendingRemove] = useState<StartupItem | null>(null);
  const [elevated, setElevated] = useState(false);
  const showScheduledTasks = useSettingsStore(
    (state) => state.settings.showScheduledTasks,
  );

  useEffect(() => {
    void refresh();
    startWatching();
    void isElevated().then(setElevated).catch(() => setElevated(false));
  }, [refresh, startWatching]);

  return (
    <div className="page-content">
      <section className="stats-strip" aria-label={text.dashboard.statsLabel}>
        <Stat label={text.dashboard.total} value={stats.total} />
        <Stat label={text.dashboard.enabled} value={stats.enabled} />
        <Stat label={text.dashboard.disabled} value={stats.disabled} />
        <Stat label={text.dashboard.risk} value={stats.risky} />
        <Stat label={text.dashboard.readonly} value={stats.readonly} />
      </section>
      {(isLoading || error) && (
        <div className={error ? "scan-banner error" : "scan-banner"}>
          {error ? `${text.dashboard.operationFailed}: ${error}` : text.dashboard.scanning}
        </div>
      )}
      {items.find((item) => item.source === "task_scan_error") && (
        <div className="scan-banner error">
          {text.dashboard.taskScanFailed}: {items.find((item) => item.source === "task_scan_error")?.rawCommand}
        </div>
      )}
      {showScheduledTasks && !elevated && (
        <div className="scan-banner permission-banner">
          <span>{text.dashboard.taskPermissionRequired}</span>
          <button onClick={() => void restartAsAdmin()} type="button">
            {text.dashboard.restartAsAdmin}
          </button>
        </div>
      )}
      <StartupTable
        items={filteredItems()}
        onRemove={setPendingRemove}
        onToggleEnabled={(item) => void setItemEnabled(item, !item.enabled)}
      />
      <ConfirmDialog
        message={
          pendingRemove
            ? text.dashboard.removeMessage(pendingRemove.name)
            : ""
        }
        onCancel={() => setPendingRemove(null)}
        onConfirm={() => {
          if (pendingRemove) {
            void removeItem(pendingRemove).finally(() => setPendingRemove(null));
          }
        }}
        open={pendingRemove !== null}
        title={text.dashboard.removeTitle}
      />
    </div>
  );
}

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <div className="stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
