import { create } from "zustand";
import { getSettings, updateSettings } from "../lib/tauriApi";

export type AppSettings = {
  autoCleanupInvalidItems: boolean;
  backupBeforeOperations: boolean;
  showSystemItems: boolean;
  showServicesAndTasks: boolean;
  theme: string;
  language: string;
};

type SettingsState = {
  settings: AppSettings;
  isLoading: boolean;
  error: string | null;
  load: () => Promise<void>;
  update: (patch: Partial<AppSettings>) => Promise<void>;
};

export const useSettingsStore = create<SettingsState>((set) => ({
  settings: {
    autoCleanupInvalidItems: true,
    backupBeforeOperations: false,
    showSystemItems: false,
    showServicesAndTasks: false,
    theme: "system",
    language: "zh-CN",
  },
  isLoading: false,
  error: null,
  load: async () => {
    set({ isLoading: true, error: null });
    try {
      const settings = await getSettings();
      set({ settings, isLoading: false });
    } catch (error) {
      set({ error: error instanceof Error ? error.message : String(error), isLoading: false });
    }
  },
  update: async (patch) => {
    set({ isLoading: true, error: null });
    try {
      const settings = await updateSettings(patch);
      set({ settings, isLoading: false });
    } catch (error) {
      set({ error: error instanceof Error ? error.message : String(error), isLoading: false });
      throw error;
    }
  },
}));
