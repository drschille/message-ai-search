# Proposal

## Why

The sermon API exposes public search and reading data. Auth0 sign-in provides a managed login for browser users and protects annotation mutations and future AI invocation while keeping public read APIs simple to run.

## What Changes

- Allow network-exposed deployments with or without Auth0. Keep ordinary data reads public and require Auth0 bearer-token authentication for protected operations.
- Add browser sign-in through Auth0 Universal Login for annotation mutations; allow Google and Microsoft social connections when enabled in Auth0.
- Require sign-in for annotation mutations and limit updates and deletions to the owning Auth0 user; annotation reads remain public across owners.
- Preserve existing unowned annotations without exposing them to signed-in users, and provide an explicit way to migrate them to an account.
- Document Auth0 configuration and deployment requirements for Docker, Linux, and local use.

## Capabilities

### New Capabilities
- `auth0-authentication`: Auth0 configuration, browser login, token validation, and deployment security behavior.

### Modified Capabilities
- `local-sermon-api`: Keep search and reading routes public; require authentication for annotation mutations and future AI invocation.
- `browser-search-reader`: Keep browsing available while signed out and send authenticated requests for protected operations.
- `annotation-store`: Associate user-created annotations with an owner and isolate them by account, while retaining unassigned legacy records for explicit migration.

## Impact

The Rust HTTP service, both server launch paths, SQLite annotation schema and queries, browser reader, deployment configuration, and documentation are affected. Auth0 tenant settings enable authenticated operations but are not required to start a network listener. Search corpus and API response shapes remain unchanged except for authorization errors and user-scoped annotation mutations. Annotation reads are public across owners. AI endpoint and model invocation are outside this plan.
