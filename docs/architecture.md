# Message Search architecture

This guide shows how the repository is organized, how the service reads the bundled corpus, and how a browser or API client reaches the data. Auth0 token validation and owner-limited annotation mutations are implemented; all data reads remain public. Startup progress remains planned; see the [startup progress proposal](../openspec/changes/add-startup-progress-indicator/proposal.md).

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

The browser and API share an origin. An agent can call public JSON API reads directly; annotation mutations require Auth0. In the default local mode, the service listens on loopback. For server deployment, Docker or the bundled launcher can listen on a network interface.

The startup sequence below reflects current behavior. The separate startup progress proposal adds stderr messages for extraction and sermon import counts before the API begins listening.

### Auth0 for protected operations

Network listeners can start without Auth0. Health, search, vocabulary, sermon and passage reads, and annotation reads are public. Annotation creation, update, and deletion require a valid bearer access token and are limited to the owning subject. A future AI invocation route must also require authentication; no AI endpoint or model invocation is included in this plan.

```mermaid
flowchart LR
    U[Browser user] -->|sign in| AU[Auth0 Universal Login]
    AU -->|enabled social option| G[Google]
    AU -->|enabled social option| M[Microsoft]
    G --> AU
    M --> AU
    AU -->|access token| U
    U -->|Public search and reads| API[Message Search API]
    U -->|Sign in for annotation changes| AU
    U -->|Bearer token on writes| API
    API -->|verify issuer, audience, signature, expiry| JWKS[Auth0 signing keys]
    API -->|owner-limited mutations| OWN[SQLite annotations]
    API -->|public data reads| DATA[SQLite sermon, passage, and annotation queries]
```

Google and Microsoft appear as sign-in options when those social connections are enabled in the Auth0 application. The application uses Auth0's hosted login and does not handle provider passwords. Auth0 settings such as the issuer, API audience, and browser client ID are configured outside the binary. The browser client ID is public; no Auth0 client secret belongs in the browser or repository. When Auth0 is absent, the reader can still browse but annotation changes return `401`.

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

### Search and read without Auth0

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

### Sign in to change annotations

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
    Browser->>API: Public search, reading, and annotation reads
    API->>DB: Query sermon, passage, and annotation data
    DB-->>Browser: Public read responses
    Browser->>API: Annotation mutation with Bearer token
    API->>Auth0: Validate token using cached JWKS
    Auth0-->>API: Signing key metadata
    API->>DB: Mutate record owned by token subject
    DB-->>Browser: Mutation response
```

### Show annotations publicly and limit mutations by owner

```mermaid
flowchart TD
    A[All callers can read all annotations] --> B[Records are public across owners]
    C[User signs in] --> D[API reads Auth0 subject from validated token]
    D --> E[Create stores subject; update/delete check owner]
    F[Existing annotations have no owner] --> G[Remain publicly readable and not mutable by signed-in users]
    G --> H[Operator explicitly assigns unowned records to an Auth0 subject]
    H --> I[That subject can then update or delete them]
```

Existing annotations are not automatically claimed by the first person who signs in. They remain publicly readable, so they should not contain private information. The `migrate-annotations` command preserves annotation IDs, anchors, contents, and timestamps while assigning unowned records to the operator-selected account for mutation ownership.

## Deployment modes

| Mode | Listener | Authentication |
| --- | --- | --- |
| Local bundled app | `127.0.0.1` by default | Public reads; annotation changes require Auth0 |
| Local API with existing database | `127.0.0.1` by default | Public reads; annotation changes require Auth0 |
| Network-exposed server | Network interface such as `0.0.0.0` | Starts without Auth0; reads remain public and annotation changes require Auth0 |

For the exact current routes and JSON contract, see [Local sermon API v1](local-api-contract.md). For deployment configuration, see the [Auth0 setup](../README.md#enable-auth0-for-annotation-changes).
