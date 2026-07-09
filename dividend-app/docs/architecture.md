# Architecture Overview

## Design Principles

1. **User owns their hardware** — Nothing runs without explicit permission
2. **Transparency** — Every action is logged in an immutable audit trail
3. **Security first** — Signed workloads, encrypted storage, TLS communication
4. **Offline-capable** — Local SQLite cache; sync when connected
5. **Extensible** — Workload types can be added without redesigning the app

## Component Diagram

```
┌─────────────────────────────────────────────────────────┐
│                    React Frontend                        │
│  Dashboard · Onboarding · Settings · Audit Log           │
└──────────────────────┬──────────────────────────────────┘
                       │ Tauri IPC (invoke/events)
┌──────────────────────▼──────────────────────────────────┐
│                    Rust Backend                          │
│                                                          │
│  ┌──────────┐  ┌───────────┐  ┌──────────────────────┐  │
│  │ Hardware │  │ Workloads │  │ Monitoring/Scheduler │  │
│  └──────────┘  └───────────┘  └──────────────────────┘  │
│  ┌──────────┐  ┌───────────┐  ┌──────────────────────┐  │
│  │  Audit   │  │  Crypto   │  │ Networking (REST/WS) │  │
│  └──────────┘  └───────────┘  └──────────────────────┘  │
│  ┌──────────────────────────────────────────────────┐   │
│  │              SQLite Storage                       │   │
│  └──────────────────────────────────────────────────┘   │
└──────────────────────┬──────────────────────────────────┘
                       │ HTTPS / WSS
┌──────────────────────▼──────────────────────────────────┐
│              Dividend.properties Platform API              │
└─────────────────────────────────────────────────────────┘
```

## Data Flow

### Workload Lifecycle

1. Platform assigns workload via WebSocket
2. App verifies HMAC-SHA256 signature
3. User limits checked (CPU, RAM, hours, idle-only)
4. Workload executed in isolated environment
5. Resource utilization measured
6. Completion reported to platform
7. Dividend credited to earnings
8. Audit event recorded locally

### Local Storage

SQLite database at:
- **Windows:** `%APPDATA%\dividend-properties\app.db`
- **macOS:** `~/Library/Application Support/dividend-properties/app.db`
- **Linux:** `~/.local/share/dividend-properties/app.db`

Tables: `settings`, `device`, `audit_events`, `workloads`, `earnings`, `utilization_samples`

## Frontend Architecture

- **React 19** with TypeScript
- **React Router** for navigation
- **Zustand** for global state
- **Recharts** for utilization graphs
- **Tailwind CSS 4** for styling

## IPC Commands

All frontend ↔ backend communication uses Tauri `invoke()`:

| Command | Description |
|---------|-------------|
| `detect_hardware` | Scan CPU, GPU, RAM, storage, network |
| `register_device` | Register device with platform |
| `get_utilization` | Sample current resource usage |
| `simulate_workload` | Execute a signed test workload |
| `list_audit_events` | Retrieve audit log |
| `export_data` | Export all local data as JSON |

## Events

Backend emits Tauri events to the frontend:

- `device-registered`
- `workload-started`
- `dividend-received`
