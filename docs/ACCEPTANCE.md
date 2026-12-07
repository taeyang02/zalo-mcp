# Acceptance ledger

Verdict: PARTIAL — NOT READY FOR PRODUCTION.

- Offline MCP/policy foundation and independent read-only OA operator adapter authored.
- First CI run [47775699828](https://github.com/taeyang02/zalo-mcp/actions/runs/47775699828) failed: reqwest 0.13.2 requires the opt-in query feature; rustfmt also reported differences. Build and MCP smoke were skipped; clippy hit the same compile error.
- Follow-up: enable query feature, apply the rustfmt diffs from CI and add a no-network request encoding regression test. Re-run CI; no PASS asserted until the result is observed.
- CI generated a temporary lockfile successfully, but no reviewed lockfile is committed. Dependency/license review, SBOM and advisory checks remain pending.
- OA read-only HTTP adapter is implemented but not verified against live OA. No Personal integration, daemon separation, encrypted storage, OAuth, approval, admin or deployment yet.
- No actual Zalo credential used or production deployment performed. No SSH access to the user server established.
- Repository public; no live data/secrets in Git.
- No upstream implementation intentionally copied; independent provenance review pending. Project license and platform authorization review pending.

Next: verify follow-up CI and fix remaining errors; commit and review the lockfile, then implement restricted IPC and daemon isolation. Live and security gates remain mandatory.

## CI execution policy update

- Follow-up GitHub Actions run [47776305102](https://github.com/taeyang02/zalo-mcp/actions/runs/47776305102) concluded success for commit cdaf2ff (bootstrap checks only; not a live or license acceptance).
- Owner requires local-first validation before Git pushes. Automatic push/PR workflows are disabled; manual GitHub Actions runs require owner approval. No automatic cloud compute spending.
- ChatGPT execution environment checked: cargo/rustc absent and DNS to crates.io and Rust distribution unavailable. Local Rust gate remains BLOCKED until an authorized runner is available. No new Rust implementation is included in this policy-only change.

## Batch secure-foundation-01 (staging)
- New constrained Unix socket IPC, pinned UID checks on both sides, bounded framing/deadlines/concurrency, daemon and MCP gateway allowlist intersection, fixture/explicit authorized OA modes, reuse of credential loader, process E2E and negative tests authored.
- No local Rust toolchain available. This is a staging branch only; one hosted batch CI is authorized by the owner for validation. Do not merge into main until actual test and formatting evidence is reviewed. No automatic CI on main.
- Tests use the same UID for convenience; actual distinct OS-user deployment and filesystem/egress boundary are not verified. No live OA calls, no Personal protocol, no persistent encrypted vault, OAuth, write approval, admin UI or production deployment.

### Batch CI correction

- [Batch run 47777920940](https://github.com/taeyang02/zalo-mcp/actions/runs/47777920940) failed on a real security regression: internally tagged Serde unit variant `Status` accepted an unknown field despite `deny_unknown_fields`. Daemon tests (2/2) and Clippy passed; IPC tests (3/4) and rustfmt failed. Build/smoke were skipped.
- Change `Status` to a strict empty struct variant, preserve the valid wire shape, extend negative cases and peer UID tests, apply the exact rustfmt diff, and strengthen the CLI authorization assertion. No tests disabled. Follow-up CI remains pending at authoring time; not production ready.

- [Run 47778499855](https://github.com/taeyang02/zalo-mcp/actions/runs/47778499855) for 03927dc: all 16 Rust unit tests, build, MCP smoke, IPC + gateway smoke, CLI authorization assertion and Clippy passed. Only rustfmt failed on a single assertion layout. This follow-up applies the exact formatting diff; final CI remains pending. No live API or separate UID deployment verified.

## Storage batch
- Secure-foundation run [47778936374](https://github.com/taeyang02/zalo-mcp/actions/runs/47778936374) passed all 16 unit tests, build, both offline E2E suites, ACL assertion, Clippy and rustfmt for 89378fc.
- New storage crate: SQLCipher v4 required, per-account and purpose binding, owner-only file checks, literal FTS5 search, per-conversation ACL, cache expiry, separate operator vault with token validation. Tests authored for wrong keys, plaintext markers, FTS, expiry, symlinks and vault clear.
- Staging only. No local Rust toolchain; one batch CI pending. Storage and vault are not yet connected to daemon or exposed through MCP. No real credentials or messages stored. No key provisioning/rotation, cross-UID E2E, live account, retention scheduler, backup/restore or production acceptance. Lockfile and license review pending.

## Batch 03 (staging)
- Batch 02 run [47779831105](https://github.com/taeyang02/zalo-mcp/actions/runs/47779831105): 21/21 Rust unit tests, both offline E2E suites, build, authorization, Clippy and dependency inventory (221 candidates) passed; format failed. Applied 8 exact rustfmt hunks in this batch.
- Implemented opt-in cache in daemon, separate fixture/OA stores, strict raw key file loader, bounded blocking worker, periodic retention, local cached search through gateway and daemon ACL, metadata-only read/search audit, operator vault import/clear and optional vault token loading. Offline regression and process smoke tests authored. No live account used.
- Batch 03 is not yet built/tested. One combined hosted CI is authorized; main remains unchanged. No key rotation, external vault integration, tamper-evident audit, complete request audit, distinct OS-UID E2E, OAuth, remote MCP, Personal API, live E2E or production deployment. Review of native and resolved dependency licenses remains pending; not production ready.

### Batch 03 correction
- [Run 47782222708](https://github.com/taeyang02/zalo-mcp/actions/runs/47782222708) for 4813d89: 23/23 unit tests, build, offline MCP, IPC fixture with and without cache, operator vault smoke, authorization, and inventory artifact passed. Clippy rejected a collapsible nested if; rustfmt rejected 10 diff hunks. This correction uses an explicit early return and match without changing audit denial semantics, and applies the exact rustfmt diff. Follow-up validation pending; no live Zalo or production clearance.

## Batch 04 (staging)
- Batch 03 run [47782719947](https://github.com/taeyang02/zalo-mcp/actions/runs/47782719947) for 89483dd passed all 23 unit tests, build, MCP/IPC/cache/vault smoke, ACL, Clippy and rustfmt.
- Added SDK Streamable HTTP, loopback-only bind, RFC 9728 metadata and bearer challenge, HTTPS introspection against pinned issuer origin, exact resource audience, subject/client/scope/expiry checks, no token forwarding, bounded introspection response/concurrency, stateless legacy mode, host and Origin checks. Single configured OAuth principal and client only. Mock introspection and HTTP initialize test authored, no live identity provider tested.
- CI for this staging revision pending. Authentik must provide verified introspection claims including exact resource URL audience, issuer, bearer token type, expiry, subject, client ID and zalo.read. Do not weaken validation if incompatible; confirm actual issuer/claims and resource indicator support before live test. No remote deployment, GPT client registration, live Zalo data, key rotation, rate-limit fairness, full security/dep audit or production acceptance.

## Remote pilot batch 04b (staging)
- [Run 47784542430](https://github.com/taeyang02/zalo-mcp/actions/runs/47784542430) for 4e6eba6 passed 28/28 tests, build, all prior smoke suites, Clippy and inventory (230 candidates); rustfmt alone failed. Applied 5 exact rustfmt hunks, restoring redacted synthetic bearer literals from source.
- Expanded mock IdP HTTP test to protected resource metadata, revoked token denial, tools/list, gateway ACL and authorized tool call through mock Unix IPC. Added no-store headers, public OAuth metadata preflight with offline fixture, isolated fixture-only systemd and Traefik examples, and runbook.
- This is not a live deployment or true end-to-end Authentik/GPT/Zalo test. HTTP-to-IPC test uses a synthetic IPC peer; existing separate process smoke exercises real daemon. New tests/format/config templates await CI and target verification. No owner secrets, live accounts or production host used. Lockfile/native license audit pending.

## Pilot release review
- [Run 47788834760](https://github.com/taeyang02/zalo-mcp/actions/runs/47788834760) passed all steps, including expanded remote fixture HTTP-to-IPC, OAuth metadata preflight, build, previous smoke, lint and formatting. Live Authentik/GPT/Zalo still untested.
- Actual dependency artifact 16045707324 downloaded and SHA-256 verified; 230 external packages matched lock/inventory by name/version. See DEPENDENCY_REVIEW.md for unresolved expressions/native obligations and exact hashes. No license clearance or vulnerability PASS; Cargo.lock not yet committed. Review-only branch, no hosted CI triggered.

## Local debug checkpoint
- Added developer-only STDIO fixture launcher, two Python subprocess-stub tests and local runbook. Sandbox tests 2/2 PASS; not a real Rust runtime or GPT connection. Rust toolchain and network unavailable in sandbox. No new Rust changes or hosted CI, no server deployment. Exact previous Linux CI remains green at 7304bcb; local macOS runtime and Codex actual tool calls remain pending.

## Personal-first checkpoint
- Owner changed primary goal to personal conversations. Authored local user-provided JSON snapshot provider, account/ACL checks, strict bounds, local launcher and MCP smoke tests; no live login, QR or automatic sync. No private protocol or new external dependency. Source and tests pending actual local Rust execution; no new CI. Last green Rust CI remains 7304bcb (28 tests). Personal live path BLOCKED pending authorized access and independent review.

## Docker local development
- Added non-root native multi-architecture development image, restricted build context, isolated Compose CI and synthetic personal STDIO launcher. No Rust source changes, no secrets, live accounts, host mounts, published ports or hosted CI. Docker daemon unavailable here; actual image build, configuration validation, CI and MCP session pending on developer machine.
