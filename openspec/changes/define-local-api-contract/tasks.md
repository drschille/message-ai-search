# Tasks

## 1. Publish the T2 API contract

- [x] 1.1 Create `docs/local-api-contract.md` with route and field definitions, loopback defaults, stable identifiers, ordered spans, citations, and the error envelope. Verify it covers all routes and statuses in the local sermon API spec.
- [x] 1.2 Add paired request and response examples for ranked search, pagination, empty results, sermon reading, and direct passage retrieval. Parse the JSON examples and verify that search citations resolve to the same IDs and metadata in both reading responses and that a span can be copied by slicing its canonical text.
- [x] 1.3 Add paired examples for note and highlight creation, filtered listing, editing, deletion, and a rejected anchor. Parse the JSON examples and verify that valid anchor offsets select their quoted text in the reading example, including a selection after a supplementary Unicode character. Verify that a saved span note and colored span highlight resolve to the same span when listed again.
