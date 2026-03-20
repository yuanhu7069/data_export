// IPC Command Types
export interface HelloWorldCommandArgs {
  name: string;
}

export interface HelloWorldResponse {
  message: string;
}

export interface PingResponse {
  message: string;
}

// Event Types
export interface ProgressUpdateEvent {
  current: number;
  total: number;
  message: string;
}

// Store State Types
export interface AppState {
  message: string;
  isLoading: boolean;
  lastUpdate: number | null;
}

export interface AppActions {
  setMessage: (message: string) => void;
  setLoading: (loading: boolean) => void;
}
