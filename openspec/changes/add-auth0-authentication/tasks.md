# Tasks

## 1. Configure and enforce API authentication

- [x] 1.1 Add optional Auth0 runtime configuration; allow listeners to start without complete settings and verify network startup with public APIs available.
- [x] 1.2 Validate Auth0 bearer tokens for annotation mutations while keeping search, vocabulary, sermon and passage reads, health, and annotation reads public; verify valid, missing, expired, wrong-issuer, and wrong-audience token cases with API tests.
- [x] 1.3 Document Auth0 application/API setup, environment variables, callback/logout/origin URLs, public data access, and Docker/Linux configuration; verify the documented commands and settings match both launch paths.

## 2. Add browser sign-in

- [x] 2.1 Add Auth0 Universal Login and logout to the embedded reader; keep public browsing available while signed out and attach access tokens only to protected annotation mutations.
- [ ] 2.2 Add browser coverage for auth-enabled and loopback auth-disabled flows, including enabled Google and Microsoft social connections; verify both flows and document provider enablement in Auth0.

## 3. Scope annotations and migrate legacy records

- [x] 3.1 Migrate the SQLite annotation schema to include an optional owner subject while preserving existing rows as unassigned; verify upgrade and reopen behavior on a database containing annotations.
- [x] 3.2 Keep annotation reads public across owners and require authentication for create, update, and delete; verify users cannot mutate another owner's records and unassigned rows remain publicly readable.
- [x] 3.3 Add an explicit operator migration command for assigning unowned annotations to a selected Auth0 subject; verify IDs, anchors, content, and timestamps remain unchanged and rerunning the command is harmless.
- [x] 3.4 Document public annotation visibility, owner-limited mutations, and the migration command; verify a fresh install and an upgraded install follow the documented behavior.

## 4. Verify integrated deployment behavior

- [x] 4.1 Verify Auth0-configured and Auth0-absent listener behavior, signed-out browsing, public health and data reads, authenticated owner-limited annotation mutations, and public annotation visibility.

## Blocker requiring operator action

- Task 2.2's Google and Microsoft Universal Login flows require an Auth0 tenant with those social connections enabled for this application. Local browser tests verify public browsing with and without Auth0 configuration and authenticated annotation mutations, but cannot verify external provider sign-in without that tenant configuration.
