# Proposal

## Why

MessageHub punctuation markers appear in the browser as literal text, obscuring the distinction between prose, scripture, songs, and headings. The reader should display the formatting those markers represent.

## What Changes

- Render MessageHub formatting in the sermon reader, direct passage view, and historical comparison.
- Add an optional `format=original|markdown` query parameter to the sermon and passage read endpoints.
- Preserve canonical text, source spans, citation IDs, and existing annotation offsets and quotes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `browser-search-reader` renders MessageHub transcript formatting and preserves existing interactions over the formatted display.

- `local-sermon-api` can include a CommonMark rendering alongside canonical passage text.

## Impact

The browser renderer, stylesheet, read API, API contract documentation, and regression tests are affected. Translation and conversion back to MessageHub are deferred.
