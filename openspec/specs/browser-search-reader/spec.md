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
