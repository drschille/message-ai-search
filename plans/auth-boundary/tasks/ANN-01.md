# Description

Expose annotation lists to all callers while retaining authenticated, owner-limited mutations.

# Acceptance criteria

- Unauthenticated callers can list annotations across owners and filter or sort them using the existing API contract.
- Create, update, and delete require a valid Auth0 identity.
- A signed-in user can mutate only annotations owned by that subject; cross-owner mutations resolve as not found.
- Legacy unassigned annotations remain readable and follow the existing explicit migration behavior for mutations.

# Notes

The user approved public annotation reads and sign-in for writes. Preserve owner-only edits from the current Auth0 design unless the user revises that decision.
