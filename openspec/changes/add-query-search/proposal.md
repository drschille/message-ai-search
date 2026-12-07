# Proposal

## Why

Clients currently send search criteria in the URL. HTTP QUERY lets them send the same criteria in a JSON body while retaining safe, idempotent search semantics.

## What Changes

- Add `QUERY /api/v1/search` with a JSON body that accepts `q`, `limit`, and `offset`.
- Return the same ranked results and pagination as the equivalent GET request.
- Keep `GET /api/v1/search` available to existing clients.

## Capabilities

### New Capabilities

### Modified Capabilities

- `local-sermon-api` gains a JSON request form for ranked search.

## Impact

The local HTTP router, search request handling, API integration tests, and public API contract are affected.
