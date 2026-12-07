# Tasks

## 1. Implement and test block conversion

- [ ] 1.1 Parse and serialize prose, scripture, headings, and stanzas in both directions. Verify adjacent and single-line stanzas, scripture-to-prose transitions, and intentional line breaks with conversion fixtures.
- [ ] 1.2 Convert bold, italic, and regular-text overrides in both directions. Verify nested styles, adjacent and unmatched delimiters, and literal punctuation with fixtures.
- [ ] 1.3 Preserve inline and line-breaking source span boundaries. Verify both controls reappear at the intended positions after editing Unicode text around the Markdown markers.

## 2. Expose the translation workflow

- [ ] 2.1 Add the two CLI directions with file and stdin input, stdout output, and location-aware diagnostics. Verify UTF-8 input and rejection of unsupported Markdown without partial output in CLI tests.
- [ ] 2.2 Document the supported syntax and show how to export, edit translated wording, and convert back. Run the example and verify that the exported block contains the translated text and equivalent MessageHub formatting.
