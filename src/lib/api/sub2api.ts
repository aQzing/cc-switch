import { invoke } from "@tauri-apps/api/core";

// Types matching Rust structs
export interface Sub2ApiLoginResult {
  success: boolean;
  email?: string;
  base_url?: string;
  message?: string;
}

export interface Sub2ApiStatus {
  logged_in: boolean;
  email?: string;
  base_url?: string;
  expired: boolean;
}

export interface Sub2ApiKey {
  id: number;
  name: string;
  key: string;
  status: string;
  group_id?: number;
  quota?: number;
  used?: number;
  created_at?: string;
  expires_at?: string;
}

export interface Sub2ApiKeyListResult {
  success: boolean;
  keys: Sub2ApiKey[];
  message?: string;
}

export interface SyncTarget {
  codex: boolean;
  opencode: boolean;
  hermes: boolean;
}

export interface SyncResult {
  codex?: string;
  opencode?: string;
  hermes?: string;
  success: boolean;
}

export const sub2apiApi = {
  async login(
    email: string,
    password: string,
    baseUrl: string,
  ): Promise<Sub2ApiLoginResult> {
    return invoke<Sub2ApiLoginResult>("sub2api_login", {
      email,
      password,
      baseUrl,
    });
  },

  async logout(): Promise<boolean> {
    return invoke<boolean>("sub2api_logout");
  },

  async getStatus(): Promise<Sub2ApiStatus> {
    return invoke<Sub2ApiStatus>("sub2api_get_status");
  },

  async listKeys(): Promise<Sub2ApiKeyListResult> {
    return invoke<Sub2ApiKeyListResult>("sub2api_list_keys");
  },

  async syncConfig(apiKey: string, target: SyncTarget): Promise<SyncResult> {
    return invoke<SyncResult>("sub2api_sync_config", { apiKey, target });
  },
};
