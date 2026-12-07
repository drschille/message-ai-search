# Proposal

## Why

The local API contract supports notes and highlights, but the project has no durable annotation persistence yet. A store is needed so annotations survive service restarts and invalid anchors cannot silently attach to the wrong passage text.

## What Changes

- Add persistent create, list, update, and delete operations for notes and highlights.
- List annotations by the order they were created or by sermon and paragraph number.
- Allow new annotations only on the current passage version. Preserve existing annotations against superseded versions so clients can identify and review them after a correction.
- Validate passage and span anchors and ensure range anchors select the exact quoted text using half-open UTF-16 offsets.
- Enforce note body and highlight color rules, preserve annotation identity and creation time on updates, and return clear missing-record and invalid-anchor outcomes.

## Capabilities

### New Capabilities
- `annotation-store`: Durable local annotation records and validation of passage anchors.

## Impact

This is Wave 3 task T4. It affects the Rust SQLite store and annotation validation used by the later HTTP routes in T9. It depends on the shared anchor and error contract from T2 and passage/span lookup from T3. T10 must notify users when an annotation targets a superseded passage and let them compare its original anchor with the current passage before deciding whether to update it.
