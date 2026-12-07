# Proposal

## Why

T2 gives the importer, browser, agent skill, and service a shared contract before they implement search, citation resolution, and saved annotations.

## What Changes

- Define stable sermon and passage identifiers, structured citations, stable source spans, and annotation anchors for whole spans or text ranges. The reader can copy span text, mark spans with a highlight color, and attach notes to exact spans.
- Specify loopback HTTP defaults, ranked search and pagination, reading endpoints, annotation CRUD, and structured errors.
- Publish worked HTTP and JSON examples for search, reading, and annotation workflows as the T2 deliverable.

## Capabilities

### New Capabilities

- `local-sermon-api` defines the consumer contract for local search, reading, citations, and annotations.

### Modified Capabilities

## Impact

T2 supplies the contract used by T3–T12. The contract can be authored with fictional examples while T1 evaluates corpus sources. The downstream tasks implement storage, importing, the HTTP service, and its clients.
