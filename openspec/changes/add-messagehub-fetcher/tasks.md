# Tasks

## 1. Inspect MessageHub responses

- [ ] 1.1 Inspect the English inventory and one combined KJV response. Verify the inventory shape, dateCode extraction, and both JSON response types. Create representative test fixtures.

## 2. Implement the Python fetcher

- [ ] 2.1 Implement inventory retrieval and sample selection with a local output directory. Verify raw inventory bytes, deduplication, CLI help, and the sample limit with fixtures.
- [ ] 2.2 Implement raw sermon download, atomic file writes, failure reporting, and resume. Verify successful writes and recovery from HTTP errors and invalid JSON with fixtures.
- [ ] 2.3 Implement default certificate verification and opt-in bypass for the MessageHub origin. Verify default and opt-in behavior and rejection of cross-origin and downgrade redirects. Document the CLI, output layout, resume behavior, and bypass.

## 3. Verify a live sample

- [ ] 3.1 Run a small live sample into a temporary directory, confirm the inventory and sermon files parse as JSON, and rerun against the same directory to verify that completed sermon files are reused.
