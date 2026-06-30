import { useState } from "react";
import { ArchiveRestore, FolderOpen, ShieldCheck } from "lucide-react";
import { SettingsPanel } from "../components/SettingsPanel";
import { useI18n } from "../lib/i18n";
import { exportBackup, restoreBackup } from "../lib/tauriApi";
import { useStartupStore } from "../stores/startupStore";

export function Settings() {
  const text = useI18n();
  const cleanupInvalid = useStartupStore((state) => state.cleanupInvalid);
  const refresh = useStartupStore((state) => state.refresh);
  const [backupPath, setBackupPath] = useState("");
  const [message, setMessage] = useState<string | null>(null);

  async function runAction(action: () => Promise<string | void>) {
    setMessage(null);
    try {
      const result = await action();
      setMessage(result || text.settings.cleaned);
    } catch (error) {
      setMessage(
        `${text.settings.failed}: ${error instanceof Error ? error.message : String(error)}`,
      );
    }
  }

  return (
    <div className="page-content settings-page">
      <SettingsPanel />
      {message && <div className="scan-banner">{message}</div>}
      <div className="backup-restore-row">
        <input
          aria-label={text.settings.restoreBackup}
          onChange={(event) => setBackupPath(event.target.value)}
          placeholder={text.settings.restorePlaceholder}
          value={backupPath}
        />
      </div>
      <div className="directory-actions">
        <button
          onClick={() =>
            void runAction(async () => `${text.settings.backupCreated}: ${await exportBackup()}`)
          }
          type="button"
        >
          <FolderOpen size={16} />
          {text.settings.exportBackup}
        </button>
        <button
          onClick={() =>
            void runAction(async () => {
              await restoreBackup(backupPath.trim());
              await refresh();
              return text.settings.restored;
            })
          }
          type="button"
        >
          <ArchiveRestore size={16} />
          {text.settings.restoreBackup}
        </button>
        <button
          onClick={() =>
            void runAction(async () => {
              await cleanupInvalid();
              return text.settings.cleaned;
            })
          }
          type="button"
        >
          <ShieldCheck size={16} />
          {text.settings.cleanupInvalid}
        </button>
      </div>
    </div>
  );
}
