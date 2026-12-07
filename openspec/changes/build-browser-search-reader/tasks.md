# Tasks

## 1. Browser foundation and search

- [x] 1.1 Add the browser assets, accessible page shell, and a loopback fixture server. Verify the documented command loads the page and serves contract-shaped search, sermon, and passage responses from one origin without a build step.
- [x] 1.2 Implement search submission against the documented endpoint and verify query encoding, result citations, loading, empty, and error states with fixture responses.
- [x] 1.3 Implement next-page behavior using `nextOffset` and verify query continuity and page reset for a new search. Delay an older search or page response until a newer search renders and verify the newer results and pagination stay in place.

## 2. Sermon reading and citations

- [x] 2.1 Implement opening a result by retrieving its sermon and verify the cited passage is identifiable within reading order. Open two citations quickly and verify the second stays visible when the first response arrives last.
- [x] 2.2 Implement direct links by opaque passage ID. With a fixture sermon containing a corrected passage, open and reload the superseded ID in a fresh tab and verify the original text and spans returned by the passage endpoint. Verify a genuinely unknown ID displays the missing-passage state.
- [x] 2.3 Render full canonical passage text and ordered spans using UTF-16 offsets. With a supplementary Unicode fixture containing spaces and newlines between spans, verify that rendering preserves the gaps and that whole-passage and individual-span copy produce their exact strings.
- [x] 2.4 Document fixture and production same-origin usage. Run the documented fixture command and verify the end-to-end search, result opening, and fresh-tab passage-link flow.
