# Proposal

## Why

The sermon API can be exposed on a server, but currently anyone who can reach it can read the corpus and modify shared annotations. Auth0 sign-in will provide a managed login for browser users and allow authenticated API access while keeping loopback-only installs simple to run.

## What Changes

- Add optional Auth0 authentication for loopback deployments and require it for network-exposed deployments.
- Add browser sign-in through Auth0 Universal Login and bearer-token authentication for API requests; allow Google and Microsoft social connections when enabled in Auth0.
- Scope annotations to the signed-in Auth0 user so users cannot view or change one another's notes and highlights.
- Preserve existing unowned annotations without exposing them to signed-in users, and provide an explicit way to migrate them to an account.
- Document Auth0 configuration and deployment requirements for Docker, Linux, and local use.

## Capabilities

### New Capabilities
- `auth0-authentication`: Auth0 configuration, browser login, token validation, and deployment security behavior.

### Modified Capabilities
- `local-sermon-api`: Require authenticated access to data and annotation routes when Auth0 is configured.
- `browser-search-reader`: Provide sign-in and send authenticated API requests.
- `annotation-store`: Associate user-created annotations with an owner and isolate them by account, while retaining unassigned legacy records for explicit migration.

## Impact

The Rust HTTP service, both server launch paths, SQLite annotation schema and queries, browser reader, deployment configuration, and documentation are affected. The change adds Auth0/OIDC client and JWT verification dependencies and requires Auth0 tenant settings for network-exposed deployments. Search corpus and API response shapes remain unchanged except for authorization errors and user-scoped annotation visibility.
