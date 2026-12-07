# Proposal

## Why

The corpus uses MessageHub-specific markers that make transcripts harder to edit during language translation. An editable Markdown representation lets translators work on the prose and export it back to MessageHub with its formatting intact.

## What Changes

- Add a standalone script that converts UTF-8 MessageHub transcript blocks to editable CommonMark and converts edited Markdown back to MessageHub block text.
- Preserve scripture, stanzas, headings, inline emphasis, and source span breaks through edits to the wording.
- Test each supported formatting rule and representative combinations, including irregular delimiters found in the corpus.

## Capabilities

### New Capabilities

- `messagehub-transcript-conversion` provides bidirectional transcript formatting conversion for language translation.

### Modified Capabilities

## Impact

The change adds a local CLI, fixtures, and usage documentation. It operates on transcript block text, so translators can use it independently of the running service or database.
