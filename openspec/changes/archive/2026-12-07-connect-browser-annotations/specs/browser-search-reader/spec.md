# Spec Delta

## ADDED Requirements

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
