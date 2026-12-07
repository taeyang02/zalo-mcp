# Remote MCP read-only test (staging)

The Rust gateway acts as an OAuth resource server, not an authorization server. It uses the rmcp SDK Streamable HTTP transport in stateless mode, with a legacy initialization path. Start with `zalo-mcp --http`; the default STDIO behavior remains. No writes.

Configure the existing IPC gateway variables ZALO_SOCKET, ZALO_DAEMON_UID, ZALO_ACCOUNT_ID, ZALO_ALLOWED_IDS. Separately configure:

| Variable | Example / requirement |
|---|---|
| ZALO_HTTP_BIND | 127.0.0.1:8765 (loopback only) |
| ZALO_MCP_RESOURCE | https://mcp.example.invalid/mcp |
| ZALO_OAUTH_ISSUER | https://sso.example.invalid/application/o/zalo-mcp/ (exact discovered issuer) |
| ZALO_OAUTH_INTROSPECTION_URL | https://sso.example.invalid/application/o/introspect/ (same origin as issuer) |
| ZALO_OAUTH_CLIENT_ID | exact allowed OAuth client ID |
| ZALO_OAUTH_SUBJECT | exact allowed immutable subject |
| ZALO_OAUTH_INTROSPECTION_CLIENT_ID | confidential client authorized by IdP to introspect this token |
| ZALO_OAUTH_INTROSPECTION_SECRET_FILE | absolute path to owner-only secret file in private trusted directory |

The gateway secret is only for introspection, not an OA credential. Never forward an OAuth access token to the daemon or Zalo. Metadata is exposed at /.well-known/oauth-protected-resource/mcp and root equivalent. A missing/invalid token produces HTTP 401; wrong principal/client/scope produces 403; IdP failure 503. No identity from forwarded headers. Introspection on every request, no authorization cache. Eight concurrent authenticated operations; an external reverse proxy must provide request/connection rate limits and timeouts. Browser Origin headers are denied in this server-to-server staging mode. TLS termination and exact Host preservation must be done by a trusted same-host proxy. No public bind, CORS, or client-supplied endpoint.

Introspection must return active=true, exact issuer, exact resource URL audience (a string or singleton array), bearer token type, exp, subject, client_id, and scope zalo.read; optional nbf is checked. The IdP must issue an access token specifically for this resource. A generic Authentik client-ID audience does not meet this requirement; do not disable the audience check. Verify Authentik version, discovery, resource indicator/claim mapping and whether it returns all required claims; if it cannot, use a compatible authorization server or explicitly design a reviewed audience mapping. This staging build does not implement DCR, authorization-code exchange or refresh; those are IdP/client responsibilities. ChatGPT custom MCP entitlement and OAuth client registration/configuration need separate verification.

First deploy in isolated fixture mode only, not production. Do not supply real OA secrets until dependency/license audit, OS UID boundary, TLS/proxy, OAuth client registration, consent and live authorized test gates pass. No deployment has occurred. Mock IdP test uses synthetic claims only and does not certify Authentik compatibility.
