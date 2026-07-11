import { useEffect, useMemo, useState } from "react";
import { HeaderBar } from "../components/HeaderBar";
import { Sidebar } from "../components/Sidebar";
import { StartupEditor } from "../components/StartupEditor";
import { useI18n } from "../lib/i18n";
import { Dashboard } from "../pages/Dashboard";
import { Settings } from "../pages/Settings";
import { useSettingsStore } from "../stores/settingsStore";
import { useStartupStore } from "../stores/startupStore";

export type AppPage = "dashboard" | "settings";

export function App() {
  const text = useI18n();
  const [page, setPage] = useState<AppPage>("dashboard");
  const [editorOpen, setEditorOpen] = useState(false);
  const addItem = useStartupStore((state) => state.addItem);
  const loadSettings = useSettingsStore((state) => state.load);
  const theme = useSettingsStore((state) => state.settings.theme);
  const title = useMemo(
    () => (page === "dashboard" ? text.app.dashboard : text.app.settings),
    [page, text],
  );

  useEffect(() => {
    void loadSettings();
  }, [loadSettings]);

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const applyTheme = () => {
      const resolved = theme === "system" ? (media.matches ? "dark" : "light") : theme;
      document.documentElement.dataset.theme = resolved;
      document.documentElement.style.colorScheme = resolved;
    };
    applyTheme();
    media.addEventListener("change", applyTheme);
    return () => media.removeEventListener("change", applyTheme);
  }, [theme]);

  return (
    <div className="app-shell">
      <Sidebar activePage={page} onNavigate={setPage} />
      <main className="main-panel">
        <HeaderBar onAdd={() => setEditorOpen(true)} title={title} />
        {page === "dashboard" ? <Dashboard /> : <Settings />}
      </main>
      <StartupEditor
        onCancel={() => setEditorOpen(false)}
        onSubmit={async (payload) => {
          await addItem(payload);
          setEditorOpen(false);
        }}
        open={editorOpen}
      />
    </div>
  );
}
