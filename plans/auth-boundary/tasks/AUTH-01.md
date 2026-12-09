# Description

Update the OpenSpec requirements to match the agreed public-data and authenticated-action boundaries.

# Acceptance criteria

- Specify that FTS5 search, vocabulary lookup, sermon and passage reads, health, and annotation reads are public.
- Specify that annotation creation, update, and deletion require a valid Auth0 identity, and that future AI invocation requests require authentication.
- Specify that network listeners may start without Auth0 and protected operations remain unavailable without it.
- State that model invocation and the AI endpoint are outside this plan.

# Notes

Annotation reads expose all records publicly. Preserve the current owner-only mutation rule. AI access here is a contract for a future endpoint; no model or AI endpoint is added.
