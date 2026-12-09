# Design

## Context

The Axum search route decodes URL parameters and passes them to the read store. Routing must distinguish the literal QUERY method from other methods on the same path and preserve the existing handling for GET and unsupported methods.

## Goals

Keep parsing specific to each HTTP method and share search execution, defaulting, and response construction.

## Decisions

- Dispatch QUERY on the existing search route by exact HTTP method. Keep Axum's existing GET handling and preserve the API's method-not-allowed response for other methods.
- Decode the JSON fields into the same search input used by GET. Apply grammar and pagination validation through the shared search path so ranking, citation formatting, and database failures behave consistently.
- Map malformed JSON and invalid fields to the standard request error envelope. Use 415 for unsupported body media types and advertise JSON with `Accept-Query` on that response.

## Risks / Trade-offs

Clients and intermediaries must support sending QUERY to use the JSON form. Keeping GET allows current clients to continue using the existing contract.

## Migration Plan

The route is additive and requires no data migration. Update the HTTP contract with a QUERY example and leave client adoption optional.
