# Description

Allow the reader's public workflows without login and request sign-in only for protected actions.

# Acceptance criteria

- A signed-out user can search, open sermons and passages, and view annotations without a sign-in prompt.
- Annotation create, edit, and delete actions require sign-in and send the authenticated token.
- AI controls, when added, request sign-in only when the user invokes AI.
- Browser coverage verifies the signed-out public flow and authenticated annotation mutation flow.

# Notes

The current browser flow gates all data access on Auth0; remove that global gate while retaining the login flow for protected actions. No AI controls are added by this task.
