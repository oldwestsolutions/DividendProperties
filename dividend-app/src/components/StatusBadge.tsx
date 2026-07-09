import { cn, statusColor, statusLabel } from "../lib/utils";

interface StatusBadgeProps {
  status: string;
  pulse?: boolean;
}

export function StatusBadge({ status, pulse }: StatusBadgeProps) {
  const isActive = status === "idle" || status === "online";

  return (
    <span
      className={cn(
        "inline-flex items-center gap-2 px-3 py-1 rounded-full text-xs font-medium border",
        isActive
          ? "border-dp-accent/30 bg-dp-accent/10"
          : "border-dp-border bg-dp-surface-elevated",
        statusColor(status)
      )}
    >
      <span
        className={cn(
          "w-2 h-2 rounded-full",
          isActive ? "bg-dp-accent" : "bg-dp-text-muted",
          pulse && isActive && "status-online"
        )}
      />
      {statusLabel(status)}
    </span>
  );
}
