# Local sermon API v1

The default service origin is `http://127.0.0.1:8987`.

Use the service from the local host. Use the configured loopback origin if it differs from the default. Keep requests on that origin and do not follow redirects.

## Read routes

| Method and path | Successful response |
| --- | --- |
| GET /api/v1/health | 200 with `{"status":"ok"}` |
| GET /api/v1/search | 200 with `items`, `limit`, `offset`, and nullable `nextOffset` |
| GET /api/v1/sermons/{sermonId} | 200 with `sermonId`, `title`, `dateCode`, and current `passages` in reading order |
| GET /api/v1/passages/{passageId} | 200 with canonical `text`, `citation`, ordered `spans`, and nullable `currentPassageId` |

Search accepts a nonblank `q`, a `limit` from 1 through 100 (default 20), and a nonnegative `offset` (default 0). Words use implicit AND, double quotes delimit contiguous phrases, other punctuation separates tokens, and matching is case-insensitive. Each item contains a plain-text `snippet` and a `citation`. Results are sorted by descending relevance, with ties in ascending passage ID order.

A citation contains `sermonId`, `passageId`, `title`, `dateCode`, and the one-based `passageNumber`. Treat IDs as opaque and encode them when used as path segments or query parameters. A direct passage lookup still resolves a superseded ID to its original text and spans. Search and sermon reads use current versions. In a direct passage response, `currentPassageId` equals the requested ID for a current passage, names its replacement if superseded, and is null when no current version exists.

Each span has a passage-scoped `spanId` and zero-based, half-open UTF-16 offsets `start` and `end`. Copy a span from the canonical passage string using exactly those offsets.

```sh
origin=http://127.0.0.1:8987
curl --noproxy '*' --include --max-time 10 "$origin/api/v1/health"
curl --noproxy '*' --include --max-time 10 --get "$origin/api/v1/search" \
  --data-urlencode 'q="keep watch"' --data-urlencode 'limit=20'
```

## Annotation routes

| Method and path | Successful response |
| --- | --- |
| GET /api/v1/annotations | 200 with an array |
| POST /api/v1/annotations | 201 with the stored annotation |
| PATCH /api/v1/annotations/{annotationId} | 200 with the merged annotation |
| DELETE /api/v1/annotations/{annotationId} | 204 with an empty body |

List with optional `passageId` and `sort`. The default `sort=created` orders by creation time and then ID. `sort=sermon` orders by title, passage number, creation time, and ID, all ascending.

Send JSON with `Content-Type: application/json` for POST and PATCH. Local agents can omit the `Origin` header. A mismatched Origin on POST, PATCH, or DELETE returns `403 forbidden_origin`. To create an annotation, send `passageId`, `anchor`, `kind`, `body`, and `color`. A `note` needs a nonblank body and a null color. A `highlight` needs a null body and a `#RRGGBB` color. The stored response adds an opaque `annotationId` and UTC timestamps `createdAt` and `updatedAt`.

For a span, send `{"type":"span","spanId":"sp1"}` using a span from the target passage. For a range, send `{"type":"range","start":3,"end":9,"quote":"Listen"}` against a passage such as `🔔 Listen.`. The range must be nonempty, in bounds, on Unicode scalar boundaries, and select an exact quote. The emoji uses two UTF-16 code units. In JavaScript, verify `text.slice(start, end) === quote` and check that neither boundary splits a surrogate pair.

New annotations target current passages. Existing annotations retain their original targets after a correction. A content-only edit can preserve the historical anchor. Creating an annotation or submitting a replacement anchor on a superseded passage returns `422 invalid_anchor`. PATCH takes any changed `anchor`, `body`, or `color`. Omitted fields retain their saved values. An explicit null for body or color clears that field only if the merged record remains valid. Null anchors and supplied immutable fields return `400 invalid_request`. The server validates the merged record. The passage ID, annotation ID, kind, and creation timestamp are immutable. DELETE has no response body to parse.

For example, a note on the whole example span can use this POST body:

```json
{"passageId":"p1","anchor":{"type":"span","spanId":"sp1"},"kind":"note","body":"Revisit this passage.","color":null}
```

A range highlight can use this POST body:

```json
{"passageId":"p1","anchor":{"type":"range","start":3,"end":9,"quote":"Listen"},"kind":"highlight","body":null,"color":"#FFD54F"}
```

A PATCH to change that highlight's color uses:

```json
{"color":"#81C784"}
```

## Errors

Errors use `{"error":{"code":"…","message":"…"}}`.

| Status | Code | Condition |
| --- | --- | --- |
| 400 | `invalid_request` | Malformed input or invalid parameters |
| 403 | `forbidden_origin` | Supplied Origin does not match the service origin for an annotation write |
| 404 | `not_found` | Unknown resource |
| 422 | `invalid_anchor` | Range or span does not resolve on the target passage |
| 503 | `unavailable` | Database unavailable |
| 500 | `internal_error` | Unexpected failure |

A successful search with an empty `items` array means the query returned no matches. A 503 or connection failure means search could not be completed. For an invalid anchor, retrieve the target passage and verify the span ID or offsets and quote before trying a corrected request.
