# Local sermon API Specification

## Purpose

Give browser and agent clients a common HTTP contract for searching sermons, resolving citations, and saving annotations on exact passages.

## Requirements

### Requirement: Serve the API on loopback
The service SHALL use JSON under `/api/v1`, bind to `127.0.0.1:8987` by default, and expose `GET /api/v1/health`. The browser SHALL use the service origin and the API SHALL omit cross-origin access permissions by default. An initialized empty database SHALL count as ready. The service SHALL remain reachable when it cannot open the database and retry database access on subsequent requests.

#### Scenario: Check local readiness
- **WHEN** a client calls the health endpoint and the local database is ready
- **THEN** the service returns 200 with `{"status":"ok"}`
- **AND** an unavailable database returns 503 with the standard error envelope

#### Scenario: Start with an empty corpus
- **WHEN** the database is usable and contains no imported sermon
- **THEN** health returns 200 with `{"status":"ok"}` and a valid search returns 200 with an empty page

#### Scenario: Recover after SQLite becomes available
- **WHEN** database access fails at startup or during a request and becomes possible again
- **THEN** affected requests return 503 with code `unavailable` while it is inaccessible
- **AND** a subsequent request succeeds after access is restored without restarting the listener

### Requirement: Resolve stable sermon and passage identifiers
The API SHALL treat `sermonId` and `passageId` as opaque strings and preserve them across repeat imports of unchanged records. Each citation SHALL carry `sermonId`, `passageId`, `title`, `dateCode`, and a one-based `passageNumber`. A passage ID SHALL never be reassigned to different text.

#### Scenario: Reimport an unchanged sermon
- **WHEN** a client retrieves a previously cited passage after an unchanged reimport
- **THEN** the sermon ID, passage ID, and passage text still resolve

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

### Requirement: Return ordered source spans
Each readable passage SHALL include ordered spans with an opaque `spanId` and half-open UTF-16 offsets into the canonical text. Import SHALL preserve MessageHub U+001F span boundaries. A following CR SHALL produce a display newline. Canonical text SHALL omit the source separator controls. Unchanged passages and span boundaries SHALL retain their span IDs upon reimport.

#### Scenario: Select and copy a span
- **WHEN** a client selects a source span in a passage
- **THEN** the span offsets identify the exact canonical text the client can copy
- **AND** the span still resolves by ID after an unchanged reimport

### Requirement: Search with phrases and ranked snippets
`GET /api/v1/search` SHALL search only current passages and accept a nonblank `q` containing words joined by implicit AND and double-quoted contiguous phrases. Matching SHALL be case-insensitive. Each result SHALL include a plain-text snippet and structured citation, with one result per passage in descending relevance and ties ordered by passage ID ascending.

#### Scenario: Search for a quoted phrase
- **WHEN** a query includes a quoted phrase
- **THEN** each result contains that contiguous token sequence in the passage
- **AND** its snippet includes a match without HTML markup

#### Scenario: Search a passage after correction
- **WHEN** a query matches both the current and superseded versions of the same passage
- **THEN** the result for that passage uses the current text and cites the current ID

### Requirement: Page search results
Search SHALL accept `limit` from 1 through 100, defaulting to 20, and a nonnegative `offset`, defaulting to 0. The response SHALL include `items`, `limit`, `offset`, and nullable `nextOffset`. Pagination SHALL preserve the ranked order for an unchanged index.

#### Scenario: Read the last page
- **WHEN** the requested page exhausts the ranked results
- **THEN** `nextOffset` is null
- **AND** a query with no matches returns 200 with an empty `items` array

### Requirement: Accept ranked search criteria in a JSON body
`QUERY /api/v1/search` SHALL accept an `application/json` object with a required string `q` and optional integer `limit` and `offset`. It SHALL apply the existing search grammar, limits, and defaults and return the same status and JSON search page as an equivalent valid GET request against an unchanged index. The operation SHALL be safe and idempotent.

#### Scenario: Search with a JSON body
- **WHEN** a client sends `QUERY` with a quoted phrase in `q` and valid pagination values
- **THEN** the service returns 200 with the same snippets, citations, and pagination as the equivalent GET request

#### Scenario: Omit pagination values
- **WHEN** a client sends a valid `QUERY` with only `q`
- **THEN** the response uses a limit of 20 and an offset of 0

#### Scenario: Reject invalid JSON search criteria
- **WHEN** a client sends malformed JSON, omits `q`, or supplies invalid search criteria
- **THEN** the service returns 400 with the standard `invalid_request` error envelope

