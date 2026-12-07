# Design

## Context

The project uses bundled SQLite for the local service. T2 defines annotation shapes and validation outcomes, while T3 owns canonical passage and span retrieval. See the proposal and annotation-store spec for scope and behavior.

## Goals / Non-Goals

**Goals:**
- Store annotations transactionally and preserve them across database reopen.
- Validate anchors against canonical passage versions before committing writes.
- Keep storage operations independent from HTTP routing, which belongs to T9.

**Non-Goals:**
- Define HTTP request handling or browser behavior.
- Change the shared annotation JSON contract.

## Decisions

- Add a versioned SQLite migration for annotation records with indexed passage filtering. This fits the existing local database and avoids introducing a separate persistence system.
- Keep anchor validation at the storage boundary and resolve passage text and span ownership through T3 read-store APIs. A transaction should encompass validation-dependent writes so failed inputs leave no partial state.
- Check the read store's current-passage pointer in the same transaction as anchor validation. Historical annotations remain readable with their original targets after a correction. T10's browser workflow will surface that history and let the user compare it with the current passage before choosing whether to update the annotation.
- Use application-generated opaque annotation IDs and UTC timestamps, matching the API contract. Updates preserve ID and creation timestamp while refreshing update time.
- Store anchor data in a representation that preserves the discriminated span/range shape and can be reconstructed without losing UTF-16 offsets or quote text.

## Risks / Trade-offs

- [Concurrent passage corrections can race anchor validation] → Perform validation and annotation write in one SQLite transaction against a consistent passage version.
- [Incorrect UTF-16 to Rust string indexing can panic or select a different quote] → Convert offsets only at verified Unicode scalar boundaries and cover supplementary characters in tests.

## Migration Plan

Add the annotation schema as a forward-only versioned migration. Existing databases receive the table on next initialization and require no backfill. Rollback consists of restoring the prior database backup because dropping annotation data would be destructive.
