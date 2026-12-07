# Tasks

## 1. Prepare and serve the package

- [x] 1.1 Rename the skill source directory and frontmatter name to `message-search`. Document installation and invocation as `$message-search` in Codex CLI and `/message-search` in Claude Code. Update the bundled API reference and examples and verify their routes, status codes, and package-relative links.
- [x] 1.2 Package the four skill files under a single `message-search/` directory and serve `message-search.zip` from `/downloads/message-search.zip` with attachment headers. Verify the reader download link, exact archive contents, and extraction when the server runs outside the checkout.

## 2. Verify the installed skill against the live service

- [x] 2.1 Seed a disposable database with fictional passages and run scripted checks against the Rust service for health, search, exact citation retrieval, annotation create/list/edit/delete, and lookup of an original annotation after a correction. Document the repeatable test setup and verify the database can be discarded after the run.
- [x] 2.2 Start a live Codex CLI session from a fresh extraction and invoke the installed skill. Verify that one model-generated answer retrieves the exact passage before quoting and citing it and that a second answer reports insufficient evidence. Record verifiable results using fictional content.
- [ ] 2.3 Repeat clean extraction and the two live answer checks in Claude Code. Verify that the downloaded reference files resolve and record verifiable results using fictional content.
