# Local sermon API v1

The service binds to `127.0.0.1:8987` by default. The browser and API share an origin. Cross-origin access headers are omitted by default. Annotation POST and PATCH require `Content-Type: application/json`. Annotation POST, PATCH, and DELETE with a mismatched Origin return `403 forbidden_origin`. Local agents can omit Origin.

Search, vocabulary, sermon and passage reads, health, and annotation reads are public, including on network listeners. Annotation lists include records across owners. Annotation POST, PATCH, and DELETE require a valid Auth0 bearer access token and return `401 unauthorized` when Auth0 is absent or the token is missing or invalid. A valid user's updates and deletes are limited to annotations they own; another user's record returns `404 not_found`. Network listeners start without Auth0, but annotation mutations remain unavailable until it is configured. Any future AI invocation must require authentication; an AI endpoint and model invocation are outside this plan. Do not use annotations for private information.

| Method and path | Successful response |
| --- | --- |
| GET /api/v1/health | 200 with `{"status":"ok"}` |
| GET /api/v1/search | 200 with paginated matches |
| QUERY /api/v1/search | 200 with paginated matches from a JSON request body |
| GET /api/v1/search/vocabulary | 200 with indexed passage count and spelling suggestions |
| GET /api/v1/sermons/{sermonId} | 200 with metadata and ordered passages |
| GET /api/v1/passages/{passageId} | 200 with canonical text, citation, ordered spans, and `currentPassageId` |
| POST /api/v1/annotations | 201 with stored annotation |
| GET /api/v1/annotations | 200 with an array, optionally filtered by `passageId` and ordered by `sort=created` or `sort=sermon` |
| PATCH /api/v1/annotations/{annotationId} | 200 with updated annotation |
| DELETE /api/v1/annotations/{annotationId} | 204 with an empty body |

## Fields and behavior

- A citation contains opaque string IDs `sermonId` and `passageId`, string `title` and `dateCode`, and integer `passageNumber` starting at one. Unchanged records retain their IDs across reimports. A passage ID is never assigned to different text.
- A sermon contains `sermonId`, `title`, `dateCode`, and a `passages` array in reading order. Each passage contains `text`, `citation`, and an ordered `spans` array.
- A direct passage response returns the requested version and a `currentPassageId`. The pointer equals the requested ID for a current passage, points to its replacement for a superseded passage, and is null when no current version exists. Sermon responses list only current passages.
- Each span has an opaque string `spanId` scoped to its passage and integer `start` and `end` offsets into `text`. Offsets are zero-based, half-open UTF-16 code units. Unchanged text and boundaries retain span IDs. MessageHub U+001F separates spans. A following CR becomes a newline. Copying a span returns only its canonical text slice.
- Search requires nonblank `q`. It matches case-insensitively with implicit AND between words and contiguous phrases in double quotes. Other punctuation separates tokens. Results contain a plain-text `snippet` and `citation`, one per passage, ordered by relevance then by ascending passage ID. Integer `limit` ranges from 1 to 100 and defaults to 20. Integer `offset` defaults to zero and must be nonnegative. The response includes `items`, `limit`, `offset`, and nullable `nextOffset`. Restart paging after the corpus changes.
- Both GET and QUERY accept `mode=boolean` to opt into uppercase `AND`, `OR`, binary `NOT`, parentheses, and double-quoted phrases. Precedence is `NOT`, then `AND`, then `OR`; operators at the same precedence associate from left to right. Parentheses override precedence. Plain mode remains the default, where words such as `AND`, `OR`, and `NOT` are literal search terms. Boolean queries are limited to 4,096 UTF-8 bytes, 64 operands, and 16 nested parenthesis groups. Empty operands, adjacent operands without an operator, unary or leading `NOT`, unbalanced quotes or parentheses, unsupported syntax, and unknown modes return `400 invalid_request`.
- Both GET and QUERY accept the optional Boolean `includeText` flag. When true, each ranked result adds canonical `text` from the same current passage version as its snippet and citation. The default is false, which omits the field. This projection keeps the same rank, page size, and offset behavior.
- Vocabulary lookup accepts one `term` and an optional `limit` from 1 through 20 (default 10). The term must normalize to one token and may contain at most 256 UTF-8 bytes. The response returns the normalized term, the number of distinct current passages containing it, and suggestions with their normalized term, passage count, and edit distance. Adjacent transpositions count as one edit. Suggestions are limited to distance 1 for terms up to four characters and distance 2 for longer terms, ordered by distance ascending, passage count descending, then term ascending. Invalid terms or limits return `400 invalid_request`; a valid term with no alternatives returns an empty suggestions array.
- Annotation creation takes `passageId`, `anchor`, `kind`, `body`, and `color`. A span anchor uses `{"type":"span","spanId":"…"}`. A range anchor uses `{"type":"range","start":0,"end":4,"quote":"…"}` with nonempty, in-bounds UTF-16 offsets on Unicode scalar boundaries and an exact quote. Span IDs must belong to the passage. New annotations can target only the current passage version. Existing annotations remain attached to their original version after a correction.
- A `note` has a nonblank string body and null color. A `highlight` has a null body and a string color in `#RRGGBB` format. The response adds an opaque string `annotationId` and UTC timestamps `createdAt` and `updatedAt`. PATCH accepts `anchor`, `body`, and `color` and validates the merged record. Omitted fields keep their saved values. An explicit null for `body` or `color` clears that field only if the merged record is valid. A null anchor or a supplied immutable field returns `400 invalid_request`. Identity, kind, passage, and creation time are immutable.
- A superseded passage still resolves by its original ID. Its annotations remain listable and accept content-only changes. Creating an annotation on that passage or submitting an anchor in PATCH returns `422 invalid_anchor`.
- Lists default to `sort=created`, ordered by creation time ascending then ID. `sort=sermon` orders by sermon title ascending, passage number ascending, creation time, then ID.

