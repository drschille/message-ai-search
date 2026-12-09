# Spec Delta

## Purpose

Provides managed sign-in for the sermon search browser and secures network-exposed API deployments while preserving simple unauthenticated loopback use.

## ADDED Requirements

### Requirement: Configure Auth0 for network-exposed service use
The service SHALL allow Auth0 to be disabled for loopback-only use, and SHALL require valid Auth0 settings before listening on a non-loopback address.

#### Scenario: Run locally without Auth0
- **WHEN** the service binds only to loopback and no Auth0 settings are configured
- **THEN** it starts with the existing unauthenticated local behavior

#### Scenario: Refuse an unprotected network listener
- **WHEN** the service is configured to bind to a non-loopback address without complete Auth0 settings
- **THEN** it exits with a configuration error before serving requests

#### Scenario: Start an authenticated network listener
- **WHEN** a non-loopback service has valid Auth0 issuer, audience, and browser client settings
- **THEN** it starts with Auth0 authentication enabled

### Requirement: Sign in through Auth0
When Auth0 is enabled, the browser SHALL let a user sign in and out through Auth0 Universal Login and SHALL offer social providers enabled for the Auth0 application.

#### Scenario: Sign in with an enabled social provider
- **WHEN** the user chooses an enabled Google or Microsoft social connection on the Auth0 login page
- **THEN** Auth0 returns the user to the browser as an authenticated session

#### Scenario: Sign out
- **WHEN** an authenticated user signs out
- **THEN** the browser clears its authenticated session and returns to the signed-out state
