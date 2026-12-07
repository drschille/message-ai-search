# Tasks

## 1. Rust read-store foundation

- [x] 1.1 Establish the Rust library and configure bundled SQLite with FTS5. Verify that `cargo test` can open a database and create an FTS5 table.
- [x] 1.2 Add transactional, versioned migrations for sermons, logical passages, passage versions, spans, and the search index. Test initialization and reopening an on-disk database without rerunning applied migrations.

## 2. Corpus writes and retrieval

- [x] 2.1 Implement the source-neutral sermon write operation with atomic updates to passage versions, current pointers, and FTS entries. Test retrying unchanged data and rolling back a failure after writes begin.
- [x] 2.2 Implement current sermon retrieval and version-specific passage lookup for downstream callers, distinguishing missing records from storage errors. Use a fixture with a supplementary Unicode character to verify that the original citation, span IDs, and UTF-16 selection still resolve after a correction and reopen. Verify that a change to span boundaries preserves the original spans under the old ID.

## 3. Ranked search

- [x] 3.1 Translate the API query grammar into bound FTS expressions. Test case-insensitivity, implicit AND, contiguous phrases, punctuation, malformed quotes, and queries with no searchable tokens.
- [x] 3.2 Return ranked plain-text snippets, citations, and pagination metadata from the current index. Test relevance, exact ties across pages, empty and terminal pages, and the absence of superseded passages in search. Verify that every returned citation resolves through passage lookup with the same identifiers and metadata.
