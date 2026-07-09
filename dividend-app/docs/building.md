# Building from Source

## Prerequisites

Install the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform.

- **Node.js** 20 or later
- **Rust** 1.77 or later (via [rustup](https://rustup.rs/))
- **npm** 10+

### Linux Additional Dependencies

```bash
sudo apt update
sudo apt install -y \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

## Clone and Build

```bash
git clone https://github.com/dividend-properties/dividend-app.git
cd dividend-app
npm install
```

### Development Mode

```bash
npm run tauri:dev
```

Hot-reloads the frontend. Rust changes require a rebuild.

### Production Build

```bash
npm run tauri:build
```

Output locations:

| Platform | Path |
|----------|------|
| Windows | `src-tauri/target/release/bundle/msi/` |
| macOS | `src-tauri/target/release/bundle/dmg/` |
| Linux | `src-tauri/target/release/bundle/appimage/` and `deb/` |

## Running Tests

```bash
# TypeScript type check
npm run lint

# Rust tests
cd src-tauri && cargo test
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `RUST_LOG` | Rust log level (`info`, `debug`, `trace`) |
| `DP_API_URL` | Override API base URL (development) |