#### Scenario: Reject an unsupported media type
- **WHEN** a client sends a search body with an unsupported content type
- **THEN** the service returns 415 with a JSON error envelope and `Accept-Query: application/json`

### Requirement: Opt in to Boolean passage queries
GET and QUERY search SHALL accept `mode=boolean` to enable uppercase AND, OR, binary NOT, parentheses, and double-quoted contiguous phrases. Binary NOT SHALL bind more tightly than AND, which SHALL bind more tightly than OR. Operators of equal precedence SHALL associate left to right. Plain mode SHALL remain the default on both transports.

#### Scenario: Combine alternatives and exclude a term
- **WHEN** a caller searches in Boolean mode for `listen AND (reply OR "what to say") NOT music`
- **THEN** each result contains `listen` and at least one alternative in the same current passage
- **AND** it excludes passages containing `music` and returns each matching passage once

#### Scenario: Match a literal operator word
- **WHEN** a caller submits `faith OR hope` with mode omitted or set to `plain`
- **THEN** the existing grammar treats all three words as search terms
- **AND** a quoted operator word in Boolean mode is treated as passage text

#### Scenario: Reject unsupported Boolean expressions
- **WHEN** a Boolean query has adjacent operands without an explicit operator, unbalanced grouping or quotes, empty operands, leading NOT, or unsupported syntax
- **THEN** the service returns 400 with `invalid_request`
- **AND** an unknown mode also returns 400 with `invalid_request`

### Requirement: Return full text in ranked search pages on request
GET and QUERY search SHALL accept an optional Boolean `includeText` flag. When true, each result SHALL add canonical `text` for the cited passage version alongside the snippet and citation. Omitting the flag or setting it to false SHALL omit the field. The projection SHALL preserve ranking, pagination, and the existing limit of 100 passages.

#### Scenario: Review a broad batch with exact text
- **WHEN** a caller requests `limit=100` and `includeText=true`
- **THEN** the page contains up to 100 matching results and each text equals direct lookup of its passage ID
- **AND** equivalent GET and QUERY criteria yield the same page against an unchanged index

### Requirement: Look up indexed terms and spelling candidates
`GET /api/v1/search/vocabulary` SHALL accept a `term` that normalizes to one token. It SHALL return `term` in normalized form, `passageCount`, and `suggestions`, an array of indexed alternatives with `term`, `passageCount`, and `distance`. An optional integer `limit` SHALL bound suggestions from 1 through 20 and default to 10.

#### Scenario: Look up an unfamiliar spelling
- **WHEN** a valid term is absent from the current index but has close indexed alternatives
- **THEN** the exact count is zero and suggestions include only distinct indexed terms
- **AND** suggestions are ordered by ascending edit distance, descending passage count, then ascending term

#### Scenario: Handle no alternatives and invalid input
- **WHEN** a valid lookup has no close alternatives
- **THEN** the response is 200 with an empty suggestions array
- **AND** missing terms, inputs that normalize to zero or multiple tokens, and invalid limits return 400 with `invalid_request`

### Requirement: Validate text-range anchors
Annotations SHALL reference a passage and use either a `span` anchor with a `spanId` from that passage or a `range` anchor with half-open UTF-16 offsets `start` and `end` and the exact selected `quote`. Range offsets SHALL be zero-based, in bounds, nonempty, and on Unicode scalar boundaries.

#### Scenario: Resolve a note on a whole span
- **WHEN** a client saves a note targeting a span and later retrieves the note and passage
- **THEN** the note's span ID identifies the same span in the passage

#### Scenario: Reject a mismatched selection
- **WHEN** an annotation request supplies a quote that differs from the canonical text at the given range, or supplies a span ID outside the target passage
- **THEN** the service returns 422 with code `invalid_anchor` and persists no change

### Requirement: Manage local annotations
The service SHALL support POST and GET on `/api/v1/annotations` and PATCH and DELETE on `/api/v1/annotations/{annotationId}`. An annotation SHALL include its ID, passage ID, anchor, kind (`note` or `highlight`), body, color, and UTC creation and update timestamps. Listing SHALL support filtering by passage ID.

#### Scenario: Create and edit a note
- **WHEN** a client submits a valid note with a nonblank body
- **THEN** creation returns 201 with the stored annotation
- **AND** PATCH returns 200 with the merged annotation and preserves its identity and creation timestamp

#### Scenario: Revisit and delete a highlight
- **WHEN** a client lists annotations after reopening the service and deletes a saved highlight
- **THEN** the list initially includes the highlight with a null body
- **AND** deletion returns 204 with an empty body and subsequent lists omit it

