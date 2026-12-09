# Spec Delta

## Purpose

Provides managed sign-in for protected sermon search operations while allowing public data reads and network startup without Auth0.

## ADDED Requirements

### Requirement: Configure Auth0 for protected operations
The service SHALL allow Auth0 to be absent or incompletely configured at startup, including on non-loopback listeners. Protected operations SHALL reject requests when no valid Auth0 identity is available.

#### Scenario: Run locally without Auth0
- **WHEN** the service binds only to loopback and no Auth0 settings are configured
- **THEN** it starts with public reads available while annotation mutations remain unavailable

#### Scenario: Start a network listener without Auth0
- **WHEN** the service binds to a non-loopback address without complete Auth0 settings
- **THEN** it starts and serves public data reads while protected operations remain unavailable

#### Scenario: Enable authenticated operations
- **WHEN** a service has valid Auth0 issuer, audience, and browser client settings
- **THEN** protected operations validate bearer access tokens for that issuer and audience

### Requirement: Sign in through Auth0
When Auth0 is enabled, the browser SHALL let a user sign in and out through Auth0 Universal Login and SHALL offer social providers enabled for the Auth0 application.

#### Scenario: Sign in with an enabled social provider
- **WHEN** the user chooses an enabled Google or Microsoft social connection on the Auth0 login page
- **THEN** Auth0 returns the user to the browser as an authenticated session

#### Scenario: Sign out
- **WHEN** an authenticated user signs out
- **THEN** the browser clears its authenticated session and returns to the signed-out state
