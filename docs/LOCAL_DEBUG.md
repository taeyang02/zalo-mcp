# Local debugging — synthetic data only

No deployment, public endpoint, OAuth credentials or live Zalo account is required. The Python development launcher starts the Rust fixture daemon and STDIO gateway, creates temporary 0700 state and a random 0600 cache key, passes an explicit minimal child environment, leaves MCP stdout uncontaminated and cleans up processes/state on normal exit or handled termination. Both run as the same local UID; this is not a production security boundary. SIGKILL, OS crash, or external filesystem changes can prevent cleanup. No live data.

## Docker alternative (recommended on macOS)

See [DOCKER_DEBUG.md](DOCKER_DEBUG.md) for native ARM64 Docker build, full local CI and synthetic personal STDIO. No host Rust installation needed.

## macOS / Linux developer build

Install Rust >=1.89, Python 3.11+, OpenSSL development libraries and pkg-config. On macOS with Homebrew: `brew install rust python openssl@3 pkg-config`. Check the installed versions and set `PKG_CONFIG_PATH="$(brew --prefix openssl@3)/lib/pkgconfig"` if needed. Do not modify production hosts.

Checkout batch/local-debug. Download dependency-review-inputs from successful CI run 47788834760, artifact 16045707324. Verify archive and Cargo.lock SHA-256 against docs/DEPENDENCY_REVIEW.md; copy exact Cargo.lock into the workspace only for isolated developer testing, never silently re-resolve or commit it as approved. License review remains open; no redistribution or live credentials. Run cargo build --workspace --locked and the existing offline gates (scripts/check.sh); record actual outcomes. For macOS, note the Linux CI does not certify platform compatibility.

```sh
python3 scripts/test_local_fixture.py -v
python3 scripts/local_fixture.py
```

The second command runs STDIO and expects MCP JSON-RPC, not a human interactive shell. For a local GPT-based Codex CLI client, register a separate fixture server (use absolute Python and repository paths):

```sh
codex mcp add zalo-local -- "$(command -v python3)" "$PWD/scripts/local_fixture.py"
codex mcp list
```

Alternatively add the equivalent STDIO command/args via the client's MCP settings. Start Codex and ask it to call zalo_status, list conversations, read conversation 8, search for fixture text after reading, and verify conversation 9 is denied and no write tools exist. Confirm mode is synthetic_fixture and no live connection. Never feed secrets to the client. Remove the local MCP entry after testing if desired.

ChatGPT web remote MCP requires an externally reachable authenticated HTTPS endpoint; it cannot directly access this STDIO process or your Mac's localhost. Do not expose a tunnel as a workaround before approval. Actual local Codex registration and Rust execution on macOS have not yet been verified. See docs/PILOT.md for the later isolated remote deployment.

## Evidence

Sandbox on 2026-12-07: cargo/rustc, Docker/Podman absent, DNS lookup of GitHub/crates.io/Rust distribution hosts returned no addresses. Executed the Python launcher tests with explicit synthetic subprocess stubs: 2/2 PASS (private key permissions/length, minimal environment, IPC socket, stdout separation, missing binaries fail closed). Not a Rust runtime test. Latest actual Rust evidence remains CI 47788834760 on Linux, 28/28. No new hosted CI, server deployment or real GPT connection performed.
