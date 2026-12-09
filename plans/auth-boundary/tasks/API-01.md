# Description

Replace blanket API authentication and the Auth0-only network startup requirement with operation-specific access checks.

# Acceptance criteria

- Requests to search, vocabulary, sermon and passage reads, health, and other ordinary data routes succeed without a bearer token.
- Network listeners start when Auth0 settings are absent or incomplete.
- Authenticated route support is reusable for future AI invocation routes; this task adds no AI endpoint.
- Protected operations reject missing or invalid identities without changing stored data.

# Notes

Auth0 settings remain public client configuration; no client secret is exposed. Auth0 absence must not disable public FTS5 or reading APIs.
