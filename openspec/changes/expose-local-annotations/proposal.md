# Proposal

## Why

The local API needs to expose the existing annotation store so browser and agent clients can work with saved notes and highlights.

## What Changes

- Add v1 annotation create, list, update, and delete routes in a separate module.
- Preserve PATCH omission and explicit null semantics and return structured errors for invalid anchors and missing resources.
- Reject annotation writes from mismatched origins with 403 and `forbidden_origin`. Verify that rejected POST, PATCH, and DELETE requests leave storage unchanged.

## Capabilities

### New Capabilities

### Modified Capabilities

- `local-sermon-api` specifies annotation HTTP mutation checks, listing orders, and handling of historical targets.

## Impact

T9 uses the annotation store and mounts on the shared T8 service. Route work can be tested independently with a temporary SQLite fixture before final composition.
