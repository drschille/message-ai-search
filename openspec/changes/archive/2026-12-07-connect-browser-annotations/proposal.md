# Proposal

## Why

The browser can search and display fixture sermons. Readers need the live local corpus and a way to save highlights and notes while reading, then find them again without repeating a search.

## What Changes

- Serve the existing browser from the local Rust service and connect search and reading to its live API.
- Let readers highlight a selection within one passage, including selections that cross spans. Let readers attach a note to a selection and edit or delete saved annotations.
- Add a Saved annotations view that opens each annotation at its original passage and selection.
- Let readers compare the original and current passage when a saved annotation refers to an older version. Use a version link supplied by the API.

## Capabilities

### New Capabilities

### Modified Capabilities

- `browser-search-reader` adds live serving, annotation editing and revisit, and historical passage comparison.
- `local-sermon-api` adds a current-version pointer to direct passage responses.

## Impact

T10 builds on T6's browser assets and the T8 and T9 routes. Each selection belongs to one passage. Historical annotations keep their original anchor. The version comparison is read-only.
