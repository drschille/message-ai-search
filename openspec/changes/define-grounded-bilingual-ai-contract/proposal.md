# Proposal

## Why

Natural-language sermon Q&A needs a stable contract before retrieval, model invocation, usage limiting, and browser presentation can be built independently. The contract must make grounded support and provider usage visible without letting generated prose appear to be an exact source quotation.

## What Changes

- Define `POST /api/v1/questions` with a bounded question request and a structured answer in the question language plus a companion answer in the cited sermon source language.
- Define claim-level citations that resolve to current `passageId` values and carry exact, checkable excerpts with sermon title, date code, and passage number.
- Define normal no-evidence and insufficient-evidence outcomes, distinguishing generated explanation from exact quotations.
- Define token usage, cost estimate availability, model invocation state, installation-wide budget status, and a pre-invocation budget rejection.
- Define validation, timeout, malformed model output, and model failure responses using the existing API error envelope.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `local-sermon-api`: Add the grounded bilingual question endpoint and its success, evidence, citation, usage, budget, and failure behavior to the existing HTTP API contract.

## Impact

- Affects the public JSON contract under `/api/v1`, implemented later by the AI retrieval, model adapter, endpoint, and usage-limit tasks.
- Depends on the current stable passage IDs and citation metadata supplied by the read store. The current imported corpus is English; the response will identify the source language so the contract can support additional sermon languages without changing citation identity.
- No provider-specific request format or credential is exposed to browser clients.
