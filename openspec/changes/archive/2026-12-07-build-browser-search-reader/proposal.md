# Proposal

## Why

T2 defines the local API contract, and Wave 3 needs a browser client that makes that contract usable for local sermon search and reading. The repository currently has no browser search or reader implementation.

## What Changes

- Add a browser interface for searching the local sermon API with query input, paginated results, and clear loading, empty, and error states.
- Resolve a selected search citation into sermon reading order and render passage text with stable citations and selectable spans.
- Support direct passage links and copying passage or span text using canonical UTF-16 offsets.
- Provide a documented same-origin fixture demo that exercises search and reading before the production API is available.

## Capabilities

### New Capabilities

- `browser-search-reader` provides the local browser search and sermon reading experience.

### Modified Capabilities

## Impact

This is Wave 3 task T6 and depends on T2's `local-sermon-api` contract. It establishes the browser foundation for T10, which connects annotation workflows. It does not implement annotations or API endpoints.
