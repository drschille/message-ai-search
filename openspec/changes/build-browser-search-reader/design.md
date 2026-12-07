# Design

## Context

The repository contains a Rust read store and a versioned same-origin HTTP contract, but no browser search or reader. T6 supplies this browser foundation for T10 annotation integration.

## Goals / Non-Goals

**Goals:**
- Build a small browser client that follows the documented API contract.
- Keep search, citation navigation, reading order, and span copying usable with keyboard and pointer input.

**Non-Goals:**
- Implement or change the HTTP service.
- Add annotation creation or editing controls, which belong to T10.

## Decisions

- Use native HTML, CSS, and JavaScript assets served from the same origin as the API. This avoids a second development/build stack and honors the contract's same-origin model.
- Provide a loopback-only fixture server that serves the same browser assets and contract-shaped search, sermon, and passage responses from one origin. The browser uses the same relative API URLs in fixture and production runs.
- Treat API identifiers as opaque and use URL encoding when constructing direct passage navigation.
- Resolve a direct link through the passage endpoint using the exact ID in the URL. A newer version in the sermon response has a separate ID. Render a missing-passage state for a 404.
- Slice canonical text with the specified UTF-16 offsets. Render text before, between, and after span ranges as text nodes and preserve the passage's whitespace. Copy a whole passage from its canonical string and copy a span from its exact slice.
- Keep the active query and page offset as explicit client state. A changed query resets pagination, and a failed request leaves the user able to retry.
- Track the active request separately for search and reader navigation. Apply results, errors, and loading-state changes only while the originating request remains active.

## Risks / Trade-offs

- [Browser selection or copy behavior can mishandle Unicode offsets] → Add tests with supplementary characters and verify the copied slice against the contract fixture.
- [The HTTP service is implemented in a later wave] → Verify search, reading, and direct-link reload against the documented fixture server.
