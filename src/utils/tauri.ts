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
