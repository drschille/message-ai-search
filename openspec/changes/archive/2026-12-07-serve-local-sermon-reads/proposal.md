# Proposal

## Why

The browser and agent skill need a running local API to search the corpus and resolve citations. They also need to distinguish a usable empty database from an unavailable database.

## What Changes

- Start the shared loopback HTTP service and expose health, search, sermon, and passage routes under v1.
- Return a structured 503 when SQLite is temporarily unavailable and retry database access on later requests without restarting the service.
- Verify the read routes against a seeded SQLite database, including old passage IDs after corrections.

## Capabilities

### New Capabilities

### Modified Capabilities

- `local-sermon-api` defines readiness for an empty database and recovery from temporary database failure.

## Impact

T8 owns listener startup, database access, common HTTP errors, and read routes. T9 contributes annotation routes. T10 serves the browser assets, and T11 publishes the skill.
