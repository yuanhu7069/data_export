import { create } from 'zustand';

export enum DataSourceType {
  MySQL = 'mysql',
  TiDB = 'tidb',
  Oracle = 'oracle',
  Hive = 'hive',
  Excel = 'excel',
  Csv = 'csv',
}

export interface MySQLConfig {
  type: 'mysql';
  host?: string;
  port?: number;
  database?: string;
  username?: string;
  password?: string;
}

export interface TiDBConfig {
  type: 'tidb';
  host?: string;
  port?: number;
  database?: string;
  username?: string;
  password?: string;
}

export interface OracleConfig {
  type: 'oracle';
  host?: string;
  port?: number;
  service_name?: string;
  username?: string;
  password?: string;
}

export interface HiveConfig {
  type: 'hive';
  host?: string;
  port?: number;
  database?: string;
  username?: string;
  password?: string;
}

export type DatabaseConfig =
  | MySQLConfig
  | TiDBConfig
  | OracleConfig
  | HiveConfig;

export interface FileConfig {
  type: 'file';
  path: string;
  encoding?: string;
  has_header?: boolean;
}

export interface DataSourceConfig {
  Database?: DatabaseConfig;
  File?: FileConfig;
}

export interface DataSource {
  id: string;
  name: string;
  source_type: DataSourceType;
  config: DataSourceConfig;
  is_default: boolean;
  created_at: string;
  updated_at: string;
}

export interface DataSourceState {
  dataSources: DataSource[];
  isLoading: boolean;
  error: string | null;
}

export interface DataSourceActions {
  fetchDataSources: () => Promise<void>;
  createDataSource: (
    name: string,
    sourceType: DataSourceType,
    config: DataSourceConfig
  ) => Promise<DataSource>;
  updateDataSource: (
    id: string,
    name?: string,
    config?: DataSourceConfig
  ) => Promise<void>;
  deleteDataSource: (id: string) => Promise<void>;
  testConnection: (id: string) => Promise<string>;
  setDefaultDataSource: (id: string) => Promise<void>;
  clearError: () => void;
}

interface DataSourceStore extends DataSourceState, DataSourceActions {}

export const useDataSourceStore = create<DataSourceStore>((set) => ({
  // State
  dataSources: [],
  isLoading: false,
  error: null,

  // Actions
  fetchDataSources: async () => {
    set({ isLoading: true, error: null });
    try {
      const { listDataSources } = await import('../utils/tauri');
      const sources = await listDataSources();

      set({
        dataSources: sources,
        isLoading: false,
      });
    } catch (error) {
      set({
        error:
          error instanceof Error
            ? error.message
            : 'Failed to fetch data sources',
        isLoading: false,
      });
    }
  },

  createDataSource: async (
    name: string,
    sourceType: DataSourceType,
    config: DataSourceConfig
  ) => {
    set({ isLoading: true, error: null });
    try {
      const { createDataSource: createDs } = await import('../utils/tauri');
      const dataSource = await createDs(name, sourceType, config);

      set((state) => ({
        dataSources: [...state.dataSources, dataSource],
        isLoading: false,
      }));

      return dataSource;
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Failed to create data source';
      set({
        error: errorMessage,
        isLoading: false,
      });
      throw new Error(errorMessage);
    }
  },

  updateDataSource: async (
    id: string,
    name?: string,
    config?: DataSourceConfig
  ) => {
    set({ isLoading: true, error: null });
    try {
      const { updateDataSource: updateDs } = await import('../utils/tauri');
      await updateDs(id, name, config);

      set((state) => ({
        dataSources: state.dataSources.map((ds) =>
          ds.id === id
            ? {
                ...ds,
                ...(name && { name }),
                ...(config && { config }),
                updated_at: new Date().toISOString(),
              }
            : ds
        ),
        isLoading: false,
      }));
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Failed to update data source';
      set({
        error: errorMessage,
        isLoading: false,
      });
      throw new Error(errorMessage);
    }
  },

  deleteDataSource: async (id: string) => {
    set({ isLoading: true, error: null });
    try {
      const { deleteDataSource: deleteDs } = await import('../utils/tauri');
      await deleteDs(id);

      set((state) => ({
        dataSources: state.dataSources.filter((ds) => ds.id !== id),
        isLoading: false,
      }));
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Failed to delete data source';
      set({
        error: errorMessage,
        isLoading: false,
      });
      throw new Error(errorMessage);
    }
  },

  testConnection: async (_id: string) => {
    set({ isLoading: true, error: null });
    try {
      const { testConnection } = await import('../utils/tauri');
      const result = await testConnection(_id);

      set({ isLoading: false });
      return result;
    } catch (error) {
      const errorMessage =
        error instanceof Error ? error.message : 'Connection test failed';
      set({
        error: errorMessage,
        isLoading: false,
      });
      throw new Error(errorMessage);
    }
  },

  setDefaultDataSource: async (id: string) => {
    set({ isLoading: true, error: null });
    try {
      const { setDefaultDataSource: setDefaultDs } =
        await import('../utils/tauri');
      await setDefaultDs(id);

      set((state) => ({
        dataSources: state.dataSources.map((ds) => ({
          ...ds,
          is_default: ds.id === id,
        })),
        isLoading: false,
      }));
    } catch (error) {
      const errorMessage =
        error instanceof Error
          ? error.message
          : 'Failed to set default data source';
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
