import { create } from 'zustand';

// 字段映射配置
export interface FieldMapping {
  sourceField: string;
  targetField: string;
}

// 数据库导出配置
export interface DatabaseExportConfig {
  targetDataSourceId: string;
  targetTableName: string;
  fieldMappings: FieldMapping[];
}

// 文件格式枚举
export enum FileFormat {
  Excel = 'excel',
  Csv = 'csv',
}

// 文件冲突处理策略枚举
export enum FileConflictAction {
  Overwrite = 'overwrite',
  Rename = 'rename',
  Skip = 'skip',
}

// CSV 分隔符类型
export enum CsvDelimiter {
  Comma = ',',
  Semicolon = ';',
  Tab = '\t',
}

// 文件编码类型
export enum FileEncoding {
  Utf8 = 'utf8',
  Gbk = 'gbk',
}

// 文件导出配置
export interface FileExportConfig {
  filePath: string;
  fileFormat: FileFormat;
  conflictAction: FileConflictAction;
  // Excel 专用选项
  sheetName: string;
  includeHeader: boolean;
  applyStyling: boolean;  // Whether to apply Excel styling
  // CSV 专用选项
  delimiter: CsvDelimiter;
  encoding: FileEncoding;
}

// 导出进度状态
export interface ExportProgress {
  current: number;
  total: number;
  status: 'idle' | 'running' | 'success' | 'error' | 'cancelled';
  message: string;
}

// 导出结果
export interface ExportResult {
  success: boolean;
  targetDataSourceName?: string;
  targetTableName?: string;
  filePath?: string;
  rowCount: number;
  durationMs: number;
  error?: string;
}

/**
 * 导出历史记录条目
 * 用于存储每次导出操作的元数据
 */
export interface ExportHistoryEntry {
  id: string;
  timestamp: string;
  exportType: 'database' | 'file';
  sourceDataSource: string;
  targetInfo: string;
  status: 'success' | 'failed';
  rowCount: number;
  durationMs: number;
  errorMessage?: string;
}

// 导出状态
export interface ExportState {
  // 配置
  exportType: 'database' | 'file';
  dbConfig: DatabaseExportConfig;
  fileConfig: FileExportConfig;
  
  // 进度
  progress: ExportProgress;
  
  // 结果
  result: ExportResult | null;
  
  // UI 状态
  isModalOpen: boolean;
  currentStep: 'config' | 'progress' | 'result';
  
  // 历史记录
  exportHistory: ExportHistoryEntry[];
}

// 导出操作
export interface ExportActions {
  // 配置设置
  setExportType: (type: 'database' | 'file') => void;
  setTargetDataSource: (dataSourceId: string) => void;
  setTargetTableName: (tableName: string) => void;
  setFieldMappings: (mappings: FieldMapping[]) => void;
  addFieldMapping: (mapping: FieldMapping) => void;
  removeFieldMapping: (sourceField: string) => void;
  
  // 文件导出配置设置
  setFilePath: (filePath: string) => void;
  setFileFormat: (format: FileFormat) => void;
  setFileConflictAction: (action: FileConflictAction) => void;
  setSheetName: (sheetName: string) => void;
  setIncludeHeader: (include: boolean) => void;
  setApplyStyling: (apply: boolean) => void;
  setDelimiter: (delimiter: CsvDelimiter) => void;
  setFileEncoding: (encoding: FileEncoding) => void;
  
  // 进度更新
  updateProgress: (progress: Partial<ExportProgress>) => void;
  resetProgress: () => void;
  
  // 结果设置
  setResult: (result: ExportResult) => void;
  clearResult: () => void;
  
  // UI 操作
  openModal: () => void;
  closeModal: () => void;
  setStep: (step: 'config' | 'progress' | 'result') => void;
  
  // 历史记录操作
  addExportHistory: (entry: Omit<ExportHistoryEntry, 'id' | 'timestamp'>) => void;
  getExportHistory: (limit?: number) => ExportHistoryEntry[];
  clearExportHistory: () => void;
  loadExportHistory: () => void;
  
  // 重置
  resetExport: () => void;
}

interface ExportStore extends ExportState, ExportActions {}

const initialDbConfig: DatabaseExportConfig = {
  targetDataSourceId: '',
  targetTableName: '',
  fieldMappings: [],
};

const initialFileConfig: FileExportConfig = {
  filePath: '',
  fileFormat: FileFormat.Excel,
  conflictAction: FileConflictAction.Rename,
  sheetName: 'Sheet1',
  includeHeader: true,
  applyStyling: true,  // Enable styling by default
  delimiter: CsvDelimiter.Comma,
  encoding: FileEncoding.Utf8,
};

