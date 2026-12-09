# Design

## Context

The repository already contains the four T7 package files under `skills/sermon-search/`. The T10 reader and annotation API run on the same loopback service. T7 checked package discovery and used fixture answers. T11 adds delivery and live answers.

## Goals / Non-Goals

**Goals**

- Keep one portable skill source and document installation for both local hosts.
- Record separate evidence for archive contents, HTTP behavior, and live Codex CLI responses.

**Non-goals**

- This change serves local installations. Public ChatGPT distribution and remote access are separate work.

## Decisions

- Rename the source directory to `skills/message-search/` and set the skill's frontmatter name to `message-search`. Build a ZIP from a fixed manifest of the four tracked files under one `message-search/` directory. Embed it in the application at build time so the download works outside the source checkout. Serve it as `message-search.zip` from the direct route and link to it from the reader.
- Document local project installation under `.agents/skills/message-search/` for Codex CLI and `.claude/skills/message-search/` for Claude Code. Document invocation using `$message-search` and `/message-search`, respectively, and how to supply a different loopback port. Verify live use through Codex CLI with access to the local service.
- Update the bundled reference for the actual v1 contract, including PATCH field presence, origin errors, and historical passage lookup. Verify relative reference links from the extracted archive.
- Use a temporary SQLite database seeded with fictional text. Exercise the live API directly for retrieval, annotation CRUD, and historical anchors. Run the worked questions in a real, signed-in local Codex CLI session after installing from the downloaded ZIP. Capture the commands or tool calls and enough output to verify each answer. Score citation resolution and evidence handling by behavior, since wording can vary between runs.

## Risks / Trade-offs

- A package created from the whole workspace could include unrelated files. Use a fixed manifest and inspect the downloaded entry list.
- Local authentication, session permissions, or network restrictions may prevent a live Codex CLI run. Report a blocked live check explicitly and keep its verification task open until the required run can be observed.
- The deployed binary contains the skill snapshot from build time. Rebuilding after an edit must refresh the ZIP.
