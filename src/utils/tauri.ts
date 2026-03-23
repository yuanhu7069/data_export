import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { HelloWorldCommandArgs, PingResponse } from '../types';

/**
 * Invoke a Tauri command with error handling
 */
export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    console.error(`Error invoking command ${command}:`, error);
    throw error;
  }
}

// ==================== Configuration Management ====================

export interface AppSettings {
  theme: string;
  language: string;
  auto_save: boolean;
  save_interval: number;
}

/**
 * Get application configuration
 */
export async function getAppConfig(): Promise<Record<string, unknown>> {
  return invokeCommand('get_app_config');
}

/**
 * Update application configuration
 */
export async function updateAppConfig(
  config: Record<string, unknown>
): Promise<void> {
  return invokeCommand('update_app_config', { config });
}

/**
 * Export configuration as JSON string
 */
export async function exportConfig(): Promise<string> {
  return invokeCommand('export_config');
}

/**
 * Import configuration from JSON string
 */
export async function importConfig(json: string): Promise<void> {
  return invokeCommand('import_config', { json });
}

/**
 * Get application settings
 */
export async function getAppSettings(): Promise<AppSettings> {
  return invokeCommand('get_app_settings');
}

/**
 * Update application settings
 */
export async function updateAppSettings(settings: AppSettings): Promise<void> {
  return invokeCommand('update_app_settings', { settings });
}

// ==================== Logging Management ====================

export interface LogEntry {
  timestamp: string;
  level: string;
  module: string;
  message: string;
}

/**
 * Get recent log entries
 */
export async function getLogs(limit: number): Promise<LogEntry[]> {
  return invokeCommand('get_logs', { limit });
}

/**
 * Clear all log files
 */
export async function clearLogs(): Promise<void> {
  return invokeCommand('clear_logs');
}

/**
 * Get list of available log files
 */
export async function getLogFiles(): Promise<string[]> {
  return invokeCommand('get_log_files');
}

// ==================== Data Source Management ====================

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

/**
 * Create a new data source
 */
export async function createDataSource(
  name: string,
  sourceType: DataSourceType,
  config: DataSourceConfig
): Promise<DataSource> {
  return invokeCommand('create_data_source', {
    sourceType,
    name,
    config,
  });
}

/**
 * Update an existing data source
 */
export async function updateDataSource(
  id: string,
  name?: string,
  config?: DataSourceConfig
): Promise<void> {
  return invokeCommand('update_data_source', { id, name, config });
}

/**
 * Delete a data source
 */
export async function deleteDataSource(id: string): Promise<void> {
  return invokeCommand('delete_data_source', { id });
}

/**
 * Get a data source by ID
 */
export async function getDataSource(id: string): Promise<DataSource> {
  return invokeCommand('get_data_source', { id });
}

/**
 * List all data sources
 */
export async function listDataSources(): Promise<DataSource[]> {
  return invokeCommand('list_data_sources');
}

/**
 * Test a data source connection
 */
export async function testConnection(id: string): Promise<string> {
  return invokeCommand('test_connection', { id });
}

/**
 * Set a data source as default
 */
export async function setDefaultDataSource(id: string): Promise<void> {
  return invokeCommand('set_default_data_source', { id });
}

// ==================== Common Commands ====================

/**
 * Hello World command example
 */
export async function helloWorld(args: HelloWorldCommandArgs): Promise<string> {
  return invokeCommand<string>('hello_world', { name: args.name });
}

/**
 * Ping command for testing
 */
export async function ping(): Promise<PingResponse> {
  return invokeCommand<PingResponse>('ping');
}

/**
 * Listen to Tauri events
 */
export async function listenToEvent<T>(
  eventName: string,
  callback: (payload: T) => void
): Promise<() => void> {
  try {
    const unlisten = await listen<T>(eventName, (event) => {
      callback(event.payload as T);
    });
    return unlisten;
  } catch (error) {
    console.error(`Error listening to event ${eventName}:`, error);
    throw error;
  }
}
