import { create } from 'zustand';

export interface SqlInputState {
  currentSql: string;
}

export interface SqlInputActions {
  setSql: (sql: string) => void;
  getSql: () => string;
  clearSql: () => void;
}

interface SqlInputStore extends SqlInputState, SqlInputActions {}

export const useSqlInputStore = create<SqlInputStore>((set, get) => ({
  // State
  currentSql: '',

  // Actions
  setSql: (sql: string) => {
    set({ currentSql: sql });
  },

  getSql: () => {
    return get().currentSql;
  },

  clearSql: () => {
    set({ currentSql: '' });
  },
}));
