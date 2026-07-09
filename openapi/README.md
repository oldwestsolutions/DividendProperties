# OpenAPI Specification

OpenAPI 3.1 specification for the Dividend.properties REST API.

## Files

| File | Description |
|------|-------------|
| `openapi.yaml` | Complete API specification |
| `schemas/` | JSON Schema definitions for core resources |

## Validation

```bash
npm install -g @redocly/cli
redocly lint openapi.yaml
```

## Code Generation

```bash
# TypeScript
npx openapi-typescript openapi.yaml -o ../sdk-js/src/generated/types.ts

# Python
datamodel-codegen --input openapi.yaml --output ../sdk-python/src/dividend_properties/models.py
```

## Coverage

- Assets, Owners, Ownership (CRUD + transfer/split/merge)
- Dividends (create, issue, cancel)
- Revenue (record, forecast, reports)
- Documents (upload, list)
- Registry (register, transfer title, archive/restore)
- Audit (immutable event log)
- Compliance (KYC, AML, sanctions)
- Notifications, Webhooks, Events
- Organizations, Users
