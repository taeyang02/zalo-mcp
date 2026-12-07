# Personal-first direction

Primary target is Zalo personal conversations; OA is optional. See [Personal provider and live access boundary](docs/PERSONAL.md). Current personal mode is an offline user-supplied snapshot, NOT a live personal inbox integration.

# zalo-mcp-rs

Security-first Rust MCP integration project. **PARTIAL — NOT READY FOR PRODUCTION.**

Current milestone: offline STDIO MCP with explicit synthetic demo mode, exact conversation ACL, bounded reads, no write tools, no credentials, no live Zalo network integration.

## Docker local development (recommended on macOS)

No host Rust toolchain required. From the repository root run `docker compose build ci` then `docker compose run --rm --no-deps ci`. See [Docker debug and Codex STDIO](docs/DOCKER_DEBUG.md). Synthetic personal snapshot only; no live login. Docker path not yet executed.

## Local verification

Requires Rust >=1.89 and Python 3. From a clean development checkout:

```sh
cargo generate-lockfile
cargo fmt --all
bash scripts/check.sh
```

Review and commit the generated lockfile before release. Default mode denies all conversation reads; `--demo` explicitly enables only the synthetic demo conversation. Launch the built binary as an MCP client child process; stdout is reserved for MCP messages.

See [architecture](docs/ARCHITECTURE.md), [acceptance status](docs/ACCEPTANCE.md), [engineering rules](AGENTS.md).
Do not connect a real Zalo account yet. No verified build or live test is claimed.

## Independent development

This is a new Rust implementation, not a fork or language port. The project must not incorporate restricted upstream code. See [policy](docs/INDEPENDENT_DEVELOPMENT.md) and [provenance](docs/PROVENANCE.md). Third-party dependency obligations remain applicable. No claim of affiliation with Zalo or freedom from all legal claims is made.

## Staging batch

See [local daemon and IPC](docs/IPC.md) for the new read-only gateway and fixture workflow. These changes are on a staging branch pending CI; no claim of live connectivity or production readiness.

## Storage batch (staging)

See [encrypted cache and vault](docs/STORAGE.md). Rust >=1.89 and system OpenSSL development libraries are required for this batch. Storage APIs are offline libraries pending daemon integration and verification. No live credentials are required for tests.

## Batch 03 staging

See [cache integration and operator vault](docs/CACHE_INTEGRATION.md). No live integration is verified; use synthetic fixture only before release review.

## Remote MCP staging

See [Remote MCP and OAuth configuration](docs/REMOTE_MCP.md). Single-principal read-only HTTP transport; no verified live identity provider or ChatGPT connection yet.

## Synthetic pilot

See [isolated pilot runbook](docs/PILOT.md) and deploy/pilot examples. No deployment has occurred; live OAuth and GPT remain unverified.

## Local debugging

See [local fixture launcher and Codex runbook](docs/LOCAL_DEBUG.md). Developer-only synthetic STDIO setup; no public endpoint and no live Zalo data.
