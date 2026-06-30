import { BarChart3, Settings, ShieldCheck } from "lucide-react";
import type { AppPage } from "../app/App";
import { useI18n } from "../lib/i18n";

type SidebarProps = {
  activePage: AppPage;
  onNavigate: (page: AppPage) => void;
};

export function Sidebar({ activePage, onNavigate }: SidebarProps) {
  const text = useI18n();
  const items: Array<{ id: AppPage; label: string; icon: typeof BarChart3 }> = [
    { id: "dashboard", label: text.app.dashboard, icon: BarChart3 },
    { id: "settings", label: text.app.settings, icon: Settings },
  ];

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark">
          <ShieldCheck size={19} />
        </div>
        <div>
          <div className="brand-name">Auto Start</div>
          <div className="brand-subtitle">{text.sidebar.subtitle}</div>
        </div>
      </div>

      <nav aria-label={text.sidebar.nav} className="nav-list">
        {items.map((item) => {
          const Icon = item.icon;
          return (
            <button
              className={item.id === activePage ? "nav-item active" : "nav-item"}
              key={item.id}
              onClick={() => onNavigate(item.id)}
              type="button"
            >
              <Icon size={18} />
              <span>{item.label}</span>
            </button>
          );
        })}
      </nav>
    </aside>
  );
}
