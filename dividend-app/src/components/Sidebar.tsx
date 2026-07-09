import { NavLink } from "react-router-dom";
import {
  LayoutDashboard,
  Cpu,
  History,
  Shield,
  Settings,
  Monitor,
  ScrollText,
} from "lucide-react";
import { cn } from "../lib/utils";
import { StatusBadge } from "./StatusBadge";
import { useAppStore } from "../stores/appStore";

const navItems = [
  { to: "/dashboard", icon: LayoutDashboard, label: "Dashboard" },
  { to: "/device", icon: Monitor, label: "Device" },
  { to: "/workloads", icon: Cpu, label: "Workloads" },
  { to: "/audit", icon: ScrollText, label: "Audit Log" },
  { to: "/history", icon: History, label: "History" },
  { to: "/settings", icon: Settings, label: "Settings" },
];

export function Sidebar() {
  const status = useAppStore((s) => s.status);
  const device = useAppStore((s) => s.device);

  return (
    <aside className="w-56 shrink-0 border-r border-dp-border bg-dp-surface flex flex-col h-full">
      <div className="p-5 border-b border-dp-border">
        <div className="flex items-center gap-2.5">
          <div className="w-8 h-8 rounded-lg bg-dp-accent flex items-center justify-center">
            <Shield className="w-4 h-4 text-black" />
          </div>
          <div>
            <div className="text-sm font-semibold text-dp-text">Dividend</div>
            <div className="text-[10px] text-dp-text-muted tracking-wide uppercase">
              Properties
            </div>
          </div>
        </div>
      </div>

      <nav className="flex-1 p-3 space-y-0.5">
        {navItems.map(({ to, icon: Icon, label }) => (
          <NavLink
            key={to}
            to={to}
            className={({ isActive }) =>
              cn(
                "flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors",
                isActive
                  ? "bg-dp-surface-elevated text-dp-text font-medium"
                  : "text-dp-text-muted hover:text-dp-text hover:bg-dp-surface-elevated/50"
              )
            }
          >
            <Icon className="w-4 h-4" />
            {label}
          </NavLink>
        ))}
      </nav>

      <div className="p-4 border-t border-dp-border">
        {device && (
          <div className="text-xs text-dp-text-muted mb-2 truncate">
            {device.name}
          </div>
        )}
        <StatusBadge status={status} pulse />
      </div>
    </aside>
  );
}
