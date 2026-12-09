# AI search deployment and privacy boundary

This document records the deployment and data-handling decisions for the AI search MVP. This is the target design, not a description of a live deployment: the Auth0 integration, AI endpoint, and deployment changes are still planned.

## Selected deployment

Run the browser, Rust/Axum API, corpus, SQLite database, and agent CLI on one private Linux VPS. The CLI calls a hosted model endpoint over outbound HTTPS. Put the application behind an HTTPS reverse proxy, expose HTTPS only through the VPS firewall, and do not publish the API's port 8987 directly to the internet.

Allow only a small invited group to sign in. Auth0 is the identity provider and enforces an allow-list of approved identities; Google and Microsoft social connections are optional sign-in methods, not open enrollment. The API uses the Auth0 subject to keep annotations private per user. AI usage limits are shared across the whole installation.

The current `compose.yaml` publishes port 8987 directly, and Auth0 is not implemented. Do not use that configuration as the production public ingress. The reverse proxy, firewall restriction, Auth0 allow-list, and API token checks are prerequisites for the selected network deployment.

## Alternatives considered

| Topology | Data and request path | Benefits | Trade-offs |
| --- | --- | --- | --- |
| Local-only desktop | Browser, API, corpus, SQLite, and agent CLI run on the user's computer. A hosted model option would still send questions and evidence off-device; a local model would avoid that transfer. | Keeps the corpus and database on the user's machine; no VPS to operate. | Available only while that computer is running; remote group access and updates are less convenient. A local model also needs suitable hardware and maintenance. |
| **Private Linux VPS (selected)** | Browser, API, corpus, SQLite, and agent CLI run together on a private VPS. The CLI sends each question and selected evidence to a hosted model endpoint. | One always-on service for invited users; corpus, annotations, and aggregate usage have one persistent home. | Requires VPS, HTTPS, firewall, Auth0, and backup operations. Question/evidence content leaves the VPS and is subject to the model provider's normal retention and training policy. |
| Split: local app and corpus, model endpoint on VPS | Browser, API, and corpus remain on the user's computer; the model endpoint runs remotely on a VPS and receives the question and selected excerpts. | Corpus and annotations stay on the user's computer; model inference is isolated from the local application. | Still transfers question and sermon text to the VPS; adds a separately secured endpoint and remote connection. It does not serve the invited group from one shared browser/API deployment. |

## Runtime architecture

```mermaid
flowchart LR
    U[Invited browser user] -->|HTTPS| RP[Reverse proxy]
    U -->|Sign in| AU[Auth0 allow-list]
    AU -->|Access token| U
    RP --> API[Rust API and embedded browser]
    API -->|Verify token and read/write data| DB[(SQLite on VPS volume)]
    ZIP[Embedded sermons.zip] -. first start .-> API
    API -->|Extract corpus and import| DB
    API -->|Question + selected evidence| CLI[Agent CLI beside API]
    CLI -->|Outbound HTTPS| MP[Hosted model provider]
    API -->|Aggregate counters only| USAGE[(Usage totals in SQLite)]
```

The same Rust process serves the browser and API. SQLite runs in that process through the local store; there is no separate SQL server. On first launch, the bundled archive is extracted and imported into SQLite. The Docker named volume is the persistent location for the extracted corpus and database.

## Data locations and handling

| Data | Location | Sent to model provider? | Retention decision |
| --- | --- | --- | --- |
| Bundled archive and extracted sermon corpus | Archive ships inside the application binary; extracted sermon files live on the VPS persistent volume. | Selected passage excerpts and the citation metadata needed to resolve citations are sent for a question. The full archive is not sent. | The VPS keeps the corpus and database across restarts and backups. |
| SQLite sermon index | SQLite database on the VPS persistent volume. | Only bounded passages selected as evidence for a question are sent. | Kept on the VPS with the corpus. |
| User question and generated answer | In memory while the request is handled and returned to the signed-in browser. | The question and selected evidence are sent to the hosted model endpoint. | The Message Search application does not store full questions or answers in SQLite, browser storage, or ordinary application logs. The invited users accept that the provider may retain and use requests and answers for training under its normal policy. Disclose this before use. |
| Annotation records | SQLite database on the VPS persistent volume, associated with the user's Auth0 subject. | Not sent to the model unless a future feature explicitly selects their text as evidence. | Private to the owning Auth0 subject. Existing unassigned annotations require an explicit operator migration before an account can access them. |
| Auth0 identities | Auth0 account and connection configuration. The application uses the authenticated subject for ownership and access checks. | No Auth0 token, subject, email, or other identity field is sent to the model by the AI request path. | Access is limited to identities approved by the Auth0 allow-list. |
| AI usage | Aggregate installation-wide counters stored on the VPS; a single per-request result is returned to the caller. | No user identity is needed for usage accounting. | Retain aggregate request/token/cost totals only. One shared monthly cap applies to all invited users. |
| Operational logs and secrets | Logs and runtime configuration on the VPS; secrets are supplied server-side. | Never send credentials, bearer tokens, or raw server logs to the model. | Logs exclude question and answer content. Keep provider credentials out of browser assets, source control, and backups that are not access-controlled. |

Because the provider may train on and retain submitted requests, questions should be treated as disclosed to that provider. The application avoids retaining those contents locally, but it cannot override the provider's data policy. The specific endpoint can be chosen later, with its normal processing policy disclosed to invited users before access is enabled.

## Access boundary

```text
Internet
   |
   | HTTPS only (firewall)
   v
Reverse proxy with TLS
   |
   v
Message Search API ---- Auth0: approved identities only
   |                         |
   |                         +-- Google/Microsoft only if enabled
   v
VPS persistent volume
```

The public listener accepts HTTPS at the reverse proxy. The application port remains private to the VPS or container network. Auth0 allows only approved invitees; there is no public sign-up. All sermon, annotation, and AI data routes require a valid Auth0 access token. Health and non-sensitive login bootstrap endpoints may remain public. Cross-origin access is not needed because the browser and API share an origin.

Backups of the VPS volume contain sermon data, per-user annotations, and aggregate AI usage. Protect backup access at least as carefully as the live volume. No app-level cloud synchronization is part of this plan.
