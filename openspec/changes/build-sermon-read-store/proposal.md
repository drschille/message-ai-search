# Proposal

## Why

Message Search needs a persistent read store before it can import the English corpus or serve ranked search and sermon retrieval. Transcript corrections can shift annotation offsets, so a saved citation or highlight must still resolve to the exact passage text it originally referenced.

## What Changes

- Establish the Rust read store with SQLite migrations for sermons, canonical passage text, ordered spans, and a passage-level FTS5 index.
- Provide ranked search with plain-text snippets, word and phrase matching, and deterministic pagination. Verify phrases, ranking, pagination, and empty results against fixtures.
- Retrieve sermons in reading order and resolve individual passages by opaque ID. Preserve existing IDs for unchanged passages and spans under the existing contract.
- Give corrected passage text a new ID and keep the previous passage's canonical text, citation, and spans readable by its original ID. Search and normal sermon reading use the current passage. Verify that an older citation still resolves after a correction and that its original span offsets still select the original text.

## Capabilities

### New Capabilities

- `sermon-read-store` covers persistent sermon and passage storage, full-text indexing, and retrieval of current and historical passages.

### Modified Capabilities

- `local-sermon-api` guarantees that a superseded passage remains retrievable by ID and that search and sermon reads use current passages.

## Impact

This is Wave 3 task T3. It supplies passage lookup for T4 annotation validation, storage and index operations for T5 corpus import, and read operations for T8 HTTP endpoints. Annotation persistence, MessageHub import and reconciliation, and HTTP routing are covered by their respective tasks.
