# Tasks

## 1. Add the JSON search method

- [x] 1.1 Route the literal QUERY method and share the search execution path with GET. Verify equivalent phrase searches, explicit pagination, omitted pagination, and empty pages in HTTP integration tests.
- [x] 1.2 Map invalid JSON and search criteria to 400 and unsupported media types to 415 with `Accept-Query`. Verify the JSON error envelopes and continued GET and unsupported-method behavior in HTTP integration tests.
- [x] 1.3 Update `docs/local-api-contract.md` with a QUERY example and its errors. Run the documented request against the test corpus and verify the response matches GET.

## 2. Verify existing clients

- [x] 2.1 Run `cargo test` to verify the local HTTP API and browser integration still pass.
