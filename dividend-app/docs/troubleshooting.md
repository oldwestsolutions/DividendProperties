# Troubleshooting

## Application Won't Launch

### Windows

1. Install [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)
2. Run as Administrator once to complete setup
3. Check Windows Event Viewer for errors

### macOS

1. Right-click the app → Open (bypasses Gatekeeper on first launch)
2. System Settings → Privacy & Security → Allow
3. Ensure macOS 11+ and WebKit is available

### Linux

1. Install WebKitGTK: `sudo apt install libwebkit2gtk-4.1-0`
2. For AppImage: `chmod +x` the file
3. Check `~/.local/share/dividend-properties/` for crash logs

## Hardware Not Detected

1. Restart the application
2. Run with debug logging: `RUST_LOG=debug npm run tauri:dev`
3. On Linux, ensure `/proc` and `/sys` are accessible

## Connection Issues

1. Check internet connectivity
2. Verify firewall allows `api.dividend.properties` (HTTPS, port 443)
3. Corporate proxies may block WebSocket connections

## High CPU Usage

1. Lower max CPU percentage in sharing settings
2. Enable "Idle Only" mode
3. Pause participation when not needed

## Database Errors

Reset local data:

1. Export data first (Settings → Export Data)
2. Delete the database file:
   - Windows: `%APPDATA%\dividend-properties\app.db`
   - macOS: `~/Library/Application Support/dividend-properties/app.db`
   - Linux: `~/.local/share/dividend-properties/app.db`
3. Restart the application and re-register

## Getting Help

- [GitHub Issues](https://github.com/dividend-properties/dividend-app/issues)
- [FAQ](faq.md)
- developers@dividend.properties

When reporting issues, include:
- OS and version
- App version (Settings → About)
- Debug logs (`RUST_LOG=debug`)
