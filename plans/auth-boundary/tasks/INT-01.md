# Description

Cover unauthenticated network startup, public data access, and protected annotation mutations in the integrated API and browser behavior.

# Acceptance criteria

- Verify network startup without Auth0 and successful unauthenticated search, vocabulary, passage reading, and annotation reads.
- Verify annotation writes reject absent or invalid identity and valid users can mutate only their own records.
- Verify signed-out browser browsing and sign-in for annotation mutations.
- Confirm the public API behavior and Auth0 setup guidance agree.

# Notes

AI/model invocation remains outside this plan because no AI endpoint exists yet. The Auth0 access contract for a future AI endpoint is recorded in AUTH-01.
