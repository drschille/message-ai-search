# Tasks

## 1. Render formatted passages

- [ ] 1.1 Parse and render scripture, stanzas, headings, bold, italics, and regular-text overrides in the browser. Verify each marker, mixed styles, consecutive stanzas, literal and adjacent delimiters, and formatting across source span gaps in fixtures.
- [ ] 1.2 Use the same renderer in the sermon, direct passage, and historical comparison views. Verify both historical and current formatting in a browser regression and document the supported reader styles.

## 2. Preserve canonical interactions

- [ ] 2.1 Map formatted DOM selections to canonical UTF-16 ranges and retain span selection and explicit copy behavior. Verify selections across hidden delimiters and supplementary Unicode, and compare copied span and passage text to canonical slices.
- [ ] 2.2 Render and reopen saved annotation ranges over formatted text. Verify with the live-service browser test that writes carry exact canonical offsets and quotes, reload restores the highlight, and the original anchor stays attached during historical comparison.

## 3. Expose Markdown through the read API

- [ ] 3.1 Add the CommonMark formatter in Rust and verify the browser marker fixtures against its output, including mixed emphasis, stanzas, and escaped punctuation.
- [ ] 3.2 Add `format=original|markdown` to both read handlers. Verify default and original response equality, Markdown for every sermon passage and for historical IDs, canonical field preservation, and invalid format errors. Document and exercise both query forms in the local API contract.

## 4. Verify the reader end to end

- [ ] 4.1 Run the fixture smoke test, live browser regression, and Rust suite to verify both browser entry points and the API behavior.
