# Tasks

## 1. Report startup phases

- [ ] 1.1 Add stderr messages for extraction and database import start/completion, preserve the API-origin line on stdout, and add launcher coverage verifying output order and phase-specific failures.
- [ ] 1.2 Document the startup progress output for packaged application users and verify the documented stream behavior matches the launcher.

## 2. Report sermon import progress

- [ ] 2.1 Count the total sermons before import and report successful writes periodically through the final total on stderr; verify counts advance only after successful writes and are omitted when import is skipped.
- [ ] 2.2 Add or update import-progress coverage for empty, normal, and failing imports, verifying no sermon text appears in progress output.

## 3. Verify packaged startup behavior

- [ ] 3.1 Run the documented startup command against a fresh bundled installation and an already initialized installation; verify progress appears on stderr, the API-origin line remains on stdout, and the API begins serving only after initialization completes.
