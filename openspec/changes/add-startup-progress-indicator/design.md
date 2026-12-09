# Design

## Context

See `proposal.md` for the motivation. The launcher currently extracts the embedded archive and imports each sermon synchronously before binding the HTTP listener. It only prints the API origin after preparation finishes.

## Goals / Non-Goals

**Goals:**
- Make the extraction and import phases visible in terminal and service logs.
- Show import counts that reflect sermons committed successfully.
- Keep the API-origin line on stdout and avoid adding a runtime dependency.

**Non-Goals:**
- Change API readiness or health semantics.
- Add a web-based progress endpoint, a background initializer, or a configurable progress format.

## Decisions

### Write progress to stderr as stable log lines

Emit phase start/completion messages to stderr. Keep the existing API-origin message on stdout so callers that capture stdout do not receive progress text. Use ordinary newline-terminated messages instead of an in-place terminal bar: the same output remains readable when launched by Docker, Homebrew services, or systemd.

### Tie import counts to successful sermon writes

After the launcher has enumerated sermon files, report the total and increment the completed count only after a sermon is successfully written. Emit periodic count updates, using an interval based on the total (roughly fifty updates at most), and always emit the final total. If initialization markers show that import was skipped, do not emit an import count.

### Add phase context to failures

Wrap extraction and import errors with their phase names before returning from startup. This lets the existing top-level error reporting explain where initialization stopped without changing API error responses.

### Keep the implementation local to the launcher

Add small progress helpers around the existing extraction and import flow. Do not introduce a progress-bar crate or change the API and database layers; those layers do not own application startup.

## Risks / Trade-offs

- Periodic line output is less visually compact than a terminal-only bar, but remains useful in non-interactive service logs.
- A sermon count advances after each successful database write, so an import failure can leave a partial database as it does today; startup still fails and does not report initialization complete.

## Migration Plan

No data migration is required. Existing installations gain progress output on their next launch; API behavior and stored data remain unchanged.
