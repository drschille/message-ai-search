# Browser search and reader Specification

## Purpose

Provides a browser interface for searching the local sermon corpus and reading passages returned by the local sermon API.

## Requirements

### Requirement: Search sermons through the local API
The browser SHALL submit search queries to the same-origin `/api/v1/search` endpoint and present the returned plain-text snippets and citations. It SHALL expose pagination using the response's `nextOffset`.

#### Scenario: Display search results
- **WHEN** a user submits a valid query and the API returns matches
- **THEN** the browser displays each result's snippet and citation and allows the user to open that citation

#### Scenario: Continue to another page
- **WHEN** a search response includes a non-null `nextOffset`
- **THEN** the browser can request and display the next page using the same query and returned offset

#### Scenario: Show empty and error states
- **WHEN** a search returns no matches or the API reports an error or cannot be reached
- **THEN** the browser presents a clear empty or error state and remains usable for another query

#### Scenario: An older search response arrives last
- **WHEN** a search or pagination request completes after results for a newer query are displayed
- **THEN** the browser keeps the newer query's results and pagination state

### Requirement: Read cited sermons and passages
The browser SHALL resolve search citations using the local sermon reading endpoint and display passages in returned reading order with their citation metadata. It SHALL permit direct passage retrieval by opaque passage ID.

#### Scenario: Open a result
- **WHEN** a user opens a search result
- **THEN** the browser displays the corresponding sermon and makes the cited passage identifiable in its reading context

#### Scenario: Open a direct passage
- **WHEN** a user follows a browser passage link containing an opaque passage ID
- **THEN** the browser retrieves and displays that passage through the passage endpoint

#### Scenario: Reload a link to a superseded passage
- **WHEN** a user opens a saved passage link in a fresh tab or reloads it after the transcript is corrected
- **THEN** the browser displays the original text and ordered spans returned for the ID in the link
- **AND** the newer version in the sermon response leaves the linked passage unchanged

#### Scenario: Open an unknown passage
- **WHEN** the API returns 404 for the ID in a direct passage link
- **THEN** the browser displays a missing-passage state and leaves search usable

#### Scenario: An older reader response arrives last
- **WHEN** the user opens two citations and the request for the first citation completes last
- **THEN** the browser keeps displaying the second citation and its reading context

### Requirement: Preserve canonical span interactions
The browser SHALL render canonical passage text, including text outside span ranges, using the API's half-open UTF-16 offsets for span boundaries. It SHALL let a user select and copy an individual span or copy the whole passage without altering the copied text.

#### Scenario: Copy a span
- **WHEN** a user invokes copy for a displayed span
- **THEN** the copied value is the canonical passage text slice identified by that span's start and end offsets

#### Scenario: Render supplementary Unicode text
- **WHEN** a passage contains supplementary Unicode characters before or within its spans
- **THEN** span boundaries and copied text correspond to the API's UTF-16 offsets

#### Scenario: Copy a passage with gaps between spans
- **WHEN** a user copies a passage that has spaces or newlines outside its span ranges
- **THEN** the rendered passage preserves that text and the clipboard contains the full canonical passage string
- **AND** copying an individual span returns just its exact slice

### Requirement: Serve the browser against the live local API
The local service SHALL serve the browser and its assets from the API origin. The browser SHALL use the live search, reading, and annotation routes and support direct passage links served by that origin.

#### Scenario: Open a saved link on the running service
- **WHEN** a reader opens a direct passage link in a fresh tab
- **THEN** the service loads the browser and the browser retrieves the exact linked passage from the live API

### Requirement: Save annotations on a single passage
The reader SHALL allow a highlight or note on a nonempty selection within one canonical passage, including selections that cross ordered spans. It SHALL preserve the passage ID, half-open UTF-16 offsets, and exact quote. It SHALL reject selections spanning multiple passages before sending a write.

#### Scenario: Select across spans in one passage
- **WHEN** a reader selects text spanning multiple source spans within one passage and saves a highlight or note
- **THEN** the annotation targets that passage and selects the exact canonical text, including any intervening whitespace

#### Scenario: Select across passages
- **WHEN** a reader attempts to annotate a selection spanning two passages
- **THEN** the reader explains the single-passage limit and sends no mutation request

### Requirement: Manage annotations in the reader
The reader SHALL show saved notes and highlights at their passage anchors. It SHALL let users edit note text or highlight color and delete a saved annotation. It SHALL report failed writes and retain unsaved input for correction or retry.

#### Scenario: Reopen edited annotations
- **WHEN** a reader saves a note or highlight, edits its content or color, and reopens the passage
- **THEN** the reader shows the persisted edit at its original anchor

#### Scenario: Delete an annotation
- **WHEN** a reader deletes a saved annotation and the service confirms success
- **THEN** the annotation is absent from the reader and the Saved annotations view, including after reload

#### Scenario: Lose a save response
- **WHEN** the browser cannot determine whether a create request succeeded
- **THEN** it identifies the outcome as unknown and refreshes saved annotations before a user-directed retry

### Requirement: Reopen a saved annotation directly
The browser SHALL provide a Saved annotations view that lists saved notes and highlights and lets the user open each record at its exact saved passage and anchor without a search.

#### Scenario: Revisit an annotation from a fresh session
- **WHEN** a reader reopens the browser and selects a record in Saved annotations
- **THEN** the browser opens the stored passage ID and brings that annotation's original anchor into view

### Requirement: Compare a historical annotation with the current passage
When a saved annotation targets a historical passage, the reader SHALL identify the original and use the API's version link to offer the current text alongside it when available. The comparison SHALL keep the original annotation attached to its saved passage and anchor.

#### Scenario: Compare two passage versions
- **WHEN** a reader reopens an annotation whose passage has a newer version
- **THEN** the original text shows the saved anchor and the reader can display the current version alongside it

#### Scenario: No current passage exists
- **WHEN** a historical passage has no current version
- **THEN** the original annotation remains readable and the reader explains why there is no comparison

### Requirement: Browse publicly and authenticate annotation mutations
The reader SHALL allow signed-out search, sermon and passage reading, and annotation viewing. It SHALL send an Auth0 bearer token with annotation creation, update, and deletion requests when configured, and SHALL request sign-in only when the user invokes a protected mutation. Without Auth0 configuration, public browsing SHALL remain available and mutations SHALL report that sign-in is unavailable.

#### Scenario: Browse while signed out
- **WHEN** a user searches, opens a passage, or views saved annotations without a signed-in session
- **THEN** the browser displays the public data without sending an authorization header

#### Scenario: Change an annotation while signed out
- **WHEN** a signed-out user invokes an annotation mutation while Auth0 is configured
- **THEN** the browser offers sign-in and does not send the mutation
