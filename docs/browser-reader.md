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

Run the Rust service with the SQLite database containing your indexed sermons:

```sh
cargo run --bin serve-message-search -- /absolute/path/to/sermons.sqlite
```

Open <http://127.0.0.1:8987/> to search and read the live corpus. Pass `0` after the database path to use a free port and open the address printed by the server. The built binary can start from another directory because it embeds the browser assets. Direct links at `/?passage=…` open the requested passage on the same origin as the [local API](local-api-contract.md).

## Run browser regression checks

The smoke test uses Node.js and a Chromium-based browser with headless mode and remote debugging over a pipe. From the repository root, run:

```sh
BROWSER_BINARY="/path/to/chromium" node browser/tests/smoke.mjs
```

Use the full browser executable path. The test starts the fixture server on a free loopback port and uses a temporary browser profile.

The Auth0 browser check stubs the Auth0 client and verifies that signed-out users can search, read passages, and view annotations without bearer tokens; signed-in annotation create, edit, and delete requests carry bearer tokens; and logout returns to the service origin:

```sh
BROWSER_BINARY="/path/to/chromium" node browser/tests/auth.mjs
```

## Verify annotations with the live service

Select text within one passage and choose **Annotate selection**. Pick a highlight or a note, then use **Saved annotations** to return to the exact selection. A saved annotation on an original passage may offer **Compare with current passage**.

The end-to-end test launches the Rust service with a temporary database and uses the same browser executable setting as the fixture smoke test:

```sh
cargo build --bins
BROWSER_BINARY="/path/to/chromium" node browser/tests/live.mjs
```

If the binaries are outside `target/debug/`, set `SERVER_BINARY` and `IMPORTER_BINARY` to their paths.

## Download the Message Search skill

Use **Download Message Search skill** in the reader served by the Rust app, or open `/downloads/message-search.zip` on the same local address. Follow `INSTALL.md` inside the ZIP for Codex CLI or Claude Code.

To repeat the download and API checks from the repository root:

```sh
cargo build --bins
python3 -B tests/verify_skill_download.py target/debug
```

The script starts the built service outside the checkout using a temporary SQLite database with fictional text. It checks the archive contents, citation retrieval, annotation operations, and historical anchors, then removes the temporary files.

### Live agent check

Extract a fresh download into a temporary project and follow `INSTALL.md` for the host you are testing. Point the agent at the running fictional corpus and ask both [worked questions](../skills/message-search/references/verification.md#worked-answers).

On 2026-12-07, Codex CLI `0.174.0-alpha.17` loaded the extracted skill and its references. For the listening question, the session called health, searched for `listen`, and retrieved the cited passage by ID. The answer quoted “🔔 Please Listen.” with the matching title, date code, passage number, and ID. For the postponement question, the session checked health and tried several queries. The local API returned zero matches, and the answer stated it could not verify the reason.
