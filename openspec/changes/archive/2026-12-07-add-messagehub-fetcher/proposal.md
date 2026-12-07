# Proposal

## Why

T0 needs a repeatable way to collect English sermon inventory and response samples. Those files give the next task evidence for evaluating MessageHub's corpus coverage and reuse terms.

## What Changes

- Add a Python command-line tool that saves the MessageHub English inventory and the combined KJV response for each selected sermon as raw JSON.
- Resume interrupted downloads by reusing valid local responses and fetching failed or missing ones.
- Verify TLS certificates by default and provide an explicit per-run bypass restricted to MessageHub.
- Verify the fetcher with offline fixtures and a small live sample.

## Capabilities

### New Capabilities

- `messagehub-corpus-fetch` covers downloading and resuming local snapshots from the MessageHub English API.

### Modified Capabilities

## Impact

This introduces a standalone Python tool and fixture tests. It uses the MessageHub English sermons API and writes local files for corpus evaluation.
