# Search measurements

Measured on 2026-12-08 against a disposable SQLite database imported from the five bundled MessageHub sermons in `data/messagehub-first-five`. The active index contained 331 passages and 319,372 UTF-8 bytes of current passage text; the database file was 2,646,016 bytes. The service ran on loopback at port 18987.

## Full-text projection

The same request, `GET /api/v1/search?q=the&limit=100`, returned the first 100 hits in both cases. After warming both routes, 15 requests per variant were alternated; latency is the median client-observed elapsed time. Payload size is the UTF-8 JSON response body, excluding HTTP headers.

| Projection | Median latency | Response bytes |
| --- | ---: | ---: |
| `includeText` omitted | 4.415 ms | 31,819 |
| `includeText=true` | 7.063 ms | 139,478 |

The text projection added 107,659 response bytes for this page.

## Vocabulary lookup

After warming the endpoint, each query was measured over 15 requests against the same active index. Values are median client-observed elapsed time.

| Lookup | Median latency |
| --- | ---: |
| Exact: `term=faith` | 6.006 ms |
| Fuzzy: `term=faiht` | 6.115 ms |

These are local sample-corpus measurements, not production capacity targets. They include loopback HTTP and JSON serialization, and do not represent cold-start latency.
