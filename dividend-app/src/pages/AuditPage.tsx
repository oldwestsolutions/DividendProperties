import { useEffect, useState } from "react";
import { Card } from "../components/Card";
import { api, AuditEvent } from "../api/tauri";
import { formatTimestamp } from "../lib/utils";

export function AuditPage() {
  const [events, setEvents] = useState<AuditEvent[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.listAuditEvents(100).then(setEvents).finally(() => setLoading(false));
  }, []);

  const formatEventType = (type: string) =>
    type
      .replace(/"/g, "")
      .replace(/([A-Z])/g, " $1")
      .trim()
      .replace(/^./, (s) => s.toUpperCase());

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-dp-text">Audit Log</h1>
        <p className="text-sm text-dp-text-muted mt-1">
          Immutable record of every action on this device
        </p>
      </div>

      <Card>
        {loading ? (
          <div className="text-center py-8 text-dp-text-muted">Loading...</div>
        ) : events.length === 0 ? (
          <div className="text-center py-8 text-dp-text-muted">No audit events yet.</div>
        ) : (
          <div className="space-y-0">
            {events.map((event, i) => (
              <div
                key={event.id}
                className={`flex gap-4 py-3 ${
                  i < events.length - 1 ? "border-b border-dp-border-subtle" : ""
                }`}
              >
                <div className="text-xs text-dp-text-muted w-36 shrink-0 pt-0.5">
                  {formatTimestamp(event.timestamp)}
                </div>
                <div className="flex-1 min-w-0">
                  <div className="text-xs font-medium text-dp-accent mb-0.5">
                    {formatEventType(event.event_type)}
                  </div>
                  <div className="text-sm text-dp-text">{event.details}</div>
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>
    </div>
  );
}
