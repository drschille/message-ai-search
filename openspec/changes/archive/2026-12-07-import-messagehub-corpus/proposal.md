# Proposal

## Why

T5 turns the downloaded English MessageHub corpus into a searchable local database. Refreshes must retain saved citations and protect previously imported sermons from incomplete replacements.

## What Changes

- Import local MessageHub snapshots and reconcile outcomes against the pinned 1,204-sermon baseline.
- Match logical source passages by date code and paragraph number. Keep local IDs for unchanged content and retain old passage versions after corrections.
- Flag a sermon for review when a previously imported paragraph disappears. Keep that sermon intact and commit valid imports elsewhere in the batch.

## Capabilities

### New Capabilities

- `messagehub-corpus-import` covers canonicalization, guarded refreshes, and reconciliation reporting.

### Modified Capabilities

## Impact

T5 builds on the Python download format and Rust read store. The importer consumes local files, and the fixture-backed HTTP work can proceed independently.
