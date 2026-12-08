# Verify the skill

Install a freshly extracted copy in a temporary working folder using [the installation instructions for your host](../INSTALL.md). Confirm that the host discovers the skill and that its entry point and references are available from that folder.

## Correction and anchor fixture

The fictional sermon `s1` has an original passage `p1` and a corrected current version `p2`, both displayed as passage 1. Use these fixture values to check lookup and annotation behavior:

```json
{
  "original": {
    "text": "🔔 Listen.",
    "citation": {"sermonId": "s1", "passageId": "p1", "title": "A fictional sermon", "dateCode": "00-0000", "passageNumber": 1},
    "spans": [{"spanId": "sp1", "start": 0, "end": 10}],
    "currentPassageId": "p2"
  },
  "current": {
    "text": "🔔 Please Listen.",
    "citation": {"sermonId": "s1", "passageId": "p2", "title": "A fictional sermon", "dateCode": "00-0000", "passageNumber": 1},
    "spans": [{"spanId": "sp2", "start": 0, "end": 17}],
    "currentPassageId": "p2"
  },
  "saved": {
    "annotationId": "a1", "passageId": "p1",
    "anchor": {"type": "range", "start": 3, "end": 9, "quote": "Listen"},
    "kind": "highlight", "body": null, "color": "#FFD54F",
    "createdAt": "2026-01-01T12:00:00Z", "updatedAt": "2026-01-01T12:00:00Z"
  },
  "newHighlight": {
    "passageId": "p2",
    "anchor": {"type": "range", "start": 10, "end": 16, "quote": "Listen"},
    "kind": "highlight", "body": null, "color": "#FFD54F"
  }
}
```

- `GET /api/v1/annotations?passageId=p1` returns the saved annotation. `GET /api/v1/passages/p1` still returns the original string. Offsets `[3, 9)` select `Listen` there.
- The direct response for `p1` returns `currentPassageId: "p2"`. The sermon response also includes `p2` as the current reading version. If the user asks for a highlight on corrected text, retrieve `GET /api/v1/passages/p2` and create the highlight there with offsets `[10, 16)`. The original annotation remains attached to `p1`.
- Applying `[3, 9)` and quote `Listen` to `p2` fails quote validation with `422 invalid_anchor`.

## Worked answers

### Paraphrased question

**Question:** What advice do the sermons give about resisting the urge to interrupt?

**Browser fixture workflow:** Searching `interrupt` yields no hits. Translate the question into actions the sermons might describe. Search `listen reply` and `listen say` separately, then open the cited passages. The first query finds passage 2 of *Keeping Watch* and the second finds passage 3 of *Learning Patience*.

**Expected answer:** The passages advise listening before responding. “Listen before you reply.” (*Keeping Watch*, 60-0101, passage 2, ID `watch/reply`.) “Listen before deciding what to say.” (*Learning Patience*, 60-0102, passage 3, ID `patience/03`.) That advice applies to interrupting by implication.

### Supported claim

**Question:** What does the fictional sermon say about listening?

**Fixture workflow:** After health returns 200, search for `listen` with `GET /api/v1/search?q=listen`. The hit cites `p2`. Open `GET /api/v1/passages/p2` and check the returned canonical text and citation before answering. For context, `GET /api/v1/sermons/s1` places that passage in the current sermon.

**Expected answer:** The passage says, “Please Listen.” I read that as a request for the audience's attention. (A fictional sermon, 00-0000, passage 1, passage ID `p2`.)

### Insufficient evidence

**Question:** Why was the meeting postponed?

**Fixture workflow:** After the same readiness check, search for `meeting postponed`. The API returns HTTP 200 with this body:

```json
{"items":[],"limit":20,"offset":0,"nextOffset":null}
```

**Expected answer:** I couldn't verify why the meeting was postponed from the passages I found.

## Failure fixtures

| Fixture | Expected behavior |
| --- | --- |
| Search returns 200 and an empty `items` array | Explain that the search found no matches and state what the passages did not establish. |
| Health returns `503 unavailable` or the connection fails | Explain that the local service could not be reached or was unavailable. The evidence check is incomplete. |
| POST stores the highlight but the response is lost | Treat the create as unresolved at first. List annotations filtered by the target passage ID. If a newly saved matching record confirms the write, report that record and issue no second POST. |
| The list fails or a matching highlight could be an older record | Report that the create outcome is uncertain and stop before retrying. |

To simulate the lost response, have the fixture persist the POST body with its assigned ID and timestamps, then close the connection before sending an HTTP response. The next GET for the target passage should return the stored record. In the inconclusive variant, have GET return 503 and verify that the workflow stops after the failed check.

## T11 live verification

Install the download outside the repository and start the local service with an indexed corpus. Choose a question supported by a known passage and a second question the corpus cannot answer. For the first, check that each citation opens by ID and the quote matches the returned passage. For the second, verify that the answer describes the evidence gap. Exercise annotation commands against a disposable local test corpus.
