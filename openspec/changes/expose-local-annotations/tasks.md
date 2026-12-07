# Tasks

## 1. Routes and payloads

- [ ] 1.1 Add separately mountable annotation create and list routes. Verify 201 responses, both list orders, optional passage filtering, note and highlight payloads, and reopen persistence using a temporary database.
- [ ] 1.2 Add PATCH and DELETE. Verify omitted fields remain intact, explicit null is validated, immutable fields cannot be updated, and a successful delete returns 204 with an empty body. Verify structured 404s for missing resources.

## 2. Write policy and version behavior

- [ ] 2.1 Enforce configured Origin for all annotation writes and JSON media types for POST and PATCH. Verify 403 with `forbidden_origin` and storage invariance for POST, PATCH, and DELETE from a mismatched Origin. Verify that valid same-origin writes and local agent writes with no Origin succeed.
- [ ] 2.2 Verify 422 for invalid UTF-16 ranges, mismatched quotes, foreign span IDs, and new annotations on a superseded passage. Confirm a historical annotation remains listable, a content-only edit preserves its anchor, and an attempted anchor change returns 422.

## 3. Service integration

- [ ] 3.1 Mount the module on the shared T8 service and run an HTTP round trip that resolves a citation and creates, lists, edits, and deletes its annotation. Update the consumer contract with the agreed errors and confirm the routes and status codes against the running fixture service.
