# Proposal

## Why

Agents can retrieve exact sermon citations today, but a question phrased differently from the transcripts can produce sparse results and require repeated lookups. Give agents a way to test likely spellings, combine alternative wording, and review more evidence in one request.

## What Changes

- Add opt-in Boolean queries with AND, OR, binary NOT, parentheses, and exact phrases on both search transports.
- Expose indexed terms, passage counts, and bounded spelling suggestions from the current corpus.
- Let callers request canonical passage text alongside ranked snippets and citations, using the existing page size of up to 100.
- Teach the downloadable skill to generate, test, and refine query alternatives and verify what the retrieved passages support.

## Capabilities

### New Capabilities

### Modified Capabilities

- `local-sermon-api` gains advanced queries, text projection, and vocabulary lookup.
- `sermon-read-store` supports advanced queries and vocabulary lookup over current passages.
- `sermon-agent-skill` gains a corpus-guided search workflow and worked examples.

## Impact

The Rust query parser, SQLite read store, HTTP search contract, and downloadable skill are affected. Existing plain searches retain their grammar and response shape. The proposal uses the existing SQLite index and passage identifiers.
