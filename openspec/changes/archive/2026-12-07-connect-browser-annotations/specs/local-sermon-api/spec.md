# Spec Delta

## MODIFIED Requirements

### Requirement: Read sermons and passages
`GET /api/v1/sermons/{sermonId}` SHALL return sermon metadata and current passages in reading order. `GET /api/v1/passages/{passageId}` SHALL return the requested version's exact canonical text, structured citation, and ordered spans, including for superseded IDs. The direct response SHALL include `currentPassageId`, the current version's opaque ID for the same logical passage, or null if there is no current version.

#### Scenario: Follow a search citation
- **WHEN** a client retrieves the cited passage ID from a current search result before the corpus changes
- **THEN** the response exposes the full passage text and the same citation fields used in search
- **AND** `currentPassageId` equals the requested passage ID
- **AND** the corresponding sermon response includes that passage in context

#### Scenario: Open a citation after a transcript correction
- **WHEN** a client retrieves a superseded passage ID after a correction
- **THEN** the passage response returns 200 with the original text, citation, and ordered spans
- **AND** `currentPassageId` points to the corrected version of that logical passage, even if its displayed passage number changed
- **AND** the sermon response contains the corrected text under the new passage ID

#### Scenario: Open a passage that has no current version
- **WHEN** a client retrieves a historical passage ID whose logical passage no longer has a current version
- **THEN** the passage response returns 200 with the requested version's original text, citation, and ordered spans
- **AND** `currentPassageId` is null
