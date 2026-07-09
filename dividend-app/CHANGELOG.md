# Changelog

All notable changes to the Dividend.properties Desktop app are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-07-09

### Added

- Initial release of Dividend.properties Desktop
- Cross-platform support (Windows, macOS, Linux) via Tauri 2
- First-run onboarding flow (welcome, auth, hardware detection, configure, register)
- Hardware discovery (CPU, GPU, RAM, storage, network, OS)
- Resource sharing configuration with granular limits
- Workload engine with HMAC-SHA256 signature verification
- Live dashboard with utilization graphs and earnings tracking
- Immutable audit log for all device actions
- Device management (rename, pause, resume, remove)
- Settings (notifications, auto-start, auto-update, data export)
- SQLite local storage for cache, logs, and earnings
- Signed auto-update support via Tauri updater
- GitHub Actions CI/CD for multi-platform builds and releases

[0.1.0]: https://github.com/dividend-properties/dividend-app/releases/tag/v0.1.0
