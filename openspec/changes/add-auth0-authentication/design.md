# Design

## Context

See `proposal.md` for motivation and `specs/` for the required behavior. The service currently serves embedded browser assets and API routes from one Axum origin. Both launch paths can run loopback-only; the bundled launcher can also bind a caller-selected address, and Docker binds to all interfaces. Annotation rows currently have no owner, and each database upgrade is versioned in `src/lib.rs`.

## Goals / Non-Goals

**Goals:**
- Use Auth0 as the identity provider for browser sessions and bearer access tokens on protected operations.
- Keep search, reading, health, and annotation reads public.
- Require authentication for annotation mutations and future AI invocation requests.
- Allow network listeners to start without Auth0 and fail protected operations closed.
- Enforce annotation ownership in storage queries, not only in the browser.

**Non-Goals:**
- Implement Google or Microsoft OAuth directly; Auth0 tenant connections control which social providers appear.
- Add roles, organization membership, or fine-grained sermon permissions.
- Synchronize annotations across separate database installations.

## Decisions

### Allow public network reads without Auth0

Use `AUTH0_DOMAIN`, `AUTH0_AUDIENCE`, and `AUTH0_CLIENT_ID` to enable authentication. The service starts with any listener address when those settings are absent or incomplete. Public APIs remain available, while annotation mutations reject requests without a valid Auth0 identity. The browser client ID and issuer/audience are public configuration, so an unauthenticated `/auth/config` response tells the embedded reader whether to initialize Auth0. Auth0 callback, logout, and allowed-origin URLs must match the deployed service origin.

The listener does not fail closed because reads are intentionally public; deployments that need to restrict reads must restrict ingress at the firewall or reverse proxy.

### Use Auth0 Universal Login and standard access tokens

Use the Auth0 SPA SDK with Authorization Code Flow and PKCE for the browser. The SDK performs redirect login/logout and obtains an access token for the configured API audience. The Rust service validates signature, issuer, audience, and expiry against Auth0's JWKS, caching keys and refreshing when a key ID is not found. The browser attaches the access token to annotation mutations. Search, sermon and passage reads, health, and annotation reads are public. Google and Microsoft login are offered by Auth0 when their social connections are enabled in the Auth0 application.

Alternative considered: implement the OAuth redirect and PKCE exchange in the browser manually. The SDK reduces custom authentication protocol code and handles token renewal and callback state.

### Keep health and static login bootstrap public

Keep `GET /api/v1/health` and the non-sensitive `/auth/config` response unauthenticated so deployment probes and the signed-out browser can initialize. Keep all ordinary data reads public. Require tokens for annotation creation, update, and deletion, and for any future AI invocation route. Do not add cross-origin access; the browser and API continue to share an origin. The AI endpoint and model invocation are outside this plan.

### Enforce annotation ownership in SQLite operations

Add a nullable owner subject to annotation rows. Create stores the validated token's `sub`; update and delete filter by that subject and cross-owner mutations resolve as not found. Annotation reads do not filter by owner and expose all records publicly. The schema migration leaves existing records unassigned; they remain publicly readable but cannot be changed by an authenticated account until explicitly migrated.

Provide a deliberate administrative migration command that assigns all unowned annotations to a selected Auth0 subject without altering IDs, anchors, contents, or timestamps. This is safer than claiming legacy data for the first account to sign in.

### Keep public client settings separate from server secrets

The browser receives only the Auth0 domain, client ID, and API audience. No client secret is stored in the app or exposed by `/auth/config`. Document the same environment variables for Docker and Linux; keep Auth0 tenant secrets, if ever needed for a future server-side feature, outside the binary and repository.

## Risks / Trade-offs

- [Auth0 or its JWKS endpoint is unavailable] → Existing cached keys can validate previously seen signing keys; a token requiring an unknown key fails closed, and authenticated data access is unavailable until key refresh succeeds.
- [A listener is moved from loopback to a public address without Auth0 settings] → Public APIs remain available; annotation mutations return 401 until Auth0 is configured.
- [Legacy annotations may contain private content or belong to different people] → They are publicly readable, so operators must not expose sensitive content and should assign ownership explicitly before mutation.
- [Auth0 callback URLs must be registered for each deployment origin] → Document callback, logout, and allowed-origin settings; Auth0 sign-in errors do not disable public reads.
- [Auth0 is unavailable for offline users] → Preserve unauthenticated loopback operation when Auth0 is not configured; Auth0-enabled deployments require connectivity for login and signing-key refresh.

## Migration Plan

1. Add a SQLite schema migration for nullable annotation owners; existing rows remain unassigned and are preserved.
2. Restrict network ingress as needed because search, reading, and annotation APIs are public. Deploy Auth0 configuration and registered callback URLs before enabling annotation mutations.
3. Existing annotations remain publicly readable. Assign unowned records explicitly before a selected account needs to update or delete them.
4. Disabling Auth0 leaves public reads available and returns 401 for annotation mutations. The owner column and assigned records remain in SQLite; no destructive rollback is required.
