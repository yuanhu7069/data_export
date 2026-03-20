import { create } from 'zustand';
import type { AppState, AppActions } from '../types';

interface AppStore extends AppState, AppActions {}

export const useAppStore = create<AppStore>((set) => ({
  // State
  message: 'Welcome to Data Export Tool',
  isLoading: false,
  lastUpdate: null,

  // Actions
  setMessage: (message: string) =>
    set({
      message,
      lastUpdate: Date.now(),
    }),

  setLoading: (isLoading: boolean) =>
    set({
      isLoading,
    }),
}));
