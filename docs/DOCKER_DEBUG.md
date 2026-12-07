# Local Docker development — synthetic personal snapshot only

Requires Docker Desktop with Compose v2 on macOS, or Docker Engine + Compose v2 on Linux. No host Rust, Cargo, OpenSSL or Python installation required. The official Rust Debian image supports ARM64 and AMD64; Docker chooses the native platform. No image published, no host mounts, no public ports and no real Zalo data. Build downloads dependencies; runtime containers use network_mode none (loopback inside the container is still available to mock HTTP tests). Both fixture processes use the same non-root UID; not a production identity boundary.

From the repository root:

```sh
docker compose version
docker compose config -q
docker compose build ci
docker compose run --rm --no-deps ci
```

The image builds the Rust workspace and fetches locked dependencies. If no lockfile is supplied it generates an unreviewed debug-only one in the image; a supplied lockfile is preserved and build fails if inconsistent. The base tag and OS packages are not yet digest/version pinned; this is not a release or reproducibility guarantee. Local CI runs the existing full test script, including rustfmt, clippy and actual personal snapshot MCP smoke, without GitHub Actions. A failure is a failure: do not skip formatting or other gates. The CI container is disposable; source edits inside it do not alter the host checkout. Fix source on the host, then rebuild. To retrieve formatter suggestions after an initial build, run `docker compose run --rm --no-deps ci cargo fmt --all -- --check`. To inspect exact bootstrap lockfile, run `docker compose run --rm -T --no-deps ci cat Cargo.lock > /tmp/zalo-debug-Cargo.lock`; this is evidence, not approved for release.

After CI passes, launch a synthetic personal MCP session:

```sh
docker compose run --rm -T --no-deps mcp
```

This waits for MCP JSON-RPC on stdin, not human shell commands. Stop with Ctrl-C. For Codex use a direct Docker STDIO process (no pseudo-terminal and no compose progress output), after image build:

```sh
codex mcp add zalo-personal-local -- "$(command -v docker)" run --rm -i --init --pull=never --network=none --read-only --cap-drop=ALL --security-opt=no-new-privileges --tmpfs /tmp:rw,nosuid,nodev,mode=1777,size=64m zalo-mcp-local:dev python3 scripts/docker_personal.py
codex mcp list
```

Restart Codex, call status, list conversations, read 8 and 9, search 8 for HỌP, deny unlisted 10, and check no write tools exist. Data is explicitly synthetic; connected=false. No real QR login or Zalo sync. ChatGPT web cannot access the local STDIO container directly. No tunnel or production deployment is part of this change. Do not mount real snapshots or pass tokens.

References: https://hub.docker.com/_/rust/ ; https://docs.docker.com/reference/cli/docker/compose/run/ ; https://docs.docker.com/reference/cli/docker/container/run/ .

Verification: Docker daemon/toolchain unavailable in ChatGPT sandbox. New Dockerfile, Compose and actual container build/test are not executed here. No hosted CI triggered. Latest previously verified Rust CI remains Batch 04b; the Personal provider and Docker path require local verification.
