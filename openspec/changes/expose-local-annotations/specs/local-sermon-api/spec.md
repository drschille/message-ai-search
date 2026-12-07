# Spec Delta

## ADDED Requirements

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
