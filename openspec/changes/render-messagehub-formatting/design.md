# Design

## Context

The importer turns raw MessageHub span controls into canonical gaps and UTF-16 span offsets. The API still returns the printable markers. The browser currently builds transcript nodes around source spans and annotations, and measures the selected range as text to derive its offsets.

## Goals

Use one formatting parser for the browser's reading views. Offer CommonMark on demand through the read API. Keep source ranges, copy operations, and annotation persistence tied to canonical text.

## Decisions

- Parse the canonical passage into blocks and styled runs with UTF-16 source coordinates. Recognize line prefixes at logical line starts. Use the existing span ranges to distinguish source display newlines in gaps from line breaks within a span. Handle inline markers across spans and reset parser state between passages.
- Render structured DOM with text nodes and stylesheet rules. Intersect styled runs with source ranges and existing annotation ranges so styling, span selection, and annotation highlighting can coexist.
- Map DOM selection endpoints back to canonical offsets explicitly. Once recognized delimiters are hidden, measuring selected or preceding visible text can produce incorrect offsets. Use canonical slices for the explicit passage and span copy actions and for saved quotes.
- Use the same rendering path for the original and current text in historical comparison. Leave search snippets as returned by the existing plain-text search contract.

- Validate the same optional format selector on both Rust read handlers and use the shared passage response builder for Markdown. Serialize the added field only when requested. Generate it from the exact canonical text and spans of each returned passage version.
- Use a shared fixture set to check marker semantics in the browser renderer and Rust Markdown converter. Markdown uses blockquotes, headings, emphasis runs, and hard breaks. Renderer-specific alignment and indentation can vary, and the Markdown string carries no separate source offsets.

## Risks / Trade-offs

Irregular source delimiters can resemble intentional markup. Use predictable fallback for unmatched tokens and test adjacent pairs, literal punctuation, and source span breaks. Test supplementary Unicode and selection endpoints on both sides of hidden syntax because the API indexes UTF-16 code units.
