# MessageHub corpus import Specification

## Purpose

Import downloaded English MessageHub sermons into the local database and account for coverage, duplicate records, and refreshes that require review.

## Requirements

### Requirement: Reconcile imports against the English baseline
The importer SHALL reconcile downloaded records against the pinned English MessageHub date-coded inventory. It SHALL report successful imports, duplicates, missing files, invalid files, excluded entries, and sermons held for review by date code.

#### Scenario: Import a partial batch
- **WHEN** the download directory contains a mix of valid sermons, missing files, and invalid entries
- **THEN** valid sermons are committed and the report identifies gaps and failures
- **AND** missing or invalid replacements leave previously committed sermons intact

### Requirement: Canonicalize MessageHub paragraphs
The importer SHALL preserve MessageHub paragraph numbers and produce canonical text and ordered spans under the local sermon API's separator and UTF-16 rules.

#### Scenario: Import separator-delimited text
- **WHEN** a paragraph contains supplementary Unicode and MessageHub span delimiters with and without a following carriage return
- **THEN** the displayed text omits separator controls and preserves the required word separators and newlines
- **AND** each span's UTF-16 offsets select its exact canonical slice

### Requirement: Preserve local identity across refreshes
The importer SHALL reconcile a sermon by English MessageHub edition and date code and a logical paragraph by its paragraph number within that sermon. The upstream block ID SHALL NOT determine local passage identity.

#### Scenario: Only the upstream block ID changes
- **WHEN** a paragraph is imported again with the same number, canonical text, and span boundaries but a different upstream block ID
- **THEN** the sermon, passage, and span IDs remain unchanged and search returns a single current passage

#### Scenario: Correct the text at an existing paragraph number
- **WHEN** an imported paragraph's text is corrected while its paragraph number remains the same
- **THEN** the current paragraph receives a new local passage ID
- **AND** the previous ID still returns the original text and spans

### Requirement: Hold incomplete sermon replacements for review
The importer SHALL reject duplicate paragraph numbers and hold any refresh that omits previously imported paragraph numbers. Such a refresh SHALL preserve the entire stored sermon and report its date code and offending numbers. Other valid sermons in the batch SHALL still be imported.

#### Scenario: A paragraph disappears from a refresh
- **WHEN** a replacement drops a previously stored paragraph through deletion or truncation
- **THEN** the report lists the missing paragraph numbers and the previous sermon, passage IDs, and search results remain intact

#### Scenario: A paragraph number is duplicated
- **WHEN** a replacement contains a duplicate paragraph number
- **THEN** the report identifies the duplicate and any previously stored numbers missing from the replacement
- **AND** the existing sermon remains unchanged while valid updates to other sermons are committed
