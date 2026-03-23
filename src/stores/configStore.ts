import { create } from 'zustand';
import {
  getAppSettings,
  updateAppSettings,
  exportConfig,
  importConfig,
} from '../utils/tauri';

export interface AppSettings {
  theme: string;
  language: string;
  auto_save: boolean;
  save_interval: number; // seconds
}

export interface ConfigState {
  appSettings: AppSettings | null;
  isLoading: boolean;
  error: string | null;
}

export interface ConfigActions {
  loadSettings: () => Promise<void>;
  saveSettings: (settings: AppSettings) => Promise<void>;
  exportConfig: () => Promise<string>;
  importConfig: (json: string) => Promise<void>;
  clearError: () => void;
}

interface ConfigStore extends ConfigState, ConfigActions {}

export const useConfigStore = create<ConfigStore>((set) => ({
  // State
  appSettings: null,
  isLoading: false,
  error: null,

  // Actions
  loadSettings: async () => {
    set({ isLoading: true, error: null });
    try {
      const settings = await getAppSettings();

      set({
        appSettings: settings,
        isLoading: false,
      });
    } catch (error) {
      set({
        error:
          error instanceof Error ? error.message : 'Failed to load settings',
        isLoading: false,
      });
    }
  },

  saveSettings: async (settings: AppSettings) => {
    set({ isLoading: true, error: null });
    try {
      await updateAppSettings(settings);

      set({
        appSettings: settings,
        isLoading: false,
      });
    } catch (error) {
      set({
        error:
          error instanceof Error ? error.message : 'Failed to save settings',
        isLoading: false,
      });
    }
  },

  exportConfig: async () => {
    set({ isLoading: true, error: null });
    try {
      const config = await exportConfig();

      set({ isLoading: false });
      return config;
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Failed to export config';
      set({
        error: errorMessage,
        isLoading: false,
      });
      throw new Error(errorMessage);
    }
  },

  importConfig: async (json: string) => {
    set({ isLoading: true, error: null });
    try {
      await importConfig(json);

      // Reload settings after import
      const settings = await getAppSettings();
      set({
        appSettings: settings,
        isLoading: false,
      });
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Failed to import config';
      set({
        error: errorMessage,
        isLoading: false,
      });
      throw new Error(errorMessage);
    }
  },

  clearError: () => {
    set({ error: null });
  },
}));
