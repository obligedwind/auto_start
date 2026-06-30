import { create } from "zustand";
import {
  addStartupItem,
  cleanupInvalidItems,
  disableStartupItem,
  enableStartupItem,
  getStartupItems,
  listenStartupChanges,
  removeStartupItem,
} from "../lib/tauriApi";

export type StartupItem = {
  id: string;
  name: string;
  source: string;
  scope: "user" | "machine";
  targetPath: string;
  rawCommand: string;
  args: string[];
  workingDirectory: string;
  enabled: boolean;
  editable: boolean;
  readonlyReason: string | null;
  launchMode: "default" | "template";
  delaySeconds: number;
  orderIndex: number;
  riskFlags: string[];
  managedByAutoStart: boolean;
  lastSeenAt: string;
};

export type StartupItemPayload = {
  name: string;
  source: "registry_run" | "registry_run_once" | "startup_folder";
  scope: "user" | "machine";
  targetPath: string;
  args: string[];
  workingDirectory: string;
  environment: Record<string, string>;
  launchMode: "default" | "template";
  enabled: boolean;
  delaySeconds: number;
};

type StartupState = {
  items: StartupItem[];
  query: string;
  sourceFilter: string;
  isLoading: boolean;
  error: string | null;
  stats: {
    total: number;
    enabled: number;
    disabled: number;
    risky: number;
    readonly: number;
  };
  filteredItems: () => StartupItem[];
  refresh: () => Promise<void>;
  addItem: (payload: StartupItemPayload) => Promise<void>;
  setItemEnabled: (item: StartupItem, enabled: boolean) => Promise<void>;
  removeItem: (item: StartupItem) => Promise<void>;
  cleanupInvalid: () => Promise<void>;
  startWatching: () => void;
  setQuery: (query: string) => void;
  setSourceFilter: (source: string) => void;
};

let watcherStarted = false;
let pendingWatchRefresh: number | undefined;

export const useStartupStore = create<StartupState>((set, get) => ({
  items: [],
  query: "",
  sourceFilter: "all",
  isLoading: false,
  error: null,
  stats: buildStats([]),
  filteredItems: () => {
    const query = get().query.trim().toLowerCase();
    const sourceFilter = get().sourceFilter;

    return get().items.filter(
      (item) =>
        (sourceFilter === "all" || item.source === sourceFilter) &&
        (!query ||
          [item.name, item.source, item.targetPath, item.rawCommand].some((value) =>
            value.toLowerCase().includes(query),
          )),
    );
  },
  refresh: async () => {
    set({ isLoading: true, error: null });
    try {
      const items = await getStartupItems();
      set({ items, stats: buildStats(items), isLoading: false });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      set({ error: message, isLoading: false });
    }
  },
  addItem: async (payload) => {
    set({ isLoading: true, error: null });
    try {
      const items = await addStartupItem(payload);
      set({ items, stats: buildStats(items), isLoading: false });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      set({ error: message, isLoading: false });
      throw error;
    }
  },
  setItemEnabled: async (item, enabled) => {
    set({ isLoading: true, error: null });
    try {
      const items = enabled
        ? await enableStartupItem(item.id)
        : await disableStartupItem(item.id);
      set({ items, stats: buildStats(items), isLoading: false });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      set({ error: message, isLoading: false });
      throw error;
    }
  },
  removeItem: async (item) => {
    set({ isLoading: true, error: null });
    try {
      const items = await removeStartupItem(item.id);
      set({ items, stats: buildStats(items), isLoading: false });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      set({ error: message, isLoading: false });
      throw error;
    }
  },
  cleanupInvalid: async () => {
    set({ isLoading: true, error: null });
    try {
      const items = await cleanupInvalidItems();
      set({ items, stats: buildStats(items), isLoading: false });
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      set({ error: message, isLoading: false });
      throw error;
    }
  },
  startWatching: () => {
    if (watcherStarted) {
      return;
    }

    watcherStarted = true;
    void listenStartupChanges(() => {
      window.clearTimeout(pendingWatchRefresh);
      pendingWatchRefresh = window.setTimeout(() => {
        void get().refresh();
      }, 350);
    }).catch((error) => {
      const message = error instanceof Error ? error.message : String(error);
      set({ error: message });
      watcherStarted = false;
    });
  },
  setQuery: (query) => set({ query }),
  setSourceFilter: (sourceFilter) => set({ sourceFilter }),
}));

function buildStats(items: StartupItem[]) {
  return {
    total: items.length,
    enabled: items.filter((item) => item.enabled).length,
    disabled: items.filter((item) => !item.enabled).length,
    risky: items.filter((item) => item.riskFlags.length > 0).length,
    readonly: items.filter((item) => !item.editable).length,
  };
}
