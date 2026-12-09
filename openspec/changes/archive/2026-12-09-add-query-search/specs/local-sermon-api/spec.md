# Spec Delta

## ADDED Requirements

### Requirement: Accept ranked search criteria in a JSON body

`QUERY /api/v1/search` SHALL accept an `application/json` object with a required string `q` and optional integer `limit` and `offset`. It SHALL apply the existing search grammar, limits, and defaults and return the same status and JSON search page as an equivalent valid GET request against an unchanged index. The operation SHALL be safe and idempotent.

#### Scenario: Search with a JSON body

- **WHEN** a client sends `QUERY` with a quoted phrase in `q` and valid pagination values
- **THEN** the service returns 200 with the same snippets, citations, and pagination as the equivalent GET request

#### Scenario: Omit pagination values

- **WHEN** a client sends a valid `QUERY` with only `q`
- **THEN** the response uses a limit of 20 and an offset of 0

#### Scenario: Reject invalid JSON search criteria

- **WHEN** a client sends malformed JSON, omits `q`, or supplies invalid search criteria
- **THEN** the service returns 400 with the standard `invalid_request` error envelope

#### Scenario: Reject an unsupported media type

- **WHEN** a client sends a search body with an unsupported content type
- **THEN** the service returns 415 with a JSON error envelope and `Accept-Query: application/json`
