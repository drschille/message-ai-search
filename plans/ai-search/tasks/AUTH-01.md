# Description

Load Auth0 settings at runtime, require them before network exposure, and provide public browser bootstrap settings.

# Acceptance criteria

- Read the Auth0 issuer/domain, API audience, and browser client ID from server-side environment configuration.
- Permit loopback startup without Auth0, but refuse non-loopback startup when Auth0 configuration is missing or incomplete.
- Expose only the public Auth0 client settings required by the browser before login; never expose a client secret.

# Notes

Register the deployed origin's callback, logout, and allowed web origins in Auth0.
