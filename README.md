# Message Search

See the [architecture guide](docs/architecture.md) for a project tree, service architecture, and diagrams of the startup, browser, and planned Auth0 flows.

## Download an English MessageHub sample

Run the standard-library Python 3 fetcher from the repository root.

```sh
python3 fetch_messagehub.py /tmp/messagehub-sample --limit 2
```

If MessageHub's certificate fails verification, add `--insecure` to opt out for that run. The bypass applies only to the MessageHub HTTPS origin.

Omit `--limit` to download the full inventory. The fetcher saves the raw inventory as `inventory.json` and the combined KJV responses as `sermons/<dateCode>.json` under the output directory. Rerun the same command to refresh the inventory and reuse any parseable sermon files. A failed run reports affected date codes and exits with a nonzero status.

Run the offline tests with `python3 -m unittest discover -s tests`.

## Import downloaded sermons

Pass the download directory and the destination SQLite path to the Rust importer.

```sh
cargo run --bin import-messagehub -- /tmp/messagehub-sample /tmp/messagehub.sqlite > /tmp/messagehub-import.json
```

The importer reads `inventory.json` and `sermons/<dateCode>.json` from the download directory. The JSON report includes imported sermons, duplicate inventory entries, missing or invalid files, exclusions, and refreshes held for review. Exit status 1 means the run needs attention even though valid sermons were committed. Exit status 2 indicates a command or run-level failure.

Repeat the command to refresh the same database. If a replacement drops a previously imported paragraph or contains a duplicate paragraph number, the importer reports the offending numbers and preserves that sermon. Unchanged paragraphs retain their IDs. Corrections get new passage IDs while the old text remains readable.

See the [corpus baseline and sample results](docs/corpus-source-evaluation.md#t5-import-verification) for the pinned reconciliation inputs and observed coverage.

## Run the local read API

Pass a SQLite path to the server. Use the database produced by the importer for a populated search index. A new database is initialized on the first request if its parent directory exists.

```sh
cargo run --bin serve-message-search -- /tmp/messagehub.sqlite
```

The service binds to `127.0.0.1:8987` by default. Pass a port after the database path to override it, or pass `0` and use the address printed at startup.

The service also exposes a stateless, read-only MCP endpoint at `/mcp` for remote clients. The hosted service can be connected from ChatGPT at `https://search.designsolutions.no/mcp`; it provides sermon search, passage and sermon retrieval, and vocabulary lookup without requiring ChatGPT's execution environment to make outbound HTTP requests.

```sh
curl -fsS http://127.0.0.1:8987/api/v1/health
curl -fsS --get --data-urlencode 'q=faith' http://127.0.0.1:8987/api/v1/search
```

A usable database returns `200` from health, and an empty database returns an empty search page. If SQLite is unavailable, affected requests return a JSON `503`. A later request retries database access on the same listener. See the [v1 contract](docs/local-api-contract.md) for search and passage retrieval.

## Install the bundled application

The `message-search` executable packages `data/sermons.zip`. At first launch it unpacks the sermon JSON files, imports them into a SQLite database, then starts the API. The database and unpacked corpus live in the user's application data directory and persist across launches. Set `MESSAGE_SEARCH_DATA_DIR` or pass `--data-dir` to choose another location. The default port is `8987`; use `--port` to change it.

On macOS, install the published Homebrew formula and run the service in a terminal:

```sh
brew install drschille/tap/message-search
message-search
```

The formula in [Formula/message-ai-search.rb](Formula/message-ai-search.rb) builds the binary from the tagged source repository. Homebrew install is available from `drschille/tap`.

## Run on a Linux server with Docker Compose

Install Docker Engine with the Compose plugin, then from a checkout containing this repository run:

```sh
docker compose up -d --build
curl -fsS http://127.0.0.1:8987/api/v1/health
```

Compose builds the executable with the sermon archive embedded, binds the API to the server's network interfaces, and stores the database and extracted corpus in a named volume. The container restarts automatically after a reboot. Restrict port `8987` with your firewall or reverse proxy if it should not be publicly reachable.

### Enable Auth0 for annotation changes

Network listeners can start without Auth0. Search, vocabulary, sermon and passage reads, health, and annotation reads are public on every listener. Annotation creation, update, and deletion require a valid Auth0 identity, so those operations return `401` until Auth0 is configured. Do not store sensitive information in annotations on a network-exposed service.

To enable annotation changes, create an Auth0 **Single Page Application** for the browser and an Auth0 **API** whose identifier is the audience. Configure the application callback URL, logout URL, and web origin to match the service origin (for example, `https://search.example.org` for all three). Enable the Google and Microsoft social connections in the Auth0 dashboard and enable them for this application if users should see those providers on Universal Login.

Set these environment variables in the deployment environment; the domain, audience, and client ID are public client settings, and no client secret is used by this application:

```sh
export AUTH0_DOMAIN=your-tenant.example.auth0.com
export AUTH0_AUDIENCE=https://sermons.example.org/api
export AUTH0_CLIENT_ID=your-auth0-application-client-id
docker compose up -d --build
```

Compose forwards the three values to the container. Set all three non-empty values to enable Auth0; if any are absent or incomplete, the service still starts and serves public reads, while annotation mutations return `401`. The bundled `message-search` and `serve-message-search` launch paths use the same behavior. For a Linux binary, export the same variables before running `message-search --host 0.0.0.0`.

`GET /auth/config` returns only the public domain, audience, and client ID needed by the browser. Keep the configured callback, logout, and origin URLs aligned with the exact scheme and hostname users visit, including any reverse-proxy HTTPS origin.

Existing annotations stay unassigned and publicly readable. Authenticated users cannot update or delete an unassigned record until an operator assigns it to the intended Auth0 subject. This migration affects mutation ownership only; it does not make annotation reads private:

```sh
migrate-annotations /var/lib/message-search/message-search.sqlite 'auth0|provider-user-id'
```

For Docker Compose, run the same operator command against the persistent volume:

```sh
docker compose run --rm --entrypoint migrate-annotations message-search \
  /var/lib/message-search/message-search.sqlite 'auth0|provider-user-id'
```

The command changes only records without an owner. It prints the number assigned; rerunning it is safe and assigns zero records once none remain.

Each versioned GitHub release also publishes ready-to-run Linux binaries for x86_64 and ARM64, with SHA256 checksum files. Download the archive matching the server's architecture, verify it with the adjacent `.sha256` file, extract it, and run `message-search --host 0.0.0.0`.
