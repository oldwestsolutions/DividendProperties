import { useEffect, useState } from "react";
import { Card } from "../components/Card";
import { api, WorkloadRecord } from "../api/tauri";
import { formatTimestamp, formatUsd } from "../lib/utils";

export function WorkloadsPage() {
  const [workloads, setWorkloads] = useState<WorkloadRecord[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.listWorkloads(50).then(setWorkloads).finally(() => setLoading(false));
  }, []);

  const statusColor = (status: string) => {
    switch (status) {
      case "Completed":
      case "completed":
        return "text-dp-accent";
      case "Running":
      case "running":
        return "text-dp-warning";
      case "Failed":
      case "failed":
        return "text-dp-danger";
      default:
        return "text-dp-text-muted";
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-dp-text">Workload History</h1>
        <p className="text-sm text-dp-text-muted mt-1">
          All workloads received, executed, and completed on this device
        </p>
      </div>

      <Card>
        {loading ? (
          <div className="text-center py-8 text-dp-text-muted">Loading...</div>
        ) : workloads.length === 0 ? (
          <div className="text-center py-8 text-dp-text-muted">
            No workloads yet. Workloads will appear here when assigned.
          </div>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="text-left text-dp-text-muted border-b border-dp-border">
                  <th className="pb-3 font-medium">Job ID</th>
                  <th className="pb-3 font-medium">Type</th>
                  <th className="pb-3 font-medium">Status</th>
                  <th className="pb-3 font-medium">Duration</th>
                  <th className="pb-3 font-medium">Reward</th>
                  <th className="pb-3 font-medium">Completed</th>
                </tr>
              </thead>
              <tbody>
                {workloads.map((w) => (
                  <tr key={w.id} className="border-b border-dp-border-subtle">
                    <td className="py-3 font-mono text-xs">{w.id.slice(0, 16)}...</td>
                    <td className="py-3">{w.workload_type}</td>
                    <td className={`py-3 ${statusColor(w.status)}`}>
                      {typeof w.status === "string"
                        ? w.status.replace(/"/g, "").replace(/_/g, " ")
                        : w.status}
                    </td>
                    <td className="py-3">
                      {w.resource_usage
                        ? `${w.resource_usage.duration_secs}s`
                        : "—"}
                    </td>
                    <td className="py-3 text-dp-accent">{formatUsd(w.reward_usd)}</td>
                    <td className="py-3 text-dp-text-muted">
                      {w.completed_at ? formatTimestamp(w.completed_at) : "—"}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>
    </div>
  );
}
