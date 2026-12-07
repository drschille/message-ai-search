# Tasks

## 1. Service and readiness

- [ ] 1.1 Add a configurable loopback listener, shared router state, and consistent JSON errors. Verify the default address, loopback binding on a test port, and the reusable routing and configured-origin interface for T9.
- [ ] 1.2 Implement reusable SQLite access and health. Start against a temporarily inaccessible database and verify 503; restore access and verify health and a read succeed on the same listener. Verify 200 health with an initialized empty database.

## 2. Read routes

- [ ] 2.1 Implement ranked search, defaults, pagination, and request validation through the store. Check camelCase response fields, phrase matches, page continuity, terminal and empty pages, and 400 errors over HTTP.
- [ ] 2.2 Implement sermon and passage reads, including historical lookup. Resolve a search hit to its exact citation, verify sermon reading order and UTF-16 spans, and test that an old ID still returns the original text after a correction. Verify structured 404s for unknown IDs.
- [ ] 2.3 Document startup, database path selection, and readiness behavior. Run the documented command against a temporary database and exercise health and search through the running listener.
