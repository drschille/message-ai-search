# Spec Delta

## ADDED Requirements

### Requirement: Select the passage text representation

The sermon and passage read endpoints SHALL accept an optional `format` query parameter. Omitting it or specifying `original` SHALL return the existing JSON shape and canonical `text`, including MessageHub formatting markers. Specifying `markdown` SHALL add a `markdown` string to each returned passage and preserve all original response fields. Other values SHALL return 400 with `invalid_request`.

#### Scenario: Read the original representation

- **WHEN** a client omits `format` or requests `format=original` on either endpoint
- **THEN** both requests return the same JSON, with canonical text and no `markdown` field

#### Scenario: Read a sermon as Markdown

- **WHEN** a client requests a sermon with `format=markdown`
- **THEN** each passage includes a Markdown rendering of its own text
- **AND** canonical text, spans, citations, and passage order match the original response

#### Scenario: Read Markdown for a superseded passage

- **WHEN** a client requests a superseded passage ID with `format=markdown`
- **THEN** the Markdown reflects the requested historical text and all original response fields are preserved, including `currentPassageId`

#### Scenario: Reject an invalid format

- **WHEN** a client supplies an unsupported or empty format value on either endpoint
- **THEN** the service returns 400 with the standard `invalid_request` envelope

### Requirement: Represent MessageHub formatting in Markdown

The Markdown rendering SHALL represent scripture as blockquotes with italic text, headings as Markdown headings, and stanza lines as paragraphs with hard line breaks. It SHALL preserve bold, italics, and regular-text overrides using CommonMark emphasis. It SHALL escape literal transcript punctuation where needed to prevent unintended Markdown syntax.

#### Scenario: Convert a passage with mixed formatting

- **WHEN** a Markdown request returns scripture with an upright aside, a heading, a stanza, and bold or italic text
- **THEN** the response contains the corresponding CommonMark formatting and preserves the visible text
- **AND** the canonical source offsets still refer to `text`
