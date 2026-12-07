# Provenance ledger

Initial record: 2026-12-07. This is an evidence register, not a completed audit.

| Material | Origin / purpose | Review status |
|---|---|---|
| Initial workspace, policy crate and offline MCP fixture | Newly authored in this project using owner requirements and generic Rust/MCP patterns | Pending independent source review |
| MCP SDK usage | Official Rust MCP SDK documentation and examples, https://github.com/modelcontextprotocol/rust-sdk; pinned rmcp 3.12.1 | Verify published package and exact license/notice requirements |
| Synthetic messages and ACL tests | Independently authored test inputs; no real Zalo data | Pending independent review |
| Prior research on external Zalo MCP and CLI | Research agent inspected third-party source and documentation before project initialization | Disclosed; no reuse authorized; exclude from fresh implementation agent context |
| Rust dependencies, native libraries, build inputs | Cargo manifests; lockfile and resolved graph not yet generated | BLOCKED: full version/license/SBOM review pending |
| Zalo OA API | Official developer portal, https://developers.zalo.me/ | Candidate only; terms and permissions review pending |
| Zalo Personal adapter | Not implemented | BLOCKED: authorized access path and platform terms review |

For each future dependency or specification, record exact version/revision, origin, applicable license, required notices, purpose, reviewer, and approval evidence. Record uncertainty explicitly. Never claim a complete inventory before reviewing the resolved dependency graph. Project license remains undecided by owner.

- OA adapter: independently authored against the official OA endpoints listed in `docs/OA_PROVIDER.md`; not live verified. Exact reqwest 0.13.2 API feature verified from https://github.com/seanmonstar/reqwest/blob/v0.13.2/Cargo.toml. Dependency license review is pending.

- Secure-foundation batch: original generic bounded length-prefixed JSON IPC, Linux/Unix socket peer identity and layered ACL design; uses existing Tokio/Serde and first-party OA adapter only. No referenced upstream Zalo implementation used. No new external crate declared. Resolved graph and independent review remain pending.
