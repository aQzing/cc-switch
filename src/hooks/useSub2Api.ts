import { useState, useEffect, useCallback } from "react";
import { sub2apiApi } from "@/lib/api/sub2api";
import type {
  Sub2ApiStatus,
  Sub2ApiKey,
  SyncTarget,
  SyncResult,
} from "@/lib/api/sub2api";

interface UseSub2ApiReturn {
  // State
  status: Sub2ApiStatus | null;
  keys: Sub2ApiKey[];
  loading: boolean;
  error: string | null;

  // Actions
  login: (
    email: string,
    password: string,
    baseUrl: string,
  ) => Promise<boolean>;
  logout: () => Promise<void>;
  refreshKeys: () => Promise<void>;
  syncConfig: (
    apiKey: string,
    target: SyncTarget,
  ) => Promise<SyncResult | null>;
  clearError: () => void;
}

export function useSub2Api(): UseSub2ApiReturn {
  const [status, setStatus] = useState<Sub2ApiStatus | null>(null);
  const [keys, setKeys] = useState<Sub2ApiKey[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Load status on mount
  useEffect(() => {
    sub2apiApi
      .getStatus()
      .then(setStatus)
      .catch(() => {});
  }, []);

  const login = useCallback(
    async (email: string, password: string, baseUrl: string) => {
      setLoading(true);
      setError(null);
      try {
        const result = await sub2apiApi.login(email, password, baseUrl);
        if (result.success) {
          const newStatus = await sub2apiApi.getStatus();
          setStatus(newStatus);
          // Auto-load keys after login
          const keyResult = await sub2apiApi.listKeys();
          setKeys(keyResult.keys);
          return true;
        }
        setError(result.message || "Login failed");
        return false;
      } catch (e: any) {
        setError(e?.toString() || "Login failed");
        return false;
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  const logout = useCallback(async () => {
    setLoading(true);
    try {
      await sub2apiApi.logout();
      setStatus(null);
      setKeys([]);
      setError(null);
    } catch (e: any) {
      setError(e?.toString() || "Logout failed");
    } finally {
      setLoading(false);
    }
  }, []);

  const refreshKeys = useCallback(async () => {
    if (!status?.logged_in) return;
    setLoading(true);
    setError(null);
    try {
      const result = await sub2apiApi.listKeys();
      setKeys(result.keys);
    } catch (e: any) {
      setError(e?.toString() || "Failed to load keys");
    } finally {
      setLoading(false);
    }
  }, [status?.logged_in]);

  const syncConfig = useCallback(
    async (apiKey: string, target: SyncTarget) => {
      setLoading(true);
      setError(null);
      try {
        const result = await sub2apiApi.syncConfig(apiKey, target);
        if (!result.success) {
          const errors = [result.codex, result.opencode, result.hermes]
            .filter((v) => v?.startsWith("Error"))
            .join("; ");
          setError(errors || "Sync completed with errors");
        }
        return result;
      } catch (e: any) {
        setError(e?.toString() || "Sync failed");
        return null;
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  const clearError = useCallback(() => setError(null), []);

  return {
    status,
    keys,
    loading,
    error,
    login,
    logout,
    refreshKeys,
    syncConfig,
    clearError,
  };
}
