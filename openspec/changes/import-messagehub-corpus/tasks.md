# Tasks

## 1. Read and canonicalize downloaded sermons

- [x] 1.1 Parse the English inventory and match downloaded files by date code. Verify the baseline counting rule, book-chapter exclusions, duplicate inventory records, filename and payload identity mismatches, missing files, and invalid payloads with fixtures.
- [x] 1.2 Convert source paragraphs into edition-aware sermon and paragraph keys, canonical text, and ordered UTF-16 spans. Test supplementary Unicode, U+001F with and without carriage return, exact span slices, and preserved paragraph numbers.

## 2. Guard refreshes and preserve identities

- [x] 2.1 Add an opt-in store write that checks prior paragraph keys and writes within one transaction. Test a single missing paragraph, a truncated replacement, and a duplicated paragraph number. Verify each report identifies the offending numbers and that the stored sermon, IDs, and search results stay intact.
- [x] 2.2 Verify refresh identity with independent mutations to sample text. Change only the upstream block ID and check that local sermon, passage, and span IDs remain stable. Correct the text at the same paragraph number and verify a new ID, exact lookup by the old ID, and current-only search.

## 3. Run and reconcile imports

- [x] 3.1 Add the local import command and deterministic per-date-code reconciliation report. Test a batch containing a valid update, a flagged sermon, a missing file, and an invalid file. Verify the valid write persists, the previously imported flagged sermon survives reopen, and the report and exit status identify incomplete coverage.
- [x] 3.2 Document the command and pinned 1,204-entry baseline. Run against the available local MessageHub snapshot and report observed coverage, or use the committed fixture if the local download is absent. Verify that rerunning does not duplicate current passages.
