# Spec Delta

## MODIFIED Requirements

### Requirement: Serve the API on loopback
The service SHALL use JSON under `/api/v1`, bind to `127.0.0.1:8987` by default, and expose `GET /api/v1/health`. The browser SHALL use the service origin and the API SHALL omit cross-origin access permissions by default. An initialized empty database SHALL count as ready. The service SHALL remain reachable when it cannot open the database and retry database access on subsequent requests.

#### Scenario: Check local readiness
- **WHEN** a client calls the health endpoint and the local database is ready
- **THEN** the service returns 200 with `{"status":"ok"}`
- **AND** an unavailable database returns 503 with the standard error envelope

#### Scenario: Start with an empty corpus
- **WHEN** the database is usable and contains no imported sermon
- **THEN** health returns 200 with `{"status":"ok"}` and a valid search returns 200 with an empty page

#### Scenario: Recover after SQLite becomes available
- **WHEN** database access fails at startup or during a request and becomes possible again
- **THEN** affected requests return 503 with code `unavailable` while it is inaccessible
- **AND** a subsequent request succeeds after access is restored without restarting the listener
