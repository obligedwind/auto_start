import { AlertTriangle, ExternalLink, FilePenLine, Info, Power, Trash2 } from "lucide-react";
import { useI18n, type Translation } from "../lib/i18n";
import type { StartupItem } from "../stores/startupStore";
import { revealPath } from "../lib/tauriApi";

type StartupTableProps = {
  items: StartupItem[];
  onRemove: (item: StartupItem) => void;
  onToggleEnabled: (item: StartupItem) => void;
};

export function StartupTable({ items, onRemove, onToggleEnabled }: StartupTableProps) {
  const text = useI18n();

  return (
    <div className="table-shell">
      <table>
        <thead>
          <tr>
            <th>{text.table.name}</th>
            <th>{text.table.target}</th>
            <th>{text.table.status}</th>
            <th>{text.table.source}</th>
            <th>{text.table.command}</th>
            <th>{text.table.delay}</th>
            <th>{text.table.risk}</th>
            <th>{text.table.actions}</th>
          </tr>
        </thead>
        <tbody>
          {items.length === 0 && (
            <tr>
              <td className="empty-cell" colSpan={8}>
                {text.table.empty}
              </td>
            </tr>
          )}
          {items.map((item) => (
            <tr key={item.id}>
              <td>
                <div className="item-name">{item.name}</div>
                <div className="item-meta">
                  {item.scope === "user" ? text.table.currentUser : text.table.machine}
                </div>
              </td>
              <td className="path-cell">{item.targetPath}</td>
              <td>
                <span className={item.enabled ? "status on" : "status off"}>
                  {item.enabled ? text.table.enabled : text.table.disabled}
                </span>
              </td>
              <td>{sourceLabel(item.source, text)}</td>
              <td className="command-cell">{item.rawCommand}</td>
              <td>{item.delaySeconds ? `${item.delaySeconds}s` : "-"}</td>
              <td>
                {item.riskFlags.length ? (
                  <span className="risk-wrap" tabIndex={0}>
                    <span
                      aria-label={text.table.issueCount(item.riskFlags.length)}
                      className="risk"
                    >
                      <AlertTriangle size={14} />
                      {item.riskFlags.length}
                    </span>
                    <span className="risk-tooltip" role="tooltip">
                      <strong>{text.table.issueTooltipTitle}</strong>
                      <span>{text.table.issueTooltipIntro}</span>
                      <ul>
                        {item.riskFlags.map((flag) => (
                          <li key={flag}>{riskFlagLabel(flag, text)}</li>
                        ))}
                      </ul>
                    </span>
                  </span>
                ) : (
                  <span className="quiet">{text.table.ok}</span>
                )}
              </td>
              <td>
                <div className="row-actions">
                  <button
                    disabled={!item.editable}
                    onClick={() => onToggleEnabled(item)}
                    title={item.enabled ? text.table.disable : text.table.enable}
                    type="button"
                  >
                    <Power size={15} />
                  </button>
                  <button
                    disabled={!item.editable || isSystemManaged(item)}
                    title={text.table.editLater}
                    type="button"
                  >
                    <FilePenLine size={15} />
                  </button>
                  <button
                    disabled={!item.targetPath.trim()}
                    onClick={() => void revealPath(item.targetPath)}
                    title={text.table.openTarget}
                    type="button"
                  >
                    <ExternalLink size={15} />
                  </button>
                  <button title={item.readonlyReason ?? text.table.details} type="button">
                    <Info size={15} />
                  </button>
                  <button
                    disabled={!item.editable || isSystemManaged(item)}
                    onClick={() => onRemove(item)}
                    title={text.table.remove}
                    type="button"
                  >
                    <Trash2 size={15} />
                  </button>
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function riskFlagLabel(flag: string, text: Translation) {
  const labels: Record<string, string> = {
    command_parse_failed: text.risks.commandParseFailed,
    missing_target: text.risks.missingTarget,
    system_component_impersonation: text.risks.systemComponentImpersonation,
  };
  return labels[flag] ?? text.risks.unknown(flag);
}

function isSystemManaged(item: StartupItem) {
  return item.source.startsWith("service_") || item.source.startsWith("task_");
}

function sourceLabel(source: string, text: Translation) {
  const labels: Record<string, string> = {
    registry_run: text.sources.registryRun,
    registry_run_once: text.sources.registryRunOnce,
    startup_folder: text.sources.startupFolder,
    service_system: text.sources.serviceSystem,
    service_resource: text.sources.serviceResource,
    service_third_party: text.sources.serviceThirdParty,
    task_system: text.sources.taskSystem,
    task_third_party: text.sources.taskThirdParty,
    task_scan_error: text.sources.taskScanError,
    app_config_readonly: text.sources.appConfigReadonly,
    managed: text.sources.managedShort,
  };

  return labels[source] ?? source;
}
