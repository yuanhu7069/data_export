import { create } from 'zustand';

export interface SqlHistoryItem {
  id: string;
  sql: string;
  dataSourceId: string;
  timestamp: number;
  executionCount: number;
}

export interface SqlHistoryState {
  history: SqlHistoryItem[];
  maxCount: number;
  isLoading: boolean;
  error: string | null;
}

export interface SqlHistoryActions {
  addHistory: (sql: string, dataSourceId: string) => void;
  clearHistory: () => void;
  deleteHistory: (id: string) => void;
  exportHistory: () => string;
  importHistory: (json: string) => void;
  searchHistory: (keyword: string) => SqlHistoryItem[];
  clearError: () => void;
}

interface SqlHistoryStore extends SqlHistoryState, SqlHistoryActions {}

const MAX_HISTORY_COUNT = 100;

export const useSqlHistoryStore = create<SqlHistoryStore>((set, get) => ({
  // State
  history: [],
  maxCount: MAX_HISTORY_COUNT,
  isLoading: false,
  error: null,

  // Actions
  addHistory: (sql: string, dataSourceId: string) => {
    try {
      const { history, maxCount } = get();

      // Check if this SQL already exists in history
      const existingIndex = history.findIndex(
        (item) => item.sql === sql && item.dataSourceId === dataSourceId
      );

      if (existingIndex >= 0) {
        // Update existing item
        const updated = [...history];
        updated[existingIndex] = {
          ...updated[existingIndex],
          timestamp: Date.now(),
          executionCount: updated[existingIndex].executionCount + 1,
        };
        set({ history: updated });
      } else {
        // Add new item
        const newItem: SqlHistoryItem = {
          id: crypto.randomUUID(),
          sql,
          dataSourceId,
          timestamp: Date.now(),
          executionCount: 1,
        };

        let updated = [newItem, ...history];

        // Trim if exceeds max count
        if (updated.length > maxCount) {
          updated = updated.slice(0, maxCount);
        }

        set({ history: updated });
      }
    } catch (error) {
      set({
        error: error instanceof Error ? error.message : 'Failed to add history',
      });
    }
  },

  clearHistory: () => {
    try {
      set({ history: [] });
    } catch (error) {
      set({
        error:
          error instanceof Error ? error.message : 'Failed to clear history',
      });
    }
  },

  deleteHistory: (id: string) => {
    try {
      const { history } = get();
      const updated = history.filter((item) => item.id !== id);
      set({ history: updated });
    } catch (error) {
      set({
        error:
          error instanceof Error ? error.message : 'Failed to delete history',
      });
    }
  },

  exportHistory: () => {
    try {
      const { history } = get();
      return JSON.stringify(history, null, 2);
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Failed to export history';
      set({ error: errorMessage });
      throw new Error(errorMessage);
    }
  },

  importHistory: (json: string) => {
    try {
      const items = JSON.parse(json) as SqlHistoryItem[];
      set({ history: items });
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Failed to import history';
      set({ error: errorMessage });
      throw new Error(errorMessage);
    }
  },

  searchHistory: (keyword: string) => {
    const { history } = get();
    if (!keyword.trim()) {
      return history;
    }

    const lowerKeyword = keyword.toLowerCase();
    return history.filter((item) =>
      item.sql.toLowerCase().includes(lowerKeyword)
    );
  },

  clearError: () => {
    set({ error: null });
  },
}));
