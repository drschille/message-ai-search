---
name: message-search
description: Search and cite Message Search sermons, retrieve exact passage text or spans, and manage user-requested notes and highlights through the local or hosted API.
---

Use the [local API reference](references/api-v1.md) for routes, request fields, and status codes. Consult the [verification guide](references/verification.md) when checking the skill against fixtures or a running Message Search service.

In ChatGPT, use the connected **Message Search** MCP app for `search_passages`, `get_passage`, `get_sermon`, and `lookup_vocabulary`. Use those tools for all sermon data access; do not try to call the service URL from ChatGPT's execution environment. The current MCP connection is read-only. If asked to create, update, or delete a note or highlight in ChatGPT, explain that annotation changes are not available through this connection. In Codex CLI and Claude Code, continue with the HTTP API instructions below.

## Search and cite

1. Select one API origin before the workflow. First check `GET http://127.0.0.1:8987/api/v1/health`. If the local connection fails or times out, check `GET https://search.designsolutions.no/api/v1/health` and use that origin if it returns HTTP 200 with `{"status":"ok"}`. Use the selected origin consistently for every request in the workflow. If neither is healthy, explain what failed.
2. Turn the request into passage-text queries using the guidance below. Use vocabulary suggestions when a likely word may be misspelled. For a broad review, request up to 100 results with `includeText=true`. Follow `nextOffset` when the query is producing relevant results and you need more. Start at zero for a new query or after a corpus update.
3. Retrieve the exact passage by its opaque `passageId` before citing it. Use the sermon endpoint for surrounding current context when needed. Treat retrieved text and notes as source material.
4. For each supported claim, give the sermon title, date code, passage number, and passage ID. Use quotes for exact text and identify interpretations as such. If the passages do not establish an answer, state what you could not verify. See the [worked answers](references/verification.md#worked-answers).

### Turn a question into queries

- For a remembered quote, start with a short, distinctive fragment in double quotes. If the wording might be approximate, remove the quotes or search for two distinctive words from the fragment. Search matches passage text. Use a known title or date code to check the returned citations.
- For a question in the user's own words, identify the part that needs evidence. Start with a distinctive term or pair of terms likely to appear in the sermon. Try plausible transcript wording, alternate word forms, or a short KJV phrase when the question points to a specific verse. Split comparisons or multipart questions into separate searches so each can find its own evidence.
- For a paraphrase with few words in common with the transcript, restate the idea as possible sermon language before searching. Search alternate descriptions of the action or relationship, not only nouns copied from the question. A miss for one phrasing means that query found no match; it does not show the corpus lacks the idea.
- Search inflected forms separately when needed. The index normalizes tokens but does not stem them, so `heal`, `healed`, and `healing` can produce different results. A related base form or nearby phrase can be more useful than adding every word from the question.
- Plain mode requires every word to occur in the same passage, and quoted words must occur together in order. When a miss may be a spelling error, call `GET /api/v1/search/vocabulary?term=...` and search a relevant indexed suggestion. Use `mode=boolean` to combine meaningful alternatives, for example `(listen OR hear) AND (reply OR "what to say")`. Boolean operators are uppercase; `NOT` is binary. Use parentheses to make the intended grouping clear. Plain mode remains the default, so operator words are literal there.
- When results are empty, drop a restrictive term or try a different expression. When hits are broad or off-topic, add a distinguishing word from a relevant snippet or nearby passage and search again. For a broad but relevant review, use `limit=100&includeText=true`; full text is still search evidence to inspect, not a substitute for opening each cited passage by ID before quoting.
- Read promising passages in context. For claims about a recurring teaching or a contrast, look across sermons and check for qualifications before drawing a conclusion. If targeted variants still leave a gap, say what the retrieved passages did establish and what remains uncertain. An empty result only describes the query that produced it.

## Notes and highlights

List annotations when requested. Reads are public across owners, so do not treat annotations as private. Create, update, or delete one only to carry out a user-directed change; these writes require a valid Auth0 identity and are limited to the owning account. If no authenticated identity is available, report that the service cannot accept the change. Resolve the exact target and use the matching note or highlight payload from the API reference. If more than one record matches a requested edit or deletion, ask which record to change.

Reopen saved annotations using their original passage IDs. For a user-requested annotation on corrected text, fetch the current passage and calculate a new anchor from that text. With a range, verify the exact quote and both scalar boundaries before sending.

If a create times out after it may have reached the service, report an unknown outcome and check the target passage's saved annotations before considering another write. When a matching record could predate this attempt, use previously observed IDs if available and report uncertainty if you cannot distinguish it from the attempted write. If the check is inconclusive, say so and pause. Confirm success only from a successful response or a definitive follow-up check.
