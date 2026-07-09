# Security Model

## Threat Model

The Dividend.properties desktop app is designed to protect users from:

- Unauthorized workload execution
- Data exfiltration from local storage
- Man-in-the-middle attacks on platform communication
- Tampered application updates

## Authentication

- Credentials are sent over TLS to the platform API
- Session tokens are stored in encrypted local storage
- No passwords are persisted locally

## Workload Verification

Every workload must include:

1. **Payload hash** — SHA-256 of the workload specification
2. **HMAC signature** — Signed with a device-specific secret
3. **Resource requirements** — Declared CPU, RAM, GPU, storage needs

Workloads failing signature verification are rejected and logged.

## Local Storage Encryption

Sensitive data uses XOR-based encryption with a device-generated 256-bit key. The key is generated on first launch and never leaves the device.

> **Note:** Production deployments should upgrade to AES-256-GCM with OS keychain integration.

## Network Security

- All API communication uses HTTPS (TLS 1.2+)
- WebSocket connections use WSS
- Certificate pinning planned for production releases

## Update Security

- Updates distributed via GitHub Releases
- Tauri updater verifies Ed25519 signatures
- Public key embedded in `tauri.conf.json`

## Permissions Model

Users explicitly control:

| Resource | Default | User Control |
|----------|---------|-------------|
| CPU | Off | Toggle + max % slider |
| GPU | Off | Toggle |
| RAM | Off | Toggle + max allocation |
| Storage | Off | Toggle + max bytes |
| Network | Off | Toggle + bandwidth limit |

Additional constraints: idle-only, battery-only, allowed hours, temperature thresholds.

## Audit Trail

Every action creates an immutable audit event:

- Device registered / removed
- Settings changed
- Workload received / started / completed / failed
- Dividend received
- Update installed
- Auth login / logout

Events are stored locally in SQLite and synced to the platform.

## Privacy

The app collects only:

- Hardware specifications (CPU model, RAM size, etc.)
- Resource utilization during active workloads
- Workload completion metrics

The app does **not** collect:

- Personal files or browsing history
- Keystrokes or screen content
- Location data (location nickname is user-provided and optional)

## Reporting Vulnerabilities

Email security issues to security@dividend.properties. Do not open public issues for security vulnerabilities.
