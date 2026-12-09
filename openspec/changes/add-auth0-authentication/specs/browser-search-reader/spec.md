# Spec Delta

## ADDED Requirements

### Requirement: Authenticate browser API requests
When Auth0 is enabled, the browser SHALL require a signed-in session before accessing sermon or annotation data and SHALL send an Auth0 access token with each API request. When Auth0 is disabled for loopback use, the existing browser flow SHALL remain available without sign-in.

#### Scenario: Open the browser while signed out
- **WHEN** a user opens the browser while Auth0 is enabled and has no active session
- **THEN** the browser presents sign-in and does not issue sermon or annotation data requests

#### Scenario: Search while signed in
- **WHEN** an authenticated user searches or opens a passage
- **THEN** each API request includes that user's Auth0 access token and the browser displays the response

#### Scenario: Use local browser without Auth0
- **WHEN** a user opens a loopback service with Auth0 disabled
- **THEN** search, reading, and annotations remain available without a sign-in prompt
