# Synthetic remote MCP pilot: operator runbook

No installation or deployment is performed by this repository. Templates end in .example so they cannot be loaded accidentally by normal unit/file discovery. Use an isolated Linux VM or test host, not the existing production deployment. All real credentials, messages and OA connections remain blocked. Do not copy production user tokens or cache. This pilot is read-only and serves synthetic data only.

## Preconditions
1. Exact revision CI green, reviewed lockfile and license inventory/native dependencies, independent security review, approved isolated host and two distinct non-root service identities. Build with reviewed Cargo.lock using scripts/check.sh. Install binaries root-owned and not writable by services.
2. Create dedicated daemon and gateway users/groups and a shared IPC group. Daemon owns private cache/key directory, gateway owns private introspection secret directory. Gateway supplementary shared group only. Use 0700 private directories, 0600 secret files. Generate a fresh fixture cache key with a cryptographic RNG; never reuse vault keys. Substitute actual UIDs in env templates. The daemon runtime directory is 0750 and the daemon socket is 0660. Gateway cannot read daemon cache or key files. Verify OS ACL with separate UIDs.
3. Use the systemd examples as review inputs, not an installer. Daemon is forced into --fixture, AF_UNIX only. Gateway uses HTTPS to the IdP and loopback to the trusted TLS proxy; enforce outbound egress to IdP/DNS separately. Check systemd-analyze verify and actual socket readiness; service ordering does not guarantee readiness. Daemon restart removes stale runtime directory only under operator-controlled systemd ownership. Stop gateway before daemon on rollback.
4. Authentik: dedicated OAuth application, explicit user/group access, exact immutable sub, dedicated client, authorization-code with S256 PKCE, exact redirect URI supplied by the actual ChatGPT/Codex registration UI, short-lived access tokens, scoped consent. Discovery and introspection endpoints must match the configured issuer. Token introspection access is scoped by provider, so the introspection client must actually be authorized for that provider. Never assume cross-provider access. See official Authentik docs and OpenAI plugin authentication docs linked below.
5. Run scripts/oauth_preflight.py with --issuer, --discovery and --introspection against the explicitly approved issuer; no token needed. PASS only proves metadata. Authentik must actually issue resource-bound tokens with exact audience URL and required claims described in REMOTE_MCP.md. Do not relax validation to client ID or skip missing claims. If Authentik cannot issue/return them, report BLOCKED and choose a reviewed compatible IdP or resource-bound mapping; no token substitution.
6. Traefik example assumes same host AND network namespace as the loopback listener. Kubernetes/Podman isolated network namespaces are not compatible with 127.0.0.1 across containers; do not replace loopback with 0.0.0.0. Use an explicitly reviewed co-located proxy or separate private network/TLS design. Verify TLS certificate, exact Host forwarding, entrypoint, rate limits, body/header/read/idle timeouts. The rate limit example is per source as seen by Traefik; it is not a global rate limiter. Do not log Authorization, request bodies, query strings, tokens or messages. Check configuration syntax on target Traefik version. Never expose daemon IPC over TCP.

## Acceptance
- Without a bearer token, POST /mcp returns 401 with resource_metadata. Discovery metadata contains exact resource and issuer. MCP tokens are stripped before SDK dispatch; no Zalo token at gateway.
- Use the supported ChatGPT/Codex registration flow (predefined client where supported) and actual callback URL. Obtain owner consent; never paste token into chat or shell history. Confirm app entitlement independently. If OAuth registration/discovery fails, stop without bypass.
- Initialize, list tools, call status, read conversation 8, search cache, deny conversation 9, reject wrong audience/scope/subject/expired/revoked token. Verify no write tools. Verify separate UID ACL, ingress/egress isolation and no sensitive logs. All fixtures must be labeled. Record only statuses, commit, timestamps and test verdicts, not credentials or conversation content.
- Rollback: disable pilot router, stop gateway and daemon, revoke pilot OAuth client/tokens at IdP, then remove fixture-only state per operator policy. Never remove shared SSO or production services.

References:
- https://docs.goauthentik.io/add-secure-apps/providers/oauth2/
- https://developers.openai.com/plugins/build/auth
- https://doc.traefik.io/traefik/reference/dynamic-configuration/file/
- https://doc.traefik.io/traefik/reference/routing-configuration/http/middlewares/inflightreq/
- https://modelcontextprotocol.io/specification/

This is a runbook and unexecuted deployment templates, not a deployed or certified service. Live OAuth, actual GPT client and real Zalo OA remain separate acceptance gates.

## Dependency evidence checkpoint
Batch 04b passed offline CI. See DEPENDENCY_REVIEW.md for exact reviewed-input hashes and unresolved release blockers. Do not mistake a green build for permission to deploy. Do not re-resolve or use a different lockfile as the tested dependency set.
