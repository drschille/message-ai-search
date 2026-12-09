# Design

## Context

See `proposal.md` for motivation. The existing Rust API lives under `/api/v1`, uses camelCase JSON, and returns errors as `{ "error": { "code": ..., "message": ... } }`. The read store already gives stable current `passageId` values and citations with `sermonId`, `title`, `dateCode`, and `passageNumber`. The currently imported MessageHub corpus is English.

## Goals / Non-Goals

**Goals:**

- Give retrieval, model adapter, endpoint, usage accounting, and browser work one provider-neutral contract.
- Make every answer claim auditable against canonical passage text.
- Expose whether model work happened and what aggregate usage/cap state is known.

**Non-Goals:**

- Select a model provider, CLI, prompt format, or pricing source.
- Store full questions or answers in VPS usage records.
- Define browser presentation or Auth0 behavior, which are covered by dependent tasks.

## Decisions

### Request and route

Use `POST /api/v1/questions` with JSON `{ "question": "..." }`. Reject missing, blank, or over-4000-scalar questions with 400 `invalid_request`. A POST endpoint keeps natural-language input out of URLs, browser history, and access-log query strings. The size ceiling is a contract default; the server may enforce a lower deployment limit only if it documents that limit consistently.

Example request:

```http
POST /api/v1/questions
Content-Type: application/json
Authorization: Bearer <access-token>

{"question":"Que dit le sermon sur le pardon ?"}
```

### Success response

Return 200 with `outcome`, `questionLanguage`, `sourceLanguage`, `answer`, `companionAnswer`, `citations`, and `usage`. Language values use BCP 47 tags (for example `fr` and `en`). Each answer has a `language` and `claims`; each claim has `type` (`explanation` or `quotation`), `text`, and `citationPassageIds`. A citation is a response-local lookup by passage ID and includes the current read-store metadata plus an exact excerpt. This avoids duplicating long excerpts on every claim while keeping each claim traceable.

Illustrative response (IDs and excerpt are placeholders; production values must resolve exactly):

```json
{
  "outcome": "answered",
  "questionLanguage": "fr",
  "sourceLanguage": "en",
  "answer": {
    "language": "fr",
    "claims": [
      {"type": "explanation", "text": "Le sermon présente le pardon comme...", "citationPassageIds": ["<current-passage-id>"]}
    ]
  },
  "companionAnswer": {
    "language": "en",
    "claims": [
      {"type": "explanation", "text": "The sermon presents forgiveness as...", "citationPassageIds": ["<current-passage-id>"]}
    ]
  },
  "citations": [
    {
      "sermonId": "<sermon-id>",
      "passageId": "<current-passage-id>",
      "title": "<sermon title>",
      "dateCode": "<date code>",
      "passageNumber": 1,
      "excerpt": "<exact contiguous canonical source text>"
    }
  ],
  "usage": {
    "modelInvoked": true,
    "tokenUsage": {"input": 320, "output": 145, "total": 465},
    "costEstimate": {"availability": "available", "amount": 0.0012, "currency": "USD"},
    "budget": {
      "scope": "installation",
      "request": {"used": 465, "limit": 2000, "remaining": 1535, "unit": "tokens"},
      "monthly": {"used": 12000, "limit": 100000, "remaining": 88000, "unit": "tokens", "periodEndsAt": "<UTC timestamp>"}
    }
  }
}
```

Token counts are nullable when the CLI/provider omits them. Cost availability is `available`, `unavailable`, or `not_incurred`; amount and currency are null unless calculable. The `budget` reports configured installation-wide request and monthly caps, with each cap's unit explicit. AI-06 can select supported cap units without changing the response shape.

### Evidence and quotation semantics

Use `outcome: "no_evidence"` when retrieval finds no usable current passage; do not invoke the model. Use `outcome: "insufficient_evidence"` when passages were retrieved but they do not support a useful response. Both return bilingual explicit no-support messages in each answer object's `message` field, empty `claims` arrays, and no unsupported assertions. No-evidence responses have an empty citation list. Insufficient-evidence responses may include retrieved citations only as reviewed evidence; they must not be linked to answer claims. For `quotation`, `text` must exactly equal the canonical cited excerpt; all other answer prose is typed `explanation`.

### Failure mapping

Keep input errors on the existing envelope: 400 `invalid_request`. Return 429 `budget_exceeded` before model invocation and include `usage` with `modelInvoked: false`, null token counts, `costEstimate.availability: "not_incurred"`, and current cap values. Return 503 `model_unavailable` when required server-side model configuration is missing, 504 `model_timeout`, 502 `invalid_model_output`, and 502 `model_error` for the corresponding model failures. Do not return raw CLI output or secrets in error messages. Auth failures remain the standard 401 behavior defined by the authentication change.

### Compatibility and rollout

This adds a new v1 endpoint and does not change existing search, passage-reading, or annotation routes. Implement the schema and validation at the API boundary, then wire retrieval, CLI invocation, and shared usage accounting to it. The browser can treat all no-evidence outcomes as successful responses and use `outcome` to distinguish them from transport and service errors. Rollback can disable the new route without a data migration; aggregate-usage storage introduced later can remain unused or be removed independently.

## Risks / Trade-offs

- [Model output may contain citations that are stale or fabricated] → Validate every `passageId` against current read-store records and verify each excerpt against canonical text before returning 200.
- [A single source language is assumed for the companion answer in the current corpus] → Include explicit language fields and keep each claim tied to cited source passages; revisit grouping if multilingual source sermons are introduced.
- [Cost cannot always be computed] → Report availability explicitly and never substitute a guessed price.
- [Cap units may differ by model or deployment] → Return the unit with each cap and keep enforcement policy in AI-06 rather than hard-coding a provider into this contract.
