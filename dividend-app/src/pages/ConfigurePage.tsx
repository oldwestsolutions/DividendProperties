import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { Toggle } from "../components/Toggle";
import { api, SharingConfig } from "../api/tauri";
import { useAppStore } from "../stores/appStore";
import { formatBytes } from "../lib/utils";

export function ConfigurePage() {
  const navigate = useNavigate();
  const { sharing, setSharing, hardware } = useAppStore();
  const [config, setConfig] = useState<SharingConfig | null>(sharing);
  const [deviceName, setDeviceName] = useState(
    hardware?.os.hostname ?? "My Device"
  );
  const [registering, setRegistering] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!config) {
      api.getSharingConfig().then(setConfig);
    }
  }, []);

  const updateConfig = (patch: Partial<SharingConfig>) => {
    if (!config) return;
    setConfig({ ...config, ...patch });
  };

  const updateLimits = (patch: Partial<SharingConfig["limits"]>) => {
    if (!config) return;
    setConfig({ ...config, limits: { ...config.limits, ...patch } });
  };

  const handleRegister = async () => {
    if (!config) return;
    setRegistering(true);
    setError(null);
    try {
      await api.setSharingConfig(config);
      setSharing(config);
      const device = await api.registerDevice(deviceName);
      useAppStore.getState().setDevice(device);
      await api.completeOnboarding();
      navigate("/dashboard");
    } catch (err) {
      setError(String(err));
    } finally {
      setRegistering(false);
    }
  };

  if (!config) return null;

  return (
    <div className="min-h-full p-8 max-w-2xl mx-auto animate-fade-in">
      <h2 className="text-xl font-semibold text-dp-text mb-1">Configure Sharing</h2>
      <p className="text-sm text-dp-text-muted mb-6">
        Choose which resources to share. You can change these settings anytime.
      </p>

      <Card className="mb-4">
        <label className="text-xs text-dp-text-muted block mb-1.5">Device Name</label>
        <input
          type="text"
          value={deviceName}
          onChange={(e) => setDeviceName(e.target.value)}
          className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent"
        />
      </Card>

      <Card className="mb-4" title="Resources" subtitle="Enable only what you're comfortable sharing">
        <div className="divide-y divide-dp-border">
          <Toggle
            label="CPU"
            description="Share idle CPU cycles for compute workloads"
            checked={config.share_cpu}
            onChange={(v) => updateConfig({ share_cpu: v })}
          />
          <Toggle
            label="GPU"
            description="Share GPU compute for ML and rendering workloads"
            checked={config.share_gpu}
            onChange={(v) => updateConfig({ share_gpu: v })}
          />
          <Toggle
            label="RAM"
            description="Allocate memory for workload execution"
            checked={config.share_ram}
            onChange={(v) => updateConfig({ share_ram: v })}
          />
          <Toggle
            label="Storage"
            description="Provide temporary storage for workload data"
            checked={config.share_storage}
            onChange={(v) => updateConfig({ share_storage: v })}
          />
          <Toggle
            label="Network"
            description="Share bandwidth for distributed workloads"
            checked={config.share_network}
            onChange={(v) => updateConfig({ share_network: v })}
          />
        </div>
      </Card>

      <Card className="mb-6" title="Limits" subtitle="Set maximum resource usage">
        <div className="space-y-4">
          <div>
            <label className="text-xs text-dp-text-muted">
              Max CPU: {config.limits.max_cpu_percent}%
            </label>
            <input
              type="range"
              min={10}
              max={100}
              value={config.limits.max_cpu_percent}
              onChange={(e) =>
                updateLimits({ max_cpu_percent: Number(e.target.value) })
              }
              className="w-full mt-1 accent-dp-accent"
            />
          </div>
          <Toggle
            label="Idle Only"
            description="Only share resources when the system is idle"
            checked={config.limits.idle_only}
            onChange={(v) => updateLimits({ idle_only: v })}
          />
          <Toggle
            label="Battery Only"
            description="Only participate when on battery power"
            checked={config.limits.battery_only}
            onChange={(v) => updateLimits({ battery_only: v })}
          />
          <div className="text-xs text-dp-text-muted">
            Max RAM: {formatBytes(config.limits.max_ram_bytes)} · Bandwidth:{" "}
            {config.limits.max_bandwidth_mbps} Mbps
          </div>
        </div>
      </Card>

      {error && <p className="text-sm text-dp-danger mb-4">{error}</p>}

      <Button size="lg" className="w-full" loading={registering} onClick={handleRegister}>
        Register Device & Start Earning
      </Button>
    </div>
  );
}
