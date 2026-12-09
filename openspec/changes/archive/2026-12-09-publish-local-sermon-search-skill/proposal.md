# Proposal

## Why

T7 supplies a local search skill in the repository. T11 publishes it as `message-search` and verifies that a freshly installed copy works with the running Message Search service.

## What Changes

- Offer the `message-search` skill as one self-contained ZIP through a reader link and the direct same-origin URL `/downloads/message-search.zip`.
- Document local installation and invocation for Codex CLI and Claude Code and align the bundled reference with the live API.
- Verify live model-generated answers in Codex CLI against a disposable corpus, covering a supported answer with a resolvable citation and an answer that reports insufficient evidence.
- Exercise citation lookup and annotation workflows independently against the live API so service behavior can be checked separately from agent output.

## Capabilities

### New Capabilities

### Modified Capabilities

- `sermon-agent-skill` adds local delivery, installation instructions for Codex CLI and Claude Code, and live verification in Codex CLI.

## Impact

T11 uses the T7 package, T8 and T9 API, and the T10 reader for the link. The service and the download stay on loopback. Evaluation uses fictional passages and a disposable database.
