# Spec Delta

## Purpose

Let translators edit MessageHub transcript blocks as CommonMark and export their translated wording with the source formatting conventions.

## ADDED Requirements

### Requirement: Convert transcript blocks in either direction

The CLI SHALL convert UTF-8 MessageHub block text to editable CommonMark and convert the supported Markdown representation back to MessageHub block text. The reverse conversion SHALL use the Markdown's current wording and formatting. A round trip SHALL preserve supported formatting semantics and may normalize equivalent marker spellings.

#### Scenario: Export translated prose

- **WHEN** a translator converts a MessageHub block to Markdown, replaces its prose with translated Unicode text, and retains the formatting syntax
- **THEN** the reverse conversion emits the translated text with MessageHub formatting in the corresponding locations

### Requirement: Preserve block-level formatting

Conversion SHALL preserve ordinary prose, scripture lines marked by `@@`, stanza starts and continuations marked by `%#` and `%%`, and headings marked by `==`. It SHALL distinguish adjacent stanzas and preserve intentional line breaks.

#### Scenario: Convert a mixed block

- **WHEN** a block combines a heading, adjacent scripture lines, prose, and two stanzas
- **THEN** Markdown displays distinguishable block types and preserves stanza line breaks
- **AND** conversion back emits the corresponding MessageHub line prefixes in order

### Requirement: Preserve inline formatting

Conversion SHALL preserve bold `**…**`, italic `++…++`, and regular-text overrides `^^…^^`, including regular text within a scripture line or bold question. Literal punctuation SHALL remain visible without becoming unintended formatting.

#### Scenario: Translate regular text within emphasis

- **WHEN** a translator edits an upright phrase within italic scripture or a regular-weight aside within a bold question
- **THEN** reverse conversion wraps the edited regular text in the appropriate override markers and preserves the surrounding emphasis

### Requirement: Preserve source span boundaries

The Markdown representation SHALL distinguish an inline U+001F span boundary from one followed by CR. The converter SHALL reconstruct these controls at the locations retained or moved by the translator.

#### Scenario: Export translated spans

- **WHEN** a translator changes text around the Markdown span markers while retaining one inline boundary and one boundary with a display break
- **THEN** export emits U+001F at the first marker and U+001F followed by CR at the second

### Requirement: Handle unsupported formatting explicitly

Conversion SHALL handle adjacent and empty delimiter pairs deterministically. Unmatched source delimiters SHALL remain literal. Unsupported Markdown structures that cannot be represented in MessageHub SHALL produce a diagnostic with a location and a nonzero exit status without emitting partial output.

#### Scenario: Convert irregular delimiters

- **WHEN** a block includes adjacent delimiters, an unmatched delimiter, or text that resembles Markdown syntax
- **THEN** the converter preserves the supported styles and retains literal text without carrying emphasis outside its block

#### Scenario: Reject unsupported Markdown

- **WHEN** the reverse conversion encounters a Markdown table or another structure outside the documented transcript subset
- **THEN** it reports the location and exits with no converted output
