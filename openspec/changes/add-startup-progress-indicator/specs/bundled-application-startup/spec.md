# Spec Delta

## Purpose

This capability tells operators what the bundled application is doing while it prepares its sermon corpus and database, so first-launch initialization is distinguishable from a stalled process.

## ADDED Requirements

### Requirement: Report bundled startup phases
The launcher SHALL report corpus extraction and database import progress to standard error before it starts listening. It SHALL report successful completion of initialization before serving requests, and a startup failure SHALL identify the phase that failed. The API-origin message SHALL remain on standard output.

#### Scenario: Initialize the bundled corpus on first launch
- **WHEN** the launcher starts without an extracted corpus or imported database
- **THEN** standard error identifies extraction and import as they begin and complete
- **AND** standard output remains available for the API-origin message

#### Scenario: Start after initialization is complete
- **WHEN** the launcher starts with the bundled corpus and database already prepared
- **THEN** it does not display an import count for work it skipped
- **AND** it reports that it is starting the API

#### Scenario: Fail during startup preparation
- **WHEN** corpus extraction or database import fails
- **THEN** the startup output identifies the failed phase and does not report initialization as complete

### Requirement: Show sermon import counts
During a corpus import, the launcher SHALL report completed and total sermon counts on standard error so an operator can see that import is progressing. Progress output SHALL NOT include sermon text.

#### Scenario: Follow first-run import progress
- **WHEN** the launcher imports the bundled corpus
- **THEN** standard error reports the number of sermons completed and the total number to import
- **AND** the completed count increases until it reaches the total
