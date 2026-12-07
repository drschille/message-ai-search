# Design

## Context

The v1 contract is documented in `docs/local-api-contract.md`. The repository currently has no agent skill package. Wave 5 T11 owns publication and verification after the API routes are available.

## Goals / Non-Goals

**Goals:**
- Make the skill installable and usable by compatible local coding agents.
- Keep instructions aligned with the local API contract and portable across installations.

**Non-Goals:**
- Implement API endpoints or publish the skill to an external catalog.
- Define a specific agent vendor's marketplace format unless required by the chosen package target.

## Decisions

- Package a top-level `SKILL.md` with name and description metadata and bundle the API reference and worked examples it uses. Document installation and invocation for one named local host and verify discovery from a clean extraction outside the repository.
- Use `docs/local-api-contract.md` as the source for bundled route names, payload shapes, IDs, and error codes. Use package-relative references so the installed skill can be read outside the checkout.
- Use fictional fixtures for one supported answer and one insufficient-evidence answer. In the supported answer, resolve the opaque passage ID before citing the passage and label any inference. T11 repeats the workflows against the running service.
- Describe annotation changes as explicit user-directed actions. The skill explains how to call the API and report outcomes without assuming permission to create or edit annotations.
- State that UTF-16 range offsets must be calculated against canonical passage text and validated by exact quote, since other offset conventions can produce incorrect anchors.
- Resolve saved citations and annotations using their original passage IDs. For a new annotation on corrected text, retrieve the current passage and compute its anchor from that version.
- Distinguish a successful empty search, an unavailable service, and an annotation write with an unknown outcome. After a create timeout, list annotations for the target passage to check for the write before considering a retry. Report uncertainty if the list cannot establish the outcome.

## Risks / Trade-offs

- **Contract drift** → Keep route examples minimal and add a task to compare all described operations with the contract during verification.
- **Agent-specific packaging requirements** → Choose a common portable skill directory format and keep the content independent of any one host's runtime.
