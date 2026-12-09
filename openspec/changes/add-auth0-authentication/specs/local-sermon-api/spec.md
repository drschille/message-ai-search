# Spec Delta

## ADDED Requirements

### Requirement: Keep public data reads available
Search, vocabulary, sermon and passage reads, health, and annotation reads SHALL be available without authentication, whether or not Auth0 is configured.

### Requirement: Authenticate protected API operations
Annotation creation, update, and deletion SHALL require a valid Auth0 bearer access token for the configured issuer and audience. Future AI invocation requests SHALL also require authentication. Missing or invalid identities SHALL return 401 with the standard error envelope and code `unauthorized`. Model invocation and an AI endpoint are outside this plan.

#### Scenario: Call an annotation mutation without a token
- **WHEN** a client requests an annotation mutation without an access token
- **THEN** the service returns 401 with code `unauthorized` and does not perform the request

#### Scenario: Reject a token for another audience or issuer
- **WHEN** a client supplies a token whose signature, issuer, audience, or expiration is invalid
- **THEN** the service returns 401 with code `unauthorized`

#### Scenario: Read public data without a token
- **WHEN** a client requests search, vocabulary, sermon, passage, health, or annotation data without an access token
- **THEN** the request is handled according to the existing API contract

#### Scenario: Check health without a token
- **WHEN** a client requests `GET /api/v1/health` without a token
- **THEN** the service returns the existing readiness response without exposing sermon or annotation data
