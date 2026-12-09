# Description

Align listener setup, Auth0 guidance, API behavior, and deployment privacy language with the approved access boundary.

# Acceptance criteria

- Document that network deployments can start without Auth0 and serve public non-AI APIs.
- Document that Auth0 is required for annotation mutations and future AI invocation, while annotation reads are public.
- Remove guidance that makes Auth0 a prerequisite for exposing search and reading.
- Keep Docker, Linux, and browser setup instructions consistent with runtime behavior.

# Notes

Update README.md, docs/ai-search-deployment.md, and API contract documentation where access behavior is described.
