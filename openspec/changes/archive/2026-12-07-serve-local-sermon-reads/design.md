# Design

## Context

The Rust read store exposes search, sermon, and historical passage retrieval synchronously. The browser and skill already use the v1 contract. The browser fixture server serves fictional data, and Wave 5 owns production asset serving.

## Goals / Non-Goals

**Goals**

- Give T8 and T9 a common HTTP router, configured loopback origin, database access boundary, and JSON error format.
- Exercise the production read routes over HTTP with an ordinary temporary SQLite database.

**Non-goals**

- T9 owns annotation handlers. T10 owns production browser serving. T11 owns skill download and live workflow verification.

## Decisions

- Use a single Rust HTTP server and place the shared service and read routes in named modules. Use a router with typed JSON and query extraction and translate extraction failures to the contract's error envelope. Separate servers for reads and annotations would split the origin and duplicate error handling.
- Default the listener to IPv4 loopback at port 8987. Expose a database path and loopback port for local use and tests. Derive the canonical origin from listener configuration and share that value with T9.
- Bind the listener independently from opening SQLite. Run synchronous store access off the async request executor and reuse a connection during normal operation. On an open or connectivity failure, leave the service running and attempt access on a subsequent request. A fail-fast startup would leave clients unable to receive the agreed readiness response.
- Keep HTTP request and response shapes explicit, including camelCase keys, nullable next offsets, and the read error mapping. Pass search text and paging values into the store and return its ranked order unchanged. Treat opaque identifiers as decoded path parameters.
- Keep the router state and error contract independent of annotation handler internals. T9 can register its routes on the same state; the T8 fixture uses the read router without waiting for T5 or T9.

## Risks / Trade-offs

- SQLite contention or inaccessible storage may be transient. Bound the time spent on each request and map recognized availability failures to 503. Map unexpected failures to 500 without returning internal database details.
- A valid corpus can contain zero rows. Readiness checks verify usable storage without requiring a populated corpus.
