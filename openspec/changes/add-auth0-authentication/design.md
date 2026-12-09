# Design

## Context

See `proposal.md` for motivation and `specs/` for the required behavior. The service currently serves embedded browser assets and API routes from one Axum origin. Both launch paths can run loopback-only; the bundled launcher can also bind a caller-selected address, and Docker binds to all interfaces. Annotation rows currently have no owner, and each database upgrade is versioned in `src/lib.rs`.

## Goals / Non-Goals

**Goals:**
- Use Auth0 as the identity provider for browser sessions and bearer access tokens.
- Reject network-exposed startup unless authentication is configured.
- Enforce annotation ownership in storage queries, not only in the browser.
- Preserve existing local and loopback behavior when Auth0 is disabled.

**Non-Goals:**
- Implement Google or Microsoft OAuth directly; Auth0 tenant connections control which social providers appear.
- Add roles, organization membership, or fine-grained sermon permissions.
- Synchronize annotations across separate database installations.

## Decisions

### Require Auth0 for non-loopback listeners

Use `AUTH0_DOMAIN`, `AUTH0_AUDIENCE`, and `AUTH0_CLIENT_ID` to enable authentication. The HTTP service validates that all three are present before binding a non-loopback address; loopback listeners may omit them. The browser client ID and issuer/audience are public configuration, so a small unauthenticated `/auth/config` response can tell the embedded reader whether to show login and initialize Auth0. This avoids baking per-install settings into the binary. Auth0 callback, logout, and allowed-origin URLs must match the deployed service origin.

Alternative considered: make authentication opt-in on every bind address. That permits an accidental public unauthenticated listener, so network binds instead fail closed.

### Use Auth0 Universal Login and standard access tokens

Use the Auth0 SPA SDK with Authorization Code Flow and PKCE for the browser. The SDK performs redirect login/logout and obtains an access token for the configured API audience. The Rust service validates signature, issuer, audience, and expiry against Auth0's JWKS, caching keys and refreshing when a key ID is not found. The browser attaches the access token as a bearer token to all data API calls. Google and Microsoft login are offered by Auth0 when their social connections are enabled in the Auth0 application.

Alternative considered: implement the OAuth redirect and PKCE exchange in the browser manually. The SDK reduces custom authentication protocol code and handles token renewal and callback state.

### Keep health and static login bootstrap public

Keep `GET /api/v1/health` and the non-sensitive `/auth/config` response unauthenticated so deployment probes and the signed-out browser can initialize. Require tokens for all sermon and annotation data routes. Do not add cross-origin access; the browser and API continue to share an origin.

### Enforce annotation ownership in SQLite operations

Add a nullable owner subject to annotation rows and include it in create, list, update, and delete operations. When Auth0 is enabled, the validated token's `sub` is the owner filter; cross-owner mutations resolve as not found. With authentication disabled on loopback, retain the existing local-store behavior. The schema migration leaves existing records unassigned, and authenticated queries exclude them.

Provide a deliberate administrative migration command that assigns all unowned annotations to a selected Auth0 subject without altering IDs, anchors, contents, or timestamps. This is safer than claiming legacy data for the first account to sign in.

### Keep public client settings separate from server secrets

The browser receives only the Auth0 domain, client ID, and API audience. No client secret is stored in the app or exposed by `/auth/config`. Document the same environment variables for Docker and Linux; keep Auth0 tenant secrets, if ever needed for a future server-side feature, outside the binary and repository.

## Risks / Trade-offs

- [Auth0 or its JWKS endpoint is unavailable] → Existing cached keys can validate previously seen signing keys; a token requiring an unknown key fails closed, and authenticated data access is unavailable until key refresh succeeds.
- [A listener is moved from loopback to a public address without Auth0 settings] → Startup fails before accepting requests and reports the missing configuration.
- [Legacy annotations may belong to different people] → Leave them unassigned and hidden in authenticated mode; require an explicit operator-selected subject for migration.
- [Auth0 callback URLs must be registered for each deployment origin] → Document the required callback, logout, and allowed-origin settings and surface clear startup/configuration errors.
- [Auth0 is unavailable for offline users] → Preserve unauthenticated loopback operation when Auth0 is not configured; Auth0-enabled deployments require connectivity for login and signing-key refresh.

## Migration Plan

1. Add a SQLite schema migration for nullable annotation owners; existing rows remain unassigned and are preserved.
2. Deploy Auth0 configuration and registered callback URLs before enabling network access. Network listeners without complete settings fail closed.
3. Existing loopback installs continue to work without Auth0. When Auth0 is enabled on a database with old annotations, those records remain hidden from signed-in accounts until an operator runs the migration command for the intended account.
4. Rollback can disable Auth0 for loopback-only access. The owner column and assigned records remain in SQLite; no destructive rollback is required.
