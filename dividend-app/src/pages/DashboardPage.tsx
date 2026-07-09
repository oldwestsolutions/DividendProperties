import { useEffect, useState } from "react";
import { Activity, Cpu, HardDrive, Wifi } from "lucide-react";
import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { EarningsGrid } from "../components/EarningsGrid";
import { ResourceChart } from "../components/ResourceChart";
import { StatusBadge } from "../components/StatusBadge";
import { api } from "../api/tauri";
import { useAppStore } from "../stores/appStore";
import { formatBytes, formatPercent } from "../lib/utils";

export function DashboardPage() {
  const { status, utilization, earnings, refreshDashboard } = useAppStore();
  const [history, setHistory] = useState<
    { timestamp: string; cpu_percent: number; memory_used_bytes: number; memory_total_bytes: number }[]
  >([]);
  const [simulating, setSimulating] = useState(false);

  useEffect(() => {
    refreshDashboard();
    api.getUtilizationHistory(60).then((data) =>
      setHistory(
        data as {
          timestamp: string;
          cpu_percent: number;
          memory_used_bytes: number;
          memory_total_bytes: number;
        }[]
      )
    );

    const interval = setInterval(() => {
      refreshDashboard();
      api.getUtilizationHistory(60).then((data) =>
        setHistory(
          data as {
            timestamp: string;
            cpu_percent: number;
            memory_used_bytes: number;
            memory_total_bytes: number;
          }[]
        )
      );
    }, 5000);

    return () => clearInterval(interval);
  }, []);

  const handleSimulateWorkload = async () => {
    setSimulating(true);
    try {
      await api.simulateWorkload();
      await refreshDashboard();
    } finally {
      setSimulating(false);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-semibold text-dp-text">Dashboard</h1>
          <p className="text-sm text-dp-text-muted mt-1">
            Monitor your device, resources, and earnings
          </p>
        </div>
        <div className="flex items-center gap-3">
          <StatusBadge status={status} pulse />
          <Button
            variant="secondary"
            size="sm"
            loading={simulating}
            onClick={handleSimulateWorkload}
          >
            Simulate Workload
          </Button>
        </div>
      </div>

      {earnings && <EarningsGrid earnings={earnings} />}

      {utilization && (
        <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
          {[
            {
              icon: Cpu,
              label: "CPU",
              value: formatPercent(utilization.cpu_percent),
            },
            {
              icon: Activity,
              label: "Memory",
              value: formatPercent(
                (utilization.memory_used_bytes / utilization.memory_total_bytes) * 100
              ),
            },
            {
              icon: HardDrive,
              label: "Storage",
              value: formatPercent(
                (utilization.storage_used_bytes / utilization.storage_total_bytes) * 100
              ),
            },
            {
              icon: Wifi,
              label: "Network",
              value: `${formatBytes(utilization.network_rx_bytes)}/s`,
            },
          ].map(({ icon: Icon, label, value }) => (
            <Card key={label}>
              <div className="flex items-center gap-2 mb-2">
                <Icon className="w-4 h-4 text-dp-accent" />
                <span className="text-xs text-dp-text-muted">{label}</span>
              </div>
              <div className="text-xl font-semibold text-dp-text">{value}</div>
            </Card>
          ))}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <ResourceChart data={history} title="CPU Utilization" dataKey="cpu_percent" />
        <ResourceChart data={history} title="Memory Utilization" dataKey="memory_percent" />
      </div>
    </div>
  );
}
