import { useState } from "react";
import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { StatusBadge } from "../components/StatusBadge";
import { api } from "../api/tauri";
import { useAppStore } from "../stores/appStore";
import { formatTimestamp } from "../lib/utils";

export function DevicePage() {
  const { device, setDevice, status } = useAppStore();
  const [saving, setSaving] = useState(false);

  if (!device) {
    return (
      <div className="text-center py-20 text-dp-text-muted">
        No device registered. Complete onboarding first.
      </div>
    );
  }

  const updateField = async (patch: Partial<typeof device>) => {
    setSaving(true);
    try {
      const updated = await api.updateDevice({ ...device, ...patch });
      setDevice(updated);
    } finally {
      setSaving(false);
    }
  };

  const handlePause = async () => {
    const updated = device.paused
      ? await api.resumeParticipation()
      : await api.pauseParticipation();
    setDevice(updated);
  };

  const handleRemove = async () => {
    if (!confirm("Remove this device from the network? This cannot be undone.")) return;
    await api.removeDevice();
    setDevice(null);
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-semibold text-dp-text">Device Management</h1>
          <p className="text-sm text-dp-text-muted mt-1">
            Manage your registered device and participation settings
          </p>
        </div>
        <StatusBadge status={status} pulse />
      </div>

      <Card title="Device Details">
        <div className="space-y-4">
          <div>
            <label className="text-xs text-dp-text-muted block mb-1.5">Device Name</label>
            <input
              type="text"
              value={device.name}
              onChange={(e) => setDevice({ ...device, name: e.target.value })}
              onBlur={() => updateField({ name: device.name })}
              className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent"
            />
          </div>
          <div>
            <label className="text-xs text-dp-text-muted block mb-1.5">Location Nickname (optional)</label>
            <input
              type="text"
              value={device.location_nickname ?? ""}
              onChange={(e) => setDevice({ ...device, location_nickname: e.target.value || undefined })}
              onBlur={() => updateField({ location_nickname: device.location_nickname })}
              placeholder="e.g. Home Office"
              className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent"
            />
          </div>
          <div>
            <label className="text-xs text-dp-text-muted block mb-1.5">Notes</label>
            <textarea
              value={device.notes ?? ""}
              onChange={(e) => setDevice({ ...device, notes: e.target.value || undefined })}
              onBlur={() => updateField({ notes: device.notes })}
              rows={3}
              className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent resize-none"
            />
          </div>
          <div className="grid grid-cols-2 gap-4 text-sm">
            <div>
              <span className="text-dp-text-muted">Device ID</span>
              <p className="text-dp-text font-mono text-xs mt-0.5">{device.id}</p>
            </div>
            <div>
              <span className="text-dp-text-muted">Registered</span>
              <p className="text-dp-text mt-0.5">{formatTimestamp(device.registered_at)}</p>
            </div>
          </div>
        </div>
      </Card>

      <Card title="Participation">
        <div className="flex items-center gap-3">
          <Button
            variant={device.paused ? "primary" : "secondary"}
            onClick={handlePause}
            loading={saving}
          >
            {device.paused ? "Resume Participation" : "Pause Participation"}
          </Button>
          <Button variant="danger" onClick={handleRemove}>
            Remove Device
          </Button>
        </div>
      </Card>
    </div>
  );
}
