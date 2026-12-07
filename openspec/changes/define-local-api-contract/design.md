# Design

## Context

The repository currently has MessageHub fetch code and raw response fixtures, and the corpus decision is tracked in T1. T2's clients need an API that works with independent fixtures before T5 imports the approved source.

## Goals / Non-Goals

Publish a versioned, source-independent HTTP contract with examples that browser and agent developers can use as fixtures. Service, database, and importer implementation are tracked in downstream tasks.

## Decisions

- Use importer-owned opaque identifiers. The importer should reconcile source records using edition-aware source keys and retain passage IDs only for the same logical passage with identical canonical text. Title, date code, and passage number are display metadata and can change independently of identity. Store canonical text once at import and use that exact string for reading, snippets, and anchor validation.
- Preserve MessageHub U+001F boundaries as ordered spans during import. A following CR becomes a display newline. A boundary without CR contributes a space only when needed to separate adjacent text. The reader copies the canonical span slice, which excludes separator controls. Identify each span with an opaque ID scoped to its passage and preserve IDs when the text and span boundaries are unchanged. Use a single span for a nonempty passage without source boundaries.
- Use FTS5 relevance for ranking with an explicit ID tie-breaker. Translate the documented word-and-phrase grammar into FTS expressions and treat other punctuation as token separators. Keep ranking scores internal. Offset pagination keeps client requests simple for a locally imported corpus. Clients restart from offset zero after a corpus refresh.
- Use UTF-16 offsets to match browser string indexing. Convert them against the canonical string in the service and validate scalar boundaries before slicing. The selected quote verifies that the client and service are using the same text.
- Keep annotation IDs, kinds, and passage targets immutable. PATCH accepts changes to the anchor, body, or color. An anchor selects either a whole span by ID or an exact range within the passage. Validate the merged record before saving. Notes require nonblank bodies. Highlights use null bodies and a stored RGB color. Notes use null colors. Return filtered lists in creation order with an ID tie-breaker so fixtures can reproduce the order.
- Use a single loopback origin for the browser and API. Require JSON on POST and PATCH, and reject browser mutation requests whose supplied Origin differs from the service origin, including DELETE. Allow local agent requests without an Origin header. Keep endpoint routing and annotation persistence independently implementable.
- Publish the consumer contract at `docs/local-api-contract.md` during T2 apply. Show paired request and response examples using one fictional sermon and passage throughout. Include field types, route status codes, and a pagination example.

## Risks / Trade-offs

- Reimporting edited passages can break old citations. Preserve the identity of unchanged passages and never reuse an ID for edited text. A retired passage unavailable for resolution returns 404.
- Browser DOM selections can span multiple passages. Create one range per passage and require each range to resolve independently.
- Corpus refreshes between offset requests can shift page boundaries. Document that offsets are valid for the same query and unchanged index.
