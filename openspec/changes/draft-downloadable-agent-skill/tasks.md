# Tasks

## 1. Create the downloadable skill package

- [x] 1.1 Add a self-contained package with top-level `SKILL.md`, bundled references, and installation and invocation steps for a named local host. Verify all package-relative references resolve.
- [x] 1.2 Document readiness checks, search queries and pagination, opening citations, and retrieving passage context using only v1 routes.
- [x] 1.3 Document note and highlight lifecycle operations, including span and UTF-16 range anchors. Verify a fixture where an old ID still resolves the original annotation and a new annotation uses the corrected passage, with a supplementary Unicode character before the selected quote.
- [x] 1.4 Add worked questions and expected answers using fictional fixtures. Verify that the supported answer opens the exact cited passage and distinguishes quotation from inference, and that the insufficient-evidence answer states uncertainty without an unsupported citation. Document the equivalent live verification for T11.

## 2. Review the package against the API contract

- [x] 2.1 Check every route, field, status, and error example against `docs/local-api-contract.md` and correct any drift.
- [x] 2.2 Verify that a clean extraction outside the checkout is discoverable and invocable by the documented host.
- [x] 2.3 Verify examples distinguish a successful empty search from an unavailable service. Simulate a lost create response and verify the instructions call for checking saved annotations before a retry and reporting uncertainty when the outcome cannot be established.
