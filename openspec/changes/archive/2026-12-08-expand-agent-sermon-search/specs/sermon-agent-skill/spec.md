# Spec Delta

## ADDED Requirements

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
