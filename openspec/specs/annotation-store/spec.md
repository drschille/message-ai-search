# Annotation store Specification

## Purpose

The annotation store keeps notes and highlights available across service restarts, associates each new annotation with its creator, and validates passage anchors. The API exposes annotation reads publicly while limiting mutations to the owning account.

## Requirements

### Requirement: Persist annotation records
The store SHALL persist notes and highlights with stable IDs, passage anchors, kind-specific content, and UTC creation and update timestamps.
Annotation listings SHALL support chronological order and sermon/paragraph order. Chronological order SHALL use creation time ascending with annotation ID as a tie-breaker. Sermon/paragraph order SHALL use sermon title ascending, passage number ascending, then creation time and annotation ID.

#### Scenario: Reopen saved annotations
- **WHEN** a client lists annotations after the store has been closed and reopened
- **THEN** each saved annotation is returned with its original ID, anchor, content, and timestamps

#### Scenario: List annotations in either order
- **WHEN** a client requests chronological order or sermon/paragraph order
- **THEN** annotations are returned in the requested deterministic order

### Requirement: Validate annotation anchors before writing
The store SHALL accept an annotation only when its target passage is current. It SHALL accept a span anchor only when its span ID belongs to the target passage and SHALL accept a range anchor only when its nonempty half-open UTF-16 offsets are in bounds, on Unicode scalar boundaries, and select the exact supplied quote.

#### Scenario: Reject annotation on a superseded passage
- **WHEN** a client creates or retargets an annotation to a passage that has been superseded by a correction
- **THEN** the store rejects the write as an invalid anchor and persists no annotation change

#### Scenario: Reject invalid range without writing
- **WHEN** a range is out of bounds, splits a Unicode scalar, is empty, or its quote differs from the selected canonical text
- **THEN** the store rejects the write as an invalid anchor and persists no annotation change

#### Scenario: Reject span from another passage
- **WHEN** a span anchor names a span that does not belong to the target passage
- **THEN** the store rejects the write as an invalid anchor and persists no annotation change

### Requirement: Enforce note and highlight content
The store SHALL require a nonblank body and null color for notes, and a `#RRGGBB` color and null body for highlights.

#### Scenario: Reject invalid annotation content
- **WHEN** a client attempts to store a blank note or a highlight with an invalid color or non-null body
- **THEN** the store rejects the record without persisting it

### Requirement: Update and delete annotations
The store SHALL merge valid updates while preserving annotation identity and creation time, update the modification time, and delete records by ID while distinguishing missing records. Existing annotations SHALL remain readable with their original passage ID and anchor after that passage is superseded.

#### Scenario: Edit annotation content
- **WHEN** a client updates a saved annotation with valid content
- **THEN** the stored record keeps its ID and creation time and receives the updated content and modification time

#### Scenario: Preserve an annotation after passage correction
- **WHEN** its target passage is superseded by a correction
- **THEN** the annotation remains readable with its original passage ID and anchor so the client can show the original target alongside the current passage
