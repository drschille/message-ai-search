# Spec Delta

## ADDED Requirements

### Requirement: Display MessageHub transcript formatting

The browser SHALL interpret supported MessageHub markers in sermon passages, direct passage views, and both sides of historical comparisons. It SHALL hide recognized markers in the display and render all other transcript content as text. Formatting SHALL reset at passage boundaries.

#### Scenario: Read scripture and inline styles

- **WHEN** a passage contains a scripture line prefixed with `@@`, bold text delimited by `**`, or italic text delimited by `++`
- **THEN** the reader displays indented italic scripture and applies the appropriate inline bold or italic style
- **AND** text delimited by `^^` within an emphasized region displays in regular weight and upright type

#### Scenario: Read stanzas and headings

- **WHEN** a passage contains a stanza starting with `%#`, continuation lines prefixed with `%%`, or a heading prefixed with `==`
- **THEN** the reader displays an indented stanza with separate lines and a centered bold heading
- **AND** successive stanza starts produce separate stanzas

#### Scenario: Read split and irregular formatting

- **WHEN** a source span boundary or its display newline occurs inside a formatted line
- **THEN** the style continues across that boundary until the line style or inline emphasis ends
- **AND** unmatched inline delimiters remain readable as literal text without changing the style of subsequent passages

#### Scenario: Compare a historical passage

- **WHEN** the reader displays a historical passage and its current counterpart
- **THEN** both versions render their own formatting and the saved anchor remains on the historical version

### Requirement: Map formatted selections to canonical annotations

The reader SHALL map visible selection endpoints to canonical half-open UTF-16 offsets for the same passage. Annotation quotes SHALL be exact canonical slices, including any intervening hidden markers. Existing anchors SHALL display over the visible text intersecting their saved range.

#### Scenario: Annotate across hidden markers and spans

- **WHEN** a reader selects visible text across source spans and a formatting delimiter, with supplementary Unicode before or within the selection
- **THEN** saving uses the correct canonical UTF-16 offsets and exact canonical quote
- **AND** reopening the annotation highlights the corresponding visible text

## MODIFIED Requirements

### Requirement: Preserve canonical span interactions

The browser SHALL display passage text, including text outside span ranges, using the API's half-open UTF-16 offsets for span boundaries and the reader's transcript formatting. It SHALL let a user select and copy an individual span or copy the whole passage. Explicit copy actions SHALL use canonical text, including any formatting markers in the copied range.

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
