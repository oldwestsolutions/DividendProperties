import { formatUsd } from "../lib/utils";
import { Card } from "./Card";
import type { EarningsSummary } from "../api/tauri";

interface EarningsGridProps {
  earnings: EarningsSummary;
}

export function EarningsGrid({ earnings }: EarningsGridProps) {
  const items = [
    { label: "Today", value: earnings.today_usd },
    { label: "This Week", value: earnings.week_usd },
    { label: "This Month", value: earnings.month_usd },
    { label: "Lifetime", value: earnings.lifetime_usd, highlight: true },
    { label: "Pending", value: earnings.pending_usd },
    { label: "Projected / Month", value: earnings.projected_monthly_usd },
  ];

  return (
    <div className="grid grid-cols-2 lg:grid-cols-3 gap-4">
      {items.map((item) => (
        <Card key={item.label}>
          <div className="text-xs text-dp-text-muted mb-1">{item.label}</div>
          <div
            className={`text-2xl font-semibold ${
              item.highlight ? "text-dp-accent" : "text-dp-text"
            }`}
          >
            {formatUsd(item.value)}
          </div>
        </Card>
      ))}
    </div>
  );
}
