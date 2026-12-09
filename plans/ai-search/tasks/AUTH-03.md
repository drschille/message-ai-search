# Description

Add persistent annotation ownership and enforce it in every annotation operation.

# Acceptance criteria

- Add a nullable owner subject through a SQLite migration without deleting or rewriting existing annotation data.
- Associate new authenticated annotations with the validated Auth0 subject.
- Scope annotation listing, update, and delete operations to that subject; treat another user's record as not found.
- Keep existing unassigned annotations inaccessible by ID and absent from lists in authenticated mode.

# Notes

In unauthenticated loopback mode, retain the current local-store behavior.
