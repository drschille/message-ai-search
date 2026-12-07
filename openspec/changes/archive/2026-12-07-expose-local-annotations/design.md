# Design

## Context

The Rust store already validates anchors, applies annotation mutations transactionally, and distinguishes missing resources from invalid anchors. The v1 contract describes same-origin browser writes and allows local agent calls without an Origin header.

## Goals / Non-Goals

**Goals**

- Mount annotation routes on the shared T8 service while keeping their request and response handling in a separate module.
- Preserve Rust store semantics when translating HTTP payloads and errors.

**Non-goals**

- The store owns anchor validation and persistence. T10 owns browser controls and T11 owns published skill workflows.

## Decisions

- Register the annotation routes with the service's common database access and error response types. Test the route module with a temporary store and an independently mounted router; run the same tests against the composed service for the integration handoff.
- Check supplied Origin against the configured service origin before processing POST, PATCH, or DELETE. Apply the JSON media-type requirement only to POST and PATCH. Using the configured origin avoids treating a caller-supplied Host value as the expected origin.
- Decode anchors as a tagged shape and model mutable PATCH fields with presence-aware decoding. Map absence to no change and map explicit null body or color to the store's clear operation. Reject null anchors and supplied immutable fields as invalid requests. A single optional field representation would collapse omitted values and nulls.
- Delegate filtering, sorting, anchor validation, and CRUD to the store. Translate missing resources and invalid anchors to 404 and 422, respectively. Pass historical annotation content edits through without changing their original targets.
- Update the canonical API examples and errors with T9's outcomes. Coordinate with T8 on any concurrent edits to the consumer contract.

## Risks / Trade-offs

- DELETE can bypass a guard placed only in JSON decoding. Exercise origin rejection and storage invariance independently for all three write methods.
- A route can diverge from store behavior by revalidating anchors against another passage version. Pass the exact submitted ID and anchor to the store.
