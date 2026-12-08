# Design

## Context

GET and QUERY already share a request runner. The store translates literal terms and quoted phrases into a bound FTS5 match expression, ranks with BM25, and joins each match to its current passage version. The skill currently runs alternatives as separate plain searches. The completed `add-query-search` change provides the JSON transport used here.

## Goals / Non-Goals

**Goals**

- Keep one search contract across transports, with predictable evaluation and bounded work.
- Keep corpus statistics consistent with corrected passages and preserve exact citation targets.
- Measure retrieval quality and the latency and payload impact of broader pages.

**Non-goals**

- Adding a separate search service, embeddings, or automatic expansion of every keyword.
- Changing the browser's ordinary search syntax or default response size.

## Decisions

1. **Expose a narrow Boolean grammar.** Parse explicit operators, parentheses, words, and phrases in opt-in mode. Tokenize operands with the current FTS5 tokenizer and emit a fully parenthesized expression with quoted operands as a bound MATCH value. Reject unsupported punctuation syntax such as column filters, proximity operators, and wildcards. Punctuation within literal operands follows existing tokenization. Cap Boolean input at 4,096 UTF-8 bytes, 64 leaf operands, and 16 nested groups. A restricted grammar gives agents stable behavior across SQLite versions while allowing the existing plain parser to operate independently.
2. **Project text during the ranked read.** Select canonical text from the same passage-version row within the search transaction when requested. Keep the existing result count and ordering, with pagination over the same ranked sequence. This avoids an additional service request for every hit during evidence review. Keep the direct passage endpoint for final quote verification and spans.
3. **Derive vocabulary from the active index.** Read term and document counts from an `fts5vocab` row view. Start with bounded edit distance over vocabulary terms, using Unicode scalar values and counting an adjacent transposition as one edit. Suggest terms at distance 1 for normalized terms up to four characters and at distance up to 2 for longer terms. Exclude the exact term and prefilter by length difference. Validate a maximum input of 256 UTF-8 bytes. Rank before applying the suggestion limit. This uses existing corpus data and requires no additional SQLite extension or persistent dictionary.
4. **Use vocabulary hints selectively.** The agent proposes relevant transcript wording and checks uncertain spellings using the vocabulary endpoint. Its Boolean query can combine verified variants with other concepts. For broad topic questions it can request up to 100 results and use full text where snippets are insufficient. Keep examples that cover quote lookup, paraphrase, spelling, and unsupported claims.

## Risks / Trade-offs

- Broad queries can return substantial text → Keep snippets as the default. Measure response bytes and elapsed time for 100-result pages with and without text.
- Vocabulary scans may contend with searches → Measure exact and fuzzy lookup latency against a representative corpus. Narrow candidates by length and preserve the same result contract if measurements warrant caching or indexed candidate generation.
- A relevant passage can rank below the first page → Check retrieval against known passage IDs with a fixed result budget. Teach the skill to reformulate or continue paging based on the evidence found.
- A transcript correction changes counts and eligible spellings → Query the active index and verify that correction and rollback preserve consistency.

## Migration Plan

Deploy the updated service and rebuild the bundled skill. Existing callers can retain plain mode, and the existing index supplies the proposed vocabulary and text projection. Rolling back restores the prior service and skill package. The design requires no corpus reimport.