const initialProgress: ExportProgress = {
  current: 0,
  total: 0,
  status: 'idle',
  message: '',
};

const initialState: Omit<ExportState, keyof ExportActions> = {
  exportType: 'database',
  dbConfig: initialDbConfig,
  fileConfig: initialFileConfig,
  progress: initialProgress,
  result: null,
  isModalOpen: false,
  currentStep: 'config',
  exportHistory: [],
};

// localStorage key for export history
const HISTORY_STORAGE_KEY = 'export_history';
const MAX_HISTORY_ITEMS = 50;

export const useExportStore = create<ExportStore>((set, get) => ({
  ...initialState,

  // 配置设置
  setExportType: (type) => set({ exportType: type }),

  setTargetDataSource: (dataSourceId) =>
    set((state) => ({
      dbConfig: { ...state.dbConfig, targetDataSourceId: dataSourceId },
    })),

  setTargetTableName: (tableName) =>
    set((state) => ({
      dbConfig: { ...state.dbConfig, targetTableName: tableName },
    })),

  setFieldMappings: (mappings) =>
    set((state) => ({
      dbConfig: { ...state.dbConfig, fieldMappings: mappings },
    })),

  addFieldMapping: (mapping) =>
    set((state) => ({
      dbConfig: {
        ...state.dbConfig,
        fieldMappings: [...state.dbConfig.fieldMappings, mapping],
      },
    })),

  removeFieldMapping: (sourceField) =>
    set((state) => ({
      dbConfig: {
        ...state.dbConfig,
        fieldMappings: state.dbConfig.fieldMappings.filter(
          (m) => m.sourceField !== sourceField
        ),
      },
    })),

  // 文件导出配置设置
  setFilePath: (filePath) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, filePath },
    })),

  setFileFormat: (format) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, fileFormat: format },
    })),

  setFileConflictAction: (action) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, conflictAction: action },
    })),

  setSheetName: (sheetName) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, sheetName },
    })),

  setIncludeHeader: (include) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, includeHeader: include },
    })),

  setApplyStyling: (apply) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, applyStyling: apply },
    })),

  setDelimiter: (delimiter) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, delimiter },
    })),

  setFileEncoding: (encoding) =>
    set((state) => ({
      fileConfig: { ...state.fileConfig, encoding },
    })),

  // 进度更新
  updateProgress: (progress) =>
    set((state) => ({
      progress: { ...state.progress, ...progress },
    })),
  
  resetProgress: () => set({ progress: initialProgress }),

  // 结果设置
  setResult: (result) => set({ result }),
  clearResult: () => set({ result: null }),

  // UI 操作
  openModal: () => set({ isModalOpen: true, currentStep: 'config' }),
  closeModal: () => set({ isModalOpen: false }),
  setStep: (step) => set({ currentStep: step }),

  // 历史记录操作
  addExportHistory: (entry) =>
    set((state) => {
      const newEntry: ExportHistoryEntry = {
        ...entry,
        id: `${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
        timestamp: new Date().toISOString(),
      };
      
      // Add new entry at the beginning and limit to MAX_HISTORY_ITEMS
      const updatedHistory = [newEntry, ...state.exportHistory].slice(0, MAX_HISTORY_ITEMS);
      
      // Persist to localStorage
      try {
        localStorage.setItem(HISTORY_STORAGE_KEY, JSON.stringify(updatedHistory));
      } catch (e) {
        console.error('Failed to save export history:', e);
      }
      
      return { exportHistory: updatedHistory };
    }),

  getExportHistory: (limit) => {
    const history = get().exportHistory;
    return limit ? history.slice(0, limit) : history;
  },

  clearExportHistory: () => {
    try {
      localStorage.removeItem(HISTORY_STORAGE_KEY);
    } catch (e) {
      console.error('Failed to clear export history:', e);
    }
    set({ exportHistory: [] });
  },

  loadExportHistory: () => {
    try {
      const stored = localStorage.getItem(HISTORY_STORAGE_KEY);
      if (stored) {
        const history = JSON.parse(stored) as ExportHistoryEntry[];
        set({ exportHistory: history });
      }
    } catch (e) {
      console.error('Failed to load export history:', e);
    }
  },

  // 重置
  resetExport: () =>
    set({
      ...initialState,
      fileConfig: { ...initialFileConfig },
      exportHistory: get().exportHistory, // Keep history on reset
    }),
}));
