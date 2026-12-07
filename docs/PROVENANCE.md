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

- Storage batch: independent schema, ACL, cache and vault code using rusqlite 0.43.0 (MIT candidate; https://github.com/rusqlite/rusqlite/blob/v0.43.0/Cargo.toml), SQLCipher Community Edition (BSD-style; https://www.zetetic.net/sqlcipher/community/), documented PRAGMA key/cipher_version (https://www.zetetic.net/sqlcipher/sqlcipher-api/index.html), SQLite FTS5. OpenSSL native linkage and exact bundled SQLCipher source, licenses and required notices are pending review. Temporary test directory crate and all resolved transitive/build dependencies pending review. No redistribution or release until approved.

- Batch 03: original first-party daemon/cache integration, metadata audit, file-based key loading and operator CLI; no new external crates declared. Dependencies, native notices, exact lockfile and independent source review remain pending.

- Batch 04: original gateway authorization and tests using official rmcp 3.12.1 SDK and public MCP authorization specification, https://modelcontextprotocol.io/specification/ ; SDK transport docs https://docs.rs/crate/rmcp/3.12.1 ; Authentik OAuth documentation https://docs.goauthentik.io/add-secure-apps/providers/oauth2/ ; RFC 7662, RFC 9728. Added axum 0.8 candidate dependency and enabled reqwest form and rmcp HTTP transport. Exact resolved dependencies and notices pending review. No external Zalo source reused.

- Pilot batch 04b: first-party HTTP/IPC fixture tests, metadata preflight and deployment templates based on official OpenAI plugin auth, Authentik OAuth and Traefik file provider docs referenced in PILOT.md. Existing tempfile candidate used for test only; no new production dependencies.

- Pilot release review: downloaded CI artifact 16045707324 and checked GitHub digest, exact lock hash and 230 external package name/version pairs. Original conservative evidence checker; no new dependency. Unicode/CDLA/SQLCipher primary references recorded in DEPENDENCY_REVIEW.md, pending exact-source review.

- Personal-first batch: original local snapshot schema, parsing, read/search, gateway projection, launcher and synthetic fixtures. Official Zalo Social/Open APIs, terms and backup docs referenced in PERSONAL.md. No upstream Zalo client source, private protocol, native backup decoding or account secrets. Existing serde dependency declared directly in daemon; no new external crate. Lock/source review pending.

- Local Docker development: original Dockerfile/Compose and synthetic launcher. Official Rust Debian image and Docker CLI docs referenced in DOCKER_DEBUG.md; base image and OS package license/SBOM/vulnerability review remain pending for any release. No new Rust dependency.
