import React, { useState, useEffect } from "react";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Checkbox } from "@/components/ui/checkbox";
import { useSub2Api } from "@/hooks/useSub2Api";
import type { SyncTarget } from "@/lib/api/sub2api";

interface Sub2ApiLoginDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

const DEFAULT_BASE_URL = "https://api.mcorgai.com";

export function Sub2ApiLoginDialog({
  open,
  onOpenChange,
}: Sub2ApiLoginDialogProps) {
  const {
    status,
    keys,
    loading,
    error,
    login,
    logout,
    refreshKeys,
    syncConfig,
    clearError,
  } = useSub2Api();

  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [baseUrl, setBaseUrl] = useState(DEFAULT_BASE_URL);
  const [syncTarget, setSyncTarget] = useState<SyncTarget>({
    codex: true,
    opencode: true,
    hermes: false,
  });
  const [selectedKeyId, setSelectedKeyId] = useState<number | null>(null);
  const [syncResult, setSyncResult] = useState<string | null>(null);

  // Auto-fill base URL from status
  useEffect(() => {
    if (status?.base_url) {
      setBaseUrl(status.base_url);
    }
  }, [status?.base_url]);

  // Auto-select first active key
  useEffect(() => {
    if (keys.length > 0 && selectedKeyId === null) {
      const activeKey = keys.find((k) => k.status === "active");
      if (activeKey) setSelectedKeyId(activeKey.id);
    }
  }, [keys, selectedKeyId]);

  const handleLogin = async () => {
    if (!email || !password) return;
    await login(email, password, baseUrl);
  };

  const handleLogout = async () => {
    await logout();
    setEmail("");
    setPassword("");
    setSelectedKeyId(null);
    setSyncResult(null);
  };

  const handleSync = async () => {
    const key = keys.find((k) => k.id === selectedKeyId);
    if (!key) return;
    const result = await syncConfig(key.key, syncTarget);
    if (result?.success) {
      setSyncResult("✅ 配置已同步到所选 Agent");
    } else {
      setSyncResult(null);
    }
  };

  const isLoggedIn = status?.logged_in && !status?.expired;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[500px]">
        <DialogHeader>
          <DialogTitle>🔗 登录 Sub2API 服务</DialogTitle>
          <DialogDescription>
            登录后可一键配置 Codex、OpenCode 等 Agent
          </DialogDescription>
        </DialogHeader>

        {error && (
          <div className="bg-red-50 dark:bg-red-900/20 text-red-600 dark:text-red-400 text-sm p-3 rounded-md">
            {error}
            <button
              onClick={clearError}
              className="ml-2 underline text-xs"
            >
              关闭
            </button>
          </div>
        )}

        {!isLoggedIn ? (
          /* Login Form */
          <div className="space-y-4">
            <div>
              <Label htmlFor="baseUrl">服务地址</Label>
              <Input
                id="baseUrl"
                value={baseUrl}
                onChange={(e) => setBaseUrl(e.target.value)}
                placeholder="https://api.mcorgai.com"
              />
            </div>
            <div>
              <Label htmlFor="email">邮箱</Label>
              <Input
                id="email"
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="your@email.com"
              />
            </div>
            <div>
              <Label htmlFor="password">密码</Label>
              <Input
                id="password"
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="••••••••"
                onKeyDown={(e) => e.key === "Enter" && handleLogin()}
              />
            </div>
            <DialogFooter>
              <Button onClick={handleLogin} disabled={loading}>
                {loading ? "登录中..." : "登录"}
              </Button>
            </DialogFooter>
          </div>
        ) : (
          /* Logged In — Key List + Sync */
          <div className="space-y-4">
            <div className="flex items-center justify-between text-sm">
              <span className="text-green-600 dark:text-green-400">
                ✅ 已连接 {status?.email}
              </span>
              <Button variant="ghost" size="sm" onClick={handleLogout}>
                退出
              </Button>
            </div>

            {/* API Key List */}
            <div>
              <Label className="text-sm font-medium">API Keys</Label>
              {keys.length === 0 ? (
                <div className="mt-2 p-4 border rounded-md text-center text-sm text-muted-foreground">
                  <p>⚠️ 您还没有 API Key</p>
                  <p className="mt-1">
                    请先到{" "}
                    <a
                      href={`${baseUrl}/admin`}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="text-blue-500 underline"
                    >
                      管理面板
                    </a>{" "}
                    创建一个 API Key
                  </p>
                </div>
              ) : (
                <div className="mt-2 space-y-2">
                  {keys.map((key) => (
                    <div
                      key={key.id}
                      className={`flex items-center gap-3 p-3 border rounded-md cursor-pointer transition-colors ${
                        selectedKeyId === key.id
                          ? "border-blue-500 bg-blue-50 dark:bg-blue-900/20"
                          : "hover:bg-muted"
                      }`}
                      onClick={() => setSelectedKeyId(key.id)}
                    >
                      <Checkbox
                        checked={selectedKeyId === key.id}
                        onCheckedChange={() => setSelectedKeyId(key.id)}
                      />
                      <div className="flex-1 min-w-0">
                        <div className="text-sm font-medium truncate">
                          {key.name}
                        </div>
                        <div className="text-xs text-muted-foreground font-mono">
                          {key.key.slice(0, 8)}...{key.key.slice(-4)}
                        </div>
                      </div>
                      <span
                        className={`text-xs px-2 py-0.5 rounded-full ${
                          key.status === "active"
                            ? "bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400"
                            : "bg-gray-100 text-gray-500"
                        }`}
                      >
                        {key.status === "active" ? "活跃" : "停用"}
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </div>

            {/* Sync Target */}
            {keys.length > 0 && (
              <>
                <div>
                  <Label className="text-sm font-medium">同步到</Label>
                  <div className="mt-2 flex gap-4">
                    {(["codex", "opencode", "hermes"] as const).map((app) => (
                      <label
                        key={app}
                        className="flex items-center gap-2 text-sm cursor-pointer"
                      >
                        <Checkbox
                          checked={syncTarget[app]}
                          onCheckedChange={(checked) =>
                            setSyncTarget((prev) => ({
                              ...prev,
                              [app]: !!checked,
                            }))
                          }
                        />
                        <span className="capitalize">{app}</span>
                      </label>
                    ))}
                  </div>
                </div>

                <DialogFooter className="gap-2">
                  <Button
                    variant="outline"
                    onClick={refreshKeys}
                    disabled={loading}
                  >
                    刷新
                  </Button>
                  <Button
                    onClick={handleSync}
                    disabled={loading || !selectedKeyId}
                  >
                    {loading ? "同步中..." : "一键同步配置"}
                  </Button>
                </DialogFooter>

                {syncResult && (
                  <div className="text-sm text-green-600 dark:text-green-400 text-center">
                    {syncResult}
                  </div>
                )}
              </>
            )}
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
