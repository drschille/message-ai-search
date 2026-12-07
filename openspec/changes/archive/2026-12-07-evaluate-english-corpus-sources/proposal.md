# Proposal

## Why

T5 needs an English sermon source it can use for local indexing and agent excerpts, plus a coverage baseline against which to reconcile an import. T1 evaluates candidates and records either a source decision or the gap that blocks T5.

## What Changes

- Use the MessageHub inventory and combined KJV responses from T0 as evidence and compare MessageHub with other plausible English sermon sources.
- Document coverage, edition differences, and the evidence for local indexing and serving excerpts to agents.
- Publish a dated evaluation in `docs/corpus-source-evaluation.md` with either a source decision and coverage baseline or an explicit T5 blocker.

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

T1 depends on T0 for MessageHub source data. T5 consumes the decision and baseline when implementing and reconciling the importer.
