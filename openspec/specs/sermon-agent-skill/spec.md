# Sermon agent skill Specification

## Purpose

Provides a portable agent skill that guides compatible agents through sermon search, citation reading, and local annotation workflows using the documented API contract.

## Requirements

### Requirement: Guide agents through supported sermon workflows
The downloadable skill SHALL describe API workflows using only routes and payloads defined by Local sermon API v1.

#### Scenario: Search and open a result
- **WHEN** an agent follows the skill to search for sermons
- **THEN** it checks local service readiness, submits a supported search request, and opens a result using its opaque passage ID

### Requirement: Demonstrate evidence-grounded answers
The skill SHALL include worked questions and expected answers that pair supported claims with verified sermon citations and state uncertainty when retrieved evidence is insufficient.

#### Scenario: Answer from a verified passage
- **WHEN** a retrieved passage supports an answer
- **THEN** the example opens the exact passage by ID before citing it and includes the sermon title, date code, passage number, and opaque passage ID
- **AND** the answer distinguishes direct quotes from inferences

#### Scenario: Search provides insufficient evidence
- **WHEN** a successful search yields no passages that substantiate the claim
- **THEN** the example states what could not be verified and supplies no citation for the unsupported claim

### Requirement: Guide agents through corpus-guided query expansion
The skill SHALL teach agents to translate a question into plausible sermon wording, combine meaningful alternatives, use vocabulary lookup for uncertain spellings, and refine queries using relevant hits. It SHALL show when to request a broader page with full text and require exact passage lookup before quoting.

#### Scenario: Recover from a paraphrase that misses
- **WHEN** a worked question uses terminology absent from the passages that answer it
- **THEN** the example shows the original miss and an expanded query that retrieves known supporting passages
- **AND** the answer verifies its quotations by passage ID and distinguishes interpretation from direct evidence

#### Scenario: Find a passage under an alternate spelling
- **WHEN** a worked question supplies a spelling absent from the fixture corpus
- **THEN** the example uses vocabulary suggestions and searches for an indexed spelling to recover the expected passage

#### Scenario: Stop when evidence remains insufficient
- **WHEN** plausible variants and retrieved context still fail to substantiate a claim
- **THEN** the example reports the evidence gap and makes no unsupported claim about the corpus as a whole

### Requirement: Install from a self-contained package
The skill package SHALL include a top-level `SKILL.md` with the name `message-search`, the API reference and examples it uses, and installation and invocation instructions for Codex CLI and Claude Code.

#### Scenario: Install from a clean extraction
- **WHEN** a user follows the documented steps from a fresh extraction outside the source checkout
- **THEN** the named host can discover and invoke the skill, and the bundled references resolve locally

### Requirement: Download the sermon skill from the local reader
The loopback app SHALL serve the `message-search` skill as a ZIP attachment at `/downloads/message-search.zip`. The browser reader SHALL link to that URL. The archive SHALL contain one `message-search/` directory with the skill, installation guide, and required references.

#### Scenario: Download from a packaged server
- **WHEN** a user opens the reader or requests the direct ZIP URL from a running service outside the source checkout
- **THEN** the download returns an extractable self-contained skill package
- **AND** the archive contains only the skill's distributed files

### Requirement: Verify live evidence-grounded answers
Live verification SHALL use a fresh download installed in Codex CLI, a running local Message Search service, and a disposable database with fictional passages.

#### Scenario: Verify a supported answer
- **WHEN** Codex CLI is invoked with a question supported by the seeded corpus
- **THEN** the agent retrieves the exact passage from the live API before citing it
- **AND** its model-generated answer distinguishes quotation from inference and cites a resolvable passage ID

#### Scenario: Verify an answer with insufficient evidence
- **WHEN** Codex CLI is asked a question the healthy test corpus cannot answer
- **THEN** its model-generated answer states what could not be verified and supplies no citation for an unsupported claim

### Requirement: Preserve citation and selection semantics
The downloadable skill SHALL explain opaque citation IDs, ordered spans, and zero-based half-open UTF-16 offsets, including exact quote validation for range anchors.

#### Scenario: Create an annotation on selected text
- **WHEN** an agent creates a range annotation based on passage text
- **THEN** it uses UTF-16 offsets on Unicode scalar boundaries and supplies the exact selected quote

#### Scenario: Revisit an annotation after a correction
- **WHEN** a transcript correction supersedes an annotated passage
- **THEN** the skill directs the agent to resolve the saved citation and anchor against the original passage ID
- **AND** any user-requested new annotation on the corrected text uses a fresh anchor calculated from the current passage

### Requirement: Explain local service constraints and failures
The downloadable skill SHALL document the default loopback origin, health check, and standard API error handling so the agent can identify an unavailable service and interpret request failures.

It SHALL explain that data reads, including annotation reads, are public; annotation mutations require a valid Auth0 bearer token and are limited by owner; and annotation contents are not private.

#### Scenario: Service is unavailable
- **WHEN** the health check reports an unavailable service
- **THEN** the agent reports that local service readiness is required and does not claim that a search or annotation succeeded

#### Scenario: An annotation creation request times out
- **WHEN** the agent cannot tell whether a create request reached the service
- **THEN** the agent treats the outcome as unknown and checks the target passage's saved annotations before considering a retry
- **AND** it reports uncertainty if the outcome cannot be established
