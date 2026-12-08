# Sermon read store Specification

## Purpose

Provide durable sermon storage, ranked passage search, and exact passage lookup for citations and annotations.

## Requirements

### Requirement: Persist and reopen the read store
The read store SHALL initialize an empty database and preserve committed sermons, passage versions, and searchable content across reopen.

#### Scenario: Reopen a populated database
- **WHEN** a database containing a committed sermon is closed and reopened
- **THEN** the sermon, passage IDs, canonical text, and ordered spans remain readable
- **AND** the current passages remain searchable

### Requirement: Apply corpus writes atomically
The read store SHALL commit a sermon update and its associated passage and search changes together. Reapplying the same source record with unchanged canonical text and span boundaries SHALL preserve its sermon, passage, and span IDs without duplicate records.

#### Scenario: Retry an unchanged write
- **WHEN** an already committed sermon is written again with unchanged content and boundaries
- **THEN** the IDs are unchanged and each matching current passage appears once in search

#### Scenario: Reject an incomplete update
- **WHEN** a sermon update fails before commit
- **THEN** retrieval and search continue to reflect the last committed state

### Requirement: Preserve historical passage targets
A correction to a passage's canonical text SHALL create a new passage ID. Direct lookup of the superseded ID SHALL continue to return its original canonical text, citation, and ordered spans. Passage lookup SHALL distinguish an unknown ID from a storage failure.

#### Scenario: Resolve an existing annotation target after correction
- **WHEN** a correction inserts text before a previously selected range
- **THEN** the superseded ID still returns the original text and spans after reopen
- **AND** the original UTF-16 offsets still select the original quote
- **AND** reading the current sermon returns the corrected passage under its new ID

#### Scenario: Look up an unknown passage
- **WHEN** a caller requests an ID that has never been assigned
- **THEN** the read store returns a missing result distinct from a storage error

### Requirement: Search current passages in stable order
The read store SHALL search current passages using the local sermon API query and paging contract. It SHALL return one result per matching passage with a plain-text snippet and citation. For an unchanged index it SHALL page in descending relevance with ties ordered by ascending passage ID.

#### Scenario: Match a phrase and a word
- **WHEN** a caller searches for a double-quoted phrase followed by another word
- **THEN** every returned passage contains the contiguous phrase and the additional word
- **AND** each snippet contains a match

#### Scenario: Page search results across a relevance tie
- **WHEN** a caller reads successive pages from the same unchanged index
- **THEN** the pages preserve rank order, including ascending passage IDs across ties
- **AND** the final page has no next offset

#### Scenario: Search after a correction
- **WHEN** a query matches only the superseded text of a corrected passage
- **THEN** the search returns an empty page if no current passage matches

### Requirement: Resolve search projections from the ranked passage version
The read store SHALL support the Boolean and plain search modes and optional canonical text under the local API contract. The snippet, citation, and projected text for each result SHALL describe the same current passage version within the search snapshot.

#### Scenario: Search while a transcript is refreshed
- **WHEN** a search requests text as a correction is committed
- **THEN** each hit's snippet, citation ID, and full text agree with one passage version

### Requirement: Derive vocabulary counts from current searchable passages
The read store SHALL use the same term normalization for vocabulary lookups and search. It SHALL count distinct current passages containing each term and derive spelling candidates from terms present in those passages.

#### Scenario: Refresh a passage containing the only occurrence of a term
- **WHEN** a correction removes the last indexed instance of a word
- **THEN** its passage count becomes zero and it is ineligible as a suggestion
- **AND** the original passage is still readable by its historical ID
