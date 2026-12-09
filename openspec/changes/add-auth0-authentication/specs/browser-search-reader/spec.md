# Spec Delta

## ADDED Requirements

### Requirement: Authenticate browser API requests
The browser SHALL allow signed-out search, sermon and passage reading, and annotation viewing. It SHALL request sign-in for annotation mutations when Auth0 is configured and send an Auth0 access token with each mutation. With Auth0 absent, public browsing remains available and protected mutations are unavailable.

#### Scenario: Browse while signed out
- **WHEN** a user opens the browser without an authenticated session
- **THEN** search, sermon and passage reading, and annotation viewing are available without a sign-in prompt

#### Scenario: Mutate annotations while signed in
- **WHEN** an authenticated user creates, updates, or deletes an annotation
- **THEN** the API request includes that user's Auth0 access token and the browser displays the response

#### Scenario: Use local browser without Auth0
- **WHEN** a user opens a loopback service with Auth0 disabled
- **THEN** search, reading, and annotations remain available without a sign-in prompt
