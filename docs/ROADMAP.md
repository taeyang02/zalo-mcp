# Personal-first priority (owner direction 2026-12-07)

1. Local Personal snapshot adapter and STDIO MCP read/search, with synthetic tests. Authored, verification pending.
2. Local Rust build, actual MCP client debug, owner-controlled test data; complete source/lock/license/security review.
3. Investigate and obtain an authorized live personal inbox access path. No public authorized path identified yet. Live QR/session and sync are BLOCKED until platform authorization and independent protocol requirements are available.
4. If authorized, build independent live Personal provider, identity/session lifecycle, scoped sync, revocation and negative E2E tests. Never claim snapshot parity with live.
5. Remote pilot, consent, OAuth, least privilege and audited deployment. Writes disabled until separate approval design and verification.
6. OA remains optional; no further OA-specific feature expansion unless requested.

## Prior engineering backlog retained

# Engineering backlog (ordered by release gate)

## In progress — P0/P1
- [x] Original Rust workspace, read-only fixture MCP and explicit allowlist policy.
- [x] Independent development policy and initial provenance.
- [x] Implement authorized OA identity and bounded history adapter and local operator CLI.
- [x] Author parser/identity/ACL negative tests and CI bootstrap workflow.
- [ ] Compile, fix warnings/format, run tests, verify actual CI result.
- [ ] Commit and review Cargo.lock, cargo-deny policy, advisories, native dependency licenses and SBOM.

## P2 — actual security boundary
- [ ] Separate daemon with constrained IPC, peer credential checks, account/conversation/operation ACL.
- [ ] MCP gateway authenticates clients and enforces equivalent ACL; no credentials accessible.
- [ ] Local operator configuration, encrypted vault, per-account database and retention.
- [ ] Offline integration and attack-path tests for malformed IPC, cross-account IDs, replay and resource exhaustion.

## P3 — official integration
- [ ] Review OA permissions and terms; provision isolated authorized test OA.
- [ ] Live read-only E2E, error handling, rate limiting, token lifecycle.
- [ ] Independent human approval for write actions, audit, negative tests; no writes until approved.
- [ ] Admin UI, private deployment, monitoring.

## Separate feasibility track
- [ ] Personal account: identify legitimate authorized API path; no restricted upstream source reuse or bypass of platform restrictions. If unavailable, report unsupported instead of promising parity.

Do not mark tasks complete based solely on generated code. Every runtime gate requires actual evidence.

## Batch secure-foundation-01
- [x] Author local constrained IPC, daemon, gateway, dual conversation ACL, fixture and authorized OA provider wiring.
- [x] Author framed transport negative tests and process-level smoke tests.
- [ ] Batch CI, exact revision validation, independent review and separate OS identity E2E.
- [ ] Remaining: persistent encrypted storage and key lifecycle, OAuth/remote MCP, approval/write operations, admin UI, license audit, live authorization and E2E. Do not mark complete based on source alone.

- Batch 03927dc: 16 unit tests and both offline smoke tests passed; final format gate still pending (run 47778499855). No production acceptance.

## Batch encrypted-storage-02
- [x] Secure-foundation offline batch fully passed CI (89378fc).
- [x] Author encrypted cache, FTS5, expiry and separate credential vault with offline security tests.
- [x] Author resolved dependency inventory and CI artifact collection.
- [ ] Verify new batch CI, review Cargo.lock and native notices, commit approved lockfile.
- [ ] Integrate storage via bounded worker in daemon; opt-in caching, authenticated search, operator-only key provisioning/rotation and retention scheduling.
- [ ] OAuth/Authentik, remote MCP, independent approval, admin and deployment remain unimplemented.

## Batch storage-integration-03
- [x] Incorporate Batch 02 rustfmt output; all 21 preceding unit tests passed, final format gate pending combined CI.
- [x] Author opt-in cache, local search, key loading, metadata audit, retention and operator vault integration.
- [ ] Combined batch CI; lockfile and license review; independent security review; key rotation and audited deployment.
- [ ] Next: authenticated remote MCP/OAuth, scoped client identity, rate limits, approval workflow and admin UI.

## Batch remote-mcp-04
- [x] Batch 03 exact revision passed CI.
- [x] Author single-principal HTTP resource server, OAuth metadata, strict introspection and local mock tests.
- [ ] Combined CI, live Authentik compatibility, actual client OAuth discovery/registration, resource audience verification, dedicated isolated deployment and live authorized OA test.
- [ ] License audit, multi-principal RBAC, fair rate limits, approval, admin and independent security review remain pending.

## Batch mcp-pilot-04b
- [x] Author format corrections, expanded remote fixture test, no-store headers and OAuth preflight/deployment examples.
- [ ] Combined CI, target configuration verification, isolated authorized fixture deployment, live Authentik/GPT interoperability, independent review and dependency license gates.

## Pilot release gate
- [x] Batch 04b exact commit 7304bcb passed offline CI.
- [x] Download and verify exact dependency artifact; identify manual license review candidates.
- [ ] Inspect exact packaged license files, native linkage and notices; approve exceptions, run advisories, generate SBOM and commit reviewed lockfile.
- [ ] Isolated host deployment, live OAuth/ChatGPT fixture acceptance, authorized OA E2E remain blocked.

## Local debug
- [x] Author and exercise Python launcher with synthetic subprocess stubs (2/2).
- [ ] Build exact CI dependencies on local developer machine, run real Rust gates, register local Codex MCP and verify tool calls. No live Zalo or deployment until approved gates.
