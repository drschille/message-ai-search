# Spec Delta

## ADDED Requirements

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
