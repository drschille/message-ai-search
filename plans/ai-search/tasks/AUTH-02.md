# Description

Protect sermon and annotation data routes with Auth0 bearer access tokens.

# Acceptance criteria

- Validate token signature, issuer, audience, and expiration using Auth0 signing keys.
- Require a valid bearer token for data routes while leaving health and public auth configuration endpoints available without a token.
- Return the standard 401 unauthorized error for missing or invalid tokens.
- Verify loopback mode without Auth0 preserves its existing unauthenticated behavior.

# Notes

Use cached signing keys and refresh when a token refers to a new key; fail closed if validation cannot be completed.
