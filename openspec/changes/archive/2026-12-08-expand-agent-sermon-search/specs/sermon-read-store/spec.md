# Spec Delta

## ADDED Requirements

### Requirement: Resolve search projections from the ranked passage version

The read store SHALL support the Boolean and plain search modes and optional canonical text under the local API contract. The snippet, citation, and projected text for each result SHALL describe the same current passage version within the search snapshot.

#### Scenario: Search while a transcript is refreshed

- **WHEN** a search requests text as a correction is committed
- **THEN** each hit's snippet, citation ID, and full text agree with one passage version

### Requirement: Derive vocabulary counts from current searchable passages

The read store SHALL use the same term normalization for vocabulary lookups and search. It SHALL count distinct current passages containing each term and derive spelling candidates from terms present in those passages.

#### Scenario: Refresh a passage containing the only occurrence of a term

- **WHEN** a correction removes the last indexed instance of a word
- **THEN** its passage count becomes zero and it is ineligible as a suggestion
- **AND** the original passage is still readable by its historical ID
