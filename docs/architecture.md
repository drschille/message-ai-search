# Message Search architecture

This guide shows how the repository is organized, how the service reads the bundled corpus, and how a browser or API client reaches the data. The current service architecture is implemented. Auth0 and startup progress are **planned, not implemented yet**; see the [Auth0 proposal](../openspec/changes/add-auth0-authentication/proposal.md) and [startup progress proposal](../openspec/changes/add-startup-progress-indicator/proposal.md).

## Project structure

```text
message-search/
├── src/
│   ├── bin/
│   │   ├── message-search.rs          # Bundled archive → database → HTTP service
│   │   ├── serve-message-search.rs    # Serve an existing SQLite database
│   │   └── import-messagehub/         # Import downloaded corpus data
│   ├── http/
│   │   ├── mod.rs                     # Axum service, shared state, API composition
│   │   ├── reads.rs                   # Health, search, sermon, and passage routes
│   │   ├── annotations.rs             # Annotation HTTP routes
│   │   └── browser.rs                 # Embedded browser assets and skill download
│   ├── annotation.rs                  # Annotation persistence and validation
│   ├── corpus.rs                      # Sermon import and stable passage IDs
│   ├── reading.rs                     # Sermon and passage reads
│   ├── search.rs                      # Ranked search
│   ├── schema.sql                     # Core SQLite schema
│   └── annotation_schema.sql          # Annotation SQLite schema
├── browser/
│   ├── index.html                     # Search and reading interface
│   ├── reader.js                      # Browser API client and interactions
│   └── reader.css                     # Browser styling
├── data/
│   └── sermons.zip                    # Embedded in the bundled executable
├── tests/                             # Rust and browser/API coverage
├── docs/
│   ├── local-api-contract.md          # HTTP request and response contract
│   └── architecture.md                # This guide
├── openspec/
│   ├── specs/                         # Accepted system behavior contracts
│   └── changes/                       # Proposed or in-progress changes
├── Dockerfile                         # Linux container build
├── compose.yaml                       # Server deployment example
├── Formula/                           # Homebrew formula
└── build.rs                           # Build-time skill archive packaging
```

The `message-search` binary is the all-in-one distribution. It embeds `data/sermons.zip`, extracts it into the application data directory on first launch, imports sermons into SQLite, then starts the HTTP service. The SQL queries run inside this same service process through the SQLite-backed store; there is no separate SQL server.

## Runtime architecture

```mermaid
flowchart LR
    B[Browser user] -->|same-origin HTML, JS, CSS| S[Axum service]
    A[Agent or API client] -->|JSON API requests| S
    S -->|search/read/write operations| R[ReadStore]
    R -->|SQLite queries| DB[(message-search.sqlite)]
    Z[data/sermons.zip embedded in binary] -. first launch only .-> E[Extract sermons]
    E --> I[Import into SQLite]
    I --> DB
    S -->|serves embedded assets| B
```

The browser and API share an origin. An agent can call the JSON API directly. In the default local mode, the service listens on loopback. For server deployment, Docker or the bundled launcher can listen on a network interface.

The startup sequence below reflects current behavior. The separate startup progress proposal adds stderr messages for extraction and sermon import counts before the API begins listening.

### Planned Auth0 layer for network deployments

The Auth0 proposal keeps loopback-only use available without login. A network-exposed listener will require Auth0 configuration and reject data requests without a valid bearer access token. The health endpoint and public browser configuration bootstrap remain unauthenticated; sermon and annotation data routes require a token.

```mermaid
flowchart LR
    U[Browser user] -->|sign in| AU[Auth0 Universal Login]
    AU -->|enabled social option| G[Google]
    AU -->|enabled social option| M[Microsoft]
    G --> AU
    M --> AU
    AU -->|access token| U
    U -->|Bearer token| API[Message Search API]
    API -->|verify issuer, audience, signature, expiry| JWKS[Auth0 signing keys]
    API -->|subject scopes annotation queries| OWN[SQLite annotations]
    API --> DATA[SQLite sermon and passage queries]
```

Google and Microsoft appear as sign-in options when those social connections are enabled in the Auth0 application. The application will use Auth0's hosted login; it will not handle provider passwords. Auth0 settings such as the issuer, API audience, and browser client ID will be configured outside the binary. The browser client ID is public; no Auth0 client secret belongs in the browser or repository.

## User flows

### Start the bundled application

```mermaid
sequenceDiagram
    actor Operator
    participant App as message-search
    participant Archive as Embedded sermons.zip
    participant Store as SQLite ReadStore
    participant API as Axum API
    Operator->>App: Run application
    App->>App: Check corpus and import markers
    alt first launch or missing data
        App->>Archive: Extract sermon JSON files
        App->>Store: Import sermons and build search index
    else already initialized
        App->>App: Reuse extracted corpus and database
    end
    App->>API: Bind listener after preparation
    API-->>Operator: Print API origin and serve requests
```

### Search and read without Auth0 (loopback mode)

```mermaid
sequenceDiagram
    actor Reader
    participant Browser as Browser reader
    participant API as Local API
    participant DB as SQLite
    Reader->>Browser: Open loopback service
    Browser->>API: GET /api/v1/search?q=...
    API->>DB: Search current passages
    DB-->>API: Ranked passages
    API-->>Browser: Snippets and citations
    Reader->>Browser: Open a citation
    Browser->>API: GET /api/v1/sermons/{id}
    API->>DB: Read sermon and passages
    DB-->>Browser: Passage text and spans
```

### Sign in and use a network deployment (planned)

```mermaid
sequenceDiagram
    actor Reader
    participant Browser
    participant Auth0
    participant Social as Google or Microsoft
    participant API
    participant DB as SQLite
    Reader->>Browser: Open network service
    Browser->>API: Read public auth configuration
    Browser->>Auth0: Start Universal Login with PKCE
    opt choose an enabled social connection
        Auth0->>Social: Authenticate user
        Social-->>Auth0: Verified social identity
    end
    Auth0-->>Browser: Return signed-in session and access token
    Browser->>API: Search/read with Bearer token
    API->>Auth0: Validate token using cached JWKS
    Auth0-->>API: Signing key metadata
    API->>DB: Query sermon data
    DB-->>Browser: Search/read response
```

### Keep annotations private and migrate old notes (planned)

```mermaid
flowchart TD
    A[User signs in] --> B[API reads Auth0 subject from validated token]
    B --> C[Create/list/update/delete scoped to that subject]
    C --> D[Other users cannot see or change those annotations]
    E[Existing annotations have no owner] --> F[Remain stored but hidden in Auth0 mode]
    F --> G[Operator explicitly assigns unowned records to an Auth0 subject]
    G --> H[Assigned records become visible to that account]
```

Existing annotations will not be automatically claimed by the first person who signs in. The planned migration command preserves annotation IDs, anchors, contents, and timestamps while assigning unowned records to the operator-selected account.

## Deployment modes

| Mode | Listener | Authentication |
| --- | --- | --- |
| Local bundled app | `127.0.0.1` by default | No login required when Auth0 is not configured |
| Local API with existing database | `127.0.0.1` by default | No login required when Auth0 is not configured |
| Network-exposed server | Network interface such as `0.0.0.0` | Planned behavior: startup requires Auth0 configuration |

For the exact current routes and JSON contract, see [Local sermon API v1](local-api-contract.md). For the planned authentication behavior and implementation checklist, see [the Auth0 proposal](../openspec/changes/add-auth0-authentication/).
