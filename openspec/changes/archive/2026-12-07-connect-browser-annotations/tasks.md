# Tasks

## 1. Serve the live reader and version lookup

- [x] 1.1 Serve the existing browser and its assets through explicit routes on the Rust loopback service. Verify HTML, CSS, and JavaScript content types, live search and reading on that origin, and a direct passage link opened from a different launch directory. Update the browser startup documentation.
- [x] 1.2 Resolve the requested passage and the current pointer from one store snapshot and add `currentPassageId` to the direct passage response. Verify over HTTP that current IDs point to themselves, a superseded ID links to the current version of the same logical passage even after renumbering, and a historical passage with no current version returns null. Check that the requested text, citation, and spans still match and update the API examples.

## 2. Annotate the reader

- [x] 2.1 Translate a native selection into a single-passage UTF-16 range and capture it before opening the controls. Verify a backward selection across spans and intervening whitespace with supplementary Unicode, plus rejected empty and cross-passage selections that send no mutation.
- [x] 2.2 Load, render, create, edit, and delete notes and highlights in the reader through the live annotation API. Verify existing whole-span anchors and overlapping range highlights preserve transcript text and remain individually editable. Verify rejected writes preserve the draft and that a lost create response refreshes annotations before any user-directed retry.

## 3. Revisit and compare

- [x] 3.1 Add the Saved annotations view and open each record at its exact stored passage and anchor. Offer read-only comparison for a superseded passage using the current ID. Verify that a historical note opens on the original text, comparison leaves the anchor unchanged, and a passage with no current version remains readable with a clear explanation.
- [x] 3.2 Exercise the production flow with the Rust service and a temporary seeded database. Search, save a highlight and note, edit them, reopen from Saved annotations after a browser reload and service restart, and delete them. Verify persisted states, including an empty list after deletion, and run the existing fixture-backed browser smoke test.
