# Spec Delta

## ADDED Requirements

### Requirement: Authenticate API data access
When Auth0 is enabled, API routes other than `GET /api/v1/health` SHALL require a valid Auth0 bearer access token for the configured issuer and audience. Missing or invalid tokens SHALL return 401 with the standard error envelope and code `unauthorized`.

#### Scenario: Call a protected route without a token
- **WHEN** a client requests a protected API route without an access token while Auth0 is enabled
- **THEN** the service returns 401 with code `unauthorized` and does not perform the request

#### Scenario: Reject a token for another audience or issuer
- **WHEN** a client supplies a token whose signature, issuer, audience, or expiration is invalid
- **THEN** the service returns 401 with code `unauthorized`

#### Scenario: Use the API with a valid access token
- **WHEN** a client supplies an unexpired token issued by the configured Auth0 tenant for the configured API audience
- **THEN** the request is handled according to the existing API contract

#### Scenario: Check health without a token
- **WHEN** a client requests `GET /api/v1/health` without a token
- **THEN** the service returns the existing readiness response without exposing sermon or annotation data
