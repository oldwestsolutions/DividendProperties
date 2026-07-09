# Frequently Asked Questions

## General

### What is Dividend.properties?

Dividend.properties is infrastructure for transforming computing resources into dividend-producing digital property. The desktop app lets you contribute selected hardware resources and earn verified dividends.

### Is it safe to share my hardware?

Yes, with caveats. You control exactly which resources are shared and when. All workloads are signature-verified, logged, and run within resource limits you define. Nothing executes without your permission.

### How much can I earn?

Earnings depend on your hardware capabilities, resource availability, and network demand. The dashboard shows today, weekly, monthly, and projected earnings.

## Technical

### What workloads run on my machine?

Workloads are verified compute tasks assigned by the platform — benchmarks, distributed computing, ML inference, and similar tasks. Arbitrary code execution is not permitted.

### Does the app run when I'm using my computer?

By default, "Idle Only" mode is enabled. The app only shares resources when your system is idle. You can change this in Settings.

### Where is my data stored?

Locally in SQLite at your platform's application data directory. See [Architecture](architecture.md) for paths.

### Can I run multiple devices?

Yes. Register each device with a unique name from its own installation.

## Troubleshooting

### The app won't start

Ensure you have the latest version. On macOS, right-click → Open if Gatekeeper blocks the app. Check [Troubleshooting](troubleshooting.md).

### Workloads aren't being assigned

Verify participation is not paused, sharing is enabled for at least one resource, and you're within allowed hours.

### How do I uninstall?

- **Windows:** Settings → Apps → Dividend.properties → Uninstall
- **macOS:** Drag from Applications to Trash
- **Linux:** `sudo dpkg -r dividend-properties` or delete the AppImage

Local data remains until manually deleted from the application data directory.
