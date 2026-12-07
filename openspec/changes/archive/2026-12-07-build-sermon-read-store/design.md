# Design

## Context

The repository currently has a Python fetcher and raw MessageHub response fixtures. T3 introduces the first Rust persistence layer. The local API contract defines citation fields, the search grammar, and UTF-16 offsets. T5 will turn the raw response blocks into canonical records for this layer.

## Goals / Non-Goals

**Goals**

- Expose Rust operations that T4 can use to resolve an annotation target and T8 can use for search and reading. Distinguish a missing record from a database failure.
- Give T5 a source-neutral write operation that publishes one sermon atomically and can safely retry unchanged input.

**Non-goals**

- The importer owns MessageHub parsing, canonicalization, and corpus reconciliation. T4 owns annotation writes. T8 owns HTTP routing and status mapping.

## Decisions

- **Use a Rust library backed by SQLite with FTS5.** Versioned migrations initialize the schema on open. Use a bundled SQLite build with FTS5 enabled so supported environments use the same search features. Linking the system SQLite would reduce the build footprint and make FTS5 availability depend on the host.
- **Separate logical passage identity from stored versions.** A sermon row has an opaque ID and a unique edition-aware source key. A logical passage has a stable source key within the sermon and points to its current version. Each version has an opaque public ID, canonical text, and version-scoped spans. Display metadata and reading order are independent of the source keys. Keep a citation snapshot for a version when it is superseded so later metadata edits preserve the old citation. Overwriting a version would invalidate old anchors. Storing a complete copy of each sermon per correction would duplicate unchanged passages.
- **Publish versions and index changes in one transaction.** The write operation accepts source keys, display metadata, canonical text, and ordered span boundaries. Validate uniqueness and UTF-16 scalar-boundary offsets before commit. Reuse the current ID for identical text and boundaries. Treat a boundary change as a new version so old span IDs still resolve to their original slices. Update the current pointer and FTS5 row together, retaining the superseded row and its spans for direct lookup. A separate indexing pass would let readers observe a mix of old and new state.
- **Index current passages only.** Use one FTS5 entry per current passage and keep the versions table as the source for exact reads. Translate words and quoted phrases into a parameterized FTS expression using the index tokenizer's token boundaries. Join clauses with implicit AND and treat punctuation outside the phrase delimiters as token boundaries. Reject malformed quoted input through a typed validation error and return an empty page for nonblank input with no searchable tokens. Passing user text directly to FTS would expose its operator grammar.
- **Keep ranking and paging in the same query.** Sort by ascending FTS5 BM25 value, then ascending opaque passage ID using a consistent binary collation. Use plain-text snippets without highlight markup and read one extra row to determine whether a next offset exists. An in-memory sort would duplicate the database ordering logic and complicate pagination.

## Risks / Trade-offs

- Historical storage grows as passages change. Store a new version only when text or boundaries change and reuse unchanged versions on import retries.
- Offset pages can shift after a committed corpus update. The API contract calls for restarting from offset zero after a refresh.
- A failed or interrupted write could otherwise leave a search entry pointing to an obsolete version. Verify transaction rollback with a failed update and verify both stores after reopening.

## Migration Plan

Apply the initial migration to an empty database, verify FTS5 availability, and test reopen without reapplying the schema. Run migrations transactionally and keep the existing raw corpus files available for the Wave 4 importer.
