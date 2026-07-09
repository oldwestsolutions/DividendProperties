# Dividend.properties Desktop

[![CI](https://github.com/dividend-properties/dividend-app/actions/workflows/ci.yml/badge.svg)](https://github.com/dividend-properties/dividend-app/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

The official open-source desktop application for participating in the [Dividend.properties](https://dividend.properties) network.

Transform your computer into dividend-producing digital property. Share selected hardware resources, monitor utilization, view audit logs, and earn verified dividends — with full control over what runs on your machine.

## Download

Pre-built installers are available on the [Releases](https://github.com/dividend-properties/dividend-app/releases) page:

| Platform | Format |
|----------|--------|
| Windows | `.msi` installer |
| macOS | `.dmg` / `.app` bundle |
| Linux | `.AppImage` / `.deb` |

## Features

- **Hardware Discovery** — Automatic detection of CPU, GPU, RAM, storage, and network
- **Resource Sharing** — Granular control over what resources are shared and when
- **Workload Engine** — Verified workload execution with signature validation
- **Live Dashboard** — Real-time utilization graphs and earnings tracking
- **Audit Log** — Immutable record of every action on your device
- **Cross-Platform** — Native experience on Windows, macOS, and Linux
- **Privacy-First** — Nothing runs without explicit permission; minimal data collection
- **Auto Updates** — Signed, verified updates via Tauri updater

## Quick Start

```
Download → Install → Sign In → Register Device → Configure Sharing → Earn Dividends
```

## Build from Source

### Prerequisites

- [Node.js](https://nodejs.org/) 20+
- [Rust](https://rustup.rs/) 1.77+
- Platform-specific dependencies for [Tauri](https://v2.tauri.app/start/prerequisites/)

### Development

```bash
git clone https://github.com/dividend-properties/dividend-app.git
cd dividend-app
npm install
npm run tauri:dev
```

### Production Build

```bash
npm run tauri:build
```

Installers are generated in `src-tauri/target/release/bundle/`.

## Architecture

```
src-tauri/src/
├── hardware/      # CPU, GPU, memory, storage, network detection
├── permissions/   # Resource sharing configuration and limits
├── scheduler/     # Workload scheduling and device status
├── monitoring/    # Real-time resource utilization sampling
├── workloads/     # Workload verification and execution engine
├── audit/         # Immutable audit event logging
├── crypto/        # Encryption and signature verification
├── storage/       # SQLite local cache and persistence
├── networking/    # REST API and WebSocket client
├── auth/          # Authentication helpers
├── updater/       # Update checking
└── diagnostics/   # System diagnostics

src/
├── pages/         # React page components
├── components/    # Reusable UI components
├── stores/        # Zustand state management
└── api/           # Tauri command bindings
```

## Security

- Encrypted local storage for sensitive data
- HMAC-SHA256 workload signature verification
- TLS for all platform communication
- Signed update verification via Tauri updater
- No arbitrary code execution — workloads run in isolated environments
- Opt-in crash reporting only

See [docs/security.md](docs/security.md) for the full security model.

## Documentation

- [Installation Guide](docs/installation.md)
- [Building from Source](docs/building.md)
- [Architecture Overview](docs/architecture.md)
- [Security Model](docs/security.md)
- [Contributing](CONTRIBUTING.md)
- [FAQ](docs/faq.md)
- [Troubleshooting](docs/troubleshooting.md)

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

MIT © [Dividend.properties](https://dividend.properties)
