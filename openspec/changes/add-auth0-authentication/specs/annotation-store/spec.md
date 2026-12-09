# Spec Delta

## ADDED Requirements

### Requirement: Isolate annotations by authenticated owner
When Auth0 is enabled, each new annotation SHALL be stored with the authenticated user's stable Auth0 subject, and list, update, and delete operations SHALL be limited to that owner.

#### Scenario: List annotations for one user
- **WHEN** an authenticated user lists annotations
- **THEN** the service returns only annotations owned by that user's Auth0 subject

#### Scenario: Access another user's annotation
- **WHEN** a user attempts to read, update, or delete an annotation owned by another user
- **THEN** the service reports it as not found and makes no change

#### Scenario: Save a new annotation
- **WHEN** an authenticated user creates an annotation
- **THEN** the stored record is associated with that user's Auth0 subject and is not visible to another user

### Requirement: Preserve and explicitly migrate unassigned annotations
Existing annotations without an owner SHALL remain unassigned and SHALL NOT be visible to authenticated users until an operator explicitly assigns them to an Auth0 subject. Local loopback mode SHALL continue to access these records.

#### Scenario: Enable Auth0 with existing annotations
- **WHEN** Auth0 is enabled for a database containing unassigned annotations
- **THEN** those records remain stored but are excluded from authenticated users' lists and inaccessible by ID

#### Scenario: Assign legacy annotations to an account
- **WHEN** an operator runs the documented migration for a selected Auth0 subject
- **THEN** all unassigned annotations are assigned to that subject without changing their IDs, anchors, content, or timestamps

#### Scenario: Repeat the migration
- **WHEN** the migration runs again after no unassigned annotations remain
- **THEN** it makes no changes and completes successfully
