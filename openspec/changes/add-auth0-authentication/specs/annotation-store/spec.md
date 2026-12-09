# Spec Delta

## ADDED Requirements

### Requirement: Isolate annotations by authenticated owner
Annotation reads SHALL return records across owners and remain public. Annotation creation SHALL require and store the authenticated user's stable Auth0 subject. Update and delete SHALL require authentication and remain limited to the owning subject.

#### Scenario: List annotations publicly
- **WHEN** an unauthenticated caller lists annotations
- **THEN** the service returns matching annotations across all owners

#### Scenario: Mutate another user's annotation
- **WHEN** a user attempts to update or delete an annotation owned by another user
- **THEN** the service reports it as not found and makes no change

#### Scenario: Save a new annotation
- **WHEN** an authenticated user creates an annotation
- **THEN** the stored record is associated with that user's Auth0 subject and update or delete is limited to that subject

### Requirement: Preserve and explicitly migrate unassigned annotations
Existing annotations without an owner SHALL remain unassigned and publicly readable until an operator explicitly assigns them to an Auth0 subject. They SHALL NOT be mutable by authenticated users before assignment. Loopback mode without Auth0 SHALL keep public reads available, while annotation mutations remain unavailable.

#### Scenario: Enable Auth0 with existing annotations
- **WHEN** Auth0 is enabled for a database containing unassigned annotations
- **THEN** those records remain stored and publicly readable but are not mutable by authenticated users

#### Scenario: Assign legacy annotations to an account
- **WHEN** an operator runs the documented migration for a selected Auth0 subject
- **THEN** all unassigned annotations are assigned to that subject without changing their IDs, anchors, content, or timestamps

#### Scenario: Repeat the migration
- **WHEN** the migration runs again after no unassigned annotations remain
- **THEN** it makes no changes and completes successfully
