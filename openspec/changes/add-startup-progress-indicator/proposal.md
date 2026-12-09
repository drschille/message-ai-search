# Proposal

## Why

The bundled application extracts the sermon archive and imports the full corpus before it starts listening. On first launch this can take long enough that a user cannot tell whether startup is working or stalled. A small terminal progress indicator makes initialization understandable without changing the API.

## What Changes

- Report the corpus preparation phase and show import progress as sermons are processed.
- Report successful initialization before the API begins listening, and identify the phase if startup fails.
- Keep progress on standard error so the existing API-origin output and API contract remain unchanged.

## Capabilities

### New Capabilities
- `bundled-application-startup`: User-visible progress and completion feedback while the packaged application prepares its corpus and database.

### Modified Capabilities
- None. The existing API contract does not define command-line startup feedback.

## Impact

The `message-search` launcher and its startup documentation are affected. No API routes, database schema, dependencies, or Linux/macOS install formats need to change.
