# Tasks

## 1. Boolean search

- [x] 1.1 Implement opt-in Boolean parsing and bounded validation in the Rust search path. Test precedence, nested alternatives, binary NOT, quotes, input limits, malformed expressions, and unchanged literal operator words in plain mode.
- [x] 1.2 Expose mode on GET and QUERY and document the grammar and limits in the API contract. Verify equivalent ranked pages across transports, 400 errors for invalid input, one hit per passage, and compatibility with the existing browser and default API callers.

## 2. Full-text result pages

- [x] 2.1 Add optional canonical text to search results in the ranked read and document `includeText` for both transports. Test that text matches direct passage lookup, projection preserves pagination and ranking, and default JSON still omits text.
- [x] 2.2 Measure latency and payload bytes for the same representative 100-hit query with and without full text. Record corpus size and the measurements for comparison.

## 3. Vocabulary and spelling

- [x] 3.1 Derive vocabulary and passage counts from the active index and implement bounded spelling suggestions. Test exact counts, normalization, transpositions, ordering and limits, empty corpus, and consistency after a corrected or rolled-back import.
- [x] 3.2 Add and document the lookup endpoint. Verify valid absent terms, deterministic suggestions, invalid inputs, and successful lookups after a corpus refresh. Measure exact and fuzzy lookup latency on a representative corpus.

## 4. Agent workflow and retrieval checks

- [x] 4.1 Update the skill and bundled API reference with query expansion, Boolean grouping, spelling lookup, and broader result pages. Build and verify that a clean download contains the updated references and examples.
- [x] 4.2 Run a baseline plain query and an expanded query for a paraphrase and a spelling miss against a live disposable service. Verify that each baseline misses its expected passage and expansion retrieves it within the first 100 hits. Include an exact-quote control and an unsupported question.
- [x] 4.3 Exercise the downloaded skill in a supported live agent host. Record query and lookup calls, verify the cited text and passage IDs, and check that the answer to the unsupported question describes the evidence gap.
