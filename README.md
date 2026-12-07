# zalo-mcp-rs

Security-first Rust MCP integration project. **PARTIAL — NOT READY FOR PRODUCTION.**

Current milestone: offline STDIO MCP with explicit synthetic demo mode, exact conversation ACL, bounded reads, no write tools, no credentials, no live Zalo network integration.

## Local verification

Requires Rust >=1.88 and Python 3. From a clean development checkout:

```sh
cargo generate-lockfile
cargo fmt --all
bash scripts/check.sh
```

Review and commit the generated lockfile before release. Default mode denies all conversation reads; `--demo` explicitly enables only the synthetic demo conversation. Launch the built binary as an MCP client child process; stdout is reserved for MCP messages.

See [architecture](docs/ARCHITECTURE.md), [acceptance status](docs/ACCEPTANCE.md), [engineering rules](AGENTS.md).
Do not connect a real Zalo account yet. No verified build or live test is claimed.
