# Dividend.properties GraphQL API

GraphQL schema for the Dividend.properties platform. Supports queries, mutations, and real-time subscriptions.

## Endpoint

```
POST https://api.dividend.properties/graphql
```

## Subscriptions (WebSocket)

```
wss://api.dividend.properties/graphql
```

## Schema

See [`schema.graphql`](schema.graphql) for the complete schema definition.

## Example Query

```graphql
query PortfolioOverview($orgId: ID!) {
  organization(id: $orgId) {
    assets(first: 20, status: ACTIVE) {
      edges {
        node {
          id
          name
          type
          valuation { amount currency }
          ownership {
            owner { name email }
            percentage
          }
          recentDividends(first: 5) {
            edges {
              node {
                amount { amount currency }
                status
                issuedAt
              }
            }
          }
        }
      }
    }
  }
}
```
