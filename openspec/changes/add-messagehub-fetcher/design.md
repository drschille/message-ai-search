# Design

## Context

The repository currently contains the execution plan and OpenSpec workspace. This tool provides inputs for the corpus evaluation in T1. The inventory's response shape and dateCode format will be checked against a live sample before the parser fixtures are finalized.

## Goals / Non-Goals

**Goals** include observable download progress, byte-for-byte preservation of successful JSON responses, and restartable runs with local files as the checkpoint.

**Non-Goals** include rights assessment, corpus normalization, and SQLite indexing. Those are covered by later execution-plan tasks.

## Decisions

- Use a single Python standard-library CLI with an output directory, an optional positive sample limit, and an explicit `--insecure` flag. This keeps local setup small.
- Store the inventory as `inventory.json` and sermon responses under `sermons/`. Derive safe file names from each unique dateCode and URL-encode request segments. Write validated JSON bytes to temporary files in the destination directory and replace targets atomically. Existing parseable sermon files provide the resume checkpoint.
- Use sequential GET requests with finite timeouts. Report failed dateCodes and continue through the remaining selection so a later run can retry. Fail before fetching sermons when the inventory cannot be retrieved or interpreted.
- Keep certificate verification enabled by default. Scope the alternate TLS context to the fixed HTTPS origin and reject redirects that would leave that origin or downgrade to HTTP.

## Risks / Trade-offs

- MessageHub response shape may differ from assumptions. Inspect one inventory and one sermon response before finalizing fixture data.
- Using the certificate bypass weakens response authenticity. Keep it explicit per run and print a notice when enabled.
