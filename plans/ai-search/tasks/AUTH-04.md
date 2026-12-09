# Description

Give operators a deliberate way to assign pre-Auth0 annotation records to one selected Auth0 account.

# Acceptance criteria

- Add a documented operator command that assigns only unowned annotations to the selected Auth0 subject.
- Preserve annotation IDs, anchors, content, and timestamps during migration.
- Make the operation transactional and safe to rerun when no unassigned rows remain.
- Verify that Auth0 users cannot access the records before assignment and the selected user can after assignment.

# Notes

Never assign legacy annotations automatically to the first user who signs in.