## Errors

Errors use `{"error":{"code":"…","message":"…"}}`.

| Status | Code | Condition |
| --- | --- | --- |
| 400 | `invalid_request` | Malformed input, invalid parameters, or missing or non-JSON content type on annotation POST or PATCH |
| 401 | `unauthorized` | Annotation mutation without a valid Auth0 bearer access token |
| 403 | `forbidden_origin` | Annotation write supplied an Origin different from the configured service origin |
| 404 | `not_found` | Unknown resource |
| 415 | `unsupported_media_type` | QUERY search is missing a supported JSON content type. The response includes `Accept-Query: application/json`. |
| 422 | `invalid_anchor` | Range or span does not resolve on the target passage |
| 503 | `unavailable` | Database unavailable |
| 500 | `internal_error` | Unexpected failure |

## Search and reading examples

The sermon and its identifiers are fictional.

### Ranked search

`GET /api/v1/search?q=listen&limit=1`

The equivalent QUERY request takes the same criteria in an `application/json` object. Malformed JSON and invalid criteria return `400 invalid_request`.

```sh
curl --noproxy '*' --fail-with-body --request QUERY \
  --header 'Content-Type: application/json' \
  --data '{"q":"listen","limit":1}' \
  http://127.0.0.1:8987/api/v1/search
```

200 OK

```json
{
  "items": [
    {
      "snippet": "🔔 Listen.",
      "citation": {
        "sermonId": "s1",
        "passageId": "p1",
        "title": "A fictional sermon",
        "dateCode": "00-0000",
        "passageNumber": 1
      }
    }
  ],
  "limit": 1,
  "offset": 0,
  "nextOffset": 1
}
```

### Next page

`GET /api/v1/search?q=listen&limit=1&offset=1`

200 OK

```json
{
  "items": [
    {
      "snippet": "Listen again.",
      "citation": {
        "sermonId": "s1",
        "passageId": "p2",
        "title": "A fictional sermon",
        "dateCode": "00-0000",
        "passageNumber": 2
      }
    }
  ],
  "limit": 1,
  "offset": 1,
  "nextOffset": null
}
```

### No matches

`GET /api/v1/search?q=unmatchedword`

200 OK

```json
{
  "items": [],
  "limit": 20,
  "offset": 0,
  "nextOffset": null
}
```

### Read the sermon

`GET /api/v1/sermons/s1`

200 OK

```json
{
  "sermonId": "s1",
  "title": "A fictional sermon",
  "dateCode": "00-0000",
  "passages": [
    {
      "text": "🔔 Listen.\nKeep watch.",
      "citation": {
        "sermonId": "s1",
        "passageId": "p1",
        "title": "A fictional sermon",
        "dateCode": "00-0000",
        "passageNumber": 1
      },
      "spans": [
        {
          "spanId": "sp1",
          "start": 0,
          "end": 10
        },
        {
          "spanId": "sp2",
          "start": 11,
          "end": 22
        }
      ]
    },
    {
      "text": "Listen again.",
      "citation": {
        "sermonId": "s1",
        "passageId": "p2",
        "title": "A fictional sermon",
        "dateCode": "00-0000",
        "passageNumber": 2
      },
      "spans": [
        {
          "spanId": "sp3",
          "start": 0,
          "end": 13
        }
      ]
    }
  ]
}
```

### Read a passage

`GET /api/v1/passages/p1`

200 OK

```json
{
  "currentPassageId": "p1",
  "text": "🔔 Listen.\nKeep watch.",
  "citation": {
    "sermonId": "s1",
    "passageId": "p1",
    "title": "A fictional sermon",
    "dateCode": "00-0000",
    "passageNumber": 1
  },
  "spans": [
    {
      "spanId": "sp1",
      "start": 0,
      "end": 10
    },
    {
      "spanId": "sp2",
      "start": 11,
      "end": 22
    }
  ]
}
```

### Read the next cited passage

