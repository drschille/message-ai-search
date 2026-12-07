# Browser search and reader

## Run the fixture demo

From the repository root, run:

```sh
python3 browser/fixture_server.py
```

Open <http://127.0.0.1:8987/>. If the port is in use, run the command with `--port 0` and open the printed address. The server binds to IPv4 loopback and uses fictional transcripts.

1. Search for `listen` and use **Next** to see the remaining result.
2. Open a result to see its sermon and the cited passage in reading order. Open its **Passage link** in a fresh tab to read that exact passage.
3. Open [the older version of passage 1](http://127.0.0.1:8987/?passage=watch%2Fearlier+%2B+%CE%B1), substituting the port if needed. Reload the link and check that it still reads “🔔 Listen.” The current sermon shows “🔔 Listen carefully.”
4. Use **Copy passage** to copy the full text. Expand **Source spans** to select or copy an individual span. The old passage fixture includes a newline and two spaces between the spans.

## Serve with the local API

Serve `browser/index.html` at `/` and serve `browser/reader.css` and `browser/reader.js` from the same root, including on requests to `/?passage=…`. The assets make same-origin requests to the search, sermon, and passage routes in the [local API contract](local-api-contract.md). T10 integrates this with the production service.

## Run browser regression checks

The smoke test uses Node.js and a Chromium-based browser with headless mode and remote debugging over a pipe. From the repository root, run:

```sh
BROWSER_BINARY="/path/to/chromium" node browser/tests/smoke.mjs
```

Use the full browser executable path. The test starts the fixture server on a free loopback port and uses a temporary browser profile.
