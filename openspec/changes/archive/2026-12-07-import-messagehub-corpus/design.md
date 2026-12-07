# Design

## Context

The Python fetcher writes a raw inventory and per-date-code combined JSON files. The local samples have numbered transcript blocks. The read store accepts a complete sermon snapshot, so writing a truncated file could retire passages still referenced by users. The baseline and its counting rule are documented in the corpus source evaluation.

## Goals / Non-Goals

**Goals**

- Provide a local import command with a deterministic coverage and review report.
- Keep verification reproducible with local fixtures and exercise the path through the existing read store.

**Non-goals**

- Corpus fetching stays with the Python fetcher. The importer consumes downloaded snapshots.

## Decisions

- Use a Rust command that reads the saved inventory and downloaded sermon files and writes to a user-selected local database. Reuse the Rust store's canonical records, versioning, and FTS writes. A separate Python writer would need to duplicate the store's transaction and identity behavior.
- Use the English MessageHub edition and inventory date code for the sermon key and the one-based source paragraph number for the paragraph key and citation. Retain upstream block IDs as diagnostics when useful. The sampled payloads establish the fields, and upstream block ID stability is unknown.
- Validate the file's identity, paragraph numbers, and nonempty transcript before writing. Process valid paragraphs in source-number order, preserving their numbers. Build canonical text and spans together, using the contract's U+001F and carriage-return rules and counting UTF-16 code units as canonical text is appended.
- Add an opt-in guarded snapshot write for the importer. Compare prior current paragraph keys with candidate keys inside the same immediate transaction as the write. Return missing keys before applying a replacement. Keep the existing store's complete-snapshot behavior for callers that deliberately retire records. An importer-side check outside the write transaction could race a concurrent refresh.
- Accumulate deterministic outcomes by date code and keep successful per-sermon commits. Identify expected, imported, missing, invalid, duplicate, excluded, and review records. A run with gaps or failures emits its report and exits unsuccessfully so automation can distinguish partial coverage from a complete reconciliation. Use the pinned inventory explicitly for the documented 1,204-entry reconciliation and report the snapshot used.

## Risks / Trade-offs

- A genuine source deletion also triggers review. Preserve the previous sermon and report the omitted numbers so the user can investigate.
- A partial input cannot prove completeness for a first-time sermon whose JSON is valid. Reconciliation reports missing files and observable inconsistencies. Historical paragraph checks apply once a sermon has been imported.
