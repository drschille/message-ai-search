# Spec Delta

## ADDED Requirements

### Requirement: Download the sermon skill from the local reader
The loopback app SHALL serve the `message-search` skill as a ZIP attachment at `/downloads/message-search.zip`. The browser reader SHALL link to that URL. The archive SHALL contain one `message-search/` directory with the skill, installation guide, and required references.

#### Scenario: Download from a packaged server
- **WHEN** a user opens the reader or requests the direct ZIP URL from a running service outside the source checkout
- **THEN** the download returns an extractable self-contained skill package
- **AND** the archive contains only the skill's distributed files

### Requirement: Verify live evidence-grounded answers
Live verification SHALL use a fresh download installed in Codex CLI and Claude Code, a running local Message Search service, and a disposable database with fictional passages.

#### Scenario: Verify a supported answer
- **WHEN** each local host is invoked with a question supported by the seeded corpus
- **THEN** the agent retrieves the exact passage from the live API before citing it
- **AND** its model-generated answer distinguishes quotation from inference and cites a resolvable passage ID

#### Scenario: Verify an answer with insufficient evidence
- **WHEN** each local host is asked a question the healthy test corpus cannot answer
- **THEN** its model-generated answer states what could not be verified and supplies no citation for an unsupported claim

## MODIFIED Requirements

### Requirement: Install from a self-contained package
The skill package SHALL include a top-level `SKILL.md` with the name `message-search`, the API reference and examples it uses, and installation and invocation instructions for Codex CLI and Claude Code.

#### Scenario: Install from a clean extraction
- **WHEN** a user follows the documented steps from a fresh extraction outside the source checkout
- **THEN** the named host can discover and invoke the skill, and the bundled references resolve locally
