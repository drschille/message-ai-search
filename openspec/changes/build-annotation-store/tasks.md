# Tasks

## 1. Annotation schema and persistence

- [ ] 1.1 Add a versioned SQLite migration for annotation records and passage lookup indexes, then verify initialization and reopen preserve the schema.
- [ ] 1.2 Implement transactional create and list operations with passage filtering and chronological or sermon/paragraph ordering, then verify records survive reopening and return in deterministic order.

## 2. Anchor and content validation

- [ ] 2.1 Validate that the target passage is current, check span ownership, and validate UTF-16 range boundaries and quote against canonical passage text, then verify stale targets and invalid inputs make no database changes, including supplementary Unicode cases.
- [ ] 2.2 Enforce note and highlight content rules, then verify blank notes, malformed colors, and invalid body/color combinations are rejected.

## 3. Update and delete

- [ ] 3.1 Implement merged updates preserving ID and creation time while refreshing update time, then verify partial updates retain unspecified fields and old annotations remain readable after passage correction.
- [ ] 3.2 Implement deletion and missing-ID handling, then verify deleting a record removes it from subsequent filtered and unfiltered listings.
