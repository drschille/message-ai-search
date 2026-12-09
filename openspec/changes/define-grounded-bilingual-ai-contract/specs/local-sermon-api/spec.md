# Spec Delta

## ADDED Requirements

### Requirement: Accept a bounded sermon question
`POST /api/v1/questions` SHALL accept a JSON object with a nonblank `question` string of at most 4000 Unicode scalar values. The API SHALL return the standard JSON error envelope for invalid input.

#### Scenario: Submit a valid question
- **WHEN** a client posts a nonblank question within the limit as JSON
- **THEN** the API processes it and returns a question outcome

#### Scenario: Reject a missing, blank, or oversized question
- **WHEN** a client omits `question`, supplies only whitespace, or exceeds the limit
- **THEN** the API returns 400 with error code `invalid_request`

### Requirement: Return a grounded bilingual answer
A successful question response SHALL identify the question language and source language and provide an answer in each. Each answer SHALL contain typed claims, and each supported claim SHALL reference one or more citations by `passageId`.

#### Scenario: Answer in the question and source languages
- **WHEN** the corpus contains evidence for a question written in a language different from the sermon source language
- **THEN** the response returns `outcome: "answered"`, `questionLanguage`, `sourceLanguage`, an `answer` in the question language, and a `companionAnswer` in the source language
- **AND** both answers contain claims whose `citationPassageIds` resolve in the response's `citations` array

#### Scenario: Include a checkable citation
- **WHEN** an answer claim relies on a sermon passage
- **THEN** its citation includes the existing current `passageId`, `sermonId`, `title`, `dateCode`, one-based `passageNumber`, and an exact canonical `excerpt` from that passage

### Requirement: Distinguish quotations from generated explanation
Each answer claim SHALL identify whether its text is an exact source quotation or generated explanation. A quotation SHALL match its cited excerpt exactly, and generated explanation SHALL NOT be presented as source wording.

#### Scenario: Return an exact quotation and explanation
- **WHEN** the model includes both a quotation and an explanation based on the same passage
- **THEN** the quotation text exactly matches the canonical excerpt
- **AND** the explanation has a distinct `type` and cites the supporting passage ID

### Requirement: Report evidence outcomes without unsupported claims
Question responses SHALL distinguish answered, empty-evidence, and insufficient-evidence outcomes. If no retrieved passage supports an answer, the API SHALL state that the corpus does not support an answer and SHALL NOT return an unsupported claim.

#### Scenario: No passage is retrieved
- **WHEN** retrieval returns no usable current passage
- **THEN** the API returns 200 with `outcome: "no_evidence"`, an explicit no-support message in both answer languages, no citations, and `usage.modelInvoked: false`
- **AND** each answer object contains that text in `message` and an empty `claims` array

#### Scenario: Retrieved passages do not support an answer
- **WHEN** passages are retrieved but do not support a response to the question
- **THEN** the API returns 200 with `outcome: "insufficient_evidence"` and explicit no-support messages without unsupported claims
- **AND** each answer object contains its message in `message` and an empty `claims` array

### Requirement: Report model usage and shared budget state
A question response SHALL report whether the model was invoked, token counts when available, cost-estimate availability, and the installation-wide request and monthly cap state. Unknown token counts SHALL be null; a cost estimate SHALL be unavailable when pricing cannot be calculated.

#### Scenario: Report available usage
- **WHEN** a model invocation returns token counts and configured pricing is sufficient to calculate cost
- **THEN** the response includes input, output, and total tokens, an available cost estimate with currency, and the updated installation budget state

#### Scenario: Report unavailable usage or pricing
- **WHEN** token counts or sufficient pricing data are unavailable
- **THEN** the corresponding token values are null or `costEstimate.availability` is `unavailable`
- **AND** the response still reports the model invocation state and installation budget state

#### Scenario: Block at a shared cap before invocation
- **WHEN** the per-request or installation monthly cap would be exceeded
- **THEN** the API returns 429 with error code `budget_exceeded` and the current cap state
- **AND** the response reports `modelInvoked: false`, unknown token counts, and `costEstimate.availability: "not_incurred"`

### Requirement: Return explicit question failure outcomes
The question endpoint SHALL use the standard error envelope and distinct error codes for invalid input, model timeout, malformed model output, and model failure.

#### Scenario: Model configuration is unavailable
- **WHEN** the question endpoint cannot run because required server-side model configuration is missing
- **THEN** the API returns 503 with error code `model_unavailable`
- **AND** the response reports `usage.modelInvoked: false`

#### Scenario: Model times out
- **WHEN** the model process exceeds its configured timeout
- **THEN** the API returns 504 with error code `model_timeout`

#### Scenario: Model output is malformed
- **WHEN** the model returns output that cannot be parsed or does not satisfy the answer contract
- **THEN** the API returns 502 with error code `invalid_model_output`

#### Scenario: Model invocation fails
- **WHEN** the configured model process exits unsuccessfully or cannot be invoked
- **THEN** the API returns 502 with error code `model_error`
- **AND** the response does not expose credentials, raw questions, or internal process output