### Requirement: Store highlight colors
A highlight SHALL store a color as `#RRGGBB` and use a null body. A note SHALL store a nonblank body and use a null color. A client SHALL be able to update a highlight color.

#### Scenario: Reopen a colored highlight
- **WHEN** a client saves a colored span highlight and later lists annotations
- **THEN** the stored highlight includes its span anchor and color

### Requirement: Return consistent API errors
API errors SHALL return `{"error":{"code":"…","message":"…"}}`. The service SHALL return 400 with `invalid_request` for invalid parameters or malformed payloads, 404 with `not_found` for unknown resources, 422 with `invalid_anchor` for invalid ranges, 503 with `unavailable` for database unavailability, and 500 with `internal_error` for unexpected failures.

#### Scenario: Request an unknown resource
- **WHEN** a client requests a missing passage, sermon, or annotation by ID
- **THEN** the API returns 404 with a `not_found` error envelope

### Requirement: Restrict annotation writes to the local origin
Annotation POST and PATCH SHALL require a JSON content type. Annotation POST, PATCH, and DELETE SHALL reject a supplied Origin that differs from the service origin with 403 and the standard error envelope code `forbidden_origin`. A local client SHALL be allowed to omit Origin.

#### Scenario: Reject a write with a mismatched Origin
- **WHEN** a client sends an annotation POST, PATCH, or DELETE with a mismatched Origin
- **THEN** the API returns 403 with `forbidden_origin` and persists no change

#### Scenario: Validate the media type for requests with JSON bodies
- **WHEN** a permitted client sends annotation POST or PATCH without a JSON content type
- **THEN** the API returns 400 with `invalid_request` and persists no change

#### Scenario: Accept a valid local write
- **WHEN** a client sends an otherwise valid annotation write with the service origin or no Origin header
- **THEN** the API handles the write according to the annotation contract

### Requirement: Preserve annotation PATCH field presence
Annotation PATCH SHALL distinguish omitted fields from explicit nulls. Omitted fields SHALL retain their saved values. Explicit nulls SHALL be validated as part of the merged annotation. The annotation ID, kind, passage ID, and creation timestamp SHALL remain immutable.

#### Scenario: Reject an explicit null that makes the record invalid
- **WHEN** a client tries to clear the body of a note
- **THEN** the API returns 400 with `invalid_request` and preserves the note

### Requirement: List annotations in a deterministic order
The API SHALL accept `sort=created` by default and order by creation timestamp then annotation ID. It SHALL also accept `sort=sermon` and order by title, passage number, creation timestamp, and annotation ID. Both modes SHALL support filtering by passage ID.

#### Scenario: Request a filtered list in sermon order
- **WHEN** a client supplies a passage filter and requests sermon order
- **THEN** only annotations for the requested passage are returned in the documented order

### Requirement: Preserve annotations on historical passages
The API SHALL reject creation and anchor changes on a superseded passage with 422 and `invalid_anchor`. Existing annotations SHALL remain listable and their content SHALL remain editable without changing their historical passage IDs or anchors.

#### Scenario: Revisit a note after a correction
- **WHEN** a passage is superseded and its existing note is reopened or edited without supplying an anchor
- **THEN** the note remains available with its original passage ID and anchor
- **AND** an attempt to supply a new anchor or create another annotation against that superseded passage returns 422

### Requirement: Keep data reads public and protect annotation mutations
Health, search, vocabulary, sermon and passage reads, and annotation reads SHALL be available without authentication. Network listeners SHALL start when Auth0 settings are absent or incomplete. Annotation creation, update, and deletion SHALL require a valid Auth0 bearer token; missing or invalid identities SHALL return 401 with code `unauthorized`. Updates and deletions SHALL be limited to the owner, with cross-owner requests returning 404. Annotation reads SHALL include records across owners. Future AI invocation requests SHALL require authentication; model invocation and an AI endpoint are outside this plan.

#### Scenario: Read data without signing in
- **WHEN** a client requests search, vocabulary, sermon, passage, health, or annotation data without a bearer token
- **THEN** the service handles the request according to the existing API contract

#### Scenario: Start without Auth0
- **WHEN** a service starts on a network listener without complete Auth0 settings
- **THEN** it serves public reads and returns 401 for annotation mutations

#### Scenario: Mutate annotations
- **WHEN** a client sends a valid Auth0 bearer token with an annotation mutation
- **THEN** the service records the token subject as owner and limits updates and deletions to that subject
