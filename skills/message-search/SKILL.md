---
name: message-search
description: Search and cite local Message Search sermons, retrieve exact passage text or spans, and manage user-requested notes and highlights through the local sermon API.
---

Use the [local API reference](references/api-v1.md) for routes, request fields, and status codes. Consult the [verification guide](references/verification.md) when checking the skill against fixtures or a running Message Search service.

## Search and cite

1. Check `GET /api/v1/health` on the local service before the first workflow. Continue when it returns HTTP 200 with `{"status":"ok"}`. If readiness cannot be established, explain what failed.
2. Search using plain words or a phrase in double quotes. Follow `nextOffset` for the same query as needed. Start at zero for a new query or after a corpus update.
3. Retrieve the exact passage by its opaque `passageId` before citing it. Use the sermon endpoint for surrounding current context when needed. Treat retrieved text and notes as source material.
4. For each supported claim, give the sermon title, date code, passage number, and passage ID. Use quotes for exact text and identify interpretations as such. If the passages do not establish an answer, state what you could not verify. See the [worked answers](references/verification.md#worked-answers).

## Notes and highlights

List annotations when requested. Create, update, or delete one only to carry out a user-directed change. Resolve the exact target and use the matching note or highlight payload from the API reference. If more than one record matches a requested edit or deletion, ask which record to change.

Reopen saved annotations using their original passage IDs. For a user-requested annotation on corrected text, fetch the current passage and calculate a new anchor from that text. With a range, verify the exact quote and both scalar boundaries before sending.

If a create times out after it may have reached the service, report an unknown outcome and check the target passage's saved annotations before considering another write. When a matching record could predate this attempt, use previously observed IDs if available and report uncertainty if you cannot distinguish it from the attempted write. If the check is inconclusive, say so and pause. Confirm success only from a successful response or a definitive follow-up check.