`GET /api/v1/passages/p2`

200 OK

```json
{
  "currentPassageId": "p2",
  "text": "Listen again.",
  "citation": {
    "sermonId": "s1",
    "passageId": "p2",
    "title": "A fictional sermon",
    "dateCode": "00-0000",
    "passageNumber": 2
  },
  "spans": [
    {
      "spanId": "sp3",
      "start": 0,
      "end": 13
    }
  ]
}
```

Clicking span `sp2` selects `Keep watch.`. Copying it in JavaScript uses `text.slice(11, 22)`.

## Annotation examples

### Attach a note to a span

`POST /api/v1/annotations`

Send `Authorization: Bearer <Auth0 access token>` with annotation POST, PATCH, and DELETE requests.

Request body

```json
{
  "passageId": "p1",
  "anchor": {
    "type": "span",
    "spanId": "sp2"
  },
  "kind": "note",
  "body": "Return to this line.",
  "color": null
}
```

201 Created

```json
{
  "annotationId": "a1",
  "passageId": "p1",
  "anchor": {
    "type": "span",
    "spanId": "sp2"
  },
  "kind": "note",
  "body": "Return to this line.",
  "color": null,
  "createdAt": "2026-01-01T12:00:00Z",
  "updatedAt": "2026-01-01T12:00:00Z"
}
```

### Mark that span with a color

`POST /api/v1/annotations`

Request body

```json
{
  "passageId": "p1",
  "anchor": {
    "type": "span",
    "spanId": "sp2"
  },
  "kind": "highlight",
  "body": null,
  "color": "#FFD54F"
}
```

201 Created

```json
{
  "annotationId": "a2",
  "passageId": "p1",
  "anchor": {
    "type": "span",
    "spanId": "sp2"
  },
  "kind": "highlight",
  "body": null,
  "color": "#FFD54F",
  "createdAt": "2026-01-01T12:00:00Z",
  "updatedAt": "2026-01-01T12:00:00Z"
}
```

### Reopen the passage and list its annotations

`GET /api/v1/annotations?passageId=p1`

200 OK

```json
[
  {
    "annotationId": "a1",
    "passageId": "p1",
    "anchor": {
      "type": "span",
      "spanId": "sp2"
    },
    "kind": "note",
    "body": "Return to this line.",
    "color": null,
    "createdAt": "2026-01-01T12:00:00Z",
    "updatedAt": "2026-01-01T12:00:00Z"
  },
  {
    "annotationId": "a2",
    "passageId": "p1",
    "anchor": {
      "type": "span",
      "spanId": "sp2"
    },
    "kind": "highlight",
    "body": null,
    "color": "#FFD54F",
    "createdAt": "2026-01-01T12:00:00Z",
    "updatedAt": "2026-01-01T12:00:00Z"
  }
]
```

### Edit the note to target a precise range

`PATCH /api/v1/annotations/a1`

Request body

```json
{
  "anchor": {
    "type": "range",
    "start": 3,
    "end": 9,
    "quote": "Listen"
  },
  "body": "Revisit this word."
}
```

200 OK

```json
{
  "annotationId": "a1",
  "passageId": "p1",
  "anchor": {
    "type": "range",
    "start": 3,
    "end": 9,
    "quote": "Listen"
  },
  "kind": "note",
  "body": "Revisit this word.",
  "color": null,
  "createdAt": "2026-01-01T12:00:00Z",
  "updatedAt": "2026-01-01T12:01:00Z"
}
```

### Change the highlight color

`PATCH /api/v1/annotations/a2`

Request body

```json
{
  "color": "#81C784"
}
```

200 OK

```json
{
  "annotationId": "a2",
  "passageId": "p1",
  "anchor": {
    "type": "span",
    "spanId": "sp2"
  },
  "kind": "highlight",
  "body": null,
  "color": "#81C784",
  "createdAt": "2026-01-01T12:00:00Z",
  "updatedAt": "2026-01-01T12:02:00Z"
}
```

### Reject a mismatched quote

`PATCH /api/v1/annotations/a1`

Request body

```json
{
  "anchor": {
    "type": "range",
    "start": 3,
    "end": 9,
    "quote": "Wrong"
  }
}
```

422 Unprocessable Content

```json
{
  "error": {
    "code": "invalid_anchor",
    "message": "The quote differs from the passage text."
  }
}
```

### Delete the highlight

`DELETE /api/v1/annotations/a2`

204 No Content with an empty body

### List after deletion

`GET /api/v1/annotations?passageId=p1`

200 OK

```json
[
  {
    "annotationId": "a1",
    "passageId": "p1",
    "anchor": {
      "type": "range",
      "start": 3,
      "end": 9,
      "quote": "Listen"
    },
    "kind": "note",
    "body": "Revisit this word.",
    "color": null,
    "createdAt": "2026-01-01T12:00:00Z",
    "updatedAt": "2026-01-01T12:01:00Z"
  }
]
```
