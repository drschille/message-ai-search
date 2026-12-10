# Local sermon API v1

The default service origin is `http://127.0.0.1:8987`. If the local connection fails or times out, the skill may fall back to `https://search.designsolutions.no` after its health check succeeds.

For ChatGPT, connect the remote MCP server at `https://search.designsolutions.no/mcp` and use its read-only tools: `search_passages`, `get_passage`, `get_sermon`, and `lookup_vocabulary`. ChatGPT should call those tools directly rather than making outbound HTTP requests from its execution environment. The HTTP routes below remain for local agent hosts.

Use one healthy service origin consistently for the whole workflow. Keep requests on that origin and do not follow redirects.

## Read routes

| Method and path | Successful response |
| --- | --- |
| GET /api/v1/health | 200 with `{"status":"ok"}` |
| GET /api/v1/search | 200 with `items`, `limit`, `offset`, and nullable `nextOffset` |
| QUERY /api/v1/search | 200 with the same search page from a JSON request body |
| GET /api/v1/search/vocabulary | 200 with an indexed passage count and spelling suggestions |
| GET /api/v1/sermons/{sermonId} | 200 with `sermonId`, `title`, `dateCode`, and current `passages` in reading order |
| GET /api/v1/passages/{passageId} | 200 with canonical `text`, `citation`, ordered `spans`, and nullable `currentPassageId` |

Search accepts a nonblank `q`, a `limit` from 1 through 100 (default 20), a nonnegative `offset` (default 0), `mode`, and `includeText`. GET query parameters and QUERY JSON fields use the same names and behavior. Words use implicit AND, double quotes delimit contiguous phrases, other punctuation separates tokens, and matching is case-insensitive. The tokenizer does not stem words, so inflected forms such as `heal`, `healed`, and `healing` may need separate searches. Each item contains a plain-text `snippet` and a `citation`. Results are sorted by descending relevance, with ties in ascending passage ID order.

`mode` defaults to `plain`. Set `mode=boolean` to opt into uppercase `AND`, `OR`, binary `NOT`, parentheses, and double-quoted contiguous phrases. Precedence is `NOT`, then `AND`, then `OR`; operators at each level associate left to right. Plain mode treats operator words as literal terms. Boolean queries are limited to 4,096 UTF-8 bytes, 64 operands, and 16 nested groups. Malformed expressions, unsupported syntax, and unknown modes return `400 invalid_request`.

`includeText` is an optional Boolean defaulting to false. When true, each search item adds canonical `text` from the same current passage version as its snippet and citation. This keeps pagination and ranking unchanged while allowing review of up to 100 results in one page. Search pages can be large; open the cited passage by ID before quoting.

Vocabulary lookup accepts a `term` that normalizes to one token and is no more than 256 UTF-8 bytes. `limit` ranges from 1 through 20 and defaults to 10. The response contains the normalized `term`, its `passageCount`, and `suggestions`, whose entries have `term`, `passageCount`, and `distance`. Suggestions use adjacent-transposition distance and are ordered by distance ascending, passage count descending, then term ascending. Valid terms without close alternatives return an empty suggestions array. Invalid terms and limits return `400 invalid_request`.

A citation contains `sermonId`, `passageId`, `title`, `dateCode`, and the one-based `passageNumber`. Treat IDs as opaque and encode them when used as path segments or query parameters. A direct passage lookup still resolves a superseded ID to its original text and spans. Search and sermon reads use current versions. In a direct passage response, `currentPassageId` equals the requested ID for a current passage, names its replacement if superseded, and is null when no current version exists.

Each span has a passage-scoped `spanId` and zero-based, half-open UTF-16 offsets `start` and `end`. Copy a span from the canonical passage string using exactly those offsets.

```sh
origin=http://127.0.0.1:8987
curl --noproxy '*' --include --max-time 10 "$origin/api/v1/health"
curl --noproxy '*' --include --max-time 10 --get "$origin/api/v1/search" \
  --data-urlencode 'q="keep watch"' --data-urlencode 'limit=20'
curl --noproxy '*' --include --max-time 10 --get "$origin/api/v1/search" \
  --data-urlencode 'q=(listen OR hear) AND (reply OR "what to say")' \
  --data-urlencode 'mode=boolean' --data-urlencode 'limit=100' --data-urlencode 'includeText=true'
curl --noproxy '*' --include --max-time 10 --get "$origin/api/v1/search/vocabulary" \
  --data-urlencode 'term=litsen' --data-urlencode 'limit=5'
```

The equivalent QUERY search sends the same fields as JSON, for example `{"q":"listen AND (reply OR \"what to say\")","mode":"boolean","limit":100,"includeText":true}` with `Content-Type: application/json`.

## Annotation routes

Search, vocabulary, sermon and passage reads, health, and annotation reads are public. Annotation lists include records across owners; do not store private information in annotations. POST, PATCH, and DELETE require a valid Auth0 bearer access token. A valid account can update or delete only its own records. Without complete Auth0 configuration, the service still starts and serves reads, but annotation writes return `401 unauthorized`.

| Method and path | Successful response |
| --- | --- |
| GET /api/v1/annotations | 200 with an array |
| POST /api/v1/annotations | 201 with the stored annotation |
| PATCH /api/v1/annotations/{annotationId} | 200 with the merged annotation |
| DELETE /api/v1/annotations/{annotationId} | 204 with an empty body |

List with optional `passageId` and `sort`. The default `sort=created` orders by creation time and then ID. `sort=sermon` orders by title, passage number, creation time, and ID, all ascending.

Send `Authorization: Bearer <Auth0 access token>` and JSON with `Content-Type: application/json` for POST and PATCH. Local agents can omit the `Origin` header. A mismatched Origin on POST, PATCH, or DELETE returns `403 forbidden_origin`. To create an annotation, send `passageId`, `anchor`, `kind`, `body`, and `color`. A `note` needs a nonblank body and a null color. A `highlight` needs a null body and a `#RRGGBB` color. The stored response adds an opaque `annotationId` and UTC timestamps `createdAt` and `updatedAt`.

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
| 401 | `unauthorized` | Annotation mutation without a valid Auth0 bearer access token |
| 403 | `forbidden_origin` | Supplied Origin does not match the service origin for an annotation write |
| 404 | `not_found` | Unknown resource |
| 415 | `unsupported_media_type` | QUERY search requires `Content-Type: application/json`; the response includes `Accept-Query: application/json` |
| 422 | `invalid_anchor` | Range or span does not resolve on the target passage |
| 503 | `unavailable` | Database unavailable |
| 500 | `internal_error` | Unexpected failure |

A successful search with an empty `items` array means the query returned no matches. A 503 or connection failure means search could not be completed. For an invalid anchor, retrieve the target passage and verify the span ID or offsets and quote before trying a corrected request.
