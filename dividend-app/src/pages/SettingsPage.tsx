import { useEffect, useState } from "react";
import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { Toggle } from "../components/Toggle";
import { api, AppSettings } from "../api/tauri";
import { useAppStore } from "../stores/appStore";

export function SettingsPage() {
  const { settings: storeSettings, session } = useAppStore();
  const [settings, setSettings] = useState<AppSettings | null>(storeSettings);
  const [saving, setSaving] = useState(false);
  const [exported, setExported] = useState(false);

  useEffect(() => {
    if (!settings) {
      api.getSettings().then(setSettings);
    }
  }, []);

  const update = (patch: Partial<AppSettings>) => {
    if (!settings) return;
    setSettings({ ...settings, ...patch });
  };

  const save = async () => {
    if (!settings) return;
    setSaving(true);
    try {
      await api.saveSettings(settings);
    } finally {
      setSaving(false);
    }
  };

  const handleExport = async () => {
    const data = await api.exportData();
    const blob = new Blob([data], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `dividend-export-${Date.now()}.json`;
    a.click();
    URL.revokeObjectURL(url);
    setExported(true);
    setTimeout(() => setExported(false), 3000);
  };

  const handleLogout = async () => {
    await api.logout();
    useAppStore.getState().setSession(null);
    window.location.href = "/";
  };

  if (!settings) return null;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-dp-text">Settings</h1>
        <p className="text-sm text-dp-text-muted mt-1">
          Configure application preferences and privacy options
        </p>
      </div>

      <Card title="General">
        <div className="divide-y divide-dp-border">
          <Toggle
            label="Notifications"
            description="Receive alerts for workloads and dividends"
            checked={settings.notifications_enabled}
            onChange={(v) => update({ notifications_enabled: v })}
          />
          <Toggle
            label="Auto Start"
            description="Launch Dividend.properties when you log in"
            checked={settings.auto_start}
            onChange={(v) => update({ auto_start: v })}
          />
          <Toggle
            label="Automatic Updates"
            description="Install verified updates automatically"
            checked={settings.auto_update}
            onChange={(v) => update({ auto_update: v })}
          />
          <Toggle
            label="Crash Reporting"
            description="Send anonymous crash reports to help improve the app (opt-in)"
            checked={settings.crash_reporting}
            onChange={(v) => update({ crash_reporting: v })}
          />
        </div>
      </Card>

      <Card title="Logging">
        <div>
          <label className="text-xs text-dp-text-muted block mb-1.5">Log Level</label>
          <select
            value={settings.logging_level}
            onChange={(e) => update({ logging_level: e.target.value })}
            className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent"
          >
            <option value="error">Error</option>
            <option value="warn">Warning</option>
            <option value="info">Info</option>
            <option value="debug">Debug</option>
          </select>
        </div>
      </Card>

      <Card title="Data & Privacy">
        <div className="flex items-center gap-3">
          <Button variant="secondary" onClick={handleExport}>
            Export Data
          </Button>
          {exported && (
            <span className="text-sm text-dp-accent">Export downloaded</span>
          )}
        </div>
      </Card>

      <Card title="Account">
        {session && (
          <p className="text-sm text-dp-text-muted mb-4">
            Signed in as <span className="text-dp-text">{session.email}</span>
          </p>
        )}
        <Button variant="danger" onClick={handleLogout}>
          Sign Out
        </Button>
      </Card>

      <Button onClick={save} loading={saving}>
        Save Settings
      </Button>
    </div>
  );
}
