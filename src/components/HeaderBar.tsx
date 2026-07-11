import { useEffect, useState } from "react";
import { Plus, RefreshCw, Search, Shield, ShieldAlert } from "lucide-react";
import { isElevated, restartAsAdmin } from "../lib/tauriApi";
import { useI18n } from "../lib/i18n";
import { useStartupStore } from "../stores/startupStore";

type HeaderBarProps = {
  title: string;
  onAdd: () => void;
};

export function HeaderBar({ onAdd, title }: HeaderBarProps) {
  const text = useI18n();
  const { query, refresh, setQuery, setSourceFilter, sourceFilter } = useStartupStore();
  const [elevated, setElevated] = useState(false);

  useEffect(() => {
    void isElevated()
      .then(setElevated)
      .catch(() => setElevated(false));
  }, []);

  return (
    <header className="header-bar">
      <div>
        <h1>{title}</h1>
        <button
          className={elevated ? "mode-pill elevated" : "mode-pill"}
          onClick={() => {
            if (!elevated) {
              void restartAsAdmin();
            }
          }}
          title={elevated ? text.header.adminMode : text.header.restartAsAdmin}
          type="button"
        >
          {elevated ? <Shield size={13} /> : <ShieldAlert size={13} />}
          {elevated ? text.header.adminMode : text.header.standardMode}
        </button>
      </div>
      <div className="header-actions">
        <div className="search-box">
          <Search size={16} />
          <input
            aria-label={text.header.searchLabel}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={text.header.searchPlaceholder}
            value={query}
          />
        </div>
        <select
          aria-label={text.header.sourceFilter}
          className="source-filter"
          onChange={(event) => setSourceFilter(event.target.value)}
          value={sourceFilter}
        >
          <option value="all">{text.header.allSources}</option>
          <option value="registry_run">{text.sources.registryRun}</option>
          <option value="registry_run_once">{text.sources.registryRunOnce}</option>
          <option value="startup_folder">{text.sources.startupFolder}</option>
          <option value="managed">{text.sources.managed}</option>
          <option value="app_config_readonly">{text.sources.appConfigReadonly}</option>
          <option value="service_system">{text.sources.serviceSystem}</option>
          <option value="service_resource">{text.sources.serviceResource}</option>
          <option value="service_third_party">{text.sources.serviceThirdParty}</option>
          <option value="task_system">{text.sources.taskSystem}</option>
          <option value="task_third_party">{text.sources.taskThirdParty}</option>
        </select>
        <button
          className="icon-button"
          onClick={() => void refresh()}
          title={text.header.refresh}
          type="button"
        >
          <RefreshCw size={17} />
        </button>
        <button className="primary-button" onClick={onAdd} type="button">
          <Plus size={17} />
          {text.header.add}
        </button>
      </div>
    </header>
  );
}
