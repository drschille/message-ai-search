# Live skill verification

Run on 2026-12-08 with a freshly downloaded skill archive installed at `.agents/skills/message-search/` in a temporary Codex CLI workspace. The agent used a disposable one-passage fixture and made read-only requests to the local service.

## Calls and results

| Request | Result |
| --- | --- |
| `GET /api/v1/health` | 200, `{"status":"ok"}` |
| Plain search: `q=interrupt`, `limit=20` | No matches |
| Boolean search: `q=listen AND (reply OR "what to say")`, `mode=boolean`, `limit=100`, `includeText=true` | One passage returned |
| Vocabulary lookup: `term=litsen`, `limit=10` | Suggested `listen`, passage count 1, distance 1 |
| Plain search: `q=listen`, `limit=100`, `includeText=true` | The same passage returned |
| Phrase search: `q="Listen before you reply."`, `limit=20` | The same passage returned |
| Direct lookup: `GET /api/v1/passages/fda326f78a7f601626f7d7f7c0c91f5c` | Canonical text matched the search projection |
| Sermon lookup: `GET /api/v1/sermons/434762e99027bef0c2d3394b7205b4b9` | Same current passage and citation |
| Unsupported search: `q=meeting postponed`, `limit=100`, `includeText=true` | No matches |
| Boolean unsupported searches using `meeting` with postponement, delay, cancellation, or rescheduling alternatives | No matches |

The agent cited “Listen before you reply. Listen before deciding what to say.” as an interpretation about interrupting, with title *A fictional sermon*, date code `00-0000`, passage 1, and passage ID `fda326f78a7f601626f7d7f7c0c91f5c`. It stated that the corpus did not establish why a meeting was postponed and did not generalize from the empty queries to the wider corpus. No API writes were made.
