# Spec Delta

## MODIFIED Requirements

### Requirement: Read sermons and passages
`GET /api/v1/sermons/{sermonId}` SHALL return sermon metadata and current passages in reading order. `GET /api/v1/passages/{passageId}` SHALL return a passage's exact canonical text and structured citation, including for superseded passage IDs.

#### Scenario: Follow a search citation
- **WHEN** a client retrieves the cited passage ID from a current search result before the corpus changes
- **THEN** the response exposes the full passage text and the same citation fields used in search
- **AND** the corresponding sermon response includes that passage in context

#### Scenario: Open a citation after a transcript correction
- **WHEN** a client retrieves a superseded passage ID after a correction
- **THEN** the passage response returns 200 with the original text, citation, and ordered spans
- **AND** the sermon response contains the corrected text under the new passage ID

### Requirement: Search with phrases and ranked snippets
`GET /api/v1/search` SHALL search only current passages and accept a nonblank `q` containing words joined by implicit AND and double-quoted contiguous phrases. Matching SHALL be case-insensitive. Each result SHALL include a plain-text snippet and structured citation, with one result per passage in descending relevance and ties ordered by passage ID ascending.

#### Scenario: Search for a quoted phrase
- **WHEN** a query includes a quoted phrase
- **THEN** each result contains that contiguous token sequence in the passage
- **AND** its snippet includes a match without HTML markup

#### Scenario: Search a passage after correction
- **WHEN** a query matches both the current and superseded versions of the same passage
- **THEN** the result for that passage uses the current text and cites the current ID
