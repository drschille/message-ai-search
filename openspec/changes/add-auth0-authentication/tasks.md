# Tasks

## 1. Configure and enforce API authentication

- [x] 1.1 Add Auth0 runtime configuration and reject non-loopback listeners without complete settings; verify loopback starts without Auth0 and network binds fail closed in configuration tests.
- [x] 1.2 Validate Auth0 bearer tokens and protect sermon and annotation routes while keeping health and auth bootstrap public; verify valid, missing, expired, wrong-issuer, and wrong-audience token cases with API tests.
- [x] 1.3 Document Auth0 application/API setup, environment variables, callback/logout/origin URLs, and Docker/Linux configuration; verify the documented commands and required Auth0 settings match both launch paths.

## 2. Add browser sign-in

- [x] 2.1 Add Auth0 Universal Login and logout to the embedded reader, and attach access tokens to every data API request when auth is enabled; verify signed-out users issue no data requests and signed-in search, reading, and annotation calls carry bearer tokens.
- [ ] 2.2 Add browser coverage for auth-enabled and loopback auth-disabled flows, including enabled Google and Microsoft social connections; verify both flows and document provider enablement in Auth0.

## 3. Scope annotations and migrate legacy records

- [x] 3.1 Migrate the SQLite annotation schema to include an optional owner subject while preserving existing rows as unassigned; verify upgrade and reopen behavior on a database containing annotations.
- [x] 3.2 Scope annotation creation, listing, update, and deletion to the authenticated owner; verify one account cannot list or mutate another account's records and that unassigned rows stay hidden in authenticated mode.
- [x] 3.3 Add an explicit operator migration command for assigning unowned annotations to a selected Auth0 subject; verify IDs, anchors, content, and timestamps remain unchanged and rerunning the command is harmless.
- [x] 3.4 Document legacy annotation visibility and the migration command; verify a fresh install and an upgraded install follow the documented behavior.

## 4. Verify integrated deployment behavior

- [x] 4.1 Run the browser and API against an Auth0-configured network test deployment and a loopback deployment without Auth0; verify sign-in flows, search, passage reading, per-user annotations, public health checks, and fail-closed network startup.

## Blocker requiring operator action

- Task 2.2's Google and Microsoft Universal Login flows require an Auth0 tenant with those social connections enabled for this application. The local browser tests cover Auth0-enabled and loopback-disabled behavior, but cannot verify external provider sign-in without that tenant configuration.
