# Design

## Context

Raw MessageHub downloads store markup in each `blockText` field. The Rust importer interprets U+001F and U+001F followed by CR for source spans and display breaks. Translated wording needs a separate conversion path from that storage and indexing flow.

## Goals

Provide an editable Markdown form that a translator can use without keeping an original file or sidecar. Reverse conversion reconstructs equivalent MessageHub formatting from the edited document.

## Decisions

- Provide one Python CLI with `to-markdown` and `to-messagehub` directions, accepting one UTF-8 block as a file or stdin and writing stdout. Match the repository's existing standalone Python entry point. Leave language translation and sermon JSON assembly to the caller.
- Parse each direction into the same transcript structure with block types, inline style runs, and span boundaries. Serialize each format from that structure so nesting and escaping can be checked independently of source spelling.
- Use headings, italic blockquotes for scripture, bold and italic inline runs, and hard breaks for stanza lines. End and resume emphasis around regular-text overrides. Use a reserved Markdown HTML comment to identify each stanza, including a one-line stanza that would otherwise read as ordinary prose.
- Encode the two source span controls as distinct inline Markdown comments. Document which comments and formatting syntax translators should retain or reposition. Escape source text that would otherwise be parsed as Markdown.
- Document a supported CommonMark subset and validate reverse input before writing output. Use tests with real marker patterns and short synthetic Unicode translations to verify both directions.

## Risks / Trade-offs

Markdown editors and translation tools can strip HTML comments or rewrite line breaks. Translators should edit the Markdown source, where the stanza and span tokens remain accessible. Formatting equivalence permits normalized delimiters and does not preserve the exact source bytes.
