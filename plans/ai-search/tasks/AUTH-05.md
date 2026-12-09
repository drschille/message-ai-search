# Description

Integrate Auth0 Universal Login with the embedded browser and authenticated API calls.

# Acceptance criteria

- Present login before requesting sermon or annotation data when Auth0 is enabled; preserve no-login loopback behavior when it is disabled.
- Complete Auth0 login and logout with Authorization Code Flow and PKCE, and attach access tokens to every data API request.
- Offer Google and Microsoft when those social connections are enabled in the Auth0 application.
- Verify signed-out, signed-in, callback, logout, and API-token behavior in browser coverage.

# Notes

Auth0 owns provider credential handling; the browser must not store or receive a client secret.
