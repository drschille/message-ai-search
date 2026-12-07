# Proposal

## Why

Users need a portable agent skill that lets a local coding agent search sermons, open cited passages, and work with notes and highlights through the documented local API. The T2 contract exists, but there is no agent-facing package that teaches the supported workflows and safeguards.

## What Changes

- Define a self-contained downloadable skill with a top-level `SKILL.md`, a bundled v1 API reference, and installation and invocation instructions verified from a clean extraction on one supported local host.
- Cover readiness checks, search and pagination, citation follow-through, span copying, and annotation create/list/update/delete operations.
- Explain loopback-only access and distinguish an empty search, an unavailable service, and a timed-out annotation create. After a create timeout, check whether the annotation was saved before considering a retry.
- Show how to resolve saved citations and annotations against the original passage after a transcript correction and calculate fresh UTF-16 anchors for new annotations on corrected text.
- Include two fixture-based answers. One opens the exact supporting passage before citing it and distinguishes quotations from inferences. The other states what the available passages could not verify.

## Capabilities

### New Capabilities

- `sermon-agent-skill`: Defines the content and behavior expected of the downloadable sermon search agent skill.

### Modified Capabilities

## Impact

T7 adds the skill source files and package metadata and verifies the examples with fictional fixtures. T11 publishes the local download and repeats the workflows against the running v1 service.
