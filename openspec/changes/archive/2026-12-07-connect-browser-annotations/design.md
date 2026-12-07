# Design

## Context

T6 already has a dependency-free browser reader, canonical text rendering, passage links, and a fixture-backed browser smoke test. T8 serves the read API from a shared loopback router. T9 supplies annotation CRUD on that router. The read store keeps historical text versions and their shared logical passage identity.

## Goals / Non-Goals

**Goals**

- Keep search, the transcript, and saved notes and highlights usable through one live local server.
- Preserve exact selection offsets and old passage links across annotation edits and transcript corrections.

**Non-goals**

- Transcript editing, cross-passage annotation writes, and reattaching a saved annotation to another passage version are outside T10.
- T11 owns serving the downloadable agent skill.

## Decisions

- **Serve the existing browser assets from the shared router.** Embed the checked-in HTML, CSS, and JavaScript in the service and expose explicit asset routes with the appropriate content types. Use the existing root route for both search and query-string passage links. A development-only server or filesystem lookup relative to the launch directory would impose a second run command or a working-directory dependency.
- **Keep selection and annotation controls separate from the transcript text nodes.** Map browser range boundaries within a single passage body to offsets in its canonical string. Capture the selection before a toolbar or editor steals focus. Obtain the quote from the canonical slice, including text between source spans. Use range anchors for free selections, and resolve span anchors already saved by other clients against the source spans. Render the annotation layers within the passage body without changing its text content or duplicating overlapping text. Insert note text as text, so its contents cannot become page markup.
- **Make a single passage the unit of an annotation.** Reject a selection crossing passage boundaries and keep the selection or draft available. The early API design discussed splitting a selection across passages. The agreed browser scope uses one annotation write per user action and avoids partial saves across passages.
- **Use one API-backed annotation view model for the open reader and Saved annotations view.** List saved annotations through the unfiltered route and open their stored passage IDs directly. Match the stored anchor against that exact version and move focus or scroll it into view. Reconcile the visible reader and list after confirmed writes and refresh after reopen. Scope asynchronous reads and editor state to their active reader or annotation so late responses cannot affect a different passage.
- **Derive the version link from the store's logical passage identity.** In a single read snapshot, resolve the requested `passage_versions` row and its `logical_passages.current_version_id`. Preserve the requested version's text, citation, and spans. Return the current pointer only on the direct passage response. Display numbers are presentation metadata and can change; the logical ID provides the relation even when the old and current citations have different numbers. Existing databases already store the relation.
- **Open comparison on demand.** Reopen the original record when the user asks to compare, then follow the returned current ID when present. Keep the original annotation and both texts visible in the comparison, with content edits and deletions still targeting the saved annotation record. If the current version disappears during comparison, retain the original and explain the result. Never reuse a historical anchor's offsets on the new text.

## Risks / Trade-offs

- **Selection changes on focus or rerender** → Snapshot the selection against canonical text before opening an editor. Exercise backward selections, an emoji, text gaps, and overlapping highlights.
- **A mutation response arrives after navigation or is lost** → Apply UI changes to the matching state. For an unknown create outcome, refresh the list, retain the draft, and let the user decide whether to retry.
- **A transcript refresh races a mutation** → Use the API response as the authority. Keep the draft and reopen the relevant versions when the store rejects a superseded anchor.
