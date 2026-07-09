# Dividend.properties Developer Platform

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Infrastructure for registering, managing, auditing, and distributing income from dividend-producing assets.**

## Desktop Application

The official **[Dividend.properties Desktop App](dividend-app/)** lets users download, install, and participate in the network by sharing selected hardware resources and earning verified dividends.

```bash
cd dividend-app
npm install
npm run tauri:dev
```

See [dividend-app/README.md](dividend-app/README.md) for full documentation.

## Developer Platform

The rest of this repository contains the open-source developer ecosystem (SDKs, OpenAPI, CLI, docs, examples).

## Organization Structure

This repository is the **meta-repository** for the [dividend-properties](https://github.com/dividend-properties) GitHub organization. Each top-level directory maps to an independent open-source repository.

| Repository | Description |
|------------|-------------|
| [`openapi`](openapi/) | OpenAPI 3.1 specification & JSON Schema |
| [`graphql`](graphql/) | GraphQL schema & federation definitions |
| [`sdk-js`](sdk-js/) | JavaScript/TypeScript SDK |
| [`sdk-python`](sdk-python/) | Python SDK |
| [`sdk-go`](sdk-go/) | Go SDK |
| [`sdk-rust`](sdk-rust/) | Rust SDK |
| [`sdk-java`](sdk-java/) | Java SDK |
| [`sdk-dotnet`](sdk-dotnet/) | .NET SDK |
| [`sdk-swift`](sdk-swift/) | Swift SDK |
| [`sdk-kotlin`](sdk-kotlin/) | Kotlin SDK |
| [`cli`](cli/) | Command-line interface |
| [`terraform-provider`](terraform-provider/) | Terraform provider |
| [`github-action`](github-action/) | GitHub Actions for CI/CD |
| [`webhooks`](webhooks/) | Webhook verification libraries |
| [`docs`](docs/) | Developer documentation site |
| [`examples`](examples/) | Production-ready integration examples |
| [`postman`](postman/) | Postman collection |
| [`insomnia`](insomnia/) | Insomnia workspace |
| [`docker`](docker/) | Docker images & Compose |
| [`kubernetes`](kubernetes/) | Kubernetes manifests |
| [`helm-charts`](helm-charts/) | Helm charts |
| [`terraform-examples`](terraform-examples/) | Infrastructure-as-code examples |
| [`starter-*`](starter-nextjs/) | Framework starter templates |
| [`audit-engine`](audit-engine/) | Immutable audit event engine |
| [`registry-engine`](registry-engine/) | Asset registry engine |
| [`payments`](payments/) | Distribution & payment processing |
| [`identity`](identity/) | Auth, OAuth2, RBAC |
| [`notifications`](notifications/) | Email, SMS, push, Slack integrations |
| [`compliance`](compliance/) | AML, KYC, sanctions screening |
| [`event-stream`](event-stream/) | Event streaming & subscriptions |

## Quick Start

```bash
# Install the CLI
npm install -g @dividend-properties/cli

# Authenticate
dividend login

# Initialize a project
dividend init

# List assets
dividend assets list
```

### JavaScript SDK

```typescript
import { DividendProperties } from '@dividend-properties/sdk';

const dp = new DividendProperties({ apiKey: process.env.DP_API_KEY });

const asset = await dp.assets.create({
  name: 'Sunset Apartments Unit 4B',
  type: 'residential_rental',
  valuation: { amount: 450000, currency: 'USD' },
});

const distribution = await dp.dividends.issue({
  assetId: asset.id,
  amount: { amount: 2400, currency: 'USD' },
  schedule: 'monthly',
});
```

### Python SDK

```python
from dividend_properties import DividendProperties

dp = DividendProperties(api_key=os.environ["DP_API_KEY"])

asset = dp.assets.create(
    name="Oak Creek Solar Farm",
    type="solar_farm",
    valuation={"amount": 12_500_000, "currency": "USD"},
)
```

## API Overview

| Resource | Base Path | Description |
|----------|-----------|-------------|
| Assets | `/v1/assets` | Register and manage dividend-producing assets |
| Owners | `/v1/owners` | Legal and beneficial owners |
| Ownership | `/v1/ownership` | Ownership records, transfers, splits |
| Dividends | `/v1/dividends` | Distribution scheduling and issuance |
| Revenue | `/v1/revenue` | Revenue recording and forecasting |
| Documents | `/v1/documents` | Deeds, contracts, tax forms |
| Registry | `/v1/registry` | Title registration and transfers |
| Audit | `/v1/audit` | Immutable audit trail |
| Compliance | `/v1/compliance` | KYC, AML, entity verification |
| Webhooks | `/v1/webhooks` | Event delivery configuration |

**Base URL:** `https://api.dividend.properties/v1`

## Authentication

- **API Keys** — `Authorization: Bearer dp_live_...`
- **OAuth 2.0** — Authorization code flow with PKCE
- **JWT** — Scoped tokens for service accounts
- **Organizations** — Multi-tenant with RBAC

See [docs/authentication.md](docs/content/authentication.md) for full details.

## Events & Webhooks

Every API action emits an event. Configure webhooks to receive real-time notifications:

```
asset.created          asset.updated           asset.deleted
asset.registered       ownership.transferred   ownership.split
ownership.merged         revenue.recorded        dividend.created
dividend.paid            document.uploaded       audit.created
compliance.completed     user.invited            organization.created
```

## License

MIT © [Dividend.properties](https://dividend.properties)
